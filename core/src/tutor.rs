//! The tutor: picks the right tool for a message without asking a model, and turns lessons into
//! videos, handwritten notes, slides, PDFs and quizzes.
use crate::{hindi::{self, Lang}, board::{self, Beat, Host}, lesson::{self, aloud, caveman, Lesson, Point, Style}, solve, video::{self, Track}, R};
use std::{path::Path, sync::Arc};

// ---------- the quick chooser ----------
// Decision models such as Jev answer "which of these?" without writing any text. The same idea fits a
// phone when the choices are few and fixed: plain rules decide in microseconds, so no model has to
// wake up just to work out what is being asked.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Make {
    Video,
    Notes,
    Slides,
    Quiz,
}
impl Make {
    pub fn kind(self) -> &'static str {
        match self {
            Make::Video => "video",
            Make::Notes => "notes",
            Make::Slides => "slides",
            Make::Quiz => "quiz",
        }
    }
}
const FILLER: &[&str] = &[
    "make", "making", "create", "creat", "generate", "give", "get", "do", "draw", "write", "prepare", "produce", "build", "design", "show", "send", "me", "us", "a", "an", "the", "some", "my", "one", "please", "pls", "plz", "can", "could", "would", "will", "you", "i", "want", "need", "like", "to", "of", "on", "about", "for", "from", "with", "and",
    "in", "as", "by", "into", "that", "which", "explain", "explains", "explaining", "explained", "explanation", "teach", "teaches", "teaching", "tell", "video", "videos", "vedio", "vidio", "explainer", "explaner", "explanatory", "animated", "animation", "animations", "clip", "movie", "film", "short", "quick", "small", "nice", "good", "funny", "simple", "easy", "interesting", "detailed", "full", "complete", "proper", "beautiful", "cute",
    "notes", "note", "handwritten", "handmade", "hand", "written", "made", "study", "revision", "class", "lecture", "photo", "picture", "image", "page", "pages", "presentation", "presentations", "slides", "slide", "slideshow", "powerpoint", "ppt", "pptx", "deck", "quiz", "quizzes", "test", "mcq", "mcqs", "practice", "questions", "question", "exam", "ask", "topic", "subject", "chapter", "lesson", "kids", "using", "wren", "hey", "hi", "hello", "ok", "okay", "now", "then", "also", "its", "it's", "is", "are", "what", "voice", "talking", "whiteboard", "style", "file", "pdf", "document",
];
/// The subject of a request: what is left when the asking words are gone from both ends.
pub fn topic(text: &str) -> String {
    let w: Vec<&str> = text.split_whitespace().collect();
    let bare = |s: &str| s.to_lowercase().trim_matches(|c: char| !c.is_alphanumeric() && c != '=' && c != '√').to_string();
    let mut a = 0;
    // "what is" and "how do" belong to the subject once the asking words are over
    let keep = |s: &str| ["what", "is", "are"].contains(&s);
    while a < w.len() && FILLER.contains(&bare(w[a]).as_str()) && !(keep(&bare(w[a])) && a > 0) {
        a += 1;
    }
    let mut b = w.len();
    while b > a && (FILLER.contains(&bare(w[b - 1]).as_str()) || ["this", "that", "it", "above"].contains(&bare(w[b - 1]).as_str()) && b - a == 1) {
        b -= 1;
    }
    w[a..b].join(" ").trim_matches(|c: char| "?.!,: \"'“”".contains(c)).to_string()
}

