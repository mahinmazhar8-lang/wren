//! Turns a file the person picked into plain text.
use crate::R;
use std::io::Read;

pub fn to_text(name: &str, bytes: &[u8]) -> R<String> {
    let ext = name.rsplit('.').next().unwrap_or("").to_lowercase();
    let text = match ext.as_str() {
        "pdf" => {
            // the PDF reader can panic on odd files
            std::panic::catch_unwind(|| pdf_extract::extract_text_from_mem(bytes)).ok().and_then(|r| r.ok()).ok_or("This PDF could not be read.")?
        }
        "docx" => docx(bytes).ok_or("This Word file could not be read.")?,
        "html" | "htm" => strip_tags(&String::from_utf8_lossy(bytes)),
        _ => {
            if bytes.iter().take(8000).any(|&b| b == 0) {
                return Err("Wren can read text, PDF and Word files, but not this one.".into());
            }
            String::from_utf8_lossy(bytes).into_owned()
        }
    };
    let text = if ext == "pdf" { crate::pdf::reflow(&tidy(&text)) } else { tidy(&text) };
    if text.chars().filter(|c| c.is_alphanumeric()).count() < 3 {
        return Err(if ext == "pdf" { "There is no text in this PDF. It may be a scan." } else { "This file has no text in it." }.into());
    }
    Ok(text)
}

fn docx(bytes: &[u8]) -> Option<String> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).ok()?;
    let mut xml = String::new();
    z.by_name("word/document.xml").ok()?.take(64 << 20).read_to_string(&mut xml).ok()?;
    Some(strip_tags(&xml.replace("</w:p>", "\n").replace("<w:tab/>", "\t").replace("<w:br/>", "\n")))
}

fn strip_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len() / 2);
    let mut rest = s;
    while let Some(i) = rest.find('<') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let low: String = rest.chars().take(8).collect::<String>().to_lowercase();
        let close = if low.starts_with("<script") { "</script>" } else if low.starts_with("<style") { "</style>" } else { ">" };
        match rest.find(close) {
            Some(j) => rest = &rest[j + close.len()..],
            None => {
                rest = "";
                break;
            }
        }
        if ["<p", "<br", "<div", "<li", "<h", "<tr", "</p", "</h"].iter().any(|t| low.starts_with(t)) {
            out.push('\n');
        }
    }
    out.push_str(rest);
    for (a, b) in [("&nbsp;", " "), ("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\""), ("&#39;", "'"), ("&apos;", "'"), ("&amp;", "&")] {
        out = out.replace(a, b);
    }
    out
}

fn tidy(s: &str) -> String {
    let mut out = String::new();
    let mut blank = 0;
    for l in s.lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")) {
        if l.is_empty() {
            blank += 1;
            continue;
        }
        if !out.is_empty() {
            out.push_str(if blank > 0 { "\n\n" } else { "\n" });
        }
        blank = 0;
        out.push_str(&l);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn reads_word_files() {
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
        z.start_file("word/document.xml", zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(b"<w:document><w:p><w:r><w:t>Hello &amp; welcome</w:t></w:r></w:p><w:p><w:t>Second line</w:t></w:p></w:document>").unwrap();
        let b = z.finish().unwrap().into_inner();
        assert_eq!(to_text("a.DOCX", &b).unwrap(), "Hello & welcome\nSecond line");
    }

    #[test]
    fn reads_html_without_scripts() {
        assert_eq!(to_text("a.html", b"<h1>Title</h1><script>var x='<p>';</script><p>Body text</p>").unwrap(), "Title\n\nBody text");
    }

    #[test]
    fn refuses_what_it_cannot_read() {
        assert!(to_text("a.jpg", &[0xff, 0xd8, 0, 0, 0]).is_err());
        assert!(to_text("a.pdf", b"not a pdf").is_err());
        assert!(to_text("a.txt", b"  \n ").is_err());
    }
}
