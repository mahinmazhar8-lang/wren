//! Connects the tutor to the chat: instant answers, videos, notes, slides and quizzes.
use super::*;
use hindi::Lang;
use lesson::{Lesson, Style};

pub(crate) fn code(s: Style) -> &'static str {
    match s { Style::Normal => "normal", Style::Kid => "kid", Style::Caveman => "caveman" }
}
/// Only the words, for reading an answer aloud.
pub(crate) fn for_voice(md: &str) -> String {
    if voice_lang(md).is_hi() {
        return spoken_lines(md).into_iter().map(|l| hindi::spoken(&l.0) + "\n").collect::<String>().trim_end().into();
    }
    spoken_lines(md).into_iter().map(|l| l.0 + "\n").collect::<String>().trim_end().into()
}
/// The language a finished answer is in.
pub(crate) fn voice_lang(md: &str) -> Lang {
    if hindi::has_deva(md) || hindi::is_hinglish(md) { Lang::Hinglish } else { Lang::English }
}
/// Each line to say, and whether it is a joke.
pub(crate) fn spoken_lines(md: &str) -> Vec<(String, bool)> {
    let mut o = vec![];
    let hi = voice_lang(md).is_hi();
    let mut code = false;
    for l in md.lines() {
        if l.trim_start().starts_with("```") {
            code = !code;
            continue;
        }
        if code || l.trim_start().starts_with('|') {
            continue;
        }
        let joke = l.contains('😄') || l.to_lowercase().starts_with("why did ") && l.contains('?') && l.len() < 200;
        // the short English headings are for the eyes
        let l = match l.split_once(":** ") {
            Some((a, b)) if hi && a.contains("**") && !a.contains("Yaad") && !a.contains("Check") && !b.trim().is_empty() => b,
            _ => l,
        };
        let l = l.trim().trim_start_matches(['#', '>', '-', '*', ' ']).replace(['*', '`', '_'], "");
        let l: String = l.chars().filter(|c| !('\u{1F000}'..='\u{1FAFF}').contains(c)).collect();
        // "1. Two poles" is read as "Two poles"
        let digits = l.chars().take_while(char::is_ascii_digit).count();
        let l = if (1..3).contains(&digits) && l[digits..].starts_with(". ") { l[digits + 2..].to_string() } else { l };
        if !l.is_empty() {
            let end = if l.ends_with(['.', '!', '?', ':', '।']) { "" } else { "." };
            o.push((if hi { l.trim().to_string() } else { lesson::aloud(l.trim()) } + end, joke));
        }
    }
    o
}
/// Keeps Markdown marks and line breaks, changes the words.
pub(crate) fn caveman_answer(s: &str) -> String {
    let body = s.lines().map(|l| {
        let t = l.trim_start();
        let k = l.len() - t.len() + t.find(|c: char| !(c.is_ascii_digit() || "#.-*> )".contains(c))).unwrap_or(0);
        format!("{}{}", &l[..k], lesson::caveman(&l[k..]))
    }).collect::<Vec<_>>().join("\n");
    format!("Ugh! {}", body.trim_start())
}

impl App {
    /// The teaching style for this message: asked for now, or earlier in this chat.
    /// The language to answer this message in: the one asked for, the one written in, else the setting.
    pub(crate) fn lang_of(&self, text: &str) -> Lang {
        let low = format!(" {} ", text.to_lowercase());
        let set = Lang::of(&self.setting("lang").unwrap_or("hinglish".into()));
        if [" in english ", " english mein ", " english me ", " angrezi mein "].iter().any(|k| low.contains(k)) {
            return Lang::English;
        }
        if [" in hindi ", " hindi mein ", " hindi me ", " in hinglish ", " hinglish mein ", " hinglish me "].iter().any(|k| low.contains(k)) || hindi::has_deva(text) || hindi::is_hinglish(text) {
            return Lang::Hinglish;
        }
        set
    }
    /// The chat model that speaks Hinglish is here.
    pub(crate) fn speaks_hindi(&self) -> bool {
        self.active("chat").is_some_and(|m| m.id == DESI)
    }

