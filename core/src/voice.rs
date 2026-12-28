//! Wren's English voice: a woman who sounds happy, surprised or sorry, spoken on the phone itself.
//! (The Hinglish lessons are recordings, see `recorded`.)
//! The model is Chatterbox Turbo by Resemble AI (MIT). The voice comes from a person who gave a
//! recording to Kyutai's voice donation project (CC0) and agreed to have it cloned.
use crate::{device, lesson::Style, video::{Track, RATE}, R};
use ort::{session::{Session, SessionInputValue}, value::{DynValue, Tensor}};
use std::{borrow::Cow, collections::HashMap, io::Read, path::Path, sync::OnceLock};

pub const REPO: &str = "ResembleAI/chatterbox-turbo-ONNX";
pub const FILES: &[&str] = &["embed_tokens_q4", "language_model_q4", "conditional_decoder_q4"];
pub const SIZE: u64 = 490_596_754;
const START: i64 = 6561;
const STOP: i64 = 6562;
const QUIET: i64 = 4299;

fn unpack(b: &[u8]) -> Vec<u8> {
    let mut o = vec![];
    let _ = flate2::read::GzDecoder::new(b).read_to_end(&mut o);
    o
}
fn half(b: &[u8]) -> f32 {
    let x = u16::from_le_bytes([b[0], b[1]]) as u32;
    let (s, e, m) = (x >> 15, x >> 10 & 31, x & 1023);
    let v = if e == 0 { m as f32 / 1024.0 / 16384.0 } else { (1.0 + m as f32 / 1024.0) * 2f32.powi(e as i32 - 15) };
    if s == 1 { -v } else { v }
}

/// What makes a voice sound like one person.
struct Person {
    cond: Vec<f32>,
    prompt: Vec<i64>,
    who: Vec<f32>,
    tone: Vec<f32>,
}
fn person() -> Person {
    let b = unpack(include_bytes!("../assets/voice-female.gz"));
    let (a, r) = b.split_at(151 * 1024 * 2);
    let (p, r) = r.split_at(250 * 2);
    let (w, f) = r.split_at(192 * 4);
    Person {
        cond: a.chunks_exact(2).map(half).collect(),
        prompt: p.chunks_exact(2).map(|x| i16::from_le_bytes([x[0], x[1]]) as i64).collect(),
        who: w.chunks_exact(4).map(|x| f32::from_le_bytes(x.try_into().unwrap())).collect(),
        tone: f.chunks_exact(2).map(half).collect(),
    }
}

// ---------- text to tokens (the GPT-2 word pieces) ----------

const TAGS: &[&str] = &["[angry]", "[fear]", "[surprised]", "[whispering]", "[advertisement]", "[dramatic]", "[narration]", "[crying]", "[happy]", "[sarcastic]", "[clear throat]", "[sigh]", "[shush]", "[cough]", "[groan]", "[sniff]", "[gasp]", "[chuckle]", "[laugh]"];

