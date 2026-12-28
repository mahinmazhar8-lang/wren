//! Web requests: resumable downloads, checking for updates, and Wikipedia look-ups.
use crate::R;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{fs, io::{Read, Write}, path::Path, time::Duration};
use ureq::Agent;

const HF: &str = "https://huggingface.co";
pub const OFFLINE: &str = "Can’t reach the internet. Check your connection and try again.";

pub fn agent(total: Duration) -> Agent {
    #[allow(unused_mut)]
    let mut b = Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_global(Some(total))
        .http_status_as_error(false)
        .user_agent(concat!("Wren/", env!("CARGO_PKG_VERSION"), " (offline tutor app for Android)"));
    #[cfg(feature = "dev-ca")]
    if let Ok(pem) = std::env::var("WREN_CA").and_then(|p| fs::read(p).map_err(|_| std::env::VarError::NotPresent)) {
        use ureq::tls::{parse_pem, PemItem, RootCerts, TlsConfig};
        let certs: Vec<_> = parse_pem(&pem).filter_map(|i| if let Ok(PemItem::Certificate(c)) = i { Some(c) } else { None }).collect();
        b = b.tls_config(TlsConfig::builder().root_certs(RootCerts::new_with_certs(&certs)).build());
    }
    b.build().new_agent()
}

fn refused(status: u16) -> String {
    match status {
        429 | 500..=599 => "The download server is busy. Try again in a few minutes.".into(),
        _ => format!("The server answered with an error ({status})."),
    }
}

pub fn get_json(url: &str) -> R<Value> {
    let mut r = agent(Duration::from_secs(30)).get(url).call().map_err(|_| OFFLINE.to_string())?;
    if !r.status().is_success() {
        return Err(refused(r.status().as_u16()));
    }
    r.body_mut().with_config().limit(8 << 20).read_json().map_err(|_| "The server sent something unexpected.".to_string())
}

pub fn get_text(url: &str) -> R<String> {
    let mut r = agent(Duration::from_secs(30)).get(url).call().map_err(|_| OFFLINE.to_string())?;
    if !r.status().is_success() {
        return Err(refused(r.status().as_u16()));
    }
    r.body_mut().read_to_string().map_err(|e| e.to_string())
}

pub fn get_bytes(url: &str, limit: u64) -> R<Vec<u8>> {
    let mut r = agent(Duration::from_secs(30)).get(url).call().map_err(|_| OFFLINE.to_string())?;
    if !r.status().is_success() {
        return Err(refused(r.status().as_u16()));
    }
    r.body_mut().with_config().limit(limit).read_to_vec().map_err(|e| e.to_string())
}

#[derive(Clone, Debug, PartialEq)]
pub struct Remote {
    pub path: String,
    pub size: u64,
    pub sha: String,
}

/// Lists a model repository's files with their fingerprints.
pub fn list(repo: &str) -> R<Vec<Remote>> {
    let api = if repo.starts_with("datasets/") { format!("{HF}/api/{repo}") } else { format!("{HF}/api/models/{repo}") };
    Ok(parse_list(&get_json(&format!("{api}/tree/main?recursive=true"))?))
}

pub fn parse_list(v: &Value) -> Vec<Remote> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| {
            Some(Remote { path: f["path"].as_str()?.into(), size: f["size"].as_u64()?, sha: f["lfs"]["oid"].as_str()?.into() })
        })
        .collect()
}

pub fn file_url(repo: &str, path: &str) -> String {
    format!("{HF}/{repo}/resolve/main/{path}")
}

pub enum Got {
    Finished,
    Paused,
}