    pub(crate) fn style_of(&self, chat: i64, user: i64, text: &str) -> (Style, String) {
        let en = hindi::english(text);
        let text = en.as_deref().unwrap_or(text);
        let (now, rest) = lesson::style(text);
        let s = match now {
            Some(s) => {
                let _ = lock(&self.db).execute("UPDATE messages SET meta=json_set(meta,'$.style',?) WHERE id=?", params![code(s), user]);
                s
            }
            None => {
                let last: Option<String> = lock(&self.db)
                    .query_row("SELECT json_extract(meta,'$.style') FROM messages WHERE chat=? AND id<? AND json_extract(meta,'$.style') IS NOT NULL ORDER BY id DESC LIMIT 1", [chat, user], |r| r.get(0))
                    .optional()
                    .ok()
                    .flatten();
                match last.as_deref() { Some("kid") => Style::Kid, Some("caveman") => Style::Caveman, _ => Style::Normal }
            }
        };
        // "explain it like I'm five" is about the question before
        let bare = rest.trim().to_lowercase();
        let back = now.is_some() && ["", "explain", "explain it", "explain this", "explain that", "explain again", "teach me", "say it", "say that again", "tell me", "again", "now", "now explain it"].contains(&bare.trim_end_matches(['.', '!', '?']).trim());
        let rest = if back { self.talked_about(chat, user).unwrap_or(rest) } else { rest };
        (s, rest)
    }

    /// What "this" means: the subject of the last answer, else the last real question.
    fn talked_about(&self, chat: i64, user: i64) -> Option<String> {
        let last: Option<(Option<String>, Option<String>)> = lock(&self.db)
            .query_row("SELECT json_extract(meta,'$.more'), json_extract(meta,'$.name') FROM messages WHERE chat=? AND id<? AND role='assistant' ORDER BY id DESC LIMIT 1", [chat, user], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()
            .ok()
            .flatten();
        if let Some(t) = last.and_then(|l| l.0.or(l.1)) {
            return Some(t);
        }
        let q = lesson::style(&self.earlier_question(chat, user)?).1;
        Some(tutor::wants(&q).map(|w| w.1).filter(|t| !t.is_empty()).unwrap_or(q))
    }

    /// Answers that need no model: worked sums, ready lessons, and the encyclopedia. True if it answered.
    pub(crate) fn quick(&self, reply: i64, asked: &str, lang: Lang, q: &str, style: Style, research: bool, again: bool) -> R<bool> {
        if research && self.smart() {
            return Ok(false);
        }
        let more = |topic: &str| json!(topic);
        let in_hindi = hindi::has_deva(asked) || hindi::is_hinglish(asked);
        // "why is saline 0.9 percent?" has a number in it but isn't a sum
        let why = !q.contains('=') && q.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|w| ["why", "kyun", "kyu", "kyon"].contains(&w));
        if let Some(s) = solve::solve(q).filter(|_| !why) {
            self.save_answer(reply, &if lang.is_hi() { tutor::worked_hi(&s, style) } else { tutor::worked(&s, style) }, &json!({"solved": s.topic, "more": more(q)}))?;
            return Ok(true);
        }
        if let Some(t) = lang.is_hi().then(|| hindi::chat(asked, seed())).flatten() {
            self.save_answer(reply, &t, &json!({"talk": true}))?;
            return Ok(true);
        }
        // "try again" on a ready-made answer asks the model for its own words
        if again && self.smart() {
            return Ok(false);
        }
        let topic = if research { intent::research(q).unwrap_or(q.into()) } else { q.to_string() };
        if !research && !in_hindi && !tutor::explains(q) && style == Style::Normal {
            return Ok(false);
        }
        if let Some(l) = lesson::find_for(&topic, lang) {
            self.save_answer(reply, &l.answer(style), &json!({"lesson": l.title, "more": more(&l.title)}))?;
            return Ok(true);
        }
        if self.smart() {
            return Ok(false);
        }
        // the starter model is too small to know facts, so the encyclopedia speaks for it
        let found = lock(&self.library).about(&topic);
        if let Some(l) = found.and_then(|(id, t, b)| lesson::from_article(&t, &b, id, seed())) {
            let mut text = format!("**{}**\n\n", if style == Style::Caveman { lesson::caveman(&l.hook) } else { l.hook.clone() });
            text += &l.points.iter().take(4).map(|p| format!("- {}", l.line(p, style))).collect::<Vec<_>>().join("\n");
            if in_hindi {
                text = "Yeh jaankari mere paas English mein hai. Hinglish mein jawab chahiye toh Models se “Advanced” le lo.".to_string() + "\n\n" + &text;
            }
            self.save_answer(reply, &text, &json!({"fact": {"title": l.title, "article": l.article}, "more": more(&l.title)}))?;
            return Ok(true);
        }
        Ok(false)
    }