/// Does this message ask for a video, notes, slides or a quiz? An empty topic means "what we just talked about".
pub fn wants(text: &str) -> Option<(Make, String)> {
    let low = format!(" {} ", text.lines().next()?.to_lowercase().replace(|c: char| !c.is_alphanumeric() && c != '\'', " ").split_whitespace().collect::<Vec<_>>().join(" "));
    let has = |k: &[&str]| k.iter().any(|w| low.contains(&format!(" {w} ")));
    if low.len() > 700 || has(&["how do i make", "how to make", "how can i make", "how to create", "how do i create", "video game", "video games", "video call", "how does video", "video editing", "take notes", "taking notes", "musical notes", "music notes", "bank notes"]) {
        return None;
    }
    let order = has(&["make", "create", "generate", "give", "need", "want", "prepare", "write", "show", "do", "design", "build", "draw", "turn", "get", "produce", "making", "can you", "could you", "send"]);
    let first = low.trim().split(' ').next().unwrap_or("");
    let m = if has(&["video", "videos", "vedio", "vidio", "explainer", "explaner", "animation", "animated"]) && (order || has(&["explain", "explaining", "in a video", "teach", "about", "on", "of", "as a video", "with a video"]) || ["video", "explainer", "explaner", "animated"].contains(&first)) {
        Make::Video
    } else if has(&["presentation", "slides", "slideshow", "slide show", "powerpoint", "ppt", "pptx", "slide deck"]) && (order || has(&["about", "on", "for", "of"]) || ["presentation", "slides", "ppt", "powerpoint"].contains(&first)) {
        Make::Slides
    } else if has(&["quiz", "quiz me", "test me", "mcq", "mcqs", "practice questions", "test my knowledge", "ask me questions", "practice test"]) {
        Make::Quiz
    } else if has(&["handwritten", "hand written", "handmade", "hand made"]) && has(&["notes", "note", "page", "pages"]) || has(&["study notes", "revision notes", "class notes", "short notes", "notes on", "notes about", "notes of", "notes for", "make notes", "write notes", "give notes", "create notes", "me notes"]) && !has(&["pdf"]) {
        Make::Notes
    } else {
        return None;
    };
    // "in english make notes on atoms": the language isn't the topic
    let mut line = text.lines().next()?.trim();
    for k in ["in english", "in hinglish", "in hindi"] {
        let l = line.to_lowercase();
        if l.len() != line.len() {
            break;
        }
        if l.starts_with(&format!("{k} ")) { line = line[k.len()..].trim_start_matches([' ', ',']) } else if l.ends_with(&format!(" {k}")) { line = line[..line.len() - k.len()].trim_end() }
    }
    let t = topic(line);
    let back = ["this", "that", "it", "this video", "that video", "above", "this answer", "that answer", "the answer", "this question", "that question", "same", "last one", "previous", "this topic", "that topic", "the above"].contains(&t.to_lowercase().as_str());
    let rest: String = text.lines().skip(1).collect::<Vec<_>>().join(" ");
    let t = if back { String::new() } else { t };
    Some((m, if t.is_empty() && !rest.trim().is_empty() { rest.trim().into() } else { t }))
}

/// "Explain X", "what is X", "how does X work": a question a lesson can answer.
pub fn explains(text: &str) -> bool {
    let low = text.trim().to_lowercase();
    let n = low.split_whitespace().count();
    n >= 1
        && n <= 16
        && (["explain", "what is", "what are", "what's", "what was", "what were", "how does", "how do", "how did", "how is", "how are", "why is", "why do", "why does", "why are", "why did", "who is", "who was", "who were", "who are", "where is", "teach me", "tell me about", "describe", "define", "help me understand", "i want to learn", "learn about", "introduction to", "meaning of", "how to"].iter().any(|p| low.starts_with(p))
            || n <= 4 && !low.ends_with('!'))
}

// ---------- the voice ----------

#[derive(Clone, Copy)]
pub struct Line<'a> {
    pub text: &'a str,
    /// Ends in a laugh.
    pub joke: bool,
    pub pitch: f32,
    pub rate: f32,
}
/// Writes the spoken line to a WAV file; false if there is no voice on this device.
pub type Voice = Arc<dyn Fn(&Line, &Path) -> bool + Send + Sync>;

/// The voice used on a computer during development.
pub fn espeak() -> Voice {
    Arc::new(|l, out| {
        std::process::Command::new("espeak-ng")
            .args(["-v", "en-us", "-p", &format!("{}", (l.pitch * 45.0) as i32), "-s", &format!("{}", (l.rate * 158.0) as i32), "-w"])
            .arg(out)
            .arg(l.text)
            .status()
            .is_ok_and(|s| s.success())
    })
}
fn sound_of(s: Style) -> (f32, f32) {
    match s {
        Style::Normal => (1.0, 1.0),
        Style::Kid => (1.22, 0.94),
        Style::Caveman => (0.6, 0.88),
    }
}

// ---------- the script ----------