/// Downloads in pieces so a dropped connection or a closed app loses very little.
/// `progress` gets the bytes on disk and returns true to pause.
pub fn download(url: &str, part: &Path, size: u64, sha: &str, progress: &mut dyn FnMut(u64) -> bool) -> R<Got> {
    const PIECE: u64 = 32 << 20;
    let tag = part.with_extension("sha");
    if fs::read_to_string(&tag).ok().as_deref() != Some(sha) {
        // Nothing yet, or the file changed on the server since we started.
        let _ = fs::remove_file(part);
        fs::write(&tag, sha).map_err(disk)?;
    }
    let mut have = fs::metadata(part).map(|m| m.len()).unwrap_or(0);
    if have > size {
        fs::remove_file(part).map_err(disk)?;
        have = 0;
    }
    let mut failures = 0;
    while have < size {
        if progress(have) {
            return Ok(Got::Paused);
        }
        let last = (have + PIECE).min(size) - 1;
        let before = have;
        let result = piece(url, part, have, last, &mut have, progress);
        match result {
            Ok(true) => return Ok(Got::Paused),
            Ok(false) if have > before => failures = 0,
            r => {
                failures = if have > before { 1 } else { failures + 1 };
                if let Err(e) = &r {
                    if e.starts_with("There isn’t") {
                        return Err(e.clone());
                    }
                }
                if failures >= 5 {
                    return Err(r.err().unwrap_or(OFFLINE.into()));
                }
                for _ in 0..failures * 4 {
                    std::thread::sleep(Duration::from_millis(500));
                    if progress(have) {
                        return Ok(Got::Paused);
                    }
                }
            }
        }
    }
    progress(size);
    if hash(part)? != sha {
        let _ = fs::remove_file(part);
        let _ = fs::remove_file(&tag);
        return Err("The download was damaged on the way. Please try again.".into());
    }
    let _ = fs::remove_file(&tag);
    Ok(Got::Finished)
}

fn disk(e: std::io::Error) -> String {
    if e.raw_os_error() == Some(libc::ENOSPC) {
        "There isn’t enough free space on this phone.".into()
    } else {
        format!("The file could not be saved ({e}).")
    }
}

fn piece(url: &str, part: &Path, from: u64, to: u64, have: &mut u64, progress: &mut dyn FnMut(u64) -> bool) -> R<bool> {
    let r = agent(Duration::from_secs(300)).get(url).header("Range", format!("bytes={from}-{to}")).call().map_err(|_| OFFLINE.to_string())?;
    let status = r.status().as_u16();
    if status != 206 && !(status == 200 && from == 0) {
        return Err(refused(status));
    }
    let mut f = fs::OpenOptions::new().create(true).append(true).open(part).map_err(disk)?;
    let mut body = r.into_body().into_reader().take(to - from + 1);
    let mut buf = vec![0u8; 256 << 10];
    loop {
        let n = body.read(&mut buf).map_err(|_| OFFLINE.to_string())?;
        if n == 0 {
            return Ok(false);
        }
        f.write_all(&buf[..n]).map_err(disk)?;
        *have += n as u64;
        if progress(*have) {
            return Ok(true);
        }
    }
}

pub fn hash(p: &Path) -> R<String> {
    let mut f = fs::File::open(p).map_err(disk)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf).map_err(disk)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

pub fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

pub struct WebPage {
    pub title: String,
    pub text: String,
}

/// Looks the question up on Wikipedia. Only used when the person turned web look-ups on.
pub fn wikipedia(query: &str) -> R<Vec<WebPage>> {
    let base = "https://en.wikipedia.org/w/api.php?action=query&format=json&formatversion=2&prop=extracts&explaintext=1";
    let mut pages = parse_pages(&get_json(&format!("{base}&exintro=1&exlimit=3&generator=search&gsrlimit=3&gsrsearch={}", encode(query)))?);
    // The best match is worth reading beyond its introduction.
    if let Some(top) = pages.first_mut() {
        if let Ok(v) = get_json(&format!("{base}&titles={}", encode(&top.title))) {
            if let Some(full) = parse_pages(&v).into_iter().next() {
                top.text = full.text;
            }
        }
    }
    Ok(pages)
}

