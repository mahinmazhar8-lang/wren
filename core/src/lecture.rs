//! A question solved on paper, the way a good teacher films it: nothing on the page but the question and the
//! working, every sign written at the moment it is said, and the pencil pointing at what is being explained.
use crate::{board::{rgb, Op, H, W}, formula::{self, Say, Tok}, hindi, lesson::Lesson, tutor::{Line, Voice}, video::Track, R};
use std::path::Path;
use tiny_skia::{Color, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform};

const PAPER: u32 = 0xfdfcf7;
const PENCIL: u32 = 0x1f2a44;
const BLUE: u32 = 0x1f5fd0;
const RED: u32 = 0xd2322d;
const GREEN: u32 = 0x12804a;
const LEFT: f32 = 40.0;
const WIDE: f32 = W as f32 - 2.0 * LEFT;
/// Lines are kept above this; then the page moves up, as when a teacher pushes the sheet.
const FLOOR: f32 = H as f32 - 150.0;

// ---------- what the teacher says about the page ----------

#[derive(Clone, Copy, Debug, PartialEq)]
enum How {
    Under,
    Ring,
    Strike,
    Point,
}
/// "Dono {/tan x|tan} kat gaye": the words, and the places to mark while they are said.
fn marks(s: &str) -> (String, Vec<(usize, How, String)>) {
    let (mut text, mut out) = (String::new(), vec![]);
    let mut rest = s;
    while let Some(i) = rest.find('{') {
        text += &rest[..i];
        let Some(j) = rest[i..].find('}').map(|j| j + i) else { break };
        let inside = &rest[i + 1..j];
        let (how, body) = match inside.chars().next() {
            Some('_') => (How::Under, &inside[1..]),
            Some('o') if inside[1..].starts_with(':') => (How::Ring, &inside[2..]),
            Some('/') => (How::Strike, &inside[1..]),
            Some('>') => (How::Point, &inside[1..]),
            _ => (How::Under, inside),
        };
        let (what, words) = body.split_once('|').unwrap_or((body, body));
        out.push((text.chars().count(), how, what.to_string()));
        text += words;
        rest = &rest[j + 1..];
    }
    (text + rest, out)
}
/// The same sentence without the marks, for reading.
pub fn plain(s: &str) -> String {
    if s.contains('{') { marks(s).0 } else { s.into() }
}
fn squeeze(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace() && *c != '^').map(|c| if c == '-' { '−' } else { c }).collect()
}

// ---------- reading maths aloud ----------