    /// Is Wren's own voice wanted? The other choice is the phone's voice.
    fn wants_own(&self) -> bool {
        self.setting("voice").as_deref() != Some("phone")
    }
    /// Can Wren's own voice say all of this now? If not, the second part names the download that would help.
    pub(crate) fn own_voice(&self, lang: Lang, style: Style, lines: &[&str]) -> (bool, Option<&'static str>) {
        if !self.wants_own() || lines.is_empty() {
            return (false, None);
        }
        let _ = (lang, style);
        let ready = self.voice_here();
        (ready, (!ready).then_some("voice"))
    }
    pub(crate) fn voice_here(&self) -> bool {
        self.setting("voice_ready").as_deref() == Some("live") && voice::FILES.iter().all(|f| self.voice_dir().join(format!("{}.onnx", f.0)).exists())
    }
    /// The voice to offer before making this video, if it isn't here.
    pub(crate) fn voice_for_video(&self, _chat: Option<i64>, typed: &str) -> Option<&'static str> {
        self.own_voice(self.lang_of(typed), Style::Normal, &["Hello."]).1
    }
    fn girl(&self) -> usize {
        self.setting("girl").and_then(|g| g.parse().ok()).unwrap_or(voice::FIRST)
    }
    /// Voices from earlier versions of the app only take up room now.
    pub(crate) fn drop_old_voices(&self) {
        let dir = self.dir.join("models");
        let _ = fs::remove_dir_all(dir.join("voice"));
        for f in fs::read_dir(dir).into_iter().flatten().flatten() {
            if f.file_name().to_string_lossy().starts_with("lesson-voice") {
                let _ = fs::remove_file(f.path());
            }
        }
    }
    pub(crate) fn voice_dir(&self) -> PathBuf {
        self.dir.join("models").join("voice-live")
    }
    pub(crate) fn speak(&self, text: &str, style: Style, lang: Lang, pace: f64, stop: &dyn Fn() -> bool) -> R<Option<video::Track>> {
        if self.ram < KEEP_BOTH {
            *lock(&self.engines) = Engines::default();
        }
        let mut s = lock(&self.speech);
        if s.is_none() {
            *s = Some(voice::Speech::load(&self.voice_dir())?);
        }
        let v = s.as_mut().unwrap();
        v.pace = pace;
        v.say(text, style, lang, self.girl(), stop)
    }
    /// Reading an answer aloud: what to say, a breath at a time.
    pub(crate) fn voice_plan(&self, md: &str) -> Value {
        self.hush.store(false, SeqCst);
        let lang = voice_lang(md);
        let lines = spoken_lines(md);
        let (own, get) = self.own_voice(lang, Style::Normal, &lines.iter().map(|l| l.0.as_str()).collect::<Vec<_>>());
        let v: Vec<Value> = if own { lines.iter().flat_map(|l| voice::breaths(&l.0)).map(|t| json!({"text": t, "hindi": lang.is_hi()})).collect() } else { vec![] };
        json!({"own": own, "lines": v, "get": get})
    }
    pub(crate) fn voice_line(&self, a: &Value) -> R<Value> {
        if self.hush.load(SeqCst) || !self.wants_own() {
            return Ok(Value::Null);
        }
        let style = match a["style"].as_str() { Some("caveman") => Style::Caveman, Some("kid") => Style::Kid, _ => Style::Normal };
        let t = self.speak(a["text"].as_str().unwrap_or(""), style, if a["hindi"] == true { Lang::Hinglish } else { Lang::English }, 1.0, &|| self.hush.load(SeqCst))?;
        Ok(t.map_or(Value::Null, |t| json!(base64::engine::general_purpose::STANDARD.encode(t.to_wav()))))
    }

    /// Fetches the voice, file by file. Resumes where it stopped.
    pub(crate) fn get_voice(self: &Arc<Self>, shown: &str, base: u64, flag: &AtomicBool) -> R<bool> {
        let dir = self.voice_dir();
        fs::create_dir_all(&dir).map_err(e)?;
        self.need_space(voice::SIZE)?;
        if shown == "voice" {
            self.track("voice", |t| t.total = voice::SIZE);
        }
        let mut done = base;
        for (name, size, sha) in voice::FILES {
            let (to, part) = (dir.join(format!("{name}.onnx")), dir.join(format!("{name}.part")));
            if fs::metadata(&to).map(|m| m.len()).ok() != Some(size) {
                let mut meter = self.meter(shown, done, flag);
                if let net::Got::Paused = net::download(&voice::url(name), &part, size, sha, &mut meter)? {
                    return Ok(false);
                }
                drop(meter);
                fs::rename(&part, &to).map_err(e)?;
            }
            done += size;
        }
        // it has to say something here before it is trusted
        self.track(shown, |t| t.state = "check");
        self.hush.store(false, SeqCst);
        let mut s = voice::Speech::load(&dir)?;
        let ok = s.say("Hello! I am ready.", Style::Normal, Lang::English, self.girl(), &|| false)?.is_some_and(|t| t.seconds() > 0.5);
        if !ok {
            return Err("The voice doesn’t work on this phone.".into());
        }
        self.set("voice_ready", "live")?;
        self.track(shown, |t| t.state = "get");
        Ok(true)
    }

    /// Lets go of the "busy" flag, so the person can go on chatting while the film is made.
    fn start_film(&self, chat: i64, reply: i64, name: &str) -> Arc<AtomicBool> {
        let halt = Arc::new(AtomicBool::new(false));
        lock(&self.films).insert(reply, (chat, halt.clone()));
        self.busy.store(false, SeqCst);
        {
            // the streams of films that are finished
            let making = lock(&self.films);
            lock(&self.early).retain(|k, _| making.contains_key(k) && *k != reply);
        }
        (self.emit)("film", json!({"on": true, "id": reply, "chat": chat, "name": name}));
        halt
    }
    /// Photos from the internet, or pictures made here when there is no connection. False if stopped.
    fn slide_pictures(&self, reply: i64, l: &Lesson, plan: &mut [slides::Slide], online: bool) -> R<bool> {
        // bodies and wars are explained better, and more kindly, with drawings
        // the app's own pictures come first: they were chosen for exactly this idea
        for i in 0..plan.len() {
            let own = if plan[i].cover { (0..l.points.len()).find_map(|k| pics::of(l, k).filter(|p| p.best)) } else { l.points.iter().position(|p| p.key == plan[i].title).and_then(|k| pics::of(l, k)) };
            if let Some((p, size)) = own.and_then(|p| p.pixels().map(|x| (x.width(), x.height())).map(|s| (p, s))) {
                plan[i].photo = Some(slides::Photo { data: p.data.to_vec(), kind: if p.data.starts_with(&[0xff, 0xd8]) { "jpeg" } else { "png" }, size, credit: p.credit });
            }
        }
        const DRAWN: &[&str] = &["Reproduction and growth", "World War 1", "World War 2", "Alcohol and the body", "First aid", "Emotions and mental health"];
        if l.worked || DRAWN.contains(&l.title.as_str()) || self.setting("photos").as_deref() == Some("off") || intent::blocked_picture(&l.title) {
            return Ok(true);
        }
        let mut used: Vec<String> = vec![];
        let (mut made, mut drawn) = (0, vec![]);
        let can_make = self.active("image").is_some();
        let n = plan.iter().filter(|s| s.photo.is_none() && s.wants_photo()).count();
        // one search about the topic serves most slides; the site is free, so it is asked as little as possible
        let mut pool = vec![];
        let mut net_ok = online && n > 0;
        if net_ok {
            self.step(reply, "Finding pictures…");
            match net::photos(&l.title) {
                Ok(f) => pool = f,
                Err(_) => net_ok = false,
            }
        }
        let mut k = 0;
        for s in plan.iter_mut().filter(|s| s.photo.is_none() && s.wants_photo()) {
            if self.stop.load(SeqCst) {
                return Ok(false);
            }
            k += 1;
            let shows = s.shows();
            if net_ok {
                self.step(reply, &format!("Finding pictures… {k} of {n}"));
                let about = |f: &net::Found| {
                    let name = f.page.to_lowercase();
                    shows.iter().flat_map(|w| w.split(' ')).filter(|w| w.len() > 3 && name.contains(&w.to_lowercase())).count()
                };
                let free = |f: &&net::Found| !used.contains(&f.page);
                let mut pick = if s.cover { pool.iter().find(free).cloned() } else { pool.iter().filter(free).filter(|f| about(f) > 0).max_by_key(|f| about(f)).cloned() };
                if pick.is_none() && !s.cover {
                    if let Some(first) = shows.iter().find(|w| w.len() > 2) {
                        match net::photos(&format!("{} {first}", l.title)) {
                            Ok(f) => pick = f.into_iter().find(|f| !used.contains(&f.page)),
                            Err(_) => net_ok = false,
                        }
                    }
                }
                if let Some(f) = pick.or_else(|| pool.iter().find(|f| !used.contains(&f.page)).cloned()) {
                    if let Ok(data) = net::get_bytes(&f.url, 6 << 20) {
                        if data.starts_with(&[0xff, 0xd8]) || data.starts_with(b"\x89PNG") {
                            used.push(f.page);
                            s.photo = Some(slides::Photo { data, kind: f.kind, size: f.size, credit: f.credit });
                        }
                    }
                }
            }
            let scene = s.simple_scene().filter(|x| !drawn.contains(x));
            if let (None, false, true, true, Some(scene)) = (&s.photo, net_ok, can_make, made < 3, scene) {
                made += 1;
                drawn.push(scene);
                self.step(reply, &format!("Making pictures… {k} of {n}"));
                let prompt = intent::dress(&format!("a realistic photo of {scene}"));
                match self.paint(reply, &prompt, (768, 512), seed() as i64 % 1_000_000_000)? {
                    Some((rgb, (w, h))) => s.photo = Some(slides::Photo { data: png_bytes(&rgb, w as u32, h as u32)?, kind: "png", size: (w as u32, h as u32), credit: String::new() }),
                    None => return Ok(false),
                }
            }
        }
        Ok(true)
    }

    /// A topic without pictures of its own gets one for its first page, when there is internet.
    fn film_picture(&self, reply: i64, l: &mut Lesson) {
        if l.worked || (0..l.points.len()).any(|i| pics::of(l, i).is_some()) || self.setting("photos").as_deref() == Some("off") || intent::blocked_picture(&l.title) {
            return;
        }
        self.step(reply, "Finding pictures…");
        let name = l.title.to_lowercase();
        let Ok(found) = net::photos(&l.title) else { return };
        // only one that is named after the topic: a wrong picture teaches something wrong
        let fits = |f: &&net::Found| { let p = f.page.to_lowercase(); name.split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 3).any(|w| p.contains(w)) };
        if let Some(f) = found.iter().find(fits) {
            if let Ok(b) = net::get_bytes(&f.url, 6 << 20) {
                let p = pics::Photo { data: b.into(), credit: f.credit.clone(), ..Default::default() };
                if p.pixels().is_some() {
                    l.photos.push((usize::MAX, p));
                }
            }
        }
    }
    /// The lesson behind a video, notes, slides or quiz.
    fn material(&self, chat: i64, user: i64, reply: i64, topic: &str, lang: Lang) -> R<Lesson> {
        let mut topic = topic.trim().to_string();
        if topic.is_empty() {
            topic = self.talked_about(chat, user).ok_or("What should it be about? Try “make a video about gravity”.")?;
        }
        // a student's own solution: the same method, checked line by line
        if topic.starts_with(work::MARK) || topic.lines().filter(|l| l.contains('=')).count() > 1 {
            if let Some(s) = work::teach(&topic) {
                return Ok(if lang.is_hi() { tutor::solved_lesson_hi(&s, seed(), lang) } else { tutor::solved_lesson(&s, seed()) });
            }
            if topic.starts_with(work::MARK) {
                return Err(if lang.is_hi() { "Maine yeh solution padha, par ise pakka check nahi kar paayi, isliye iska video nahi banaungi. Poora question aur har line saaf dikhe, aisa photo lo, ya type kar do." } else { "I read this solution but couldn’t check it for certain, so I won’t make a video of it. Take a clear photo with the whole question and every line, or type it." }.into());
            }
        }
        if let Some(s) = solve::solve(&topic) {
            return Ok(if lang.is_hi() { tutor::solved_lesson_hi(&s, seed(), lang) } else { tutor::solved_lesson(&s, seed()) });
        }
        // A film explains one way of doing it from start to end. If that way might be wrong, it's better not made.
        if solve::is_a_task(&topic) {
            return Err(if lang.is_hi() { "Yeh sawaal main pakka solve nahi kar paayi, isliye iska video nahi banaungi. Galat video se achha hai koi video nahi. Ise chat mein poochho, ya sawaal poora likho." } else { "I couldn’t work this one out for certain, so I won’t make a video of it: no video is better than a wrong one. Ask it in the chat, or type the whole question." }.into());
        }
        if let Some(l) = lesson::question(&topic, lang).or_else(|| lesson::find_for(&topic, lang)) {
            return Ok(l);
        }
        self.step(reply, "Reading about it…");
        let art = lock(&self.library).about(&topic);
        let name = lesson::first_up(intent::research(&topic).as_deref().unwrap_or(&topic).trim_start_matches("the ").trim_end_matches(['?', '.', '!']));
        if self.unlocked() {
            self.step(reply, "Writing the lesson…");
            let facts = art.as_ref().map(|a| format!("Facts from an encyclopedia ({}): {}\n\n", clean(&a.1), clean(&library::chunks(&a.2, 1500).into_iter().next().unwrap_or_default()))).unwrap_or_default();
            let hi = lang.is_hi() && self.best("chat").is_some_and(|m| m.id == DESI);
            let tongue = if hi { "\n\nWrite every sentence in Hinglish: simple Hindi in English letters mixed with easy English words, the way Indian students talk. Never use Devanagari. Keep the words HOOK, REMEMBER and JOKE, and keep the key words in English." } else { "" };
            let prompt = format!(
                "{facts}Write a very short lesson about: {}\n\nUse exactly this format, plain text, one item per line:\nHOOK: one surprising sentence about it\n\
                 key words | one clear sentence for a student | the same idea in very simple words for a six-year-old\n\
                 (4 lines like that, in a sensible order, each with two | signs)\nREMEMBER: one short sentence\nJOKE: one short clean joke about it\n\n\
                 Example line:\nCatch light | Leaves hold chlorophyll, which catches sunlight. | A leaf is like a tiny solar panel.\n\nUse only facts you are sure of.{tongue}",
                clean(&topic)
            );
            let raw = self.stream(reply, &prompt, 520, 0.3, false)?;
            if let Some(l) = lesson::from_lines(&name, &raw, art.as_ref().map(|a| a.0), seed()) {
                return Ok(if hi { Lesson { lang, ..l } } else { l });
            }
        }
        if let Some((id, t, b)) = art {
            if let Some(l) = lesson::from_article(&t, &b, id, seed()) {
                return Ok(l);
            }
        }
        Err(if self.unlocked() { format!("I couldn’t find enough about “{name}”. Try other words.") } else { format!("I don’t know enough about “{name}” yet. Advanced in Models covers many more topics.") })
    }

    pub(crate) fn teach(self: &Arc<Self>, chat: i64, user: i64, reply: i64, kind: &str, again: bool, online: bool) -> R<()> {
        let text: String = lock(&self.db).query_row("SELECT text FROM messages WHERE id=?", [user], |r| r.get(0)).map_err(e)?;
        let lang = self.lang_of(&text);
        if self.wants_transcript(chat, user, reply)? {
            return Ok(());
        }
        let video = self.about_video(chat, user, &text);
        let (style, rest) = self.style_of(chat, user, &text);
        let topic = tutor::wants(&rest).map(|w| w.1).unwrap_or_else(|| tutor::topic(&rest));
        // sums to practise are made fresh
        if kind == "quiz" && video.is_none() {
            let t = if topic.is_empty() { self.talked_about(chat, user).unwrap_or_default() } else { topic.clone() };
            if let Some(q) = tutor::practice(&t, seed(), lang) {
                return self.save_answer(reply, "", &json!({"quiz": q, "name": heading(&t)}));
            }
        }
        // a photo sent along: the solution in it, or the question in it
        let topic = match self.photo_for(chat, user, &text).filter(|_| video.is_none() && self.installed(DESI).is_some() && self.eyes().exists()) {
            Some(f) if topic.split_whitespace().count() < 6 => {
                self.step(reply, "Reading the photo…");
                let ask = if photo::number(&text).is_some() { photo::copy_ask(&text) } else { "Write out the question and its whole solution in this photo exactly as written, line by line. Write only that.".into() };
                let t = photo::tidy(&self.see(reply, &f, &ask, 460, false)?)?;
                if t.lines().filter(|l| l.contains('=')).count() > 2 { format!("{}{t}", work::MARK) } else { photo::unnumbered(&t).to_string() }
            }
            _ => topic,
        };
        let topic = if topic.is_empty() { self.talked_about(chat, user).unwrap_or_default() } else { topic };
        let mut l = match &video {
            Some((v, part)) => self.video_lesson(reply, v, part, lang)?,
            None => self.material(chat, user, reply, &topic, lang)?,
        };
        // "for class 10" asks for the plain exam notebook, a lower class for the colourful pages
        if let Some(c) = lesson::class_of(&text) {
            l.class = c;
        } else if style == Style::Kid {
            l.class = 1;
        }
        if self.stop.load(SeqCst) {
            return self.save_answer(reply, "", &json!({"stopped": true}));
        }
        if !board::writable(&format!("{} {}", l.title, l.points.iter().map(|p| p.say.as_str()).collect::<String>())) {
            return Err("I can only write Latin letters on the board for now. Ask me in English and I’ll make it.".into());
        }
        if again {
            self.remove_files(&self.message(reply)?["meta"]);
        }
        let dir = self.dir.join("files");
        let save = |name: String, b: &[u8]| -> R<String> {
            fs::write(dir.join(&name), b).map_err(e)?;
            Ok(name)
        };
        let slug: String = l.title.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
        let slug = slug.split('-').filter(|p| !p.is_empty()).take(6).collect::<Vec<_>>().join("-");
        let base = format!("{reply}-{}", if slug.is_empty() { "lesson".into() } else { slug });
        let mut meta = json!({"name": l.title, "article": l.article, "more": if l.worked { topic.clone() } else { l.title.clone() }});
        if let Some((v, _)) = &video {
            meta["tube"] = json!(v.name);
        }
        let words = l.answer(style);
        match kind {
            "quiz" => {
                let q = tutor::quiz(&l, seed());
                if q.is_empty() {
                    return Err("I couldn’t think of good questions about that. Try a school topic, like “quiz me on atoms”.".into());
                }
                meta["quiz"] = json!(q);
                return self.save_answer(reply, "", &meta);
            }
            "slides" => {
                self.step(reply, "Drawing the slides…");
                let mut plan = slides::plan(&l, style);
                if !self.slide_pictures(reply, &l, &mut plan, online)? {
                    return self.save_answer(reply, "", &json!({"stopped": true}));
                }
                self.step(reply, "Drawing the slides…");
                for (i, s) in plan.iter_mut().enumerate() {
                    if let Some(p) = &s.photo {
                        s.pic = Some(save(format!("{base}-p{}.{}", i + 1, p.kind), &p.data)?);
                    }
                }
                meta["pages"] = json!(plan.iter().filter_map(|s| s.pic.clone()).collect::<Vec<_>>());
                plan.extend(slides::credits(&plan, l.lang.is_hi()));
                let b = slides::pptx(&plan)?;
                meta["size"] = json!(b.len());
                meta["file"] = json!(save(format!("{base}.pptx"), &b)?);
                meta["slides"] = json!(plan);
            }
            "notes" => {
                self.step(reply, "Writing by hand…");
                let pages = tutor::note_pages(&l, style);
                let pdf = pdf::pictures(&pages)?;
                meta["size"] = json!(pdf.len());
                meta["file"] = json!(save(format!("{base}.pdf"), &pdf)?);
                let mut names = vec![];
                for (i, p) in pages.iter().enumerate() {
                    names.push(save(format!("{base}-{}.png", i + 1), p)?);
                }
                meta["pages"] = json!(names);
            }
            _ => {
                if online {
                    self.film_picture(reply, &mut l);
                }
                let lang = l.lang;
                let script = tutor::script(&l, style);
                let own = self.own_voice(lang, style, &script.iter().map(|b| b.say.as_str()).collect::<Vec<_>>()).0;
                let phone = lock(&self.voice).clone().unwrap_or_else(|| Arc::new(|_, _| false));
                let share = if own { 0.4 } else { 0.25 };
                // Everything that needs the chat model is done. From here the film is made in the background:
                // other chats go on, and only this film's own flag stops it.
                let halt = self.start_film(chat, reply, &l.title);
                let voice: tutor::Voice = if own {
                    let (me, halt) = (self.clone(), halt.clone());
                    let pace = if l.worked { voice::CAREFUL } else { voice::THEORY };
                    Arc::new(move |l, out| match me.speak(l.text, style, lang, pace, &|| halt.load(SeqCst)) {
                        Ok(Some(t)) => fs::write(out, t.to_wav()).is_ok(),
                        Ok(None) => false,
                        Err(_) => phone(l, out),
                    })
                } else if lang.is_hi() {
                    Arc::new(move |l, out| phone(&tutor::Line { text: &hindi::spoken(l.text), ..*l }, out))
                } else {
                    phone
                };
                meta["ai_voice"] = json!(own);
                self.step(reply, "Recording the voice…");
                // one film at a time, so two don't fight over the phone
                if self.film_turn.try_lock().is_err() {
                    self.step(reply, "Waiting for the other video…");
                }
                let _turn = lock(&self.film_turn);
                if halt.load(SeqCst) {
                    return self.save_answer(reply, "", &json!({"stopped": true}));
                }
                let mut at = "";
                let v = tutor::video(&l, style, &voice, share, &dir, &mut |x| match x {
                    video::Early::Cover(b) => {
                        if save(format!("{base}-cover.png"), b).is_ok() {
                            (self.emit)("filmpart", json!({"id": reply, "cover": format!("{base}-cover.png")}));
                        }
                    }
                    video::Early::Part { bytes, seconds, total, codec } => {
                        let size = {
                            let mut l = lock(&self.early);
                            let b = l.entry(reply).or_default();
                            b.extend(bytes);
                            b.len()
                        };
                        (self.emit)("filmpart", json!({"id": reply, "size": size, "seconds": seconds, "total": total, "codec": codec}));
                    }
                }, &mut |p| {
                    let s = if p < share { "Recording the voice…" } else { "Drawing your video…" };
                    if s != at {
                        at = s;
                        self.step(reply, s);
                    }
                    (self.emit)("progress", json!({"id": reply, "done": (p * 1000.0) as u32, "total": 1000}));
                    halt.load(SeqCst)
                })?;
                if own && self.ram < KEEP_BOTH {
                    *lock(&self.speech) = None;
                }
                let Some(v) = v else {
                    self.remove_files(&json!({"poster": format!("{base}-cover.png")}));
                    return self.save_answer(reply, "", &json!({"stopped": true}));
                };
                meta["size"] = json!(v.mp4.len());
                meta["seconds"] = json!(v.seconds.round());
                meta["voiced"] = json!(v.voiced);
                meta["file"] = json!(save(format!("{base}.mp4"), &v.mp4)?);
                meta["poster"] = json!(save(format!("{base}-cover.png"), &v.poster)?);
                if self.message(reply).is_err() {
                    self.remove_files(&meta); // the chat was deleted meanwhile
                }
            }
        }
        self.save_answer(reply, &words, &meta)
    }

    /// A PDF about something we have a lesson, a solution or (without the upgrade) an article for.
    pub(crate) fn lesson_document(&self, chat: i64, user: i64, reply: i64, text: &str) -> R<Option<String>> {
        let (style, rest) = self.style_of(chat, user, text);
        let t = tutor::topic(about(&rest));
        let ready = solve::solve(&t).is_some() || lesson::find_for(&t, self.lang_of(text)).is_some();
        if t.is_empty() || !ready && self.unlocked() {
            return Ok(None);
        }
        // the starter can't write a letter or a form, only explain a topic
        match self.material(chat, user, reply, &t, self.lang_of(text)) {
            Ok(l) => Ok(Some(l.document(style))),
            Err(_) if !self.unlocked() => Err("NEED:pdf".into()),
            Err(x) => Err(x),
        }
    }
}
