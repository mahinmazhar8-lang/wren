//! Wren's own voice, made on the phone itself: one girl for Hinglish and English, for any sentence.
//! The model is Supertonic 3 by Supertone (OpenRAIL-M), with its numbers packed smaller.
use crate::{device, hindi::{self, Lang}, lesson::Style, video::{Track, RATE}, R};
use ort::{session::Session, value::Tensor};
use std::{collections::HashMap, io::Read, path::Path, sync::OnceLock};
use unicode_normalization::UnicodeNormalization;

const URL: &str = "https://raw.githubusercontent.com/mahinmazhar8-lang/wren/main/voice/live";
/// Name, size and SHA-256 of each part. A part never changes once people have the app; a new one gets a new name.
pub const FILES: [(&str, u64, &str); 4] = [
    ("length", 1189239, "caf6316d600597bbded396722ed3b8a2a3f4fcb6854b786c763ae940c16d80f0"),
    ("words", 9666493, "01c2419be8eaf694bc236f1e9f3a44bb937102a516fef8d9208ea4da5838f483"),
    ("speech", 65404483, "522fc696922ec61ff4c14db66631e9edab6e8be33d96f0e7539d18be899b8bed"),
    ("sound", 25706346, "e60c9366e11047722ec982791c4a9964a1b340153bbc22dcd7cb466eff390f12"),
];
pub const SIZE: u64 = 101_966_561;
pub fn url(name: &str) -> String {
    format!("{}/{name}.onnx", std::env::var("WREN_VOICE_URL").unwrap_or(URL.into()))
}
/// How fast she explains a worked question.
pub const CAREFUL: f64 = 0.88;
/// And a lesson: slower than chatting, so there is time to look.
pub const THEORY: f64 = 0.92;
/// The girls to choose from, and the one people hear first.
pub const GIRLS: usize = 5;
pub const FIRST: usize = 2;
/// How many times the sound is refined. More takes longer; past this it hardly changes.
const STEPS: usize = 8;
const MAKES: f64 = 44_100.0;

struct Data {
    /// Letter -> its number in the model.
    letters: HashMap<u16, i64>,
    /// Two sets of numbers for each girl: how she sounds, and her pace.
    girls: Vec<(Vec<f32>, Vec<f32>)>,
}
fn half(b: &[u8]) -> f32 {
    let x = u16::from_le_bytes([b[0], b[1]]) as u32;
    let (s, e, m) = (x >> 15, x >> 10 & 31, x & 1023);
    let v = if e == 0 { m as f32 / 1024.0 / 16384.0 } else { (1.0 + m as f32 / 1024.0) * 2f32.powi(e as i32 - 15) };
    if s == 1 { -v } else { v }
}
fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(|| {
        let mut b = vec![];
        let _ = flate2::read::GzDecoder::new(&include_bytes!("../assets/voices.gz")[..]).read_to_end(&mut b);
        let u = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
        let n = u(0) as usize;
        let letters = (0..n).map(|k| (u(2 + k * 4), u(4 + k * 4) as i64)).collect();
        let f: Vec<f32> = b[2 + n * 4..].chunks_exact(2).map(half).collect();
        let girls = f.chunks_exact(50 * 256 + 8 * 16).map(|c| (c[..50 * 256].to_vec(), c[50 * 256..].to_vec())).collect();
        Data { letters, girls }
    })
}

/// A long text in pieces of one breath.
pub fn breaths(text: &str) -> Vec<String> {
    let mut o: Vec<String> = vec![];
    for s in text.lines().flat_map(|l| l.split_inclusive(['.', '!', '?', ';', ':', '।'])).map(str::trim).filter(|s| !s.is_empty()) {
        let sound = !s.chars().any(char::is_alphanumeric);
        match o.last_mut() {
            Some(l) if sound || l.chars().count() + s.chars().count() < 130 => {
                l.push(' ');
                l.push_str(s);
            }
            _ => {
                let mut cur = String::new();
                for w in s.split(' ') {
                    if cur.chars().count() + w.chars().count() > 190 {
                        o.push(std::mem::take(&mut cur));
                    }
                    if !cur.is_empty() {
                        cur.push(' ');
                    }
                    cur.push_str(w);
                }
                o.push(cur);
            }
        }
    }
    o
}