const ONES: [&str; 20] = ["ज़ीरो", "वन", "टू", "थ्री", "फ़ोर", "फ़ाइव", "सिक्स", "सेवन", "एट", "नाइन", "टेन", "इलेवन", "ट्वेल्व", "थर्टीन", "फ़ोर्टीन", "फ़िफ़्टीन", "सिक्सटीन", "सेवनटीन", "एटीन", "नाइनटीन"];
const TENS: [&str; 10] = ["", "", "ट्वेंटी", "थर्टी", "फ़ोर्टी", "फ़िफ़्टी", "सिक्सटी", "सेवंटी", "एटी", "नाइनटी"];
/// 45 as an Indian maths teacher says it: "forty five".
fn number_hi(n: u64) -> String {
    match n {
        0..=19 => ONES[n as usize].into(),
        20..=99 => format!("{}{}", TENS[n as usize / 10], if n % 10 > 0 { format!(" {}", ONES[n as usize % 10]) } else { String::new() }),
        100..=999 => format!("{} हंड्रेड{}", ONES[n as usize / 100], if n % 100 > 0 { format!(" {}", number_hi(n % 100)) } else { String::new() }),
        1000..=99_999 => format!("{} थाउज़ेंड{}", number_hi(n / 1000), if n % 1000 > 0 { format!(" {}", number_hi(n % 1000)) } else { String::new() }),
        _ => n.to_string().chars().map(|c| ONES[c as usize - 48]).collect::<Vec<_>>().join(" "),
    }
}
fn figure(w: &str, hi: bool) -> String {
    let (a, b) = w.split_once('.').unwrap_or((w, ""));
    let mut o = match a.parse::<u64>() { Ok(n) if hi => number_hi(n), _ => a.to_string() };
    if !b.is_empty() {
        o += if hi { " पॉइंट" } else { " point" };
        for c in b.chars().filter(char::is_ascii_digit) {
            o += &if hi { format!(" {}", ONES[c as usize - 48]) } else { format!(" {c}") };
        }
    }
    o
}
fn aloud(s: &Say, hi: bool) -> String {
    match s {
        Say::Quiet => String::new(),
        Say::Name(n) => {
            let (h, e) = match *n {
                "plus" => ("प्लस", "plus"), "minus" => ("माइनस", "minus"), "equal" => ("इक्वल टू", "equals"), "into" => ("इन्टू", "times"), "divided" => ("डिवाइडेड बाय", "divided by"), "dot" => ("डॉट", "dot"),
                "less" => ("लेस दैन", "less than"), "greater" => ("ग्रेटर दैन", "greater than"), "lesseq" => ("लेस दैन इक्वल टू", "less than or equal to"), "greatereq" => ("ग्रेटर दैन इक्वल टू", "greater than or equal to"),
                "about" => ("लगभग", "about"), "so" => ("यानी", "so"), "squared" => ("स्क्वेयर", "squared"), "cubed" => ("क्यूब", "cubed"), "inverse" => ("इन्वर्स", "inverse"), "dash" => ("डैश", "dash"),
                "power" => ("की पावर", "to the power"), "upon" => ("अपॉन", "over"), "by" => ("बाय", "by"), "root" => ("रूट", "root"), "bracket" => ("ब्रैकेट में", "bracket"), "integral" => ("इंटीग्रल", "integral"), "to" => ("टू", "to"), "determinant" => ("डिटर्मिनेंट", "determinant"),
                _ => ("", ""),
            };
            if hi { h } else { e }.into()
        }
        Say::Word(w) => {
            let (w, stop) = match w.strip_suffix(',') { Some(w) => (w, ","), None => (w.as_str(), "") };
            if let Some(p) = w.strip_prefix('^') {
                return format!("{} {}", aloud(&Say::Name("power"), hi), aloud(&Say::Word(p.into()), hi));
            }
            if w.starts_with(|c: char| c.is_ascii_digit()) {
                return figure(w, hi) + stop;
            }
            let known = match w {
                "the" | "The" => ("द", "the"), "to" => ("टू", "to"), "of" => ("ऑफ़", "of"), "in" => ("इन", "in"), "is" => ("इज़", "is"), "a" if false => ("", ""), "and" => ("एंड", "and"), "on" => ("ऑन", "on"), "are" => ("आर", "are"), "at" => ("ऐट", "at"), "for" => ("फ़ॉर", "for"), "one" => ("वन", "one"),
                "sin" => ("साइन", "sine"), "cos" => ("कॉस", "cos"), "tan" => ("टैन", "tan"), "cot" => ("कॉट", "cot"), "sec" => ("सेक", "sec"), "cosec" | "csc" => ("कोसेक", "cosec"), "log" | "ln" => ("लॉग", "log"), "dx" => ("डी एक्स", "d x"), "dy" => ("डी वाई", "d y"),
                "π" => ("पाई", "pi"), "θ" => ("थीटा", "theta"), "λ" => ("लैम्ब्डा", "lambda"), "μ" => ("म्यू", "mu"), "∞" => ("इनफिनिटी", "infinity"), "IF" => ("आई एफ़", "I F"), "C" => ("सी", "C"), "II" => ("टू", "two"), "III" => ("थ्री", "three"), "∪" => ("यूनियन", "union"), "%" => ("परसेंट", "percent"), "°" => ("डिग्री", "degrees"), "₹" => ("रुपये", "rupees"),
                _ => ("", ""),
            };
            if !known.0.is_empty() {
                return format!("{}{stop}", if hi { known.0 } else { known.1 });
            }
            if !hi {
                return format!("{w}{stop}");
            }
            // letters by name, words the way they sound
            let caps = w.len() < 5 && w.chars().all(|c| c.is_ascii_uppercase());
            if w.len() == 1 || caps {
                return w.to_lowercase().chars().map(hindi::letter).collect::<Vec<_>>().join(" ") + stop;
            }
            hindi::spoken(w).trim_end_matches('.').to_string() + stop
        }
    }
}
/// Numbers inside an explanation are said the same way as on the page.
fn numbers_hi(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut o = String::new();
    let mut i = 0;
    while i < c.len() {
        if c[i].is_ascii_digit() && !(i > 0 && c[i - 1].is_alphabetic()) {
            let a = i;
            while i < c.len() && (c[i].is_ascii_digit() || c[i] == '.' && c.get(i + 1).is_some_and(char::is_ascii_digit)) {
                i += 1;
            }
            o += &figure(&c[a..i].iter().collect::<String>(), true);
            if c.get(i).is_some_and(|x| x.is_alphabetic()) {
                o.push(' ');
            }
            continue;
        }
        o.push(c[i]);
        i += 1;
    }
    o
}
pub(crate) fn talk_hi(s: &str) -> String {
    // π/4 is "pi by four" here, as on the page; and a log is never "log", people
    let mut t: String = s.split(' ').map(|w| if w.trim_matches(|c: char| !c.is_alphanumeric()).eq_ignore_ascii_case("log") { w.to_lowercase().replace("log", "logarithm") } else { w.into() }).collect::<Vec<String>>().join(" ");
    for (a, b) in [("/", " बाय "), ("×", " इन्टू "), ("=", " इक्वल टू ")] {
        t = t.replace(a, b);
    }
    hindi::spoken(&numbers_hi(&t))
}
/// How long a word takes, in letters. Vowel signs belong to their letter.
fn weight(s: &str) -> f32 {
    s.chars().map(|c| match c { ' ' => 0.35, ',' | '.' => 1.2, '\u{93e}'..='\u{94c}' => 0.55, '\u{901}'..='\u{903}' | '\u{93c}' | '\u{94d}' => 0.1, _ => 1.0 }).sum()
}