/// Key words get a bullet; a figure is drawn.
fn written(k: &str) -> String {
    if k.is_empty() || k.starts_with("region:") || k.starts_with("figure:") { k.into() } else { format!("•{k}") }
}
/// The heading over a step.
fn l_head(l: &Lesson, p: &Point, s: Style) -> String {
    if l.worked && p.key.starts_with("Step") { l.line(p, s) } else { p.key.clone() }
}
/// What the teacher says and draws, in order.
pub fn script(l: &Lesson, s: Style) -> Vec<Beat> {
    if l.lang.is_hi() {
        return script_hi(l, s);
    }
    let cave = s == Style::Caveman;
    let b = |say: String| Beat { say, ..Default::default() };
    let mut v = vec![b(if l.worked && cave { "Ugh! Number problem. No fear. Me solve.".into() } else { l.opening(s) })];
    for (i, p) in l.points.iter().enumerate() {
        let mut say = l.line(p, s);
        if let (true, Some(m)) = (l.worked && p.key != "The question", p.vis.strip_prefix('=')) {
            if m.chars().count() < 70 && m != p.say {
                say = format!("{say} {m}");
            }
        }
        if cave && i % 2 == 1 {
            say = format!("{} {say}", ["Ooga!", "Ugh.", "Hmm."][i / 2 % 3]);
        }
        // the plain version of the same idea, after the exact one
        if l.worked && !cave && !p.more.is_empty() {
            v.push(Beat { say, head: l_head(l, p, s), vis: p.vis.clone(), follows: false, ..Default::default() });
            v.push(Beat { say: p.more.clone(), vis: written(&p.key_line), pause: 1.3, ..Default::default() });
            continue;
        }
        let more = s == Style::Normal && !l.worked && !p.kid.is_empty() && p.kid != p.say;
        v.push(Beat { say, head: if l.worked && p.key.starts_with("Step") { l.line(p, s) } else { p.key.clone() }, vis: p.vis.clone(), follows: more, ..Default::default() });
        if more {
            v.push(Beat { say: format!("{} {}", ["Think of it like this.", "In simple words:", "Put another way:"][i % 3], p.kid), vis: if p.kid.chars().count() < 75 { format!("•{}", p.kid) } else { String::new() }, ..Default::default() });
        }
    }
    if !l.remember.is_empty() {
        let r = if cave { caveman(&l.remember) } else { l.remember.clone() };
        v.push(Beat { say: format!("{} {r}", if cave { "You remember this!" } else { "Remember:" }), head: "Remember!".into(), vis: format!("!{r}"), ..Default::default() });
    }
    if l.worked && !cave && !l.tip.1.is_empty() {
        v.push(Beat { say: l.tip.1.clone(), head: "Careful".into(), vis: "alert-triangle !".into(), ..Default::default() });
    }
    if let Some(q) = l.quiz.first().filter(|_| l.worked) {
        // one to do alone: time to pause the film, then only the answer
        let (a, b) = if l.lang.is_hi() { ("Ab ek tum karo. Video pause karo, copy uthao, aur yeh solve karo.", "Kar liya? Toh answer milao. Yeh aana chahiye.") } else { ("Now you try one. Pause the video, take your notebook and solve this.", "Done? Compare your answer with this.") };
        v.push(Beat { say: a.into(), head: if l.lang.is_hi() { "Ab tumhari baari" } else { "Your turn" }.into(), vis: format!("={}", q.ask), pause: 5.0, ..Default::default() });
        v.push(Beat { say: b.into(), vis: format!("!{}", q.right), ..Default::default() });
    } else if let Some(q) = l.quiz.first() {
        let mut o: Vec<&String> = q.wrong.iter().chain([&q.right]).collect();
        o.sort();
        let list = o.iter().zip(['A', 'B', 'C', 'D']).map(|(t, c)| format!("{c}) {t}")).collect::<Vec<_>>();
        v.push(Beat { say: format!("{} {}", if cave { "Me ask. You think." } else { "Your turn." }, q.ask), head: q.ask.clone(), vis: format!("={}", list.join("\n")), pause: 2.6, ..Default::default() });
        v.push(Beat { say: format!("{} {}. {}", if cave { "It is" } else { "The answer is:" }, q.right, if cave { caveman(&q.why) } else { q.why.clone() }), vis: format!("!{}", q.right), ..Default::default() });
    }
    v.push(b(match s {
        Style::Caveman => "You smart human now. Me go hunt. Bye bye!".into(),
        Style::Kid => "Great job! You are super smart. Bye bye!".into(),
        _ => "That's it. Ask me anything you like next.".into(),
    }));
    v
}

