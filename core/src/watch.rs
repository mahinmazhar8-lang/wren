//! A YouTube video in the chat: its transcript is kept with the message, and every later question,
//! note page, quiz or film about it is made from what was really said.
use super::*;
use hindi::Lang;
use lesson::Lesson;

/// A video that was opened in this chat.
pub(crate) struct Seen {
    pub msg: i64,
    doc: i64,
    pub name: String,
}
const PARTS: usize = 40;

impl App {
    /// The last video opened in this chat, up to this message.
    pub(crate) fn seen(&self, chat: i64, upto: i64) -> Option<Seen> {
        let db = lock(&self.db);
        let mut s = db.prepare("SELECT id, meta FROM messages WHERE chat=? AND id<=? AND role='user' AND meta LIKE '%\"docs\"%' ORDER BY id DESC").ok()?;
        let v: Vec<(i64, String)> = s.query_map([chat, upto], |r| Ok((r.get(0)?, r.get(1)?))).ok()?.flatten().collect();
        v.into_iter().find_map(|(msg, m)| {
            let m: Value = serde_json::from_str(&m).ok()?;
            let d = m["docs"].as_array()?.iter().find(|d| d["name"].as_str().is_some_and(|n| n.starts_with(tube::NAME)))?.clone();
            Some(Seen { msg, doc: d["id"].as_i64()?, name: d["name"].as_str()?[tube::NAME.len()..].to_string() })
        })
    }

    /// A transcript in this message, kept as a file of the chat. Gives what to do with it and the file.
    /// It belongs to the link beside it, or to the one that was sent just before.
    pub(crate) fn transcript(&self, chat: Option<i64>, raw: &str) -> R<Option<(String, Value)>> {
        let link = tube::link(raw);
        let body = link.as_ref().map_or(raw, |l| l.1.as_str());
        if body.split_whitespace().count() < 40 {
            return Ok(None);
        }
        let before: Option<Value> = chat.and_then(|c| lock(&self.db).query_row("SELECT json_extract(meta,'$.wait') FROM messages WHERE chat=? AND role='user' ORDER BY id DESC LIMIT 1", [c], |r| r.get::<_, Option<String>>(0)).optional().ok()??).and_then(|t| serde_json::from_str(&t).ok());
        if link.is_none() && before.is_none() && !tube::is_transcript(body) {
            return Ok(None);
        }
        self.ready_for("files")?;
        // a request in front of the transcript
        let first = body.lines().next().unwrap_or("").trim();
        let own = body.lines().count() > 1 && first.split_whitespace().count() < 15 && (tube::want(first).is_some() || tube::refers(first));
        let words = if own { &body[body.find(first).unwrap_or(0) + first.len()..] } else { body };
        let hi = self.setting("lang").as_deref() != Some("english");
        let ask = if own { first.to_string() } else { before.as_ref().and_then(|b| b["ask"].as_str()).filter(|a| !a.is_empty()).map_or(if hi { "Is video ko samjhao" } else { "Explain this video" }.to_string(), Into::into) };
        let (title, by) = match (&before, &link) {
            (Some(b), None) => (b["title"].as_str().unwrap_or("").to_string(), b["by"].as_str().unwrap_or("").to_string()),
            (_, Some(l)) => tube::card(&l.0).unwrap_or_default(),
            _ => Default::default(),
        };
        let v = tube::Video { title, by, lines: tube::pasted(words) };
        let name = format!("{}{}", tube::NAME, if v.title.is_empty() { "Video".into() } else { hindi::latin(&v.title) });
        let doc = lock(&self.library).add_doc(&name, &v.text(), now())?;
        Ok(Some((hindi::latin(&ask), json!([{"id": doc, "name": name}]))))
    }
    /// A link alone: finds out which video it is, and asks for its transcript. True if that was the answer.
    pub(crate) fn wants_transcript(&self, chat: i64, user: i64, reply: i64) -> R<bool> {
        let text: String = lock(&self.db).query_row("SELECT text FROM messages WHERE id=?", [user], |r| r.get(0)).map_err(e)?;
        let Some((id, ask)) = tube::link(&text) else { return Ok(false) };
        self.step(reply, "Opening the video…");
        let (title, by) = tube::card(&id).unwrap_or_default();
        let title = hindi::latin(&title);
        let wait = json!({"id": id, "title": title, "by": hindi::latin(&by), "ask": ask});
        {
            let db = lock(&self.db);
            db.execute("UPDATE messages SET meta=json_set(meta,'$.wait',json(?)) WHERE id=?", params![wait.to_string(), user]).map_err(e)?;
            if !title.is_empty() {
                db.execute("UPDATE chats SET title=? WHERE id=? AND title='YouTube video'", params![intent::title(&title), chat]).map_err(e)?;
            }
        }
        let name = if title.is_empty() { String::new() } else { format!("**{}**\n\n", short(&title)) };
        let t = if self.lang_of(&ask).is_hi() {
            format!("{name}Mujhe is video ka transcript chahiye, yaani video mein bola gaya har word. YouTube apps ko ise khud lene nahi deta, isliye ek baar tum copy kar do:\n\n1. Neeche ke button se video browser mein kholo.\n2. Browser ke menu mein “Desktop site” on karo.\n3. Description kholo aur “Show transcript” dabao.\n4. Transcript ka poora text copy karo aur yahan paste karke bhej do.\n\nPhir main har word padh kar yeh kaam kar dungi. Agar “Show transcript” nahi dikhta, toh us video mein captions nahi hain.")
        } else {
            format!("{name}I need the transcript of this video, which is every word said in it. YouTube doesn’t let apps take it, so please copy it once:\n\n1. Open the video in your browser with the button below.\n2. Turn on “Desktop site” in the browser’s menu.\n3. Open the description and tap “Show transcript”.\n4. Copy all of the transcript, paste it here and send it.\n\nThen I’ll read every word and do what you asked. If there is no “Show transcript”, the video has no captions.")
        };
        self.save_answer(reply, &t, &json!({"open": format!("https://www.youtube.com/watch?v={id}")}))?;
        Ok(true)
    }