/// A photo anyone may use, with the credit its licence asks for.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub url: String,
    pub page: String,
    pub kind: &'static str,
    pub size: (u32, u32),
    pub credit: String,
}
/// Photos from Wikimedia Commons, the free library behind Wikipedia.
pub fn photos(query: &str) -> R<Vec<Found>> {
    let site = option_env!("WREN_PHOTOS").unwrap_or("https://commons.wikimedia.org");
    let q = format!("filetype:bitmap {query}");
    Ok(parse_photos(&get_json(&format!("{site}/w/api.php?action=query&format=json&formatversion=2&generator=search&gsrnamespace=6&gsrlimit=30&gsrsearch={}&prop=imageinfo&iiprop=url%7Csize%7Cmime%7Cextmetadata&iiurlwidth=1280&iiextmetadatafilter=LicenseShortName%7CArtist%7CCategories%7CImageDescription%7CRestrictions", encode(&q)))?))
}
pub fn parse_photos(v: &Value) -> Vec<Found> {
    // this is for children: nothing with these words in its name, description or categories
    const NO: &[&str] = &["nud", "naked", "sex", "genital", "penis", "vagina", "vulva", "breast", "erotic", "porn", "topless", "bikini", "lingerie", "fetish", "corpse", "cadaver", "dead bod", "execution", "massacre", "gore", "wound", "injur", "suicide", "torture", "surgery", "autopsy", "dissect", "swastika", "nazi", "weapon", "cigar", "smoking", "beer", "wine", "liquor", "whisky"];
    let plain = |s: &str| {
        let (mut o, mut tag) = (String::new(), false);
        for c in s.chars() {
            match c { '<' => tag = true, '>' => tag = false, c if !tag => o.push(c), _ => {} }
        }
        o.replace("&amp;", "&").replace("&quot;", "\"").replace("&#039;", "'").replace("&nbsp;", " ").split_whitespace().collect::<Vec<_>>().join(" ")
    };
    let mut p: Vec<_> = v["query"]["pages"].as_array().cloned().unwrap_or_default();
    p.sort_by_key(|x| x["index"].as_i64().unwrap_or(0));
    p.iter().filter_map(|x| {
        let i = &x["imageinfo"][0];
        let m = |k: &str| i["extmetadata"][k]["value"].as_str().unwrap_or("").to_string();
        let title = x["title"].as_str()?;
        let all = format!("{title} {} {}", m("Categories"), m("ImageDescription")).to_lowercase();
        let licence = m("LicenseShortName");
        let low = licence.to_lowercase();
        let free = low.contains("public domain") || low.starts_with("pd") || low.starts_with("cc0") || low.starts_with("cc by") && !low.contains("nc") && !low.contains("nd");
        let kind = match i["mime"].as_str()? { "image/jpeg" => "jpeg", "image/png" => "png", _ => return None };
        let (w, h) = (i["thumbwidth"].as_u64()? as u32, i["thumbheight"].as_u64()? as u32);
        let shape = w as f32 / h.max(1) as f32;
        if !free || NO.iter().any(|n| all.contains(n)) || w < 640 || !(0.8..2.4).contains(&shape) {
            return None;
        }
        let who: String = plain(&m("Artist")).chars().take(60).collect();
        let name: String = title.trim_start_matches("File:").rsplit_once('.').map_or(title, |n| n.0).chars().take(60).collect();
        Some(Found { url: i["thumburl"].as_str()?.into(), page: title.into(), kind, size: (w, h), credit: format!("{name}, {}, {licence}, Wikimedia Commons", if who.is_empty() { "unknown author" } else { &who }) })
    }).collect()
}