/// The same film in Hinglish. The board shows Roman letters; the voice speaks Hindi.
fn script_hi(l: &Lesson, s: Style) -> Vec<Beat> {
    let cave = s == Style::Caveman;
    let say = |t: &str| if cave { hindi::caveman(t) } else { t.to_string() };
    let b = |say: String| Beat { say, ..Default::default() };
    // the teasing is part of the teaching: no "joke time", no drums, no laughing
    let tease = || Beat { say: say(&l.roast), vis: "mood-wink ^".into(), ..Default::default() };
    let mut v = vec![b(if l.worked && cave { "Ugh! Number problem. Darna nahi. Hum solve karega.".into() } else { l.opening(s) })];
    let half = l.points.len().div_ceil(2);
    let key = |k: &str| match k { "The question" => "Sawaal", "Answer" => "Jawab", "See it" => "Aise dikhta hai", k => k }.to_string();
    for (i, p) in l.points.iter().enumerate() {
        if i == half && !l.roast.is_empty() && !l.worked {
            v.push(tease());
        }
        let mut t = l.line(p, s);
        if let (true, Some(m)) = (l.worked && p.key != "The question", p.vis.strip_prefix('=')) {
            if m.chars().count() < 70 && m != p.say {
                t = format!("{t} {m}");
            }
        }
        if cave && i % 2 == 1 {
            t = format!("{} {t}", ["Ooga!", "Ugh.", "Hmm."][i / 2 % 3]);
        }
        let more = !cave && !p.more.is_empty();
        v.push(Beat { say: t, head: if l.worked && p.key.starts_with("Step") { l.line(p, s) } else { key(&p.key) }, vis: p.vis.clone(), follows: more && !l.worked, pause: if p.key == "The question" { 2.5 } else { 0.0 }, ..Default::default() });
        // why it is so, or where you see it, while the key words are written
        if more {
            v.push(Beat { say: p.more.clone(), vis: written(&p.key_line), pause: if l.worked { 1.3 } else { 0.0 }, ..Default::default() });
        }
    }
    if l.worked && !l.roast.is_empty() {
        v.push(tease());
    }
    if !l.remember.is_empty() {
        v.push(Beat { say: format!("Yaad rakho: {}", say(&l.remember)), head: "Yaad rakho!".into(), vis: format!("!{}", l.remember), ..Default::default() });
    }
    if !cave && !l.tip.1.is_empty() {
        v.push(Beat { say: l.tip.1.clone(), head: if l.worked { "Dhyan rakho" } else { "Exam tip" }.into(), vis: if l.worked { "alert-triangle !".into() } else { format!("•{}", l.tip.0) }, ..Default::default() });
    }
    if let Some(q) = l.quiz.first().filter(|_| l.worked) {
        // one to do alone: time to pause the film, then only the answer
        let (a, b) = if l.lang.is_hi() { ("Ab ek tum karo. Video pause karo, copy uthao, aur yeh solve karo.", "Kar liya? Toh answer milao. Yeh aana chahiye.") } else { ("Now you try one. Pause the video, take your notebook and solve this.", "Done? Compare your answer with this.") };
        v.push(Beat { say: a.into(), head: if l.lang.is_hi() { "Ab tumhari baari" } else { "Your turn" }.into(), vis: format!("={}", q.ask), pause: 5.0, ..Default::default() });
        v.push(Beat { say: b.into(), vis: format!("!{}", q.right), ..Default::default() });
    } else if let Some(q) = l.quiz.first() {
        let mut o: Vec<&String> = q.wrong.iter().chain([&q.right]).collect();
        o.sort();
        let list = o.iter().zip(['A', 'B', 'C', 'D']).map(|(t, c)| format!("{c}) {t}")).collect::<Vec<_>>();
        v.push(Beat { say: format!("Ab tumhari baari! {}", q.ask), head: q.ask.clone(), vis: format!("={}", list.join("\n")), pause: 2.6, ..Default::default() });
        v.push(Beat { say: format!("Sahi jawab hai: {}. {}", q.right, say(&q.why)), vis: format!("!{}", q.right), ..Default::default() });
    }
    v.push(b(match s {
        Style::Caveman => "Tum bahut smart ban gaye. Hum shikaar par jaata hai. Bye bye!".into(),
        Style::Kid => "Shabaash! Tum toh super smart ho. Bye bye!".into(),
        _ => "Bas itna hi! Ab jo mann kare, mujhse poochho.".into(),
    }));
    v
}

pub struct Video {
    pub mp4: Vec<u8>,
    pub poster: Vec<u8>,
    pub seconds: f32,
    /// False when the phone has no voice: the film then only has captions.
    pub voiced: bool,
    /// For a worked question: every sign, when it is written and its word.
    pub said: Vec<(f32, f32, String)>,
}