/// The model's numbers for a line of text.
fn numbers(text: &str, lang: Lang) -> Vec<i64> {
    let mut t = String::new();
    for c in text.nfkd() {
        match c {
            '–' | '—' | '‑' | '−' => t.push('-'),
            '“' | '”' => t.push('"'),
            '‘' | '’' | '´' | '`' => t.push('\''),
            '_' | '[' | ']' | '|' | '/' | '#' | '→' | '←' | '*' | '\n' | '\t' => t.push(' '),
            c if (c as u32) < 0x2000 || "…₹".contains(c) => t.push(c),
            _ => {}
        }
    }
    let mut t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    for c in [",", ".", "!", "?", ";", ":", "।"] {
        t = t.replace(&format!(" {c}"), c);
    }
    if !t.ends_with(['.', '!', '?', ';', ':', ',', '।', '"', '\'', ')']) {
        t.push('.');
    }
    let l = if lang.is_hi() { "hi" } else { "en" };
    format!("<{l}>{t}</{l}>").encode_utf16().filter_map(|c| data().letters.get(&c).copied()).collect()
}

/// 44,100 sounds a second down to the 24,000 the films use, `speed` times faster.
fn resample(w: &[f32], speed: f64) -> Vec<i16> {
    const HALF: isize = 20;
    let k = MAKES / RATE as f64 * speed;
    let cut = 0.94 / k;
    let n = (w.len() as f64 / k) as usize;
    (0..n).map(|j| {
        let p = j as f64 * k;
        let m = p.floor() as isize;
        let (mut s, mut g) = (0.0, 0.0);
        for i in m - HALF + 1..=m + HALF {
            let d = p - i as f64;
            let win = 0.5 + 0.5 * (std::f64::consts::PI * d / (HALF as f64 + 1.0)).cos();
            let a = std::f64::consts::PI * d * cut;
            let h = win * if a.abs() < 1e-9 { 1.0 } else { a.sin() / a };
            g += h;
            if let Some(x) = usize::try_from(i).ok().and_then(|i| w.get(i)) {
                s += *x as f64 * h;
            }
        }
        ((s / g).clamp(-1.0, 1.0) * 32_700.0) as i16
    }).collect()
}

pub struct Speech {
    length: Session,
    words: Session,
    speech: Session,
    sound: Session,
    seed: u64,
    /// Below 1 she takes her time, at the same pitch. For hard maths.
    pub pace: f64,
}
fn bad(e: impl std::fmt::Display) -> String {
    format!("Wren’s voice stopped working ({e}). Remove it in Models and download it again.")
}

impl Speech {
    pub fn load(dir: &Path) -> R<Speech> {
        static LIB: OnceLock<Option<ort::environment::Environment>> = OnceLock::new();
        let lib = LIB.get_or_init(|| {
            let p = std::env::var("WREN_ORT").unwrap_or("libonnxruntime.so".into());
            ort::init_from(p).ok()?.build().ok()
        });
        let Some(env) = lib else {
            return Err("Wren’s own voice doesn’t work on this phone. The phone’s voice is used instead.".into());
        };
        let open = |i: usize| -> R<Session> {
            Session::builder(env).map_err(bad)?.with_intra_threads(device::threads() as usize).map_err(bad)?.commit_from_file(dir.join(format!("{}.onnx", FILES[i].0))).map_err(bad)
        };
        Ok(Speech { length: open(0)?, words: open(1)?, speech: open(2)?, sound: open(3)?, seed: crate::seed(), pace: 1.0 })
    }
    /// Bell-curve noise, which the model shapes into speech.
    fn noise(&mut self) -> f32 {
        let mut next = || {
            self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((self.seed >> 11) as f64 / (1u64 << 53) as f64).max(1e-12)
        };
        ((-2.0 * next().ln()).sqrt() * (std::f64::consts::TAU * next()).cos()) as f32
    }