// ---------- the page ----------

struct Timed {
    op: Op,
    from: f32,
    to: f32,
}
/// Everything that happens on the paper, and when.
pub struct Lecture {
    ops: Vec<Timed>,
    /// How far the paper has moved up: (start, end, new position).
    moves: Vec<(f32, f32, f32)>,
    /// Where the pencil rests between strokes: (time, x, y).
    rests: Vec<(f32, f32, f32)>,
    /// The question stays at the top: its strokes and its height.
    head: usize,
    head_h: f32,
    seconds: f32,
    /// Every sign as it is written: from, to, and its word.
    pub said: Vec<(f32, f32, String)>,
}

struct Desk<'a> {
    voice: &'a Voice,
    dir: &'a Path,
    hi: bool,
    sound: Track,
    page: Lecture,
    /// Next free place on the paper.
    y: f32,
    shift: f32,
    /// Everything written so far, line by line, to point at.
    lines: Vec<Vec<Tok>>,
    voiced: bool,
    /// Lines of a solution share a lot: "I equal to integral zero to" is made once.
    ready: std::collections::HashMap<String, Track>,
    rate: (f32, f32),
}
impl Desk<'_> {
    fn now(&self) -> f32 {
        self.sound.seconds()
    }
    /// Says this. Returns when it starts and ends.
    fn speak(&mut self, text: &str) -> (f32, f32) {
        let from = self.now();
        if let Some(t) = self.ready.get(text) {
            self.sound.add(t);
            return (from, self.now());
        }
        let file = self.dir.join("line.wav");
        let _ = std::fs::remove_file(&file);
        let ok = self.voiced && (self.voice)(&Line { text, joke: false, pitch: self.rate.0, rate: self.rate.1 }, &file);
        let t = ok.then(|| std::fs::read(&file).ok()).flatten().and_then(|w| Track::wav(&w)).map(Track::tidy).filter(|t| t.seconds() > 0.12);
        let _ = std::fs::remove_file(&file);
        match t {
            Some(t) => {
                self.sound.add(&t);
                self.ready.insert(text.into(), t);
            }
            None => {
                self.voiced &= from > 1.0;
                self.sound.silence((weight(text) * 0.075).max(0.6));
            }
        }
        (from, self.now())
    }
    /// Moves the paper so that a line of this height fits.
    fn room(&mut self, h: f32) {
        if self.y + h - self.shift > FLOOR {
            let to = (self.y + h - FLOOR + 170.0).min(self.y - self.page.head_h - 20.0);
            let t = self.now();
            self.page.moves.push((t, t + 0.55, to));
            self.shift = to;
            self.sound.silence(0.6);
        }
    }
    /// Writes a line, saying every sign as it is written.
    fn write(&mut self, t: &str, max: f32, c: u32, indent: f32) {
        let (toks, h) = formula::dictate(t, LEFT + indent, self.y, WIDE - indent, max, c);
        self.room(h);
        let said: Vec<String> = toks.iter().map(|t| aloud(&t.say, self.hi)).collect();
        // phrases of a natural length, starting at a sign
        let mut from = 0;
        while from < toks.len() {
            let mut to = from;
            let mut n = 0.0;
            while to < toks.len() {
                let sign = matches!(&toks[to].say, Say::Name("equal" | "plus" | "minus" | "so" | "upon" | "about" | "less" | "greater" | "lesseq" | "greatereq" | "integral"));
                let limit = if sign { 9.0 } else { 34.0 };
                if to > from && n > limit {
                    break;
                }
                n += weight(&said[to]);
                to += 1;
            }
            // a last bit too short to say alone
            let left: f32 = said[to..].iter().map(|s| weight(s)).sum();
            if left < 3.0 {
                to = toks.len();
            }
            let text = said[from..to].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(" ").replace(" ,", ",");
            if text.trim().is_empty() {
                let t = self.now();
                for (k, tok) in toks[from..to].iter().enumerate() {
                    self.stroke(&tok.ops, t + k as f32 * 0.12, t + (k + 1) as f32 * 0.12);
                }
                self.sound.silence((to - from) as f32 * 0.12);
            } else {
                let end = if to == toks.len() { "." } else { "," };
                let (a, b) = self.speak(&format!("{}{end}", text.trim_end_matches([',', '.'])));
                // silent signs borrow a moment from their neighbours
                let w: Vec<f32> = toks[from..to].iter().zip(&said[from..to]).map(|(t, s)| if s.is_empty() { if t.ops.is_empty() { 0.0 } else { 0.5 } } else { weight(s) + 0.35 }).collect();
                let all: f32 = w.iter().sum::<f32>().max(0.01);
                let mut at = a;
                for ((tok, w), word) in toks[from..to].iter().zip(w).zip(&said[from..to]) {
                    let d = w / all * (b - a);
                    if !word.is_empty() {
                        self.page.said.push((at, at + d, word.clone()));
                    }
                    self.stroke(&tok.ops, at, at + d * 0.92);
                    at += d;
                }
                self.sound.silence(0.1);
            }
            from = to;
        }
        self.lines.push(toks);
        self.y += h + 8.0;
        self.sound.silence(0.35);
    }
    fn stroke(&mut self, ops: &[Op], from: f32, to: f32) {
        let n = ops.len().max(1) as f32;
        for (i, o) in ops.iter().enumerate() {
            let d = (to - from) / n;
            self.page.ops.push(Timed { op: o.clone(), from: from + d * i as f32, to: from + d * (i + 1) as f32 });
        }
    }
    /// Finds something on the page, the newest first.
    fn find(&self, what: &str) -> Option<(f32, f32, f32, f32)> {
        let want = squeeze(what);
        if want.is_empty() {
            return None;
        }
        for l in self.lines.iter().rev().take(5) {
            let t: Vec<String> = l.iter().map(|t| squeeze(&t.text)).collect();
            for i in 0..t.len() {
                let mut s = String::new();
                for j in i..t.len() {
                    if t[j].is_empty() || l[j].ops.is_empty() {
                        continue;
                    }
                    s += &t[j];
                    if s == want {
                        let r = l[i..=j].iter().filter(|t| !t.ops.is_empty()).fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |r, t| (r.0.min(t.at.0), r.1.min(t.at.1), r.2.max(t.at.2), r.3.max(t.at.3)));
                        // off the sheet already
                        return (r.1 - self.shift > self.page.head_h - 4.0 || self.lines.len() < 2).then_some(r);
                    }
                    if !want.starts_with(&s) {
                        break;
                    }
                }
            }
        }
        None
    }
    /// Explains, with the pencil on what is being talked about.
    fn talk(&mut self, s: &str) {
        self.tell(s, true)
    }
    fn tell(&mut self, s: &str, follow: bool) {
        for one in crate::photo::sentences(s) {
            let (text, mut marks) = marks(one);
            if marks.is_empty() && follow {
                marks = self.notice(&text);
            }
            let say = if self.hi { talk_hi(&text) } else { crate::lesson::aloud(&text) };
            let (a, b) = self.speak(&say);
            // the place in the sentence, weighed the way it is spoken
            let chars: Vec<char> = text.chars().collect();
            let hi = self.hi;
            let part = |k: usize| {
                let head: String = chars[..k.min(chars.len())].iter().collect();
                let w = |s: &str| if s.trim().is_empty() { 0.0 } else { weight(&if hi { talk_hi(s) } else { s.to_string() }) };
                (w(&head) / w(&text).max(0.1)).clamp(0.0, 1.0)
            };
            for (k, how, what) in marks {
                let Some((l, t, r, d)) = self.find(&what) else { continue };
                let at = a + (b - a) * part(k);
                let op = match how {
                    How::Under => vec![line(&[(l - 3.0, d + 8.0), ((l + r) / 2.0, d + 11.0), (r + 4.0, d + 7.0)], BLUE, 5.0)],
                    How::Strike => vec![line(&[(l - 4.0, d + 4.0), (r + 4.0, t - 2.0)], RED, 5.0)],
                    How::Ring => {
                        let (x, y, w, h) = ((l + r) / 2.0, (t + d) / 2.0, (r - l) / 2.0 + 13.0, (d - t) / 2.0 + 13.0);
                        vec![line(&(0..=26).map(|i| { let a = -2.2 + i as f32 / 24.0 * std::f32::consts::TAU; (x + a.cos() * w * (1.0 + 0.002 * i as f32), y + a.sin() * h) }).collect::<Vec<_>>(), RED, 4.5)]
                    }
                    How::Point => {
                        self.page.rests.push((at, r + 2.0, (t + d) / 2.0));
                        vec![]
                    }
                };
                self.stroke(&op, at, (at + 0.55).min(b + 0.4));
            }
            self.sound.silence(if one.trim_end().ends_with('?') { 0.9 } else { 0.28 });
        }
    }
    /// With no marks given, the pencil still follows along: things in the sentence that stand on the page.
    fn notice(&self, text: &str) -> Vec<(usize, How, String)> {
        const NAMES: [&str; 7] = ["sin", "cos", "tan", "log", "cot", "sec", "tan⁻¹"];
        let w: Vec<(usize, String)> = {
            let mut o = vec![];
            let mut at = 0;
            for p in text.split(' ') {
                o.push((at, p.trim_matches(|c: char| ",.?!:;".contains(c)).to_string()));
                at += p.chars().count() + 1;
            }
            o
        };
        let mathy = |s: &str| !s.is_empty() && (s.contains(['π', '²', '³', '⁻', 'ˣ', '√', '₁', '₂']) || ["P", "Q", "C", "IF", "u", "v", "Z"].contains(&s));
        let mut o: Vec<(usize, How, String)> = vec![];
        let mut i = 0;
        while i < w.len() {
            let (at, s) = &w[i];
            let mut hit = None;
            if NAMES.contains(&s.as_str()) {
                if let Some((_, n)) = w.get(i + 1).filter(|n| !n.1.is_empty() && n.1.chars().count() < 4) {
                    hit = Some(format!("{s} {n}"));
                    i += 1;
                }
            } else if mathy(s) {
                hit = Some(s.clone());
            }
            if let Some(h) = hit.filter(|h| !o.iter().any(|x| x.2 == *h) && self.find(h).is_some()) {
                o.push((*at, How::Under, h));
            }
            i += 1;
        }
        o.truncate(2);
        o
    }
    /// A figure, drawn while its explanation is told.
    fn figure(&mut self, vis: &str, say: &str) {
        let mut ops = vec![];
        let h = crate::board::draw(vis, LEFT, 0.0, WIDE, &mut ops);
        self.room(h + 20.0);
        let y = self.y;
        ops.iter_mut().for_each(|o| o.shift(0.0, y));
        let a = self.now();
        let keep = self.lines.len();
        if say.is_empty() { self.sound.silence(3.0) } else { self.talk(say) }
        self.lines.truncate(keep);
        let b = self.now();
        let w: Vec<f32> = ops.iter().map(Op::weight).collect();
        let all: f32 = w.iter().sum();
        let mut at = a;
        for (o, w) in ops.iter().zip(w) {
            let d = w / all * (b - a) * 0.95;
            self.stroke(std::slice::from_ref(o), at, at + d);
            at += d;
        }
        self.y += h + 16.0;
    }
}
fn line(p: &[(f32, f32)], c: u32, w: f32) -> Op {
    Op::Line { pts: p.to_vec(), c, w, fill: None }
}

