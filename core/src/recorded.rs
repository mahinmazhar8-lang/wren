//! The voice of the Hinglish lessons. Every line was recorded ahead of time with Chatterbox (Hindi) by
//! Resemble AI (MIT) and checked word by word. The recordings are one download, kept as AAC sound.
use crate::{hindi, lesson::Style, video::{Track, RATE}, voice::breaths, R};
use std::{collections::{HashMap, HashSet}, fs::File, io::{Read, Seek, SeekFrom}, path::Path, sync::{Mutex, OnceLock}};

/// Where the recordings are published. The app checks the file against `sha()` before using it.
const URL: &str = "https://github.com/mahinmazhar8-lang/wren/releases/download/voice-1/wren-voice.bin";
/// What the download holds: its size, its SHA-256, and the fingerprint of every line in it.
static LIST: &[u8] = include_bytes!("../assets/voice-list.bin");

pub fn url() -> String {
    std::env::var("WREN_VOICE_URL").unwrap_or(URL.into())
}
pub fn size() -> u64 {
    u64::from_le_bytes(LIST[..8].try_into().unwrap())
}
pub fn sha() -> String {
    LIST[8..40].iter().map(|b| format!("{b:02x}")).collect()
}
pub fn fingerprint(s: &str) -> u32 {
    s.bytes().fold(0x811c_9dc5, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193))
}
/// Is every breath of this Hinglish text in the recordings, downloaded or not?
pub fn covers(text: &str) -> bool {
    static L: OnceLock<HashSet<u32>> = OnceLock::new();
    let l = L.get_or_init(|| LIST[40..].chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect());
    let b = breaths(&hindi::spoken(text));
    !b.is_empty() && b.iter().all(|b| l.contains(&fingerprint(b)))
}

/// The downloaded recordings. Sounds are read from the file one at a time, so they take no memory.
pub struct Pack {
    file: Mutex<File>,
    /// Fingerprint of a line -> where its sound is.
    index: HashMap<u32, (u64, usize)>,
}
impl Pack {
    pub fn open(p: &Path) -> R<Pack> {
        let bad = |_| "The voice file can’t be read. Remove it and download it again.".to_string();
        let mut f = File::open(p).map_err(bad)?;
        let len = f.metadata().map_err(bad)?.len();
        let mut n = [0u8; 4];
        f.read_exact(&mut n).map_err(bad)?;
        let mut head = vec![0u8; (u32::from_le_bytes(n) as usize).min(100_000) * 12];
        f.read_exact(&mut head).map_err(bad)?;
        let u = |c: &[u8], i: usize| u32::from_le_bytes(c[i..i + 4].try_into().unwrap());
        let index = head.chunks_exact(12).map(|c| (u(c, 0), (u(c, 4) as u64, u(c, 8) as usize))).filter(|x| x.1 .0 + x.1 .1 as u64 <= len).collect();
        Ok(Pack { file: Mutex::new(f), index })
    }
    fn sound(&self, line: &str) -> Option<Vec<i16>> {
        let (at, len) = *self.index.get(&fingerprint(line))?;
        let mut data = vec![0u8; len];
        {
            let mut f = self.file.lock().unwrap_or_else(|e| e.into_inner());
            f.seek(SeekFrom::Start(at)).ok()?;
            f.read_exact(&mut data).ok()?;
        }
        let mut d = rusty_aac::decode::Decoder::with_stream_config(rusty_aac::config::StreamConfig::lc(1, RATE, 1)).ok()?;
        let (mut o, mut i) = (vec![], 0);
        while i + 2 <= data.len() {
            let n = u16::from_le_bytes([data[i], data[i + 1]]) as usize;
            let a = d.decode(data.get(i + 2..i + 2 + n)?, None).ok()?;
            o.extend(a.samples.iter().step_by(a.channels.max(1) as usize).map(|s| (s * 32767.0) as i16));
            i += 2 + n;
        }
        // the encoder starts one frame early
        Some(o.split_off(o.len().min(1024)))
    }
    pub fn has(&self, text: &str) -> bool {
        let b = breaths(&hindi::spoken(text));
        !b.is_empty() && b.iter().all(|b| self.index.contains_key(&fingerprint(b)))
    }
    /// The recording, or None if a part is missing.
    pub fn say(&self, text: &str, style: Style) -> Option<Track> {
        let mut t = Track::new();
        for b in breaths(&hindi::spoken(text)) {
            let w = self.sound(&b)?;
            let k = if style == Style::Kid { 1.03 } else { 1.0 };
            let pcm = (0..(w.len() as f64 / k) as usize).map(|j| {
                let p = j as f64 * k;
                let (a, f) = (p as usize, p.fract());
                let y = w[a.min(w.len() - 1)] as f64;
                (y + (*w.get(a + 1).unwrap_or(&w[a.min(w.len() - 1)]) as f64 - y) * f) as i16
            }).collect();
            t.add(&Track { rate: RATE, pcm }.tidy());
            t.silence(0.14);
        }
        Some(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_lesson_is_recorded() {
        // the recordings themselves are not in the project; point WREN_VOICE at the file to check those too
        let pack = std::env::var("WREN_VOICE").ok().map(|p| Pack::open(Path::new(&p)).unwrap());
        assert_eq!(sha().len(), 64);
        let mut n = 0;
        for l in crate::lesson::hinglish() {
            for b in crate::tutor::script(l, Style::Normal) {
                assert!(covers(&b.say), "not recorded: {}", b.say);
                n += 1;
                if let Some(p) = &pack {
                    assert!(p.has(&b.say));
                    if n % 97 == 1 {
                        let s = p.say(&b.say, Style::Normal).unwrap().seconds();
                        let want = hindi::spoken(&b.say).chars().count() as f32 / 13.0;
                        assert!(s > want * 0.5 && s < want * 2.2 + 1.0, "{} {s} {want}", b.say);
                    }
                }
            }
        }
        assert!(n > 500 && !covers("Yeh line kabhi record nahi hui."));
    }
}