    /// Says one breath. None means stopped.
    fn once(&mut self, text: &str, lang: Lang, girl: usize, stop: &dyn Fn() -> bool) -> R<Option<Vec<f32>>> {
        let ids = numbers(text, lang);
        let n = ids.len();
        let (tone, pace) = &data().girls[girl.clamp(1, GIRLS) - 1];
        let ids = || Tensor::from_array(([1usize, n], ids.clone())).map_err(bad);
        let mask = || Tensor::from_array(([1usize, 1, n], vec![1f32; n])).map_err(bad);
        let tone = || Tensor::from_array(([1usize, 50, 256], tone.clone())).map_err(bad);
        let secs = {
            let o = self.length.run(ort::inputs!["text_ids" => ids()?, "style_dp" => Tensor::from_array(([1usize, 8, 16], pace.clone())).map_err(bad)?, "text_mask" => mask()?]).map_err(bad)?;
            let s = o[0].try_extract_tensor::<f32>().map_err(bad)?.1[0];
            s.clamp(0.3, 40.0) as f64 / self.pace.clamp(0.7, 1.3)
        };
        let (shape, words) = {
            let o = self.words.run(ort::inputs!["text_ids" => ids()?, "style_ttl" => tone()?, "text_mask" => mask()?]).map_err(bad)?;
            let (s, v) = o[0].try_extract_tensor::<f32>().map_err(bad)?;
            (s.iter().map(|x| *x as usize).collect::<Vec<_>>(), v.to_vec())
        };
        let long = (secs * MAKES) as usize;
        let k = long.div_ceil(512 * 6);
        let mut x: Vec<f32> = (0..144 * k).map(|_| self.noise()).collect();
        for step in 0..STEPS {
            if stop() {
                return Ok(None);
            }
            let one = |v: f32| Tensor::from_array(([1usize], vec![v])).map_err(bad);
            let o = self.speech.run(ort::inputs![
                "noisy_latent" => Tensor::from_array(([1usize, 144, k], std::mem::take(&mut x))).map_err(bad)?,
                "text_emb" => Tensor::from_array((shape.clone(), words.clone())).map_err(bad)?,
                "style_ttl" => tone()?,
                "latent_mask" => Tensor::from_array(([1usize, 1, k], vec![1f32; k])).map_err(bad)?,
                "text_mask" => mask()?,
                "current_step" => one(step as f32)?,
                "total_step" => one(STEPS as f32)?
            ]).map_err(bad)?;
            x = o[0].try_extract_tensor::<f32>().map_err(bad)?.1.to_vec();
        }
        let o = self.sound.run(ort::inputs!["latent" => Tensor::from_array(([1usize, 144, k], x)).map_err(bad)?]).map_err(bad)?;
        let w = o[0].try_extract_tensor::<f32>().map_err(bad)?.1;
        Ok(Some(w[..long.min(w.len())].to_vec()))
    }

    /// Speaks a line: Hinglish is read as Hindi. None means stopped.
    pub fn say(&mut self, text: &str, style: Style, lang: Lang, girl: usize, stop: &dyn Fn() -> bool) -> R<Option<Track>> {
        let mut t = Track::new();
        let text = if lang.is_hi() { hindi::spoken(text) } else { text.to_string() };
        // the caveman is the same girl speaking slower and deeper; first grade is a touch slower
        let k = match style { Style::Caveman => 0.84, Style::Kid => 0.96, _ => 1.0 };
        for b in breaths(&text).into_iter().filter(|b| b.chars().any(char::is_alphanumeric)) {
            let Some(w) = self.once(&b, lang, girl, stop)? else { return Ok(None) };
            t.add(&Track { rate: RATE, pcm: resample(&w, k) }.tidy());
            t.silence(0.16);
        }
        Ok(Some(t))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_line_can_be_said() {
        assert_eq!(data().girls.len(), GIRLS);
        assert_eq!(FILES.iter().map(|f| f.1).sum::<u64>(), SIZE);
        assert!(data().girls.iter().all(|g| g.0.iter().chain(&g.1).all(|x| x.is_finite() && x.abs() < 4.0)));
        // no letter of any lesson is unknown to the voice, and no English letters are left for the Hindi one
        for l in crate::lesson::hinglish() {
            for b in crate::tutor::script(l, Style::Normal) {
                let s = hindi::spoken(&b.say);
                assert!(!s.chars().any(|c| c.is_ascii_alphabetic()), "{s}");
                let t: String = s.nfkd().collect();
                assert!(t.encode_utf16().all(|c| data().letters.contains_key(&c)), "{s}");
            }
        }
        assert!(breaths(&"A long sentence about leaves and light. ".repeat(12)).iter().all(|b| b.len() < 215));
    }
    #[test]
    fn resampling_keeps_the_pitch() {
        let w: Vec<f32> = (0..44_100).map(|i| (i as f32 * 440.0 / 44_100.0 * std::f32::consts::TAU).sin() * 0.5).collect();
        let r = resample(&w, 1.0);
        assert_eq!(r.len(), 24_000);
        let ups = r.windows(2).filter(|p| p[0] < 0 && p[1] >= 0).count();
        assert!((438..=441).contains(&ups), "{ups}");
        assert!(r[2000..22000].iter().map(|x| x.abs()).max().unwrap() > 16_000);
    }
}