/// Films a worked question. `step` gets 0 to 1 and returns true to stop.
pub fn film(l: &Lesson, voice: &Voice, rate: (f32, f32), dir: &Path, step: &mut dyn FnMut(f32) -> bool) -> R<Option<(Lecture, Track, bool)>> {
    let hi = l.lang.is_hi();
    let page = Lecture { ops: vec![], moves: vec![], rests: vec![], head: 0, head_h: 0.0, seconds: 0.0, said: vec![] };
    let mut d = Desk { voice, dir, hi, sound: Track::new(), page, y: 34.0, shift: 0.0, lines: vec![], voiced: true, ready: Default::default(), rate };
    d.sound.silence(0.3);
    let n = l.points.len() as f32 + 3.0;
    let tr = |h: &'static str, e: &'static str| if hi { h } else { e };
    for (i, p) in l.points.iter().enumerate() {
        if step(i as f32 / n) {
            return Ok(None);
        }
        let shown = p.vis.strip_prefix(['=', '!']).unwrap_or("");
        match p.key.as_str() {
            "The question" => {
                d.talk(tr("Chalo, is sawaal ko saath mein solve karte hain.", "Let's solve this question together."));
                d.write(shown, 60.0, PENCIL, 0.0);
                d.page.head = d.page.ops.len();
                // a ruled line under the question; it stays on top from now on
                let y = d.y + 4.0;
                let t = d.now();
                d.stroke(&[line(&[(LEFT - 10.0, y), (LEFT + WIDE * 0.5, y - 2.0), (LEFT + WIDE + 10.0, y)], RED, 4.0)], t, t + 0.4);
                d.sound.silence(0.5);
                d.page.head = d.page.ops.len();
                d.y = y + 18.0;
                if y < 330.0 {
                    d.page.head_h = y + 6.0;
                } else {
                    d.page.head = 0;
                }
            }
            "Answer" => {
                // the last line is the answer already: put a box around it
                let last = d.lines.last().map(|l| l.iter().filter(|t| !t.ops.is_empty()).fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |r, t| (r.0.min(t.at.0), r.1.min(t.at.1), r.2.max(t.at.2), r.3.max(t.at.3))));
                if let Some((a, b, c, e)) = last.filter(|r| r.0 < r.2) {
                    let t = d.now();
                    d.stroke(&[line(&[(a - 16.0, b - 14.0), (c + 16.0, b - 16.0), (c + 18.0, e + 16.0), (a - 15.0, e + 17.0), (a - 16.0, b - 14.0)], GREEN, 6.0)], t + 0.2, t + 1.4);
                    d.y += 16.0;
                }
                d.talk(tr("Aur yahi hamara answer hai.", "And that is our answer."));
            }
            "Idea" => d.talk(&p.more_or_say()),
            _ if p.vis.starts_with("plot:") => {
                d.figure(&p.vis, tr("Graph mein yeh aisa dikhta hai.", "This is how it looks on a graph."));
            }
            _ if shown.is_empty() => {
                if !p.vis.is_empty() { d.figure(&p.vis, &p.say) } else { d.talk(&p.say) }
            }
            _ => {
                // what comes next isn't on the page yet, so there is nothing to point at
                d.tell(&p.say, false);
                for s in shown.lines() {
                    d.write(s, 66.0, PENCIL, 0.0);
                }
                if p.key_line.starts_with("region:") || p.key_line.starts_with("figure:") {
                    d.figure(&p.key_line, &p.more);
                } else if !p.more.is_empty() {
                    d.talk(&p.more);
                }
                d.sound.silence(0.3);
            }
        }
    }
    if !l.tip.1.is_empty() {
        d.talk(&if hi { format!("Ek baat dhyan rakhna. {}", l.tip.1) } else { format!("Be careful with one thing. {}", l.tip.1) });
    }
    if let Some(q) = l.quiz.first() {
        d.talk(tr("Ab ek sawaal tumhare liye. Ise copy mein likho.", "Now one for you. Write it in your notebook."));
        d.y += 14.0;
        d.write(&q.ask, 50.0, BLUE, 0.0);
        d.talk(tr("Video pause karo aur khud solve karo. Answer yeh aana chahiye.", "Pause the video and solve it yourself. You should get this."));
        d.sound.silence(1.5);
        d.write(&q.right, 50.0, GREEN, 0.0);
    }
    d.talk(tr("Samajh aaya? Nahi aaya toh video ek baar aur dekho.", "Did it make sense? If not, watch it once more."));
    d.sound.silence(0.9);
    let _ = step(1.0);
    d.page.seconds = d.sound.seconds();
    // marks are made between the writing: in order of time, keeping the question in front
    let head = d.page.head;
    d.page.ops[head..].sort_by(|a, b| a.from.total_cmp(&b.from));
    d.page.rests.sort_by(|a, b| a.0.total_cmp(&b.0));
    let voiced = d.voiced;
    Ok(Some((d.page, d.sound, voiced)))
}