struct Words {
    byte: [char; 256],
    rank: HashMap<(String, String), i64>,
}
fn words() -> &'static Words {
    static W: OnceLock<Words> = OnceLock::new();
    W.get_or_init(|| {
        let mut byte = ['\0'; 256];
        let mut n = 0;
        for b in 0..256u32 {
            byte[b as usize] = if (33..127).contains(&b) || (161..173).contains(&b) || (174..256).contains(&b) { char::from_u32(b).unwrap() } else { n += 1; char::from_u32(255 + n).unwrap() };
        }
        let t = String::from_utf8(unpack(include_bytes!("../assets/merges.txt.gz"))).unwrap_or_default();
        let rank = t.lines().enumerate().filter_map(|(i, l)| l.split_once(' ').map(|(a, b)| ((a.into(), b.into()), i as i64))).collect();
        Words { byte, rank }
    })
}
fn byte_id(c: char) -> i64 {
    // printable bytes first, then the others, in the order GPT-2 numbered them
    static M: OnceLock<HashMap<char, i64>> = OnceLock::new();
    *M.get_or_init(|| {
        let w = &words().byte;
        let good = |b: usize| (33..127).contains(&b) || (161..173).contains(&b) || (174..256).contains(&b);
        (0..256).filter(|b| good(*b)).chain((0..256).filter(|b| !good(*b))).enumerate().map(|(i, b)| (w[b], i as i64)).collect()
    }).get(&c).unwrap_or(&0)
}
/// Cuts text the way GPT-2 does: " word", " 123", " ?!", and contractions.
fn pieces(s: &str) -> Vec<String> {
    let c: Vec<char> = s.chars().collect();
    let kind = |c: char| if c.is_alphabetic() { 1 } else if c.is_numeric() { 2 } else if c.is_whitespace() { 0 } else { 3 };
    let (mut i, mut o) = (0, vec![]);
    while i < c.len() {
        if c[i] == '\'' {
            if let Some(e) = ["'re", "'ve", "'ll", "'s", "'t", "'m", "'d"].iter().find(|e| c[i..].iter().take(e.len()).collect::<String>() == **e) {
                o.push(e.to_string());
                i += e.len();
                continue;
            }
        }
        let a = i;
        if c[i] == ' ' && c.get(i + 1).is_some_and(|x| kind(*x) != 0) {
            i += 1;
        }
        let k = kind(c[i]);
        while i < c.len() && kind(c[i]) == k {
            i += 1;
        }
        // the last space of a run belongs to the next word
        if k == 0 && i < c.len() && i - a > 1 {
            i -= 1;
        }
        o.push(c[a..i].iter().collect());
    }
    o
}
pub fn tokens(text: &str) -> Vec<i64> {
    let w = words();
    let mut out = vec![];
    let plain = |s: &str, out: &mut Vec<i64>| {
        for p in pieces(s) {
            let mut v: Vec<String> = p.bytes().map(|b| w.byte[b as usize].to_string()).collect();
            while v.len() > 1 {
                let best = v.windows(2).enumerate().filter_map(|(i, x)| w.rank.get(&(x[0].clone(), x[1].clone())).map(|r| (*r, i))).min();
                let Some((_, i)) = best else { break };
                let b = v.remove(i + 1);
                v[i] += &b;
            }
            for t in v {
                let n = t.chars().count();
                if n == 1 {
                    out.push(byte_id(t.chars().next().unwrap()));
                } else {
                    // a merged piece is numbered by the merge that made it
                    let cut = t.char_indices().skip(1).map(|x| x.0).filter_map(|i| w.rank.get(&(t[..i].into(), t[i..].into()))).min();
                    out.push(256 + cut.copied().unwrap_or(0));
                }
            }
        }
    };
    let mut rest = text;
    while !rest.is_empty() {
        match TAGS.iter().enumerate().filter_map(|(i, t)| rest.find(t).map(|p| (p, i))).min() {
            Some((p, i)) => {
                plain(&rest[..p], &mut out);
                out.push(50257 + i as i64);
                rest = &rest[p + TAGS[i].len()..];
            }
            None => {
                plain(rest, &mut out);
                break;
            }
        }
    }
    out.extend([50256, 50256]);
    out
}

// ---------- feeling ----------