/// `step` gets 0 to 1 and returns true to stop. `share`: how much of the work is the voice.
pub fn video(l: &Lesson, s: Style, voice: &Voice, share: f32, dir: &Path, early: &mut dyn FnMut(video::Early), step: &mut dyn FnMut(f32) -> bool) -> R<Option<Video>> {
    // a worked question is solved on paper, like a good teacher does it
    if s != Style::Caveman {
        let (pitch, rate) = sound_of(s);
        let Some((page, sound, voiced)) = crate::lecture::film(l, voice, (pitch, rate), dir, &mut |p| step(share * p))? else { return Ok(None) };
        let said = page.said.clone();
        let film = board::Film::on_paper(page);
        let seconds = film.seconds;
        let out = video::make(&film, &sound, early, &mut |p| step(share + (1.0 - share) * p))?;
        return Ok(out.map(|(mp4, poster)| Video { mp4, poster, seconds, voiced, said }));
    }
    let beats = script(l, s);
    let mut sound = Track::new();
    sound.silence(0.35);
    let mut spans = vec![];
    let (pitch, rate) = sound_of(s);
    let mut voiced = true;
    for (i, b) in beats.iter().enumerate() {
        if step(share * i as f32 / beats.len() as f32) {
            return Ok(None);
        }
        let from = sound.seconds();
        let file = dir.join("line.wav");
        let _ = std::fs::remove_file(&file);
        let t = if voiced { voice(&Line { text: &if l.lang.is_hi() { b.say.clone() } else { aloud(&b.say) }, joke: b.joke, pitch, rate }, &file).then(|| std::fs::read(&file).ok()).flatten().and_then(|w| Track::wav(&w)).map(Track::tidy).filter(|t| t.seconds() > 0.15) } else { None };
        let _ = std::fs::remove_file(&file);
        match t {
            Some(t) => sound.add(&t),
            None => {
                // no voice here: leave time to read
                voiced &= i > 0;
                sound.silence((b.say.split_whitespace().count() as f32 * 0.34).max(1.6));
            }
        }
        spans.push((from, sound.seconds()));
        if b.joke {
            sound.drums();
        }
        sound.silence(0.38 + b.pause);
    }
    sound.silence(0.8);
    let mouth = board::mouth(&sound);
    let secs = sound.seconds();
    let note = match s {
        Style::Caveman => "(caveman edition)",
        Style::Kid if l.lang.is_hi() => "(ekdum aasaan)",
        Style::Kid => "(super easy edition)",
        _ => "",
    };
    let title = if s == Style::Caveman && !l.worked && !l.lang.is_hi() { caveman_title(&l.title) } else { l.title.clone() };
    let film = board::film(&title, note, beats, &spans, secs, if s == Style::Caveman { Host::Caveman } else { Host::Wren }, mouth);
    let out = video::make(&film, &sound, early, &mut |p| step(share + (1.0 - share) * p))?;
    Ok(out.map(|(mp4, poster)| Video { mp4, poster, seconds: secs, voiced, said: vec![] }))
}
fn caveman_title(t: &str) -> String {
    lesson::first_up(&caveman(t))
}

// ---------- notes ----------

pub fn note_pages(l: &Lesson, s: Style) -> Vec<Vec<u8>> {
    let l = &l.clean();
    if l.notebook() && !l.worked && s == Style::Normal {
        return crate::note::senior::pages(l).iter().map(board::png).collect();
    }
    let parts: Vec<(String, String, String, String)> = l.points.iter().map(|p| {
        let t = l.line(p, s);
        (if l.worked && p.key.starts_with("Step") { "Step".to_string() + p.key.trim_start_matches("Step") } else { p.key.clone() }, t, if s == Style::Caveman || p.key_line.contains(':') && l.worked { String::new() } else { p.key_line.clone() }, p.vis.clone())
    }).collect();
    let asks: Vec<(String, String)> = if l.worked { vec![] } else {
        l.quiz.iter().map(|q| (q.ask.clone(), if q.why.is_empty() { q.right.clone() } else { format!("{}. {}", q.right.trim_end_matches('.'), q.why) })).collect()
    };
    let pages = crate::note::pages(l, parts, &asks);
    pages.iter().map(board::png).collect()
}

// ---------- quizzes ----------

#[derive(Clone, Debug, serde::Serialize)]
pub struct Ask {
    pub ask: String,
    pub options: Vec<String>,
    pub right: usize,
    pub why: String,
}
fn ask(q: String, right: String, mut wrong: Vec<String>, why: String, k: &mut u64) -> Option<Ask> {
    wrong.retain(|w| *w != right);
    wrong.dedup();
    if wrong.is_empty() {
        return None;
    }
    wrong.truncate(3);
    let at = next(k) as usize % (wrong.len() + 1);
    wrong.insert(at, right);
    Some(Ask { ask: q, options: wrong, right: at, why })
}
fn next(k: &mut u64) -> u64 {
    *k = k.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *k >> 33
}

/// Questions about a lesson: its own first, then gaps to fill from its sentences.
pub fn quiz(l: &Lesson, seed: u64) -> Vec<Ask> {
    let mut k = seed | 1;
    let mut v: Vec<Ask> = l.quiz.iter().filter_map(|q| ask(q.ask.clone(), q.right.clone(), q.wrong.clone(), q.why.clone(), &mut k)).collect();
    let keys: Vec<String> = l.points.iter().map(|p| p.key.clone()).collect();
    for p in &l.points {
        if v.len() >= 5 || l.worked || l.lang.is_hi() {
            break;
        }
        // the key word inside its own sentence becomes a gap
        let low = p.say.to_lowercase();
        if let Some(i) = low.find(&p.key.to_lowercase()).filter(|_| low.len() == p.say.len() && p.key.len() > 3) {
            let q = format!("{}_____{}", &p.say[..i], &p.say[i + p.key.len()..]);
            v.extend(ask(format!("Fill the gap: {q}"), p.key.clone(), keys.iter().filter(|x| **x != p.key).cloned().collect(), p.say.clone(), &mut k));
        } else if keys.len() >= 3 && !p.kid.is_empty() {
            v.extend(ask(format!("Which one fits? “{}”", crate::photo::sentences(&p.kid).first().map_or("", |s| s.trim())), p.key.clone(), keys.iter().filter(|x| **x != p.key).cloned().collect(), p.say.clone(), &mut k));
        }
    }
    v
}

