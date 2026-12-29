//! A YouTube video in a message: every word said in it, with its times, from the transcript the person copies.
//! Wren itself only asks YouTube for the title, the public way. YouTube's rules for robots close the address of
//! the captions, so they are not fetched from there.
use crate::{net, tutor::Make, R};

/// How the transcript is called among the person's files.
pub const NAME: &str = "YouTube: ";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Video {
    pub title: String,
    pub by: String,
    /// When it is said, and what.
    pub lines: Vec<(u32, String)>,
}

/// The id of the video a message links to, and the message without the link.
pub fn link(text: &str) -> Option<(String, String)> {
    let word = text.split_whitespace().find(|w| { let l = w.to_lowercase(); l.contains("youtu.be/") || l.contains("youtube.com/") })?;
    let low = word.to_lowercase();
    let after = |k: &str| low.find(k).map(|i| &word[i + k.len()..]);
    let rest = after("youtu.be/").or_else(|| after("/shorts/")).or_else(|| after("/live/")).or_else(|| after("/embed/")).or_else(|| after("?v=")).or_else(|| after("&v="))?;
    let id: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || "-_".contains(*c)).collect();
    (id.len() == 11).then(|| (id, text.replacen(word, " ", 1).trim().to_string()))
}

pub fn clock(s: u32) -> String {
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

const VIDEO: &[&str] = &["video", "videos", "vedio", "vidio", "lecture", "clip"];
/// Words that only point at the video or ask politely.
const POINT: &[&str] = &["this", "that", "the", "a", "an", "it", "its", "of", "from", "in", "on", "about", "for", "to", "and", "with", "using", "please", "pls", "plz", "can", "could", "you", "me", "my", "i", "want", "need", "give", "make", "create", "generate", "prepare", "write", "do", "get", "show", "tell", "say", "says", "said", "whole", "full", "all", "complete", "proper", "properly", "detailed", "short", "good", "best", "youtube", "yt", "link", "url", "here", "is", "isse", "us", "yeh", "ye", "iska", "iske", "iski", "isko", "isme", "ismein", "uska", "uske", "same", "ka", "ke", "ki", "ko", "se", "mein", "par", "pe", "aur", "ek", "mujhe", "mere", "liye", "banao", "bana", "banado", "banaa", "do", "de", "dedo", "karo", "kar", "kardo", "karke", "chahiye", "poora", "poori", "pura", "puri", "sab", "saara", "word", "by", "handwritten", "handmade", "study", "english", "hinglish", "hindi", "one", "your", "own", "new", "another"];
const NOTES: &[&str] = &["notes", "note"];
const SLIDES: &[&str] = &["slides", "ppt", "pptx", "presentation", "powerpoint"];
const QUIZ: &[&str] = &["quiz", "mcq", "mcqs"];
/// Asking for the video as a whole.
const WHOLE: &[&str] = &["explain", "summary", "summarise", "summarize", "summarised", "analyse", "analyze", "watch", "read", "understand", "samjhao", "samjha", "samajhao", "batao", "bata", "dekho", "dekh", "kya", "hai", "hain", "bolta", "bola", "what", "bataya", "bataye", "bolte", "samjhaya", "padha", "baat", "kiya", "gaya", "raha", "rahe", "rahi", "karta", "karte", "kis", "chiz", "cheez", "sikhate", "padhate", "does", "did", "teach", "teaches", "padhaya", "sikhaya", "padho", "main", "important", "key", "points", "point", "topic", "topics", "happens", "talking", "talk", "are", "there", "bare", "baare"];

fn tokens(text: &str) -> Vec<String> {
    text.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(Into::into).collect()
}
/// Does the message itself speak of the video?
pub fn refers(text: &str) -> bool {
    let t = tokens(text);
    t.windows(2).any(|w| VIDEO.contains(&w[1].as_str()) && ["this", "that", "the", "is", "yeh", "ye", "us", "same", "yt", "youtube"].contains(&w[0].as_str())) || t.windows(2).any(|w| VIDEO.contains(&w[0].as_str()) && ["ke", "ka", "ki", "se", "mein", "me", "says", "said"].contains(&w[1].as_str()))
}
/// What a message about a video wants made, and about which part of it. An empty topic means all of it.
pub fn want(text: &str) -> Option<(Make, String)> {
    let t = tokens(text);
    let has = |k: &[&str]| t.iter().any(|w| k.contains(&w.as_str()));
    // "a video of this video": one of them is the one that exists already
    let points = |i: usize| i > 0 && ["this", "that", "the", "is", "yeh", "ye", "us", "same", "yt", "youtube", "from"].contains(&t[i - 1].as_str()) || t.get(i + 1).is_some_and(|w| ["ke", "ka", "ki", "se", "mein", "me", "link"].contains(&w.as_str()));
    let order = has(&["make", "create", "generate", "banao", "bana", "banado", "banaa", "prepare", "want", "need", "chahiye", "give"]);
    let make = if has(NOTES) && !has(&["take"]) {
        Make::Notes
    } else if has(SLIDES) {
        Make::Slides
    } else if has(QUIZ) {
        Make::Quiz
    } else if order && t.iter().enumerate().any(|(i, w)| VIDEO.contains(&w.as_str()) && !points(i)) {
        Make::Video
    } else {
        return None;
    };
    let topic: Vec<&str> = t.iter().map(String::as_str).filter(|w| !POINT.contains(w) && ![VIDEO, NOTES, SLIDES, QUIZ].iter().any(|k| k.contains(w))).collect();
    let topic = topic.iter().filter(|w| !WHOLE.contains(w)).copied().collect::<Vec<_>>().join(" ");
    Some((make, topic))
}
/// "Explain this video", "kya bolta hai": about all of it, not one thing in it.
pub fn whole(text: &str) -> bool {
    let t = tokens(text);
    (t.is_empty() || t.iter().any(|w| WHOLE.contains(&w.as_str()))) && t.iter().all(|w| { let w = w.as_str(); POINT.contains(&w) || WHOLE.contains(&w) || VIDEO.contains(&w) })
}

/// A transcript copied from YouTube, or a subtitle file: times on lines of their own or in front.
pub fn pasted(text: &str) -> Vec<(u32, String)> {
    let mut o: Vec<(u32, String)> = vec![];
    let mut at = 0;
    for l in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if l.contains("-->") {
            if let Some(t) = l.split("-->").next().and_then(|x| time(x.trim())) {
                at = t;
            }
            continue;
        }
        if l.chars().all(|c| c.is_ascii_digit()) || l == "WEBVTT" || l == "Transcript" {
            continue;
        }
        let (first, rest) = l.split_once(char::is_whitespace).unwrap_or((l, ""));
        let say = match time(first) {
            Some(t) => { at = t; rest }
            None => l,
        };
        if !say.trim().is_empty() {
            o.push((at, tidy(say)));
        }
    }
    o.retain(|x| !x.1.is_empty());
    o
}
/// Is this long text a transcript? Many of its lines have a time.
pub fn is_transcript(text: &str) -> bool {
    text.split_whitespace().count() > 40 && text.lines().filter(|l| time(l.split_whitespace().next().unwrap_or("")).is_some()).count() > 3
}
fn time(s: &str) -> Option<u32> {
    let s = s.trim_matches(['[', ']', '(', ')']).split(['.', ',']).next()?;
    let p: Option<Vec<u32>> = s.split(':').map(|x| x.parse().ok()).collect();
    let p = p.filter(|p| (2..=3).contains(&p.len()) && p[1..].iter().all(|x| *x < 60))?;
    Some(p.iter().fold(0, |a, x| a * 60 + x))
}
fn tidy(s: &str) -> String {
    let mut o = String::new();
    let mut tag = false;
    for c in s.replace("&amp;", "&").replace("&#39;", "'").replace("&quot;", "\"").replace("&lt;", "‹").replace("&gt;", "›").chars() {
        match c { '<' => tag = true, '>' if tag => tag = false, c if !tag => o.push(c), _ => {} }
    }
    // "[Music]", "[Applause]"
    let o = o.trim().trim_start_matches("- ").to_string();
    if o.starts_with('[') && o.ends_with(']') { String::new() } else { o.split_whitespace().collect::<Vec<_>>().join(" ") }
}