pub fn parse_pages(v: &Value) -> Vec<WebPage> {
    let mut p: Vec<_> = v["query"]["pages"].as_array().cloned().unwrap_or_default();
    p.sort_by_key(|x| x["index"].as_i64().unwrap_or(0));
    p.iter()
        .filter_map(|x| Some(WebPage { title: x["title"].as_str()?.into(), text: x["extract"].as_str()?.trim().into() }))
        .filter(|x| !x.text.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::net::TcpListener;

    /// A tiny file server that supports ranges and can hang up half-way.
    fn serve(data: Vec<u8>, cut_first: bool) -> String {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/f", l.local_addr().unwrap());
        std::thread::spawn(move || {
            let mut first = cut_first;
            for s in l.incoming() {
                let mut s = s.unwrap();
                let mut b = [0u8; 4096];
                let n = s.read(&mut b).unwrap();
                let req = String::from_utf8_lossy(&b[..n]).to_lowercase();
                let r = req.split("bytes=").nth(1).unwrap().split_whitespace().next().unwrap().to_string();
                let (a, z) = r.split_once('-').unwrap();
                let (a, z): (usize, usize) = (a.parse().unwrap(), z.parse().unwrap());
                let body = &data[a..=z];
                write!(s, "HTTP/1.1 206 Partial\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).unwrap();
                let send = if first { &body[..body.len() / 2] } else { body };
                first = false;
                let _ = s.write_all(send);
            }
        });
        url
    }

    #[test]
    fn resumes_after_a_drop_and_checks_the_result() {
        std::env::set_var("NO_PROXY", "127.0.0.1");
        let data: Vec<u8> = (0..3_000_000u32).map(|i| (i * 7 % 251) as u8).collect();
        let d = tempfile::tempdir().unwrap();
        let part = d.path().join("m.part");
        let src = d.path().join("src");
        fs::write(&src, &data).unwrap();
        let sha = hash(&src).unwrap();
        let url = serve(data.clone(), true);
        assert!(matches!(download(&url, &part, data.len() as u64, &sha, &mut |_| false).unwrap(), Got::Finished));
        assert_eq!(fs::read(&part).unwrap(), data);

        // pause, then carry on from the same place
        fs::remove_file(&part).unwrap();
        assert!(matches!(download(&url, &part, data.len() as u64, &sha, &mut |n| n > 500_000).unwrap(), Got::Paused));
        let kept = fs::metadata(&part).unwrap().len();
        assert!(kept > 500_000 && kept < data.len() as u64);
        let mut lowest = u64::MAX;
        download(&url, &part, data.len() as u64, &sha, &mut |n| { lowest = lowest.min(n); false }).unwrap();
        assert_eq!(lowest, kept);

        // damaged file is rejected and removed
        fs::remove_file(&part).unwrap();
        assert!(download(&url, &part, data.len() as u64, "00", &mut |_| false).is_err());
        assert!(!part.exists());
    }

    #[test]
    fn only_free_and_safe_photos() {
        let f = |t: &str, lic: &str, cat: &str, mime: &str| json!({"title": t, "index": 1, "imageinfo": [{"thumburl": "https://x/a.jpg", "thumbwidth": 1280, "thumbheight": 900, "mime": mime, "extmetadata": {"LicenseShortName": {"value": lic}, "Artist": {"value": "<a href='x'>Asha &amp; Co</a>"}, "Categories": {"value": cat}}}]});
        let v = json!({"query": {"pages": [f("File:Leaf.jpg", "CC BY-SA 4.0", "Leaves", "image/jpeg"), f("File:B.jpg", "CC BY-NC 2.0", "", "image/jpeg"), f("File:C.jpg", "CC0", "Nude people", "image/jpeg"), f("File:D.svg", "CC0", "", "image/svg+xml"), f("File:E.jpg", "Fair use", "", "image/jpeg")]}});
        let p = parse_photos(&v);
        assert_eq!(p.len(), 1);
        assert_eq!(p[0].credit, "Leaf, Asha & Co, CC BY-SA 4.0, Wikimedia Commons");
    }
    #[test]
    fn reads_wikipedia_answers() {
        let v = json!({"query":{"pages":[{"index":2,"title":"B","extract":"second"},{"index":1,"title":"A","extract":"first"},{"index":3,"title":"C","extract":""}]}});
        let p = parse_pages(&v);
        assert_eq!(p.iter().map(|x| x.title.as_str()).collect::<Vec<_>>(), ["A", "B"]);
    }
}
