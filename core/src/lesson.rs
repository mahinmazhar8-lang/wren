//! One lesson, many shapes. A lesson is a handful of points, a joke and a quiz; the chat answer,
//! the video, the notes, the slides and the PDF are all made from it, so they always agree.
use crate::{board, hindi::{self, Lang}, library, solve::{spoken, Pic, Solved}};
use std::{collections::{HashMap, HashSet}, sync::OnceLock};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Style {
    #[default]
    Normal,
    /// First-grade words.
    Kid,
    Caveman,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Point {
    pub key: String,
    pub say: String,
    pub kid: String,
    /// What to draw: see `board::draw`.
    pub vis: String,
    /// A few words for the board while the reason or an example is told, and what is told.
    pub key_line: String,
    pub more: String,
    /// What stands in the book, in simple English. Empty: the same as `say`.
    pub text: String,
    /// Which idea of the original lesson this is, for its picture.
    pub place: Option<usize>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Quiz {
    pub ask: String,
    pub right: String,
    pub wrong: Vec<String>,
    pub why: String,
    /// Question, answer and reason in English for the page, when they are told in Hinglish.
    pub book: Option<Box<(String, String, String)>>,
}
impl Quiz {
    pub fn page(&self) -> (&str, &str, &str) {
        match &self.book { Some(b) => (&b.0, &b.1, &b.2), None => (&self.ask, &self.right, &self.why) }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lesson {
    pub title: String,
    pub subject: String,
    pub hook: String,
    pub kid_hook: String,
    pub points: Vec<Point>,
    pub joke: String,
    /// A friendly tease that belongs to the lesson, said while teaching.
    pub roast: String,
    pub remember: String,
    /// An exam tip: short for the board, and in full.
    pub tip: (String, String),
    pub quiz: Vec<Quiz>,
    /// The encyclopedia article it came from, if it isn't one of ours.
    pub article: Option<i64>,
    /// Steps of a worked answer rather than an explanation.
    pub worked: bool,
    pub lang: Lang,
    /// Pictures found for it on the internet, by point.
    pub photos: Vec<(usize, crate::pics::Photo)>,
    /// The class it belongs to; 0 for any age. Up to class 5 the notes are colourful, after that like an exam notebook.
    pub class: u8,
    /// The lesson whose pictures it uses, if that isn't its own name.
    pub from: String,
}

static LESSONS: &str = include_str!("../assets/lessons.txt");

fn all() -> &'static [(Lesson, Vec<Vec<String>>)] {
    static L: OnceLock<Vec<(Lesson, Vec<Vec<String>>)>> = OnceLock::new();
    L.get_or_init(|| {
        LESSONS.split("\n# ").filter_map(|b| {
            let b = b.trim_start_matches("# ");
            let mut lines = b.lines();
            let mut head = lines.next()?.split(" | ").map(str::trim);
            let mut l = Lesson { title: head.next()?.into(), subject: head.next()?.into(), ..Default::default() };
            let names: Vec<Vec<String>> = head.next().unwrap_or("").split(',').chain([l.title.as_str()]).map(words).filter(|w| !w.is_empty()).collect();
            for x in lines {
                let Some((k, r)) = x.split_once(' ') else { continue };
                let p: Vec<String> = r.split(" | ").map(|s| s.trim().to_string()).collect();
                let g = |i: usize| p.get(i).cloned().unwrap_or_default();
                match k {
                    "h:" => (l.hook, l.kid_hook) = (g(0), g(1)),
                    "-" => l.points.push(Point { key: g(0), say: g(1), kid: g(2), vis: g(3), ..Default::default() }),
                    "j:" => l.joke = r.into(),
                    "r:" => l.remember = r.into(),
                    "q:" => l.quiz.push(Quiz { ask: g(0), right: g(1), wrong: vec![g(2), g(3)], why: g(4), book: None }),
                    _ => {}
                }
            }
            Some((l, names))
        }).chain(india()).chain(chapters().iter().map(|c| (c.0.clone(), c.2.clone()))).map(|(l, n)| (deepen(l), n)).collect()
    })
}
/// The lessons made for India: their drawings and what their pages say.
fn india() -> Vec<(Lesson, Vec<Vec<String>>)> {
    include_str!("../assets/india.txt").split("\n# ").map(|b| {
        let mut lines = b.trim_start_matches("# ").lines();
        let mut head = lines.next().unwrap_or("").split(" | ").map(str::trim);
        let mut l = Lesson { title: head.next().unwrap_or("").into(), subject: head.next().unwrap_or("").into(), ..Default::default() };
        let names = head.next().unwrap_or("").split(',').chain([l.title.as_str()]).map(words).filter(|w| !w.is_empty()).collect();
        l.points = lines.filter_map(|x| x.strip_prefix("- ")?.split_once(" | ")).map(|(k, v)| {
            let (v, t) = v.split_once(" | ").unwrap_or((v, ""));
            Point { key: k.trim().into(), vis: v.trim().into(), say: t.trim().into(), kid: t.trim().into(), ..Default::default() }
        }).collect();
        (l, names)
    }).collect()
}
/// The reasons, examples, notes and exam tips of the English lessons.
fn deepen(mut l: Lesson) -> Lesson {
    static D: OnceLock<HashMap<&'static str, Vec<&'static str>>> = OnceLock::new();
    let d = D.get_or_init(|| format_static(include_str!("../assets/deep-en.txt")));
    let mut i = 0;
    for x in d.get(l.title.as_str()).into_iter().flatten() {
        let Some((k, r)) = x.split_once(' ') else { continue };
        let p: Vec<&str> = r.split(" | ").map(str::trim).collect();
        match (k, p.len()) {
            ("h:", 1) => (l.hook, l.kid_hook) = (r.into(), r.into()),
            ("-", 2) if i < l.points.len() => {
                (l.points[i].key_line, l.points[i].more) = (p[0].into(), p[1].into());
                i += 1;
            }
            ("r:", 1) => l.remember = r.into(),
            ("x", 2) => l.tip = (p[0].into(), p[1].into()),
            ("q:", 5) => l.quiz.push(Quiz { ask: p[0].into(), right: p[1].into(), wrong: vec![p[2].into(), p[3].into()], why: p[4].into(), book: None }),
            _ => {}
        }
    }
    l
}
fn format_static(t: &'static str) -> HashMap<&'static str, Vec<&'static str>> {
    t.trim_start_matches("# ").split("\n# ").filter_map(|b| { let mut l = b.lines(); Some((l.next()?, l.collect())) }).collect()
}
/// Every English lesson, for the tools that check them.
pub fn english() -> impl Iterator<Item = &'static Lesson> {
    all().iter().map(|l| &l.0)
}
type Chapter = (Lesson, Lesson, Vec<Vec<String>>);
/// Chapters written for Indian schools: English for the page, Hinglish for the voice. A newer set can be fetched.
fn chapters() -> &'static [Chapter] {
    static C: OnceLock<Vec<Chapter>> = OnceLock::new();
    C.get_or_init(|| {
        let newer = NEWER.get().and_then(|f| std::fs::read_to_string(f).ok()).map(|t| read_chapters(&t)).unwrap_or_default();
        let mut v = read_chapters(CHAPTERS);
        for c in newer {
            match v.iter_mut().find(|x| x.0.title == c.0.title) {
                Some(x) => *x = c,
                None => v.push(c),
            }
        }
        v
    })
}
static CHAPTERS: &str = include_str!("../assets/chapters.txt");
static NEWER: OnceLock<std::path::PathBuf> = OnceLock::new();
/// Where fetched chapters are kept. Has to be told before the first lesson is asked for.
pub fn chapters_from(f: std::path::PathBuf) {
    let _ = NEWER.set(f);
}
/// Every line has its parts, or the chapter is left out: a half-written lesson is worse than none.
pub fn read_chapters(t: &str) -> Vec<Chapter> {
    format!("\n{}", t.trim_start()).split("\n# ").filter_map(|b| {
        let mut lines = b.lines();
        let mut head = lines.next()?.split(" | ").map(str::trim);
        let (title, subject, names) = (head.next()?, head.next()?, head.next()?);
        let class = head.next().and_then(|c| c.parse().ok()).unwrap_or(0);
        let names: Vec<Vec<String>> = names.split(',').chain([title]).map(words).filter(|w| !w.is_empty()).collect();
        let mut en = Lesson { title: title.into(), subject: subject.into(), class, ..Default::default() };
        let mut hi = Lesson { lang: Lang::Hinglish, ..en.clone() };
        for x in lines.filter(|x| !x.trim().is_empty()) {
            let (k, r) = x.split_once(' ')?;
            let p: Vec<String> = r.split(" | ").map(|s| s.trim().to_string()).collect();
            match (k, p.len()) {
                ("h:", _) => hi.hook = r.into(),
                ("-", 6) => {
                    let base = Point { key: p[0].clone(), vis: p[5].clone(), ..Default::default() };
                    en.points.push(Point { say: p[1].clone(), kid: p[1].clone(), ..base.clone() });
                    hi.points.push(Point { say: p[2].clone(), text: p[1].clone(), key_line: p[3].clone(), more: p[4].clone(), ..base });
                }
                ("r:", _) => hi.remember = r.into(),
                ("t:", 2) => hi.tip = (p[0].clone(), p[1].clone()),
                ("q:", 7) => {
                    let wrong = vec![p[2].clone(), p[3].clone()];
                    en.quiz.push(Quiz { ask: p[0].clone(), right: p[1].clone(), wrong: wrong.clone(), why: p[4].clone(), book: None });
                    hi.quiz.push(Quiz { ask: p[5].clone(), right: p[1].clone(), wrong, why: p[6].clone(), book: Some(Box::new((p[0].clone(), p[1].clone(), p[4].clone()))) });
                }
                _ => return None,
            }
        }
        en.hook = first_sentence(&en.points.first()?.say);
        en.kid_hook = en.hook.clone();
        en.remember = hi.quiz.first().map(|q| format!("{} {}", q.right, q.page().2)).unwrap_or_default();
        (hi.points.len() > 2 && !hi.quiz.is_empty() && !hi.remember.is_empty() && !hi.tip.1.is_empty()).then_some((en, hi, names))
    }).collect()
}
fn first_sentence(s: &str) -> String {
    s.split_once(". ").map_or(s.to_string(), |x| format!("{}.", x.0))
}
/// The Hinglish lessons, with the drawings of the English ones.
fn all_hi() -> &'static [(Lesson, Vec<Vec<String>>)] {
    static L: OnceLock<Vec<(Lesson, Vec<Vec<String>>)>> = OnceLock::new();
    L.get_or_init(|| {
        let frames = all();
        include_str!("../assets/hinglish.txt").split("\n# ").filter_map(|b| {
            let mut lines = b.trim_start_matches("# ").lines();
            let mut head = lines.next()?.split(" | ").map(str::trim);
            let title = head.next()?;
            let (mut l, mut names) = frames.iter().find(|f| f.0.title == title)?.clone();
            names.extend(head.next().unwrap_or("").split(',').map(words).filter(|w| !w.is_empty()));
            (l.lang, l.quiz, l.joke, l.kid_hook, l.tip) = (Lang::Hinglish, vec![], String::new(), String::new(), Default::default());
            for p in &mut l.points {
                (p.key_line, p.more) = Default::default();
            }
            let mut i = 0;
            for x in lines {
                let Some((k, r)) = x.split_once(' ') else { continue };
                match k {
                    "h:" => l.hook = r.into(),
                    "-" if i < l.points.len() => {
                        l.points[i].text = std::mem::replace(&mut l.points[i].say, r.into());
                        l.points[i].kid = String::new();
                        i += 1;
                    }
                    "j:" => l.joke = r.into(),
                    "t:" => l.roast = r.into(),
                    "r:" => l.remember = r.into(),
                    "q:" => {
                        let p: Vec<String> = r.split(" | ").map(|s| s.trim().to_string()).collect();
                        if p.len() == 5 {
                            l.quiz.push(Quiz { ask: p[0].clone(), right: p[1].clone(), wrong: vec![p[2].clone(), p[3].clone()], why: p[4].clone(), book: None });
                        }
                    }
                    _ => {}
                }
            }
            // the reasons, examples and exam tips
            let mut k = 0;
            for (a, b) in deep().get(title).into_iter().flatten() {
                match a.split_once(' ') {
                    Some(("-", w)) if k < l.points.len() => {
                        (l.points[k].key_line, l.points[k].more) = (w.into(), b.to_string());
                        k += 1;
                    }
                    Some(("x", w)) => l.tip = (w.into(), b.to_string()),
                    _ => {}
                }
            }
            // the same question from the English lesson stands on the page
            if let Some((e, _)) = frames.iter().find(|f| f.0.title == title) {
                for (i, q) in l.quiz.iter_mut().enumerate() {
                    let same = |a: &str, b: &str| { let (a, b) = (words(a), words(b)); a.iter().any(|w| b.contains(w)) };
                    q.book = e.quiz.get(i).filter(|x| same(&x.right, &q.right)).map(|x| Box::new((x.ask.clone(), x.right.clone(), x.why.clone())));
                }
            }
            Some((l, names))
        }).chain(chapters().iter().map(|c| (c.1.clone(), c.2.clone()))).collect()
    })
}
fn deep() -> &'static HashMap<&'static str, Vec<(&'static str, &'static str)>> {
    static D: OnceLock<HashMap<&'static str, Vec<(&'static str, &'static str)>>> = OnceLock::new();
    D.get_or_init(|| include_str!("../assets/deep.txt").trim_start_matches("# ").split("\n# ").filter_map(|b| {
        let mut l = b.lines();
        Some((l.next()?, l.filter_map(|x| x.split_once(" | ")).collect()))
    }).collect())
}
/// Something Wren's own lessons say about a question, for the chat model, which knows fewer facts than it thinks.
pub fn known(question: &str) -> Option<&'static str> {
    static L: OnceLock<(Vec<(&'static str, HashSet<String>)>, HashMap<String, usize>)> = OnceLock::new();
    let (lines, seen) = L.get_or_init(|| {
        let mut n: HashMap<String, usize> = HashMap::new();
        let l: Vec<_> = [LESSONS, include_str!("../assets/hinglish.txt"), include_str!("../assets/deep.txt")].iter().flat_map(|f| f.lines()).filter(|x| !x.starts_with(['#', 'j', 't'])).map(|x| {
            let w: HashSet<String> = words(x).into_iter().collect();
            w.iter().for_each(|w| *n.entry(w.clone()).or_default() += 1);
            (x.split_once(' ').map_or(x, |s| s.1), w)
        }).collect();
        (l, n)
    });
    // a word that few lines have says more than a common one
    let ask: Vec<(String, f32)> = words(question).into_iter().filter_map(|w| seen.get(&w).filter(|n| **n < 40).map(|n| (w.clone(), 1.0 / (1.0 + *n as f32).ln()))).collect();
    let best = lines.iter().map(|(t, w)| (ask.iter().filter(|a| w.contains(&a.0)).map(|a| a.1).sum::<f32>(), ask.iter().filter(|a| w.contains(&a.0)).count(), *t)).max_by(|a, b| a.0.total_cmp(&b.0))?;
    (best.1 >= 2 && best.0 > 0.9).then_some(best.2)
}
/// A question the Hinglish lessons answer word for word: nothing has to be made up.
pub fn told(asked: &str) -> Option<&'static str> {
    let k = known(asked)?;
    let ask: HashSet<String> = words(asked).into_iter().collect();
    let have: HashSet<String> = words(k).into_iter().collect();
    let hit = ask.intersection(&have).count();
    let say = k.rsplit_once(" | ").map_or(k, |x| x.1);
    (hit >= 3 && hit * 3 >= ask.len() * 2 && hindi::is_hinglish(say) && k.matches(" | ").count() <= 1).then_some(say)
}
/// Every Hinglish lesson, for the tools that check and record them.
pub fn hinglish() -> impl Iterator<Item = &'static Lesson> {
    all_hi().iter().map(|l| &l.0)
}
pub fn hindi_jokes() -> Vec<&'static str> {
    all_hi().iter().map(|l| l.0.joke.as_str()).filter(|j| !j.is_empty()).collect()
}
pub fn count() -> usize {
    all().len()
}
pub fn titles() -> Vec<(&'static str, &'static str)> {
    all().iter().map(|l| (l.0.title.as_str(), l.0.subject.as_str())).collect()
}