    /// The important points of the whole video, each with its time. Worked out once, part by part, and kept.
    fn points(&self, reply: i64, v: &Seen) -> R<Vec<String>> {
        let kept: Option<String> = lock(&self.db).query_row("SELECT json_extract(meta,'$.points') FROM messages WHERE id=?", [v.msg], |r| r.get(0)).map_err(e)?;
        if let Some(k) = kept {
            return Ok(k.lines().map(Into::into).collect());
        }
        let words = lock(&self.library).doc_text(v.doc, usize::MAX)?;
        let all = tube::parts(&words);
        // a film of many hours: parts from all over it
        let n = all.len().min(PARTS);
        let mut o: Vec<String> = vec![];
        for i in 0..n {
            let part = &all[i * all.len() / n];
            self.step(reply, &if n > 1 { format!("Reading the video, part {} of {n}…", i + 1) } else { "Reading the video…".into() });
            let said = self.note_down(reply, &v.name, part, "")?;
            if self.stop.load(SeqCst) {
                return Ok(vec![]);
            }
            // the time is looked up in the transcript, not left to the model
            let mut at = part.strip_prefix('[').and_then(|p| p.split_once(']')).map_or("0:00".to_string(), |p| p.0.to_string());
            for l in said {
                if o.iter().any(|x| tube::alike(x.split_once("] ").map_or(x, |y| y.1), &l)) {
                    continue;
                }
                if let Some(p) = o.last_mut().filter(|_| ["This ", "It ", "They ", "These "].iter().any(|k| l.starts_with(k))) {
                    p.push(' ');
                    p.push_str(&l);
                    continue;
                }
                at = tube::when(part, &l).unwrap_or(at);
                o.push(format!("[{at}] {l}"));
            }
        }
        if !o.is_empty() {
            lock(&self.db).execute("UPDATE messages SET meta=json_set(meta,'$.points',?) WHERE id=?", params![o.join("\n"), v.msg]).map_err(e)?;
        }
        Ok(o)
    }
    /// What a piece of the transcript teaches, in whole English sentences, checked against it.
    fn note_down(&self, reply: i64, name: &str, part: &str, only: &str) -> R<Vec<String>> {
        let mut out = String::new();
        self.with_chat(reply, |c| {
            let p = c.params.turn("user", &gist(name, part, only)) + &c.params.answer_start();
            c.generate(&p, 520, Some(0.0), &mut |ev| {
                if let Event::Text(t) = ev {
                    out.push_str(t);
                    // going round in circles: the last whole line was there before
                    if t.contains('\n') {
                        let l: Vec<&str> = out.trim_end().lines().collect();
                        if l.split_last().is_some_and(|(z, b)| b.iter().any(|x| tube::alike(x, z) && x.len().abs_diff(z.len()) < 12 && x.split(' ').take(5).eq(z.split(' ').take(5)) && x == z)) {
                            return true;
                        }
                    }
                }
                self.stop.load(SeqCst)
            }).map(|_| ())
        })?;
        // a last line that was cut off is not a sentence
        let whole = if out.trim_end().ends_with(['.', '!', '?']) { out.as_str() } else { out.rsplit_once('\n').map_or("", |x| x.0) };
        Ok(bullets(whole).into_iter().map(|l| photo::sentences(&l).into_iter().map(str::trim).filter(|s| s.split_whitespace().count() < 6 || tube::faithful(part, s)).collect::<Vec<_>>().join(" ")).filter(|l| l.split_whitespace().count() > 3).collect())
    }
    /// Hinglish for the voice, a sentence at a time. Each is translated back, and if the meaning changed the English one stays.
    fn sure_hinglish(&self, reply: i64, text: &str) -> R<String> {
        let mut o = vec![];
        for s in photo::sentences(text) {
            let h = self.in_hinglish(reply, s.trim())?;
            if self.stop.load(SeqCst) {
                break;
            }
            let back = self.ask(reply, &format!("Translate this Hinglish sentence into simple English. Write only the English sentence.\n\n{h}"), 90)?;
            o.push(if h.split_whitespace().count() > 2 && tube::agrees(s, &back) { h } else { s.trim().to_string() });
        }
        Ok(o.join(" "))
    }
    /// The places in the video where this is talked about.
    fn places(&self, v: &Seen, about: &str, asked: &str) -> R<String> {
        let found = lock(&self.library).search(about, &[asked.to_string()], Some(&[v.doc]), 4)?;
        Ok(found.iter().map(|p| p.text.as_str()).collect::<Vec<_>>().join("\n…\n"))
    }