// ---------- drawing it ----------

impl Lecture {
    pub fn seconds(&self) -> f32 {
        self.seconds
    }
    fn up(&self, t: f32) -> f32 {
        let mut at = 0.0;
        for (a, b, to) in &self.moves {
            if t >= *b {
                at = *to;
            } else if t > *a {
                let k = (t - a) / (b - a);
                return at + (to - at) * k * k * (3.0 - 2.0 * k);
            } else {
                break;
            }
        }
        at
    }
}
fn fill(px: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, c: u32, a: f32) {
    if let Some(r) = Rect::from_xywh(x, y, w, h) {
        let mut p = Paint::default();
        p.set_color(rgb(c, a));
        px.fill_rect(r, &p, Transform::identity(), None);
    }
}
fn moved(o: &Op, up: f32) -> Op {
    let mut o = o.clone();
    o.shift(0.0, -up);
    o
}
pub struct Slate {
    base: Pixmap,
    frame: Pixmap,
    up: f32,
    done: usize,
}
impl Default for Slate {
    fn default() -> Slate {
        Slate { base: Pixmap::new(W, H).unwrap(), frame: Pixmap::new(W, H).unwrap(), up: f32::MIN, done: 0 }
    }
}
impl Slate {
    fn sheet(&mut self) {
        self.base.fill(rgb(PAPER, 1.0));
        // faint squares that move with the paper
        let mut y = 40.0 - self.up.max(0.0) % 40.0;
        while y < H as f32 {
            fill(&mut self.base, 0.0, y, W as f32, 1.0, 0xe7ebf3, 1.0);
            y += 40.0;
        }
        let mut x = 40.0;
        while x < W as f32 {
            fill(&mut self.base, x, 0.0, 1.0, H as f32, 0xe7ebf3, 1.0);
            x += 40.0;
        }
    }
    /// The question again, over whatever has moved beneath it.
    fn question(px: &mut Pixmap, l: &Lecture, up: f32) {
        if l.head > 0 && up > 0.0 {
            fill(px, 0.0, 0.0, W as f32, l.head_h, 0xfff6d6, 1.0);
            for o in &l.ops[..l.head] {
                o.op.paint(px, 1.0);
            }
        }
    }
    pub fn frame(&mut self, l: &Lecture, t: f32) -> &Pixmap {
        let up = l.up(t);
        if up != self.up || self.done > 0 && l.ops[self.done - 1].to > t {
            self.up = up;
            self.done = 0;
            self.sheet();
        }
        while self.done < l.ops.len() && l.ops[self.done].to <= t {
            let o = &l.ops[self.done];
            if o.op.bounds().3 - up > -80.0 {
                moved(&o.op, up).paint(&mut self.base, 1.0);
            }
            self.done += 1;
        }
        self.frame.data_mut().copy_from_slice(self.base.data());
        let mut pen = None;
        // two things can overlap for a moment: a mark, and the next sign
        for o in l.ops[self.done..].iter().take(6).filter(|o| o.from <= t) {
            pen = moved(&o.op, up).paint(&mut self.frame, ((t - o.from) / (o.to - o.from).max(0.001)).clamp(0.02, 1.0)).or(pen);
        }
        Slate::question(&mut self.frame, l, up);
        // between strokes the pencil goes on to the next place, or waits where it was
        let (x, y) = pen.unwrap_or_else(|| {
            let end = |o: &Op| { let b = o.bounds(); (b.2, b.3 - up) };
            let start = |o: &Op| match o { Op::Line { pts, .. } => (pts[0].0, pts[0].1 - up), Op::Text { x, y, .. } => (*x, y - up), o => { let b = o.bounds(); (b.0, b.1 - up) } };
            let before = l.ops[..self.done].iter().rev().max_by(|a, b| a.to.total_cmp(&b.to)).map(|o| (o.to, end(&o.op)));
            let rest = l.rests.iter().rev().find(|r| r.0 <= t).map(|r| (r.0, (r.1, r.2 - up)));
            let from = match (before, rest) { (Some(b), Some(r)) if r.0 > b.0 => r, (Some(b), _) => b, (None, Some(r)) => r, _ => (0.0, (W as f32 * 0.7, H as f32 * 0.6)) };
            let (mut x, mut y) = from.1;
            if let Some(n) = l.ops.get(self.done) {
                let k = 1.0 - ((n.from - t) / 0.35).clamp(0.0, 1.0);
                let k = k * k * (3.0 - 2.0 * k);
                let to = start(&n.op);
                x += (to.0 - x) * k;
                y += (to.1 - y) * k;
            }
            // a hand is never quite still
            (x + 14.0 + (t * 2.1).sin() * 2.0, y + 10.0 + (t * 1.7).cos() * 2.0)
        });
        pencil(&mut self.frame, x, y.clamp(10.0, H as f32 - 20.0));
        fill(&mut self.frame, 0.0, H as f32 - 8.0, W as f32 * (t / l.seconds.max(0.1)).clamp(0.001, 1.0), 8.0, 0x0f6f63, 1.0);
        &self.frame
    }
}
/// A real-looking pencil, held as a right hand holds it.
fn pencil(px: &mut Pixmap, x: f32, y: f32) {
    let at = |a: f32, b: f32| (x + a * 0.6 - b * 0.575, y + a * 0.575 + b * 0.6);
    let mut shape = |p: &[(f32, f32)], c: u32, a: f32| {
        let mut b = PathBuilder::new();
        b.move_to(p[0].0, p[0].1);
        p[1..].iter().for_each(|q| b.line_to(q.0, q.1));
        b.close();
        if let Some(path) = b.finish() {
            let mut paint = Paint::default();
            paint.set_color(rgb(c, a));
            paint.anti_alias = true;
            px.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
        }
    };
    let bar = |a: f32, b: f32, l: f32, r: f32| [at(a, l), at(b, l), at(b, r), at(a, r)];
    // its shadow on the paper
    let s = bar(34.0, 250.0, 8.0, 34.0).map(|p| (p.0 - 8.0, p.1 + 14.0));
    shape(&s, 0x000000, 0.07);
    shape(&[at(0.0, 0.0), at(36.0, -13.0), at(36.0, 13.0)], 0xf0d2a4, 1.0);
    shape(&[at(0.0, 0.0), at(12.0, -4.4), at(12.0, 4.4)], 0x2b2b33, 1.0);
    shape(&bar(36.0, 214.0, -13.0, -4.5), 0xf7c545, 1.0);
    shape(&bar(36.0, 214.0, -4.5, 5.0), 0xf0b429, 1.0);
    shape(&bar(36.0, 214.0, 5.0, 13.0), 0xd99a17, 1.0);
    shape(&bar(214.0, 232.0, -13.0, 13.0), 0xb9c0c9, 1.0);
    shape(&bar(232.0, 254.0, -12.0, 12.0), 0xe88a8a, 1.0);
    let _ = (Color::TRANSPARENT, LineCap::Round, LineJoin::Round, Stroke::default());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn marks_come_off_cleanly() {
        let (t, m) = marks("Dono {/tan x|tan} kat gaye, bacha {o:2|do}.");
        assert_eq!(t, "Dono tan kat gaye, bacha do.");
        assert_eq!(m, vec![(5, How::Strike, "tan x".to_string()), (25, How::Ring, "2".to_string())]);
    }
    #[test]
    fn every_sign_has_its_own_word() {
        let read = |s: &str| formula::dictate(s, 0.0, 0.0, 640.0, 56.0, 0).0.iter().map(|t| aloud(&t.say, true)).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
        assert_eq!(read("4 + 3 = 7"), "फ़ोर प्लस थ्री इक्वल टू सेवन");
        assert_eq!(read("I = ∫₀^(π/4) log(1 + tan x) dx"), "आई इक्वल टू इंटीग्रल ज़ीरो टू पाई बाय फ़ोर, लॉग वन प्लस टैन एक्स डी एक्स");
        assert_eq!(read("(1 − tan x)/(1 + tan x)"), "वन माइनस टैन एक्स अपॉन वन प्लस टैन एक्स");
        assert_eq!(read("x² + 5x = 14"), "एक्स स्क्वेयर प्लस फ़ाइव एक्स इक्वल टू फ़ोर्टीन");
        // what is written is exactly what is said, sign by sign
        for t in formula::dictate("2x + 3 = 7", 0.0, 0.0, 640.0, 56.0, 0).0 {
            assert!(!t.ops.is_empty() && !aloud(&t.say, true).is_empty(), "{}", t.text);
        }
    }
}