/// The words that carry meaning, cut to a rough stem.
fn words(s: &str) -> Vec<String> {
    const SKIP: &[&str] = &["work", "works", "working", "make", "made", "use", "used", "happen", "happens", "mean", "meaning", "called", "thing", "things", "lesson", "topic", "chapter", "please", "basics", "basic", "simple", "video", "notes", "teach", "learn", "understand", "class", "grade", "short", "easy", "way", "help", "homework", "summary", "lots", "form", "types", "type", "kinds", "kind",
        // Hindi asking words
        "kya", "hai", "hain", "hota", "hoti", "hote", "kaise", "kese", "kyun", "kyu", "kyon", "ka", "ki", "ke", "ko", "se", "mein", "me", "aur", "par", "pe", "samjhao", "batao", "banta", "banti", "bante", "karta", "karti", "karte", "karein", "karo", "kar", "kaam", "matlab", "baare", "bare", "wala", "wali", "wale", "kisne", "kiya", "gaya", "lagta", "lagti", "kab", "kahan", "kitne", "kitni", "kitna", "ek", "mujhe", "hum", "chahiye", "the", "hua", "hue", "hui", "dete", "leti", "lete", "do", "kare", "diya"];
    library::terms(s).into_iter().filter(|w| !SKIP.contains(&w.as_str())).map(|w| match w.strip_suffix("ies") {
        Some(b) if b.len() > 2 => format!("{b}y"),
        _ if w.len() > 3 && w.ends_with('s') && !w.ends_with("ss") && !w.ends_with("is") => w[..w.len() - 1].to_string(),
        _ => w,
    }).collect()
}