/// Adds the feeling a teacher would put into a line.
pub fn feel(line: &str) -> String {
    let l = line.trim();
    let low = l.to_lowercase();
    if l.contains('[') {
        return l.into();
    }
    let starts = |k: &[&str]| k.iter().any(|x| low.starts_with(x));
    if starts(&["wow", "right!", "yes!", "great job", "well done", "perfect", "amazing"]) {
        return format!("[surprised] {l}");
    }
    if starts(&["not quite", "sorry", "oh no", "i couldn", "i don’t know", "i don't know"]) {
        return format!("[sigh] {l}");
    }
    if starts(&["hi", "hey", "hello", "let's", "let’s", "ugh", "your turn"]) || l.ends_with('!') {
        return format!("[happy] {l}");
    }
    l.into()
}
/// Short enough pieces to say in one breath.
pub fn breaths(text: &str) -> Vec<String> {
    let mut o: Vec<String> = vec![];
    for s in text.lines().flat_map(|l| l.split_inclusive(['.', '!', '?', ';', ':', '।'])).map(str::trim).filter(|s| !s.is_empty()) {
        let sound = !s.chars().any(char::is_alphanumeric) || TAGS.contains(&s);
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

// ---------- the engine ----------

pub struct Speech {
    embed: Session,
    lm: Session,
    decoder: Session,
    layers: usize,
    me: Person,
    seed: u64,
}
fn bad(e: impl std::fmt::Display) -> String {
    format!("Wren’s voice stopped working ({e}). Remove it in Models and download it again.")
}
type Fed<'a> = Vec<(Cow<'a, str>, SessionInputValue<'a>)>;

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
        let open = |f: &str| -> R<Session> {
            Session::builder(env).map_err(bad)?.with_intra_threads(device::threads() as usize).map_err(bad)?.commit_from_file(dir.join(format!("{f}.onnx"))).map_err(bad)
        };
        let (embed, lm, decoder) = (open(FILES[0])?, open(FILES[1])?, open(FILES[2])?);
        let layers = (lm.inputs().len() - 3) / 2;
        Ok(Speech { embed, lm, decoder, layers, me: person(), seed: crate::seed() })
    }
    fn next(&mut self) -> f64 {
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.seed >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Says one breath. None means stopped.
    fn once(&mut self, text: &str, stop: &dyn Fn() -> bool) -> R<Option<(Vec<f32>, bool)>> {
        let ids = tokens(text);
        // speech runs at 25 tokens a second; a take that goes far past this has lost its way
        let most = 45 + text.chars().count() * 25 / 9 + text.matches('[').count() * 45;
        let embed = |s: &mut Session, ids: Vec<i64>| -> R<Vec<f32>> {
            let n = ids.len();
            let t = Tensor::from_array(([1usize, n], ids)).map_err(bad)?;
            let o = s.run(ort::inputs!["input_ids" => t]).map_err(bad)?;
            Ok(o[0].try_extract_tensor::<f32>().map_err(bad)?.1.to_vec())
        };
        let mut x = self.me.cond.clone();
        x.extend(embed(&mut self.embed, ids)?);
        let mut n = x.len() / 1024;
        let mut total = n;
        let mut said: Vec<i64> = vec![START];
        let mut past: Vec<(String, DynValue)> = vec![];
        for l in 0..self.layers {
            for k in ["key", "value"] {
                let t = Tensor::<f32>::new(&ort::memory::Allocator::default(), [1usize, 16, 0, 64]).map_err(bad)?;
                past.push((format!("past_key_values.{l}.{k}"), t.into_dyn()));
            }
        }
        let mut done = false;
        while said.len() < most {
            if stop() {
                return Ok(None);
            }
            let start = total - n;
            let mut feed: Fed = vec![
                ("inputs_embeds".into(), Tensor::from_array(([1usize, n, 1024], std::mem::take(&mut x))).map_err(bad)?.into()),
                ("attention_mask".into(), Tensor::from_array(([1usize, total], vec![1i64; total])).map_err(bad)?.into()),
                ("position_ids".into(), Tensor::from_array(([1usize, n], (start as i64..total as i64).collect::<Vec<_>>())).map_err(bad)?.into()),
            ];
            feed.extend(past.drain(..).map(|(k, v)| (Cow::from(k), SessionInputValue::from(v))));
            let mut out = self.lm.run(feed).map_err(bad)?;
            let mut l: Vec<f32> = {
                let (shape, v) = out["logits"].try_extract_tensor::<f32>().map_err(bad)?;
                v[v.len() - shape[2] as usize..].to_vec()
            };
            for i in 0..self.layers {
                for k in ["key", "value"] {
                    let v = out.remove(format!("present.{i}.{k}").as_str()).ok_or_else(|| bad("missing part"))?;
                    past.push((format!("past_key_values.{i}.{k}"), v));
                }
            }
            drop(out);
            let mut seen = said.clone();
            seen.sort();
            seen.dedup();
            for t in seen {
                let p = &mut l[t as usize];
                *p = if *p < 0.0 { *p * 1.2 } else { *p / 1.2 };
            }
            let t = self.choose(&l);
            said.push(t);
            if t == STOP {
                done = true;
                break;
            }
            x = embed(&mut self.embed, vec![t])?;
            n = 1;
            total += 1;
        }
        let end = said.len() - done as usize;
        let mut all = self.me.prompt.clone();
        all.extend_from_slice(&said[1..end]);
        all.extend([QUIET; 3]);
        let k = all.len();
        let o = self
            .decoder
            .run(ort::inputs![
                "speech_tokens" => Tensor::from_array(([1usize, k], all)).map_err(bad)?,
                "speaker_embeddings" => Tensor::from_array(([1usize, 192], self.me.who.clone())).map_err(bad)?,
                "speaker_features" => Tensor::from_array(([1usize, 500, 80], self.me.tone.clone())).map_err(bad)?
            ])
            .map_err(bad)?;
        let w = o[0].try_extract_tensor::<f32>().map_err(bad)?.1.to_vec();
        Ok(Some((w, done)))
    }
    /// Picks the next sound: mostly the likely ones, with enough freedom to sound alive.
    fn choose(&mut self, l: &[f32]) -> i64 {
        const HEAT: f64 = 0.88;
        let mut i: Vec<usize> = (0..l.len()).collect();
        i.select_nth_unstable_by(400, |a, b| l[*b].total_cmp(&l[*a]));
        i.truncate(400);
        i.sort_unstable_by(|a, b| l[*b].total_cmp(&l[*a]));
        let top = l[i[0]] as f64;
        let p: Vec<f64> = i.iter().map(|k| ((l[*k] as f64 - top) / HEAT).exp()).collect();
        let sum: f64 = p.iter().sum();
        let (mut keep, mut cut) = (0.0, 0);
        for q in &p {
            keep += q / sum;
            cut += 1;
            if keep >= 0.95 {
                break;
            }
        }
        let mut r = self.next() * p[..cut].iter().sum::<f64>();
        for k in 0..cut {
            r -= p[k];
            if r <= 0.0 {
                return i[k] as i64;
            }
        }
        i[0] as i64
    }

    /// Speaks a line with feeling. None means stopped.
    pub fn say(&mut self, text: &str, style: Style, stop: &dyn Fn() -> bool) -> R<Option<Track>> {
        let mut t = Track::new();
        for b in breaths(text) {
            let mut take = None;
            let only = TAGS.contains(&b.as_str());
            for _ in 0..if only { 3 } else { 2 } {
                let Some((w, done)) = self.once(&b, stop)? else { return Ok(None) };
                let good = done && w.len() as f32 / RATE as f32 > b.chars().filter(|c| c.is_alphanumeric()).count() as f32 / 40.0 && (!only || (0.9..4.5).contains(&(w.len() as f32 / RATE as f32)));
                take = Some(w);
                if good {
                    break;
                }
            }
            let w = take.unwrap_or_default();
            // the caveman is the same person speaking slower and deeper; first grade is a touch brighter
            let k = match style { Style::Caveman => 0.84, Style::Kid => 1.05, _ => 1.0 };
            let n = (w.len() as f64 / k) as usize;
            let pcm = (0..n).map(|j| {
                let p = j as f64 * k;
                let (a, f) = (p as usize, p.fract() as f32);
                let y = w.get(a).copied().unwrap_or(0.0);
                ((y + (w.get(a + 1).copied().unwrap_or(y) - y) * f).clamp(-1.0, 1.0) * 32700.0) as i16
            }).collect();
            t.add(&Track { rate: RATE, pcm }.tidy());
            t.silence(0.12);
        }
        Ok(Some(t))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn same_tokens_as_the_original() {
        let t: Vec<(String, Vec<i64>)> = serde_json::from_str(include_str!("voice-tests.json")).unwrap();
        for (s, want) in t {
            assert_eq!(tokens(&s), want, "{s}");
        }
    }
    #[test]
    fn voice_is_whole() {
        let p = person();
        assert_eq!((p.cond.len(), p.prompt.len(), p.who.len(), p.tone.len()), (151 * 1024, 250, 192, 40_000));
        assert!(p.cond.iter().chain(&p.tone).all(|x| x.is_finite()));
    }
    #[test]
    fn feelings() {
        assert_eq!(feel("Right! It is iron."), "[surprised] Right! It is iron.");
        assert_eq!(feel("Iron rusts."), "Iron rusts.");
        assert_eq!(breaths("[happy] Hello there! How are you?").len(), 1);
        assert!(breaths(&"A long sentence about leaves and light. ".repeat(12)).iter().all(|b| b.len() < 215));
    }
}