/// Fresh sums to practise, with exact answers from the solver.
pub fn practice(topic: &str, seed: u64, lang: Lang) -> Option<Vec<Ask>> {
    let t = format!(" {} ", topic.to_lowercase());
    let has = |k: &[&str]| k.iter().any(|w| t.contains(w));
    let mut k = seed | 1;
    let mut r = |a: i64, b: i64| a + (next(&mut k) % (b - a + 1) as u64) as i64;
    let mut qs: Vec<(String, String)> = vec![]; // what is shown, what the solver gets
    for _ in 0..5 {
        let q = if has(&["times table", "multiplication", "multiply"]) {
            let (a, b) = (r(2, 12), r(2, 12));
            let a = crate::solve::numbers(&t).first().map_or(a, |n| n.n as i64);
            (format!("{a} × {b} = ?"), format!("{a} * {b}"))
        } else if has(&["addition", "adding", "add "]) && !has(&["fraction"]) {
            let (a, b) = (r(3, 60), r(3, 40));
            (format!("{a} + {b} = ?"), format!("{a} + {b}"))
        } else if has(&["subtract", "taking away"]) {
            let (a, b) = (r(20, 90), r(2, 19));
            (format!("{a} − {b} = ?"), format!("{a} - {b}"))
        } else if has(&["division", "dividing"]) {
            let (a, b) = (r(2, 12), r(2, 12));
            (format!("{} ÷ {a} = ?", a * b), format!("{} / {a}", a * b))
        } else if has(&["fraction"]) {
            let (a, b, c, d) = (r(1, 4), r(5, 9), r(1, 3), r(4, 8));
            (format!("{a}/{b} + {c}/{d} = ?"), format!("{a}/{b} + {c}/{d}"))
        } else if has(&["percent"]) {
            let (a, b) = (r(1, 15) * 5, r(2, 30) * 20);
            (format!("What is {a}% of {b}?"), format!("what is {a}% of {b}"))
        } else if has(&["quadratic"]) {
            let (a, b) = (r(1, 7), r(-6, 6));
            let (p, q) = (-(a + b), a * b);
            let s = |n: i64, x: &str| if n == 0 { String::new() } else { format!(" {} {}{x}", if n < 0 { '-' } else { '+' }, if n.abs() == 1 && !x.is_empty() { String::new() } else { n.abs().to_string() }) };
            let e = format!("x^2{}{} = 0", s(p, "x"), s(q, ""));
            (format!("Solve {}", e.replace("^2", "²").replace('-', "−")), format!("solve {e}"))
        } else if has(&["algebra", "linear equation", "equations", "equation"]) {
            let (a, x, b) = (r(2, 9), r(-6, 12), r(1, 20));
            (format!("Solve {a}x + {b} = {}", a * x + b).replace('-', "−"), format!("solve {a}x + {b} = {}", a * x + b))
        } else if has(&["derivative", "differentiation", "calculus"]) {
            let (a, n, b) = (r(2, 9), r(2, 6), r(2, 9));
            (format!("Differentiate {a}x{} + {b}x", crate::maths::sup(&n.to_string()).unwrap()), format!("differentiate {a}x^{n} + {b}x"))
        } else {
            return None;
        };
        if !qs.contains(&q) {
            qs.push(q);
        }
    }
    let out: Vec<Ask> = qs.into_iter().filter_map(|(show, q)| {
        let s = solve::solve(&q)?;
        let right = s.answer.split(" ≈ ").next()?.split(" = ").collect::<Vec<_>>();
        let exact = q.contains('/').then(|| crate::maths::read(&q).map(|t| crate::maths::show(&t.e()))).flatten();
        let right = if let Some(x) = exact { x } else if s.answer.starts_with("x =") || s.answer.starts_with("dy") { s.answer.split(" ≈").next()?.to_string() } else { right[0].to_string() };
        // wrong answers that look like real slips
        let shift = |d: i128| {
            let mut o = String::new();
            let mut n = String::new();
            let mut hit = false;
            for c in right.chars().chain([' ']) {
                if c.is_ascii_digit() {
                    n.push(c);
                } else {
                    if !n.is_empty() {
                        o += &if hit { n.clone() } else { hit = true; (n.parse::<i128>().unwrap_or(0) + d).max(0).to_string() };
                        n.clear();
                    }
                    o.push(c);
                }
            }
            o.trim_end().to_string()
        };
        let hi = lang.is_hi();
        let show = match () {
            _ if !hi => show,
            _ if show.starts_with("What is ") => format!("{} kitna hota hai?", show[8..].trim_end_matches('?')),
            _ if show.starts_with("Solve ") => format!("{} solve karo", &show[6..]),
            _ => show,
        };
        let why = s.steps.last().map(|x| {
            let say = if hi { hindi::step(&x.say) } else { x.say.clone() };
            if say.contains(&x.show) { say } else { format!("{say} {}", x.show).trim().into() }
        }).unwrap_or_default();
        ask(show, right.clone(), vec![shift(1), shift(2), shift(10)], why, &mut k)
    }).collect();
    (!out.is_empty()).then_some(out)
}