const SITE: &str = match option_env!("WREN_TUBE") { Some(s) => s, None => "https://www.youtube.com" };

/// Title and channel, asked the public way.
pub fn card(id: &str) -> R<(String, String)> {
    let c = net::get_json(&format!("{SITE}/oembed?format=json&url={}", net::encode(&format!("https://www.youtube.com/watch?v={id}"))))?;
    let g = |k: &str| c[k].as_str().unwrap_or("").trim().to_string();
    Ok((g("title"), g("author_name")))
}
impl Video {
    /// The whole transcript, a paragraph for about every half minute, each with its time.
    pub fn text(&self) -> String {
        let mut o = String::new();
        let mut from = None;
        for (t, say) in &self.lines {
            if from.is_none_or(|f| *t >= f + 30) {
                o += &format!("{}[{}]", if o.is_empty() { "" } else { "\n\n" }, clock(*t));
                from = Some(*t);
            }
            o.push(' ');
            o += say;
        }
        o
    }
}
/// The transcript in parts the model can read at once.
pub fn parts(text: &str) -> Vec<String> {
    let size = if crate::hindi::has_deva(text) { 1100 } else { 1400 };
    // parts of the same length: a short rest makes the model invent things
    let all = text.chars().count().max(1);
    let size = all.div_ceil(all.div_ceil(size)) + 40;
    let mut o: Vec<String> = vec![];
    for p in text.split("\n\n") {
        match o.last_mut() {
            Some(l) if l.chars().count() + p.chars().count() < size => { l.push_str("\n\n"); l.push_str(p); }
            _ => {
                // copied without times it is one long paragraph
                let c: Vec<char> = p.chars().collect();
                o.extend(c.chunks(size).map(|c| c.iter().collect::<String>()));
            }
        }
    }
    o
}