/// The built-in lesson about this, if there is one.
pub fn find(topic: &str) -> Option<Lesson> {
    find_in(all(), topic)
}
/// The lesson in the wanted language.
pub fn find_for(topic: &str, lang: Lang) -> Option<Lesson> {
    if lang.is_hi() { find_in(all_hi(), topic).or_else(|| find_in(all_hi(), &hindi::roman(topic))).map(|l| Lesson { lang, ..l }) } else { find(topic) }
}
fn find_in(all: &[(Lesson, Vec<Vec<String>>)], topic: &str) -> Option<Lesson> {
    let t = words(topic);
    if t.is_empty() {
        return None;
    }
    let mut best: Option<(f32, &Lesson)> = None;
    for (l, names) in all {
        for n in names {
            if !n.iter().all(|w| t.contains(w)) {
                continue;
            }
            // most of the question has to be about this, so "heart" doesn't answer "Heart of Darkness"
            let cover = n.len() as f32 / t.len() as f32;
            if cover < 0.5 {
                continue;
            }
            let s = cover + n.len() as f32 * 0.1;
            if best.is_none_or(|b| s > b.0) {
                best = Some((s, l));
            }
        }
    }
    best.map(|b| b.1.clone())
}

// ---------- how to say it ----------

/// A theory question the chapters answer: a short lesson with the question, its answer and the idea behind it.
pub fn question(asked: &str, lang: Lang) -> Option<Lesson> {
    let t = words(asked);
    if t.len() < 2 {
        return None;
    }
    let set = |s: &str| words(s).into_iter().collect::<HashSet<String>>();
    let ask: HashSet<String> = t.into_iter().collect();
    let from = if lang.is_hi() { all_hi() } else { all() };
    let mut best: Option<(f32, &Lesson, usize)> = None;
    for (l, _) in from {
        for (i, q) in l.quiz.iter().enumerate() {
            for a in [q.ask.as_str(), q.page().0] {
                let have = set(a);
                let same = ask.intersection(&have).count() as f32;
                let s = same / ask.len().max(have.len()).max(1) as f32;
                if s >= 0.7 && same >= 2.0 && best.is_none_or(|b| s > b.0) {
                    best = Some((s, l, i));
                }
            }
        }
    }
    let (_, l, i) = best?;
    let q = l.quiz[i].clone();
    // the idea of the chapter that has most to do with it
    let w = set(&format!("{} {} {}", q.page().0, q.page().1, q.page().2));
    let k = (0..l.points.len()).max_by_key(|k| (set(&format!("{} {}", l.points[*k].key, l.points[*k].page())).intersection(&w).count(), std::cmp::Reverse(*k)))?;
    let hook = q.ask.clone();
    Some(Lesson {
        title: q.page().0.to_string(), subject: l.subject.clone(), class: l.class, hook: hook.clone(), kid_hook: hook, from: l.title.clone(),
        points: vec![Point { place: Some(k), ..l.points[k].clone() }],
        remember: String::new(), quiz: vec![q], lang, ..Default::default()
    })
}