/// A worked answer in chat: steps first to last, answer on top.
pub fn worked(s: &solve::Solved, style: Style) -> String {
    let cave = style == Style::Caveman;
    let mut o = if s.answer.contains('\n') { s.answer.lines().map(|l| format!("- **{l}**\n")).collect::<String>() + "\n" } else { format!("**{}{}**\n\n", if cave { "Answer: " } else { "" }, s.answer) };
    let n = s.steps.len();
    let mut k = 0;
    for x in &s.steps {
        let mut say = crate::lecture::plain(&if cave { caveman(&x.say) } else { x.say.clone() });
        // "(ii) …" begins the next part of the question, counted from one again
        if let Some((p, r)) = say.split_once(") ").filter(|(p, _)| s.answer.contains('\n') && p.starts_with('(') && p[1..].chars().all(|c| "ivx".contains(c))) {
            o += &format!("\n**{p})**\n\n");
            k = 0;
            say = r.to_string();
        }
        k += 1;
        let lead = if n > 1 { format!("{k}. ") } else { String::new() };
        o += &match (say.is_empty(), x.show.is_empty()) {
            (true, _) => format!("{lead}`{}`\n", x.show),
            (_, true) => format!("{lead}{say}\n"),
            _ => format!("{lead}{say}  \n{}", x.show.lines().map(|l| format!("   `{}`  \n", l.trim())).collect::<String>().trim_end_matches("  \n").to_string() + "\n"),
        };
        if !cave && !x.why.is_empty() {
            o = format!("{}  \n   {}\n", o.trim_end(), crate::lecture::plain(&x.why));
        }
    }
    if !cave && !s.idea.is_empty() {
        let (a, r) = o.split_once("\n\n").unwrap_or((&o, ""));
        o = format!("{a}\n\n**Idea:** {}\n\n{r}", crate::lecture::plain(&s.idea));
    }
    if !cave && !s.trap.is_empty() {
        o += &format!("\n**Careful:** {}\n", crate::lecture::plain(&s.trap));
    }
    if !s.check.is_empty() {
        o += &format!("\n**Check:** {}\n", s.check);
    }
    if !s.tip.is_empty() {
        o += &format!("\n**Easy way to remember:** {}\n", if cave { caveman(s.tip) } else { s.tip.into() });
    }
    o.trim_end().into()
}
/// The steps, tip and check in Hinglish; the sums themselves stay the same.
pub fn hinglish(s: &solve::Solved) -> solve::Solved {
    let mut s = s.clone();
    for x in &mut s.steps {
        x.say = hindi::step(&x.say);
        x.why = hindi::step(&x.why);
    }
    s.idea = hindi::step(&s.idea);
    s.trap = hindi::step(&s.trap);
    s
}
pub fn worked_hi(s: &solve::Solved, style: Style) -> String {
    let mut s = hinglish(s);
    s.check = hindi::step(&s.check);
    let tip = hindi::step(s.tip);
    s.tip = "";
    if style == Style::Caveman {
        s.steps.iter_mut().for_each(|x| x.say = hindi::caveman(&x.say));
    }
    let o = worked(&s, Style::Normal).replace("**Check:**", "**Check karo:**").replace("**Careful:**", "**Dhyan rakho:**");
    if tip.is_empty() { o } else { format!("{o}\n\n**Yaad rakhne ka tareeka:** {tip}") }
}
/// A worked sum as a Hinglish lesson.
pub fn solved_lesson_hi(s: &solve::Solved, seed: u64, lang: hindi::Lang) -> Lesson {
    let mut l = solved_lesson(&hinglish(s), seed);
    const TEASE: [&str; 6] = ["Dekha, itna mushkil nahi tha. Bas shuru karne mein aapko teen din lagte hain!", "Yeh sawaal exam mein aayega. Aur aap bolenge, yeh toh padha hi nahi tha!", "Calculator chhupa lo. Dimaag ko bhi thodi exercise chahiye!", "Copy mein step zaroor likhna. Teacher ko sirf answer dekhkar shak hota hai!", "Ab yeh mat bolna ki maths real life mein kaam nahi aati. Dukaan par chutta kaun ginega?", "Samajh aa gaya? Toh ab ek aur khud karo. Haan, abhi!"];
    l.lang = lang;
    l.remember = hindi::step(s.tip);
    l.hook = format!("Chalo, ise saath mein solve karte hain: {}.", s.title);
    l.joke = String::new();
    l.roast = TEASE[seed as usize % TEASE.len()].into();
    for p in &mut l.points {
        p.say = match p.key.as_str() {
            "The question" => "Pehle sawaal ko dhyan se padho. Kya diya hai, aur kya poocha hai?".into(),
            "Picture it" => "Chalo, tasveer mein dekhte hain.".into(),
            "Draw it" => "Pehle drawing banao aur numbers likho.".into(),
            "See it" => "Dekho, yeh aisa dikhta hai.".into(),
            "Answer" => format!("Toh jawab hai: {}", s.answer),
            _ => p.say.clone(),
        };
    }
    l
}
/// The same for a video or notes.
pub fn solved_lesson(s: &solve::Solved, seed: u64) -> Lesson {
    let mut l = lesson::from_solved(s, seed);
    let p: Point = lesson::answer_point(s);
    if l.points.last().is_some_and(|x| x.key == "See it") {
        let i = l.points.len() - 1;
        l.points.insert(i, p);
    } else {
        l.points.push(p);
    }
    l
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chooses_the_tool() {
        let w = |s: &str| wants(s);
        for (q, m, t) in [
            ("make a video about photosynthesis", Make::Video, "photosynthesis"), ("explain gravity in a video", Make::Video, "gravity"), ("give me the explaner video of world war 2", Make::Video, "world war 2"), ("Create an animated explainer video on how the heart works", Make::Video, "how the heart works"),
            ("video of 2x + 3 = 7", Make::Video, "2x + 3 = 7"), ("make a video of this", Make::Video, ""), ("can you make a video", Make::Video, ""), ("make handwritten notes on cells", Make::Notes, "cells"), ("create handmade notes about the water cycle", Make::Notes, "water cycle"), ("give me notes on inflation", Make::Notes, "inflation"),
            ("make a presentation about climate change", Make::Slides, "climate change"), ("ppt on the solar system", Make::Slides, "solar system"), ("quiz me on fractions", Make::Quiz, "fractions"), ("test me", Make::Quiz, ""), ("give me 5 mcqs about atoms", Make::Quiz, "5 mcqs about atoms"),
        ] {
            assert_eq!(w(q), Some((m, t.to_string())), "{q}");
        }
        for q in ["how do I make a video for youtube", "best video game of 2020", "how to take notes", "what is a presentation?", "hello", "draw a cat", "explain gravity", "make pdf notes on cells"] {
            assert_eq!(w(q), None, "{q}");
        }
    }
    #[test]
    fn quizzes_have_one_right_answer() {
        for t in ["fractions", "quadratic equations", "algebra", "percentages", "7 times table", "differentiation"] {
            let q = practice(t, 77, Lang::English).unwrap();
            assert!(q.len() >= 3, "{t}");
            for a in q {
                assert_eq!(a.options.iter().filter(|o| **o == a.options[a.right]).count(), 1, "{a:?}");
            }
        }
        assert!(quiz(&lesson::find("atoms").unwrap(), 5).len() >= 3);
        assert!(practice("history", 1, Lang::English).is_none());
        for t in ["fractions", "percentages", "quadratic equations", "algebra", "multiplication"] {
            for q in practice(t, 9, Lang::Hinglish).unwrap() {
                assert!(!["What is", "Then ", "Make the"].iter().any(|e| q.ask.contains(e) || q.why.contains(e)), "{q:?}");
            }
        }
        assert_eq!(crate::hindi::english("Fractions par quiz lo").as_deref(), Some("quiz me on fractions"));
        assert_eq!(crate::hindi::english("Solar system par quiz lo").as_deref(), Some("quiz me on solar system"));
    }
    #[test]
    fn scripts_have_everything() {
        let l = lesson::find("photosynthesis").unwrap();
        for s in [Style::Normal, Style::Kid, Style::Caveman] {
            let b = script(&l, s);
            assert!(!b.iter().any(|b| b.joke) && b.iter().any(|b| b.pause > 0.0) && b.iter().filter(|b| !b.vis.is_empty()).count() >= 5);
        }
    }
}