fn stems(s: &str) -> std::collections::HashSet<String> {
    let s = if crate::hindi::has_deva(s) { crate::hindi::roman(s) } else { s.into() };
    tokens(&s).into_iter().filter(|w| (w.len() > 3 || w.chars().any(|c| c.is_ascii_digit())) && !WHOLE.contains(&w.as_str()) && !["because", "which", "when", "where", "from", "with", "into", "than", "more", "that", "called", "have", "will", "kyun", "video", "their", "this", "they", "then", "also", "very", "does", "used", "using", "uses"].contains(&w.as_str())).map(|w| w.chars().take(6).collect()).collect()
}
/// The time at which this is said: the paragraph that shares the most of its rarer words.
pub fn when(text: &str, what: &str) -> Option<String> {
    let want = stems(what);
    let paras: Vec<(&str, std::collections::HashSet<String>)> = text.split("\n\n").filter_map(|p| p.strip_prefix('[')?.split_once("] ")).map(|(t, s)| (t, stems(s))).collect();
    let worth = |w: &String| 1.0 / paras.iter().filter(|p| p.1.contains(w)).count().max(1) as f32;
    let mut best: Option<(f32, &str)> = None;
    for (t, have) in &paras {
        let hit: Vec<&String> = want.intersection(have).collect();
        let s: f32 = hit.iter().map(|w| worth(w)).sum();
        if (hit.len() > 1 || s >= 1.0) && best.is_none_or(|b| s > b.0) {
            best = Some((s, t));
        }
    }
    best.map(|b| b.1.to_string())
}
/// Is this sentence really from the text? Most of its words have to be there, and of two words that look alike
/// (hypotonic, hypertonic) it has to be the one that stands near the rest.
pub fn faithful(text: &str, what: &str) -> bool {
    if crate::hindi::has_deva(text) {
        return true; // another language: its words can't be compared
    }
    let want = stems(what);
    let have = stems(text);
    if want.is_empty() || want.intersection(&have).count() * 10 < want.len() * 6 {
        return false;
    }
    let t = tokens(text);
    let mine = tokens(what);
    if what.contains("compared") && !text.contains("compar") {
        return false;
    }
    // "more inside than outside" has to be said that way round
    if let Some(k) = mine.iter().position(|w| w == "than") {
        let up = |w: &[String]| w.iter().rev().find_map(|x| match x.as_str() { "more" | "higher" | "greater" | "bigger" | "larger" | "longer" | "faster" => Some(true), "less" | "lower" | "smaller" | "fewer" | "slower" => Some(false), _ => None });
        let side = |w: &[String], rev: bool| { let f = |x: &&String| ["inside", "outside"].contains(&x.as_str()); if rev { w.iter().rev().find(f).cloned() } else { w.iter().find(f).cloned() } };
        let (way, first) = (up(&mine[..k]), side(&mine[..k], true).or_else(|| side(&mine[k..], false).map(|x| if x == "inside" { "outside".into() } else { "inside".to_string() })));
        let said = (0..t.len()).filter(|i| t[*i] == "than").any(|i| {
            let (a, b) = (i.saturating_sub(14), (i + 14).min(t.len()));
            let near = stems(&t[a..b].join(" "));
            let (w, f) = (up(&t[a..i]), side(&t[a..i], true));
            let turned = first.is_some() && f.is_some() && (first == f) != (way == w);
            !turned && first.is_some() <= f.is_some() && want.intersection(&near).count() * 2 >= want.len()
        });
        if !said {
            return false;
        }
    }
    let places = |w: &str| t.iter().enumerate().filter(|x| x.1 == w).map(|x| x.0).collect::<Vec<_>>();
    let like = |a: &str, b: &str| a != b && a.len() > 7 && b.len() > 7 && a[..1] == b[..1] && a.len().abs_diff(b.len()) < 3 && a.bytes().rev().zip(b.bytes().rev()).take_while(|x| x.0 == x.1).count() >= 5 && a.bytes().take(3).ne(b.bytes().take(3)) | (a.bytes().take(4).ne(b.bytes().take(4)));
    for w in mine.iter().filter(|w| w.is_ascii()) {
        let others: std::collections::HashSet<&String> = t.iter().filter(|x| x.is_ascii() && like(w, x) && !mine.contains(x)).collect();
        if others.is_empty() {
            continue;
        }
        let rare: Vec<usize> = mine.iter().filter(|x| *x != w && x.len() > 4).filter_map(|x| { let p = places(x); (p.len() == 1).then(|| p[0]) }).collect();
        let far = |p: Vec<usize>| rare.iter().map(|r| p.iter().map(|q| q.abs_diff(*r)).min().unwrap_or(999)).sum::<usize>();
        if !rare.is_empty() && others.iter().any(|o| far(places(o)) < far(places(w))) {
            return false;
        }
    }
    true
}
/// Do two English sentences say the same? For checking a translation by translating it back.
pub fn agrees(a: &str, b: &str) -> bool {
    let no = |s: &str| tokens(s).iter().any(|w| ["not", "no", "never", "neither", "without", "cannot", "t"].contains(&w.as_str()));
    let nums = |s: &str| { let mut v: Vec<String> = s.split(|c: char| !(c.is_ascii_digit() || c == '.')).map(|x| x.trim_matches('.').to_string()).filter(|x| !x.is_empty()).collect(); v.sort(); v };
    let (x, y) = (stems(a), stems(b));
    no(a) == no(b) && nums(a) == nums(b) && !x.is_empty() && x.intersection(&y).count() * 10 >= x.len() * 6
}
/// Is anything of the question in this text?
pub fn mentions(text: &str, asked: &str) -> bool {
    !stems(text).is_disjoint(&stems(asked))
}
/// The same thing said twice.
pub fn alike(a: &str, b: &str) -> bool {
    let (a, b) = (stems(a), stems(b));
    let n = a.len().min(b.len());
    n > 2 && a.intersection(&b).count() * 10 >= a.len().max(b.len()) * 8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_link() {
        for t in ["https://youtu.be/dQw4w9WgXcQ?si=abc", "iske notes banao https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=3s", "https://m.youtube.com/watch?app=desktop&v=dQw4w9WgXcQ explain", "youtube.com/shorts/dQw4w9WgXcQ"] {
            assert_eq!(link(t).unwrap().0, "dQw4w9WgXcQ", "{t}");
        }
        assert_eq!(link("iske notes banao https://youtu.be/dQw4w9WgXcQ").unwrap().1, "iske notes banao");
        assert!(link("https://www.youtube.com/@physics").is_none() && link("a video for youtube").is_none());
    }
    #[test]
    fn knows_what_is_wanted() {
        for (t, m, topic) in [
            ("make notes of this video", Make::Notes, ""), ("is video ke notes banao", Make::Notes, ""), ("iska video banao", Make::Video, ""),
            ("make a video about calvin cycle from this video", Make::Video, "calvin cycle"), ("is video se calvin cycle par video banao", Make::Video, "calvin cycle"),
            ("quiz me on this video", Make::Quiz, ""), ("isse ppt bana do", Make::Slides, ""), ("notes", Make::Notes, ""),
        ] {
            assert_eq!(want(t), Some((m, topic.to_string())), "{t}");
        }
        for t in ["explain this video", "is video mein kya hai", "what does he say about entropy", "summary of the video"] {
            assert_eq!(want(t), None, "{t}");
        }
        assert!(whole("is video mein kya bola hai") && whole("") && whole("explain this video properly word by word") && !whole("what is entropy in this video"));
    }
    #[test]
    fn knows_when_it_was_said() {
        let t = "[0:00] today osmosis water moves through a membrane\n\n[0:31] a raisin in water swells\n\n[1:02] saline of 0.9 percent is isotonic with blood";
        assert_eq!(when(t, "Why is saline isotonic with blood?").unwrap(), "1:02");
        assert_eq!(when(t, "A raisin swells in water.").unwrap(), "0:31");
        assert_eq!(when(t, "What is gravity?"), None);
        assert!(alike("Water moves out of the cell.", "The water moves out of a cell") && !alike("Water moves out of the cell.", "A raisin swells in plain water"));
    }
    #[test]
    fn only_what_was_said() {
        let t = "in a hypertonic solution the cell loses water and shrinks and in a plant cell this shrinking is called plasmolysis an animal cell in a hypotonic solution can burst because it has no cell wall but a plant cell becomes turgid and does not burst";
        assert!(faithful(t, "In a hypertonic solution, the cell loses water and shrinks."));
        assert!(faithful(t, "An animal cell in a hypotonic solution can burst because it has no cell wall."));
        assert!(!faithful(t, "A plant cell in a hypertonic solution becomes turgid."));
        let h = "in a hypotonic solution the water outside is more than inside so the cell swells in an isotonic solution the concentration is the same";
        assert!(faithful(h, "In a hypotonic solution, the water outside is more than inside."));
        assert!(faithful(h, "In a hypotonic solution, the water inside is less than outside."));
        assert!(!faithful(h, "The concentration of water is higher inside the cell than outside in a hypotonic solution."));
        assert!(!faithful(h, "The concentration of water is lower outside the cell than inside in a hypotonic solution."));
        assert!(!faithful(t, "Coffee contains caffeine which keeps students awake."));
        assert!(agrees("The longer the wire, the higher the resistance.", "The longer the wire is, the higher its resistance.") && !agrees("The longer the wire, the higher the resistance.", "The wire is not easily made of material."));
    }
    #[test]
    fn reads_a_copied_transcript() {
        let want = vec![(0, "hello children".to_string()), (12, "today osmosis".to_string())];
        assert_eq!(pasted("Transcript\n0:00\nhello children\n0:12\ntoday osmosis"), want);
        assert_eq!(Video { lines: want.clone(), ..Default::default() }.text(), "[0:00] hello children today osmosis");
        assert_eq!(pasted("0:00 hello children\n0:12 today osmosis"), want);
        assert_eq!(pasted("WEBVTT\n\n1\n00:00:00.000 --> 00:00:02.000\nhello children\n\n2\n00:00:12.000 --> 00:00:14.000\ntoday <i>osmosis</i>"), want);
        assert_eq!(parts(&"a".repeat(10_000)).len(), 8);
    }
}