    /// What the video teaches, from beginning to end.
    pub(crate) fn tell_video(&self, reply: i64, v: &Seen, lang: Lang) -> R<()> {
        let p = self.points(reply, v)?;
        if self.stop.load(SeqCst) {
            return self.save_answer(reply, "", &json!({"stopped": true}));
        }
        if p.is_empty() {
            return Err("I read the video but found nothing in it to explain. Ask me about one thing in it.".into());
        }
        let most = if lang.is_hi() { 12 } else { 20 };
        let mut body: Vec<String> = (0..p.len().min(most)).map(|i| p[i * p.len() / p.len().min(most)].clone()).collect();
        if lang.is_hi() && self.speaks_hindi() {
            for l in &mut body {
                let (at, say) = l.split_once("] ").map(|x| (x.0.to_string(), x.1.to_string())).unwrap_or_default();
                *l = format!("{at}] {}", self.sure_hinglish(reply, &say)?);
                if self.stop.load(SeqCst) {
                    return self.save_answer(reply, "", &json!({"stopped": true}));
                }
            }
        }
        let list = body.iter().map(|l| l.strip_prefix('[').and_then(|x| x.split_once("] ")).map_or(format!("- {l}\n"), |(t, s)| format!("- **{t}** {s}\n"))).collect::<String>();
        let t = if lang.is_hi() {
            format!("**{}**\n\n{list}\nAb is video se kuch bhi poochho. Ya bolo: “iske notes banao”, “iska video banao” ya “iska quiz lo”.", short(&v.name))
        } else {
            format!("**{}**\n\n{list}\nAsk me anything about this video, or say “make notes”, “make a video of it” or “quiz me on it”.", short(&v.name))
        };
        self.save_answer(reply, &t, &json!({"tube": v.name}))
    }
    /// What to give the model for a question about the video.
    pub(crate) fn from_video(&self, reply: i64, v: &Seen, question: &str, asked: &str) -> R<String> {
        self.step(reply, "Looking in the video…");
        let places = self.places(v, question, asked)?;
        let told = if places.is_empty() { self.points(reply, v)?.join("\n") } else { places };
        Ok(format!("From the transcript of the YouTube video “{}”. Numbers like [3:20] are the time in the video. Some words may be misheard.\n\n{}\n\nAnswer in two to five short sentences from what is said in the video. Only if nothing about it is said there, say so and answer from what you know.", clean(&v.name), clean(&told.chars().take(9000).collect::<String>())))
    }