/// "like I'm a caveman", "for a 1st grader": the style asked for, and the message without it.
pub fn style(text: &str) -> (Option<Style>, String) {
    let low = text.to_lowercase();
    if low.len() != text.len() {
        return (None, text.into());
    }
    let cave = ["caveman", "cave man", "cavemen", "cave main", "caveperson", "cavewoman", "cave style"];
    let kid = [
        "1st grade", "first grade", "2nd grade", "second grade", "3rd grade", "third grade", "grade 1", "grade 2", "grade 3", "class 1", "class 2", "class 3", "1 grade", "1 grader", "2 grader", "kindergarten", "preschool", "five year old", "5 year old", "5-year-old", "six year old",
        "6 year old", "7 year old", "8 year old", "i'm five", "im five", "i am five", "i'm 5", "im 5", "i am 5", "eli5", "a baby", "a child", "a little kid", "a kid", "for kids", "to kids", "for children", "a toddler", "a dummy", "for dummies", "a beginner", "i'm stupid", "i am stupid", "very simple words", "simplest way", "simple words",
    ];
    let normal = ["normal mode", "normal style", "normally again", "stop caveman", "like an adult", "like a university student", "like an expert"];
    // "class 12" is not "class 1"
    let whole = |k: &&&str| low.find(**k).is_some_and(|i| !low[i + k.len()..].starts_with(|c: char| c.is_ascii_digit()) && !low[..i].ends_with(|c: char| c.is_ascii_digit()));
    let (st, key) = if let Some(k) = cave.iter().find(whole) { (Style::Caveman, k) } else if let Some(k) = normal.iter().find(whole) { (Style::Normal, k) } else if let Some(k) = kid.iter().find(whole) { (Style::Kid, k) } else { return (None, text.into()) };
    // cut the whole phrase out: "… like I'm a 1st grader"
    let i = low.find(key).unwrap();
    let mut a = i;
    for lead in ["and teach me like i am ", "and teach me like i'm ", "and teach me like ", "and tought me like am ", "and explain like i'm ", "and explain it like i'm ", "and explain it like i am ", "and explain it like ", "and explain like ", "as if i am ", "as if i'm ", "as if i were ", "like i was ", "like i'm in ", "like i am in ", "like i'm ", "like i am ", "like im ", "like am ", "like you would to ", "like you're talking to ", "in the style of ", "in ", "for ", "to ", "as ", "like "] {
        for mid in ["a ", "an ", "the ", ""] {
            let l = format!("{lead}{mid}");
            if low[..a].ends_with(&l) {
                a -= l.len();
                break;
            }
        }
        if a != i {
            break;
        }
    }
    let end = i + key.len();
    let tail = low[end..].find(|c: char| !c.is_alphabetic()).map_or(text.len(), |k| end + k);
    let mut rest = text[tail..].trim_start().to_string();
    for w in ["style", "language", "way", "student", "mode"] {
        if rest.to_lowercase().starts_with(w) {
            rest = rest[w.len()..].trim_start().into();
        }
    }
    let out = format!("{} {}", text[..a].trim_end().trim_end_matches([',', '-', ':']), rest.trim_start_matches([',', ':', '-', ' ']));
    (Some(st), out.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// Turns any sentence into caveman talk. Works on every topic, instantly.
pub fn caveman(s: &str) -> String {
    const DROP: &[&str] = &["a", "an", "the", "is", "are", "was", "were", "am", "be", "been", "being", "of", "that", "which", "has", "have", "had", "will", "would", "does", "do", "did", "can", "could", "may", "might", "should", "very", "really", "usually", "often", "also", "just", "such", "its", "their", "about", "there"];
    const SWAP: &[(&str, &str)] = &[
        ("i", "me"), ("i'm", "me"), ("my", "me"), ("we", "us"), ("our", "us"), ("they", "them"), ("he", "him"), ("she", "her"), ("because", "why? because"), ("large", "big"), ("huge", "BIG BIG"), ("enormous", "BIG BIG"), ("giant", "BIG BIG"), ("small", "little"), ("tiny", "little little"), ("consume", "eat"), ("consumes", "eat"),
        ("water", "wet stuff"), ("sun", "big sky fire"), ("sun's", "big sky fire"), ("sunlight", "sky fire light"), ("energy", "strong stuff"), ("people", "humans"), ("person", "human"), ("doctor", "healer"), ("house", "cave"), ("home", "cave"), ("homes", "caves"), ("car", "rolling rock"), ("cars", "rolling rocks"), ("fast", "zoom"), ("quickly", "zoom"), ("good", "good good"), ("great", "good good"), ("bad", "bad bad"),
        ("dangerous", "bad bad"), ("many", "much much"), ("lots", "much much"), ("million", "many many many"), ("thousands", "many many"), ("beautiful", "pretty"), ("understand", "know"), ("important", "BIG"), ("food", "yum yum"), ("night", "dark time"), ("money", "shiny rocks"), ("coin", "shiny rock"), ("coins", "shiny rocks"), ("isn't", "not"), ("aren't", "not"), ("don't", "no"), ("doesn't", "no"), ("can't", "no can"), ("cannot", "no can"), ("didn't", "no"), ("you're", "you"), ("it's", "it"), ("that's", "that"),
    ];
    let mut out: Vec<String> = vec![];
    let mut start = true;
    for w in s.split_whitespace() {
        let core = w.trim_matches(|c: char| !c.is_alphanumeric());
        let low = core.to_lowercase();
        let tail: String = w.chars().rev().take_while(|c| ".,!?;:".contains(*c)).collect::<Vec<_>>().into_iter().rev().collect();
        // letters in formulas stay as they are
        let formula = core.chars().count() == 1 && core.chars().all(char::is_uppercase) && low != "i" && low != "a";
        if DROP.contains(&low.as_str()) && !formula {
            if let (true, Some(l)) = (!tail.is_empty(), out.last_mut()) {
                if !l.ends_with(['.', ',', '!', '?']) {
                    l.push_str(&tail);
                }
            }
            start |= tail.ends_with(['.', '!', '?']);
            continue;
        }
        let mut t = match SWAP.iter().find(|x| x.0 == low) {
            Some(x) if !formula => format!("{}{tail}", x.1),
            _ => w.to_string(),
        };
        if start {
            t = first_up(&t);
        }
        start = tail.ends_with(['.', '!', '?']);
        out.push(t);
    }
    out.join(" ").replace("  ", " ")
}
pub fn first_up(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

impl Point {
    /// What is written on the page.
    pub fn page(&self) -> &str {
        if self.text.is_empty() { &self.say } else { &self.text }
    }
    pub(crate) fn more_or_say(&self) -> String {
        if self.more.is_empty() { self.say.clone() } else { self.more.clone() }
    }
}
/// "class 10", "10th class", "kaksha 6": which class a message speaks of.
pub fn class_of(text: &str) -> Option<u8> {
    let low = text.to_lowercase().replace(['-', ',', '.', '?'], " ");
    let w: Vec<&str> = low.split_whitespace().collect();
    let num = |s: &str| s.trim_end_matches("st").trim_end_matches("nd").trim_end_matches("rd").trim_end_matches("th").parse::<u8>().ok().filter(|n| (1..=12).contains(n));
    const NAME: &[&str] = &["class", "std", "standard", "grade", "kaksha"];
    (0..w.len()).find_map(|i| if NAME.contains(&w[i]) { w.get(i + 1).and_then(|x| num(x)).or_else(|| i.checked_sub(1).and_then(|k| num(w[k]))) } else { None }).or_else(|| (low.contains("high school") || low.contains("board exam")).then_some(10))
}
impl Lesson {
    /// Plain notebook pages; small children get the colourful ones.
    pub fn notebook(&self) -> bool {
        !(1..=5).contains(&self.class)
    }
    /// Without the pencil marks and rough work that only the film uses.
    pub fn clean(&self) -> Lesson {
        let mut l = self.clone();
        let p = crate::lecture::plain;
        for x in &mut l.points {
            (x.say, x.kid, x.more) = (p(&x.say), p(&x.kid), p(&x.more));
        }
        l.tip.1 = p(&l.tip.1);
        l
    }
    pub fn line(&self, p: &Point, s: Style) -> String {
        if self.lang.is_hi() {
            return if s == Style::Caveman { hindi::caveman(&p.say) } else { p.say.clone() };
        }
        match s {
            Style::Normal => p.say.clone(),
            Style::Kid => if p.kid.is_empty() { p.say.clone() } else { p.kid.clone() },
            Style::Caveman => caveman(if p.kid.is_empty() { &p.say } else { &p.kid }),
        }
    }
    pub fn opening(&self, s: Style) -> String {
        if self.lang.is_hi() {
            return if s == Style::Caveman { format!("Ugh! Hum guru. {}", hindi::caveman(&self.hook)) } else { self.hook.clone() };
        }
        match s {
            Style::Normal => self.hook.clone(),
            Style::Kid => if self.kid_hook.is_empty() { self.hook.clone() } else { self.kid_hook.clone() },
            Style::Caveman => format!("Ugh! Me teach {}. {}", self.title.to_lowercase(), caveman(if self.kid_hook.is_empty() { &self.hook } else { &self.kid_hook })),
        }
    }

    /// The chat answer: the short version first, five points at most, no filler.
    pub fn answer(&self, s: Style) -> String {
        if self.worked && self.points.iter().any(|p| p.say.contains("[[") || p.more.contains(['[', '{'])) {
            return self.clean().answer(s);
        }
        let mut o = format!("**{}**\n\n", self.opening(s).trim());
        for (i, p) in self.points.iter().enumerate() {
            o += &format!("{}. **{}:** {}", i + 1, p.key, self.line(p, s));
            if let (Some(eq), Style::Normal) = (p.vis.strip_prefix('='), s) {
                o += &format!("  \n   `{}`", eq.trim());
            }
            if s != Style::Caveman && !p.more.is_empty() {
                o += &format!("  \n   {}", p.more);
            }
            o += "\n";
        }
        if !self.remember.is_empty() {
            o += &format!("\n**{}** {}\n", if self.lang.is_hi() { "Yaad rakho:" } else { "Remember:" }, if s == Style::Caveman && self.lang.is_hi() { hindi::caveman(&self.remember) } else if s == Style::Caveman { caveman(&self.remember) } else { self.remember.clone() });
        }
        if s != Style::Caveman && !self.tip.1.is_empty() {
            o += &format!("\n**Exam tip:** {}\n", self.tip.1);
        }
        if !self.roast.is_empty() {
            o += &format!("\n😏 {}\n", if s == Style::Caveman { hindi::caveman(&self.roast) } else { self.roast.clone() });
        }
        o.trim_end().to_string()
    }

    /// Markdown for a PDF: fuller than the chat answer.
    pub fn document(&self, s: Style) -> String {
        let this = self.clean();
        this.pages(s)
    }
    fn pages(&self, s: Style) -> String {
        let mut o = format!("# {}\n\n{}\n\n", self.title, self.opening(s));
        for p in &self.points {
            o += &format!("## {}\n\n{}\n\n", p.key, self.line(p, s));
            if !p.more.is_empty() {
                o += &format!("{}\n\n", crate::lecture::plain(&p.more));
            }
            if s == Style::Normal && !p.kid.is_empty() && p.kid != p.say && !self.worked {
                o += &format!("*In short:* {}\n\n", p.kid);
            }
            if let Some(eq) = p.vis.strip_prefix('=') {
                o += &format!("**{}**\n\n", eq.trim());
            }
        }
        if !self.remember.is_empty() {
            o += &format!("## {}\n\n{}\n\n", if self.lang.is_hi() { "Yaad rakho" } else { "Remember" }, self.remember);
        }
        if !self.tip.1.is_empty() {
            o += &format!("## Exam tip\n\n{}\n\n", self.tip.1);
        }
        if !self.quiz.is_empty() {
            o += if self.lang.is_hi() { "## Khud ka test lo\n\n" } else { "## Test yourself\n\n" };
            for (i, q) in self.quiz.iter().enumerate() {
                let mut c: Vec<&String> = q.wrong.iter().chain([&q.right]).collect();
                c.sort();
                o += &format!("{}. {} ({})\n", i + 1, q.ask, c.iter().map(|x| x.as_str()).collect::<Vec<_>>().join(" / "));
            }
            o += &format!("\n{} {}\n", if self.lang.is_hi() { "Jawab:" } else { "Answers:" }, self.quiz.iter().enumerate().map(|(i, q)| format!("{}. {}", i + 1, q.right)).collect::<Vec<_>>().join("; "));
        }
        o
    }
}

// ---------- making lessons ----------

pub const JOKES: &[&str] = &[
    "Why was the maths book sad? It had too many problems.", "Parallel lines have so much in common. It's a shame they'll never meet.", "Why did the student eat his homework? The teacher said it was a piece of cake.", "What is a maths teacher's favourite season? Sum-mer.",
    "Why did the two fours skip lunch? They already eight.", "What do you call friends who love maths? Alge-bros.", "Why can't you trust stairs? They are always up to something.", "What did one wall say to the other? I'll meet you at the corner.", "Why did the scarecrow win a prize? He was outstanding in his field.",
    "What do you call a bear with no teeth? A gummy bear.", "Why did the bicycle fall over? It was two tired.", "What has ears but can't hear? A cornfield.", "Why don't eggs tell jokes? They'd crack each other up.",
];
pub fn joke(seed: u64) -> String {
    JOKES[seed as usize % JOKES.len()].into()
}

/// A worked answer as a lesson, so it can become a video or a page of notes.
pub fn from_solved(s: &Solved, seed: u64) -> Lesson {
    let mut points: Vec<Point> = vec![];
    if !s.question.is_empty() && s.question.chars().count() < 330 {
        points.push(Point { key: "The question".into(), say: "First read the question slowly. What is given, and what is asked?".into(), kid: "Read the question first.".into(), vis: format!("={}", s.question), ..Default::default() });
    }
    if !s.idea.is_empty() {
        points.push(Point { key: "Idea".into(), say: s.idea.clone(), kid: s.idea.clone(), vis: "bulb ^".into(), ..Default::default() });
    }
    match &s.pic {
        Pic::Count(a, o, b) => points.push(Point { key: "Picture it".into(), say: "Let's see it with real things.".into(), kid: "Let's count together!".into(), vis: format!("count:{a}{o}{b}:apple"), ..Default::default() }),
        Pic::Pie(n, d) => points.push(Point { key: "Picture it".into(), say: format!("{n} of {d} equal slices."), kid: format!("Cut it in {d}. Take {n}."), vis: format!("pie:{n}/{d} \"{n}/{d}\""), ..Default::default() }),
        Pic::Shape(k, l) => points.push(Point { key: "Draw it".into(), say: "Draw it and write the numbers on.".into(), kid: "Draw it first!".into(), vis: format!("shape:{k}:{}", l.join(",")), ..Default::default() }),
        _ => {}
    }
    // the question stands at the top already
    const AGAIN: [&str; 4] = ["Write down the equation.", "Write the equations neatly.", "This is what we need to integrate.", "Start with the function."];
    let skip = !s.question.is_empty() && s.question.chars().count() < 330 && s.steps.len() > 1 && AGAIN.iter().any(|a| *a == s.steps[0].say || hindi::step(a) == s.steps[0].say);
    for (i, x) in s.steps.iter().skip(skip as usize).enumerate() {
        let say = if x.say.is_empty() { x.show.clone() } else { x.say.clone() };
        points.push(Point { key: format!("Step {}", i + 1), kid: say.clone(), say, vis: if x.show.is_empty() { String::new() } else { format!("={}", x.show) }, more: x.why.clone(), key_line: x.draw.clone(), ..Default::default() });
    }
    if let Pic::Plot(e, p) = &s.pic {
        points.push(Point { key: "See it".into(), say: "Here is what it looks like.".into(), kid: "Look, a picture of it!".into(), vis: format!("plot:{}:{}", crate::maths::show(&e.0), p.iter().map(|q| format!("{:.4},{:.4}", q.0, q.1)).collect::<Vec<_>>().join(";")), ..Default::default() });
    }
    Lesson {
        tip: (if s.trap.is_empty() { String::new() } else { "Careful".into() }, s.trap.clone()),
        title: s.title.clone(),
        subject: s.topic.into(),
        hook: format!("Let's solve this one together: {}.", s.title),
        kid_hook: "Let's solve this together! It's easier than it looks.".into(),
        points,
        joke: joke(seed),
        remember: s.tip.into(),
        quiz: if s.practice.0.is_empty() { vec![] } else { vec![Quiz { ask: s.practice.0.clone(), right: s.practice.1.clone(), ..Default::default() }] },
        article: None,
        worked: true, roast: String::new(), lang: Lang::English,
        ..Default::default()
    }
}

/// The part of the lesson that says the final answer.
pub fn answer_point(s: &Solved) -> Point {
    Point { key: "Answer".into(), say: format!("So the answer is: {}", s.answer), kid: format!("The answer is {}! Well done!", s.answer), vis: format!("!{}", s.answer), ..Default::default() }
}

fn sentences(t: &str) -> Vec<String> {
    let c: Vec<char> = t.chars().collect();
    let (mut o, mut a) = (vec![], 0);
    for i in 0..c.len() {
        if ".!?".contains(c[i]) && c.get(i + 1).is_none_or(|x| x.is_whitespace()) {
            // not after "Dr." or an initial
            let w: String = c[a..i].iter().rev().take_while(|x| !x.is_whitespace()).collect();
            if c[i] == '.' && (w.chars().count() == 1 || ["rD", "rM", "srM", "tS", "ac", "tb", "ge", "g.e", "e.i", "sv", "oN"].contains(&w.as_str())) {
                continue;
            }
            let s: String = c[a..=i].iter().collect::<String>().trim().into();
            if !s.is_empty() {
                o.push(s);
            }
            a = i + 1;
        }
    }
    o
}

/// A sentence that makes sense without the ones around it, and has no holes in it.
fn stands_alone(s: &str) -> bool {
    let n = s.chars().count();
    let w: Vec<&str> = s.split_whitespace().collect();
    let c: Vec<char> = s.chars().collect();
    let low = s.to_lowercase();
    let first = w.first().map(|x| x.to_lowercase()).unwrap_or_default();
    // "VolcanoesThe": a heading ran into the text
    let glued = c.windows(3).any(|x| x[0].is_lowercase() && x[1].is_uppercase() && x[2].is_lowercase()) && !["Mc", "Mac", "iPhone", "YouTube", "JavaScript", "eBay"].iter().any(|k| s.contains(k));
    let last = w.last().map(|x| x.trim_end_matches(['.', '!', '?']).to_lowercase()).unwrap_or_default();
    (25..=230).contains(&n)
        && w.len() > 4
        && c[0].is_uppercase()
        && !glued
        && !s.contains("==")
        && !c.windows(2).any(|x| x[0] == '.' && (x[1].is_lowercase() || x[1] == ','))
        && !low.starts_with("for the ") | !low.contains(" see ")
        && !["both", "of", "these", "this", "those", "such", "however", "also", "but", "and", "so", "then", "or", "see", "other"].contains(&first.trim_end_matches(','))
        && !["covers", "is", "are", "was", "of", "about", "and", "the", "a", "to", "in", "with", "by", "from", "between", "has", "have", "around", "than"].contains(&last.as_str())
        && ![" of , ", " , ", "is about and", " by the .", "spelling", "spelled", "pronounced", "plural of", "are covered by", "can mean", "may refer", "for example:"].iter().any(|k| low.contains(k))
}

/// Builds a lesson from an encyclopedia article: its clearest short sentences, with matching drawings.
pub fn from_article(title: &str, body: &str, id: i64, seed: u64) -> Option<Lesson> {
    let intro = body.split(" == ").next().unwrap_or(body);
    let clean = |s: &str| {
        // drop asides in brackets: they read badly aloud
        let (mut o, mut d) = (String::new(), 0);
        for c in s.chars() {
            match c {
                '(' | '[' => d += 1,
                ')' | ']' if d > 0 => d -= 1,
                c if d == 0 => o.push(c),
                _ => {}
            }
        }
        o.replace(" ,", ",").replace(" .", ".").split_whitespace().collect::<Vec<_>>().join(" ")
    };
    let take = |t: &str, n: usize| -> Vec<String> {
        sentences(&clean(t)).into_iter().filter(|s| stands_alone(s)).take(n).collect()
    };
    let mut s = take(intro, 6);
    if s.len() < 4 {
        for x in take(&body.replace(" === ", ". ").replace(" == ", ". "), 9) {
            if !s.contains(&x) && s.len() < 6 {
                s.push(x);
            }
        }
    }
    if s.len() < 2 {
        return None;
    }
    let hook = s.remove(0);
    s.truncate(5);
    if s.is_empty() {
        return None;
    }
    let mut used: Vec<String> = library::terms(title);
    let points = s.iter().map(|x| {
        let k = keyword(x, &used);
        used.push(k.to_lowercase());
        Point { key: first_up(&k), say: x.clone(), kid: x.clone(), vis: board::suggest(x, title), ..Default::default() }
    }).collect();
    Some(Lesson { tip: Default::default(), title: title.into(), subject: "Encyclopedia".into(), hook: hook.clone(), kid_hook: hook, points, joke: joke(seed), remember: String::new(), quiz: vec![], article: Some(id), worked: false, roast: String::new(), lang: Lang::English, ..Default::default() })
}
/// A word or two that says what a sentence is about.
fn keyword(s: &str, used: &[String]) -> String {
    let w: Vec<&str> = s.split_whitespace().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric())).collect();
    // names of two words first, then the longest plain word
    for (i, p) in w.windows(2).enumerate() {
        let cap = |x: &str| x.chars().next().is_some_and(char::is_uppercase) && x.len() > 2;
        if i > 0 && cap(p[0]) && cap(p[1]) && !used.contains(&p[0].to_lowercase()) {
            return format!("{} {}", p[0], p[1]);
        }
    }
    let good = library::terms(s);
    const DULL: &[&str] = &["called", "different", "usually", "sometimes", "important", "because", "example", "including", "however", "another", "between", "around", "during", "through", "people", "things", "something"];
    good.iter().filter(|x| !used.contains(x) && !DULL.contains(&x.as_str()) && x.chars().all(char::is_alphabetic)).max_by_key(|x| x.len().min(11)).cloned().unwrap_or("Good to know".into())
}

/// What the model wrote, line by line: "key | sentence | simple sentence".
pub fn from_lines(title: &str, text: &str, article: Option<i64>, seed: u64) -> Option<Lesson> {
    let mut l = Lesson { title: title.into(), subject: "Lesson".into(), article, ..Default::default() };
    for x in text.lines() {
        let x = x.trim().trim_start_matches(|c: char| c.is_ascii_digit() || "-*•.) ".contains(c)).replace("**", "");
        let low = x.to_lowercase();
        let rest = |k: &str| x[k.len()..].trim().to_string();
        if low.starts_with("hook:") {
            l.hook = rest("hook:");
        } else if low.starts_with("joke:") {
            l.joke = rest("joke:");
        } else if low.starts_with("remember:") {
            l.remember = rest("remember:");
        } else if x.matches('|').count() >= 1 && l.points.len() < 5 {
            let p: Vec<&str> = x.split('|').map(str::trim).collect();
            if p[0].is_empty() || p[1].split_whitespace().count() < 3 || p[0].split_whitespace().count() > 6 {
                continue;
            }
            let kid = p.get(2).filter(|k| k.split_whitespace().count() > 2).unwrap_or(&p[1]).to_string();
            l.points.push(Point { key: first_up(p[0]), say: p[1].into(), vis: board::suggest(&format!("{} {}", p[0], p[1]), title), kid, ..Default::default() });
        }
    }
    if l.points.len() < 2 {
        return None;
    }
    if l.hook.is_empty() {
        l.hook = format!("Here is {} in a few easy steps.", title);
    }
    l.kid_hook = l.hook.clone();
    if l.joke.split_whitespace().count() < 4 {
        l.joke = joke(seed);
    }
    Some(l)
}

/// Text for the voice: symbols become words.
pub fn aloud(s: &str) -> String {
    let maths = |w: &str| w.chars().any(|c| "=+×÷√²³⁴ⁿˣ∫≤≥≈±π→−".contains(c));
    let s = s.replace("**", "").replace("BCE", "B C E").replace("CE.", "C E.").replace(" e.g. ", " for example ").replace('→', " then ").replace(['…', '“', '”', '"'], " ").replace("CO₂", "C O 2").replace("H₂O", "H 2 O").replace("O₂", "O 2");
    s.split_whitespace().map(|w| if maths(w) { spoken(w) } else { w.replace('/', " over ").replace('°', " degrees ") }).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn english_lessons_are_as_complete() {
        let mut walks = 0;
        for l in english() {
            assert!(!l.hook.is_empty() && !l.remember.is_empty() && !l.tip.1.is_empty() && l.quiz.len() > 1, "{}", l.title);
            assert!(l.points.iter().all(|p| !p.say.is_empty() && !p.key_line.is_empty() && !p.more.is_empty()), "{}", l.title);
            let hi = hinglish().find(|h| h.title == l.title).unwrap();
            for i in 0..l.points.len() {
                let (a, b) = (crate::pics::tour(l, i), crate::pics::tour(hi, i));
                assert_eq!(a.len(), b.len(), "{} {i}", l.title);
                walks += usize::from(!a.is_empty());
            }
        }
        assert!(walks > 60, "{walks}");
    }
    #[test]
    fn every_point_has_a_reason_and_every_lesson_a_tip() {
        for l in hinglish() {
            assert!(!l.tip.1.is_empty(), "{}", l.title);
            for p in &l.points {
                assert!(!p.more.is_empty() && p.key_line.chars().count() < 60, "{}: {}", l.title, p.key);
            }
        }
        assert!(known("Which river is known as the 'Dakshin Ganga'?").unwrap().contains("Godavari"));
        assert!(known("What is the capital of Peru?").is_none());
        assert!(told("bijli pehle dikhti hai awaaz baad mein kyun aati hai").unwrap().contains("light bahut tez"));
        assert!(told("Titanic kyun dooba tha").is_none() && told("mera naam kya hai").is_none());
    }
    #[test]
    fn lessons_are_complete() {
        assert!(count() >= 90, "{}", count());
        for (l, _) in all() {
            assert!(l.points.len() >= 3 && !l.hook.is_empty() && !l.kid_hook.is_empty() && !l.remember.is_empty(), "{}", l.title);
            assert!((2..=3).contains(&l.quiz.len()), "{}", l.title);
            for p in &l.points {
                assert!(!p.kid.is_empty() && !p.vis.is_empty(), "{}: {}", l.title, p.key);
            }
            for q in &l.quiz {
                assert!(!q.wrong.contains(&q.right) && !q.why.is_empty(), "{}", q.ask);
            }
        }
    }
    #[test]
    fn hinglish_lessons() {
        assert_eq!((all_hi().len(), chapters().len()), (134, 25));
        for (l, names) in all_hi() {
            assert!(l.points.iter().all(|p| !p.say.is_empty() && !p.vis.is_empty()) && l.quiz.len() >= 2 && !l.remember.is_empty() && names.len() > 1, "{}", l.title);
            for t in l.points.iter().map(|p| &p.say).chain([&l.hook, &l.joke, &l.roast, &l.remember]).chain(l.quiz.iter().flat_map(|q| [&q.ask, &q.right, &q.why])) {
                assert!(board::writable(t), "{t}");
                assert!(!hindi::spoken(t).chars().any(|c| c.is_ascii_digit()), "{t}");
            }
        }
        for (q, t) in [("gravity kya hai", "Gravity"), ("aasman neela kyun hota hai", "Light"), ("bharat kaise azaad hua", "Indian freedom struggle"), ("chumbak kaise kaam karta hai", "Magnets"), ("प्रकाश संश्लेषण क्या है", "Photosynthesis"), ("explain photosynthesis", "Photosynthesis"), ("lbw kya hota hai", "Cricket rules"), ("padhai kaise karein", "Memory and learning"), ("newton ke niyam", "Forces"), ("pythagoras theorem", "Pythagoras"), ("samvidhan kya hai", "Constitution of India")] {
            assert_eq!(find_for(q, Lang::Hinglish).map(|l| l.title).as_deref(), Some(t), "{q}");
        }
        assert!(find_for("meri billi ka naam", Lang::Hinglish).is_none());
    }
    #[test]
    fn finds_lessons() {
        let f = |s: &str| find(s).map(|l| l.title);
        for (q, t) in [
            ("photosynthesis", "Photosynthesis"), ("how do plants make food", "Photosynthesis"), ("why is the sky blue?", "Light"), ("Newton's third law", "Forces"), ("world war 2", "World War 2"), ("ww1", "World War 1"), ("the quadratic formula", "Quadratic equations"),
            ("what is inflation", "Supply and demand"), ("how does the heart work", "Heart and blood"), ("why does alcohol make you drunk", "Alcohol and the body"), ("why do we have seasons", "Day, night and seasons"), ("metaphor", "Poetry and figures of speech"), ("black holes", "Stars and black holes"),
            ("partition of India", "Colonialism and independence"), ("how to write an essay", "Writing an essay"), ("nouns and verbs", "Parts of speech"), ("python programming", "Coding"),
        ] {
            assert_eq!(f(q).as_deref(), Some(t), "{q}");
        }
        for q in ["Heart of Darkness by Joseph Conrad", "best pizza in Karachi", "who won the match yesterday", "Elon Musk", "hello"] {
            assert_eq!(f(q), None, "{q}");
        }
    }
    #[test]
    fn styles() {
        let s = |t: &str| style(t);
        assert_eq!(s("explain gravity like I'm a caveman"), (Some(Style::Caveman), "explain gravity".into()));
        assert_eq!(s("make a video about gravity for a 1st grader"), (Some(Style::Kid), "make a video about gravity".into()));
        assert_eq!(s("explain black holes like i'm 5"), (Some(Style::Kid), "explain black holes".into()));
        assert_eq!(s("Explain in caveman style: why does it rain"), (Some(Style::Caveman), "Explain why does it rain".into()));
        assert_eq!(s("class 12 physics notes on light"), (None, "class 12 physics notes on light".into()));
        assert_eq!(s("explain gravity"), (None, "explain gravity".into()));
    }
    #[test]
    fn caveman_talk() {
        assert_eq!(caveman("The leaf is like a tiny solar panel."), "Leaf like little little solar panel.");
        assert_eq!(caveman("The Sun warms water, and it goes up."), "Big sky fire warms wet stuff, and it goes up.");
        assert!(caveman("Force = mass × acceleration. F = m × a").contains("F = m"));
    }
    #[test]
    fn article_lessons() {
        let l = from_article("Volcano", "A volcano is a mountain where lava comes from a magma chamber under the ground. Most volcanoes have a volcanic crater at the top (see caldera). When a volcano is active, materials come out of it. The materials include lava, steam, gases and ash. Volcanoes are found on the edges of tectonic plates.", 7, 3).unwrap();
        assert!(l.points.len() >= 2 && l.hook.starts_with("A volcano is") && !l.points.iter().any(|p| p.say.contains("caldera")));
    }
}