    /// The files a question is about. In a chat with a video, a question about something else is just a question.
    pub(crate) fn docs_for(&self, chat: i64, user: i64, asked: &str) -> R<Vec<(i64, String)>> {
        let docs = self.chat_docs(chat, user)?;
        let Some(v) = self.seen(chat, user).filter(|v| v.msg != user && docs.iter().all(|d| d.1.starts_with(tube::NAME)) && !tube::refers(asked) && docs.iter().any(|d| d.0 == v.doc)) else { return Ok(docs) };
        let q = hindi::english(asked).unwrap_or_else(|| asked.to_string());
        let points: Option<String> = lock(&self.db).query_row("SELECT json_extract(meta,'$.points') FROM messages WHERE id=?", [v.msg], |r| r.get(0)).map_err(e)?;
        let there = !self.places(&v, &q, asked)?.is_empty() || points.is_some_and(|p| tube::mentions(&p, asked));
        Ok(if there { docs } else { vec![] })
    }
    /// When the thing that is asked about is said.
    pub(crate) fn said_at(&self, v: &Seen, question: &str) -> Option<String> {
        tube::when(&lock(&self.library).doc_text(v.doc, usize::MAX).ok()?, question)
    }

    /// Is this request for notes, a film, slides or a quiz about the video? Then: about which part of it.
    pub(crate) fn about_video(&self, chat: i64, user: i64, asked: &str) -> Option<(Seen, String)> {
        let v = self.seen(chat, user)?;
        let topic = tube::want(asked).map(|w| w.1).unwrap_or_default();
        if v.msg == user || tube::refers(asked) {
            return Some((v, topic));
        }
        if topic.is_empty() {
            // "make notes": of what was talked about last
            let last: Option<bool> = lock(&self.db).query_row("SELECT json_extract(meta,'$.more') IS NULL OR json_extract(meta,'$.tube') IS NOT NULL FROM messages WHERE chat=? AND id<? AND role='assistant' ORDER BY id DESC LIMIT 1", params![chat, user], |r| r.get(0)).optional().ok()?;
            return last.unwrap_or(true).then_some((v, topic));
        }
        // Wren's own checked lessons first, then the video
        if solve::solve(&topic).is_some() || lesson::find_for(&topic, self.lang_of(asked)).is_some() {
            return None;
        }
        let there = self.places(&v, &topic, &topic).is_ok_and(|p| !p.is_empty());
        there.then_some((v, topic))
    }
    /// A lesson made of what the video says, and of nothing else.
    pub(crate) fn video_lesson(&self, reply: i64, v: &Seen, topic: &str, lang: Lang) -> R<Lesson> {
        let places = if topic.is_empty() { String::new() } else { self.places(v, topic, topic)? };
        let all = places.is_empty();
        let mut said: Vec<String> = if all {
            self.points(reply, v)?.iter().map(|p| p.split_once("] ").map_or(p.as_str(), |x| x.1).to_string()).collect()
        } else {
            self.step(reply, "Looking in the video…");
            let o = self.note_down(reply, &v.name, &places.chars().take(4000).collect::<String>(), &format!(" Only what is about “{}”.", clean(topic)))?;
            // what names the topic, and what stands right beside it
            let key: Vec<String> = topic.to_lowercase().split_whitespace().filter(|w| w.len() > 3).map(|w| w.chars().take(6).collect()).collect();
            let hit = |i: usize| o.get(i).is_some_and(|l| { let l = l.to_lowercase(); key.iter().any(|k| l.contains(k.as_str())) });
            let near: Vec<String> = (0..o.len()).filter(|i| hit(*i) || hit(i + 1) || *i > 0 && hit(i - 1)).map(|i| o[i].clone()).collect();
            if near.len() > 1 { near } else { o }
        };
        if self.stop.load(SeqCst) {
            return Ok(Lesson::default());
        }
        if said.is_empty() {
            return Err("I read the video but found nothing in it to explain.".into());
        }
        // a long video: from everywhere in it, as much as fits on eight pages
        if said.len() > 24 {
            said = (0..24).map(|i| said[i * said.len() / 24].clone()).collect();
        }
        self.step(reply, "Writing the lesson…");
        let pages = said.len().div_ceil(3).max(said.len().min(4)).min(8);
        let groups: Vec<Vec<String>> = (0..pages).map(|i| said[i * said.len() / pages..(i + 1) * said.len() / pages].to_vec()).collect();
        let list = groups.iter().enumerate().map(|(i, g)| format!("{}. {}\n", i + 1, clean(&g.join(" ")))).collect::<String>();
        let raw = self.ask(reply, &format!("{list}\nGive each of the {pages} numbered texts above a heading of two to four words that says what it is about. Write only the headings, one per line, with their numbers."), 160)?;
        let named: Vec<String> = raw.lines().filter_map(|l| l.trim().split_once(['.', ')']).filter(|x| x.0.parse::<usize>().is_ok()).map(|x| hindi::latin(x.1.trim().trim_matches(|c: char| "*\"“”.:".contains(c))))).collect();
        let hi = lang.is_hi() && self.installed(DESI).is_some();
        let name = if all { short(&v.name) } else { lesson::first_up(topic) };
        let mut l = Lesson { title: name.clone(), subject: "From the video".into(), ..Default::default() };
        for (i, g) in groups.iter().enumerate() {
            let text = g.join(" ");
            let key = named.get(i).filter(|k| named.len() == pages && (1..=6).contains(&k.split_whitespace().count()) && !l.points.iter().any(|p| p.key == **k)).cloned().unwrap_or_else(|| opening_words(&text));
            let say = if hi { self.sure_hinglish(reply, &text)? } else { text.clone() };
            if self.stop.load(SeqCst) {
                return Ok(Lesson::default());
            }
            l.points.push(lesson::Point { key: lesson::first_up(&key), kid: say.clone(), vis: board::suggest(&text, &name), text: if hi { text } else { String::new() }, say, ..Default::default() });
        }
        let name = name.trim_end_matches(['?', '.', '!']);
        l.hook = if hi { format!("Aaj hum samjhenge: {name}.") } else { format!("Today we will learn: {name}.") };
        l.kid_hook = l.hook.clone();
        l.remember = photo::sentences(&l.points[0].say).first().map(|s| s.trim().to_string()).unwrap_or_default();
        l.quiz = blanks(&said, hi);
        if l.quiz.is_empty() && l.points.len() > 2 {
            // not enough terms: which heading does a sentence belong to?
            let n = l.points.len();
            l.quiz = (0..n.min(5)).map(|i| {
                let page = groups[i].join(" ");
                let one = photo::sentences(&page).last().map(|s| s.trim().to_string()).unwrap_or_default();
                lesson::Quiz { ask: format!("{} “{one}”", if hi { "Yeh kis topic ki baat hai?" } else { "Which topic is this about?" }), right: l.points[i].key.clone(), wrong: vec![l.points[(i + 1) % n].key.clone(), l.points[(i + 2) % n].key.clone()], why: page, book: None }
            }).collect();
        }
        if hi {
            l.lang = lang;
        }
        Ok(l)
    }
}
/// Asks for what a piece of the transcript teaches.
fn gist(name: &str, part: &str, only: &str) -> String {
    format!(
        "You are taking notes for a student from the transcript of a lesson called “{}”. The transcript has no full stops and some misheard words.\n\n{}\n\n\
         Write down everything it teaches as complete, correct sentences in simple English, one per line, each starting with \"- \". Every sentence must make sense alone, so name the thing it is about. \
         Keep all definitions, formulas, numbers, examples and questions with answers.{only} When two things are compared, keep them apart as the teacher does. Add nothing that isn't there. Leave out greetings.", clean(name), clean(part))
}
fn bullets(raw: &str) -> Vec<String> {
    let mut o: Vec<String> = vec![];
    for l in raw.lines().filter_map(|l| l.trim().strip_prefix(['-', '•', '*'])) {
        let l = hindi::latin(l.replace("**", "").trim_matches(|c: char| c == '*' || c.is_whitespace()));
        let low = l.to_lowercase();
        if l.split_whitespace().count() < 4 || ["welcome", "subscribe", "this channel", "the channel", "next video", "this video", "today's lesson", "this lesson", "the lesson", "like and share", "hello", "teacher", "transcript", "will learn", "for watching"].iter().any(|k| low.contains(k)) {
            continue;
        }
        let l = if l.ends_with(['.', '!', '?']) { l } else { l + "." };
        // "This process is called …" says nothing without the line before it
        match o.last_mut() {
            Some(p) if ["This ", "It ", "They ", "These ", "That "].iter().any(|k| l.starts_with(k)) && p.len() < 260 => { p.push(' '); p.push_str(&l); }
            _ => o.push(l),
        }
    }
    o
}
/// Questions made of the sentences themselves: one of the terms is left out.
fn blanks(said: &[String], hi: bool) -> Vec<lesson::Quiz> {
    let one: Vec<&str> = said.iter().flat_map(|s| photo::sentences(s)).map(str::trim).collect();
    let bare = |w: &str| w.trim_matches(|c: char| !c.is_alphanumeric()).to_string();
    // what something "is called", and what a sentence defines
    let mut terms: Vec<(String, &str)> = vec![];
    for s in &one {
        let w: Vec<&str> = s.split_whitespace().collect();
        let after = w.iter().position(|x| *x == "called").and_then(|i| w.get(i + 1).filter(|x| !["a", "an", "the", "as"].contains(x) && i + 2 == w.len()));
        let first = (w.len() > 6 && ["is", "are", "means"].contains(&w[1]) && w[0].len() > 5).then(|| &w[0]);
        for t in after.into_iter().chain(first) {
            let t = bare(t);
            if t.len() > 4 && t.is_ascii() && !["there", "these", "those", "which", "because"].contains(&t.to_lowercase().as_str()) && !terms.iter().any(|x| x.0.eq_ignore_ascii_case(&t)) {
                terms.push((t, s));
            }
        }
    }
    if terms.len() < 3 {
        return vec![];
    }
    let n = terms.len();
    terms.iter().enumerate().take(5).map(|(i, (t, s))| {
        // the sentence before it, when the meaning is there
        let at = one.iter().position(|x| x == s).unwrap_or(0);
        let whole = if at > 0 && s.split_whitespace().count() < 9 { format!("{} {s}", one[at - 1]) } else { s.to_string() };
        let ask = whole.split_whitespace().map(|w| if bare(w).eq_ignore_ascii_case(t) { w.replacen(&bare(w), "____", 1) } else { w.to_string() }).collect::<Vec<_>>().join(" ");
        let wrong = [1, 2].iter().map(|k| lesson::first_up(&terms[(i + k) % n].0)).collect();
        lesson::Quiz { ask: format!("{} {ask}", if hi { "Khaali jagah bharo:" } else { "Fill in the blank:" }), right: lesson::first_up(t), wrong, why: whole, book: None }
    }).collect()
}
/// "A semi-permeable membrane allows …" is about a semi-permeable membrane.
fn opening_words(t: &str) -> String {
    let w: Vec<&str> = t.split_whitespace().skip_while(|w| ["a", "an", "the", "in", "when"].contains(&w.to_lowercase().as_str())).collect();
    let n = w.iter().take(5).position(|x| ["is", "are", "means", "has", "have", "can", "was", "were", "occurs", "allows", "uses", "the"].contains(x)).filter(|n| *n > 0).unwrap_or(3);
    w.iter().take(n).copied().collect::<Vec<_>>().join(" ").trim_matches(|c: char| ",.:;".contains(c)).to_string()
}
/// A video's name without the channel, class and exam names behind it.
fn short(t: &str) -> String {
    let first = t.split(['|', '#', '｜']).map(str::trim).find(|x| x.chars().filter(|c| c.is_alphabetic()).count() > 3).unwrap_or(t);
    let s: String = first.chars().filter(|c| c.is_ascii() || c.is_alphabetic()).collect();
    let mut o = String::new();
    for w in s.split_whitespace() {
        if !o.is_empty() && o.chars().count() + w.chars().count() > 48 {
            break;
        }
        if !o.is_empty() { o.push(' ') }
        o += w;
    }
    lesson::first_up(o.trim_end_matches(['-', ':', ',', ' ']))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_video_becomes_points_and_questions() {
        let b = bullets("- Welcome to the channel\n- Osmosis is the movement of water through a membrane from more to less\n- A raisin in plain water swells\n- This is called endosmosis\n- A grape in salt water shrinks\n- This is called exosmosis.\nnot a point");
        assert_eq!(b.len(), 3, "{b:?}");
        let q = blanks(&b, false);
        assert_eq!(q.iter().map(|q| q.right.as_str()).collect::<Vec<_>>(), ["Osmosis", "Endosmosis", "Exosmosis"]);
        assert_eq!(q[1].ask, "Fill in the blank: A raisin in plain water swells. This is called ____.");
        assert!(q.iter().all(|q| !q.wrong.contains(&q.right) && !q.ask.contains(&q.right.to_lowercase())));
        assert_eq!(short("Osmosis in one shot | Class 9 | #boards"), "Osmosis in one shot");
    }
}
