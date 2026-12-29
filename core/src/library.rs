//! The offline library: an encyclopedia plus the person's own files, with full-text search.
use crate::R;
use flate2::{read::DeflateDecoder, write::DeflateEncoder, Compression};
use rusqlite::{params, Connection, OptionalExtension};
use std::{collections::HashSet, io::{BufRead, Read, Write}, path::Path};

pub struct Library {
    db: Connection,
}

#[derive(Clone, Debug)]
pub struct Passage {
    pub article: i64,
    pub title: String,
    pub text: String,
}

fn e(x: impl std::fmt::Display) -> String {
    let x = x.to_string();
    if x.contains("database is locked") {
        return "Your library is being updated. Try again in a minute.".into();
    }
    format!("The library could not be read ({x}).")
}

fn pack(s: &str) -> Vec<u8> {
    let mut z = DeflateEncoder::new(Vec::new(), Compression::new(6));
    z.write_all(s.as_bytes()).unwrap();
    z.finish().unwrap()
}

fn unpack(b: &[u8]) -> String {
    let mut s = String::new();
    let _ = DeflateDecoder::new(b).read_to_string(&mut s);
    s
}

const STOP: &str = " a about above after again all also am an and any are as at be because been before being below between both but by can could did do does doing down during each few for from further get give had has have having he her here hers him his how i if in into is it its just let like many me more most much my no nor not of off on once only or other our out over own please same she should so some such tell than that the their them then there these they this those through to too under until up us very was way we were what when where which while who whom why will with would you your yours explain describe find research look information know ";

/// Words worth searching for.
pub fn terms(q: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    q.split(|c: char| !c.is_alphanumeric())
        .map(|w| w.to_lowercase())
        .filter(|w| !w.is_empty() && (w.len() > 1 || w.chars().all(|c| c.is_ascii_digit())) && !STOP.contains(&format!(" {w} ")))
        .filter(|w| seen.insert(w.clone()))
        .take(12)
        .collect()
}

/// Rough word stem, so "leaves" finds "leaf" and "pigments" finds "pigment".
pub fn stem(w: &str) -> String {
    let w = w.to_lowercase();
    let cut = |s: &str| w.strip_suffix(s).filter(|b| b.chars().count() >= 3).map(str::to_string);
    if let Some(b) = cut("ves") {
        return b + "f";
    }
    cut("ies").map(|b| b + "y").or_else(|| cut("ing")).or_else(|| cut("es")).or_else(|| cut("ed")).or_else(|| cut("s")).unwrap_or(w)
}

/// Cuts text into readable pieces of about `size` characters, at sentence ends.
pub fn chunks(body: &str, size: usize) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut cur = String::new();
    for sect in body.replace(" === ", " == ").split(" == ").flat_map(|s| s.split("\n\n")) {
        for sent in sect.split_inclusive(['.', '!', '?', '\n', '。']) {
            if !cur.is_empty() && cur.len() + sent.len() > size {
                out.push(std::mem::take(&mut cur));
            }
            // a "sentence" can be a whole table; hard-wrap it
            for ch in sent.chars() {
                cur.push(ch);
                if cur.len() >= size * 2 {
                    out.push(std::mem::take(&mut cur));
                }
            }
        }
        if !cur.is_empty() && !cur.ends_with(char::is_whitespace) {
            cur.push(' ');
        }
    }
    out.push(cur);
    out.iter().map(|s| s.trim().to_string()).filter(|s| s.len() > 1).collect()
}

/// The pieces of `body` that best match the words, in reading order.
pub fn best_chunks(body: &str, words: &[String], n: usize) -> Vec<String> {
    let all = chunks(body, 700);
    let stems: Vec<String> = words.iter().map(|w| stem(w)).collect();
    let mut scored: Vec<(f32, usize)> = all
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let have: Vec<String> = c.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(stem).collect();
            let mut s = if i == 0 { 1.2 } else { 0.0 }; // introductions define the subject
            for t in &stems {
                let k = have.iter().filter(|w| *w == t).count();
                if k > 0 {
                    s += 1.0 + (k as f32).ln() * 0.3;
                }
            }
            (s, i)
        })
        .collect();
    scored.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut keep: Vec<usize> = scored.into_iter().take(n).map(|x| x.1).collect();
    keep.sort();
    keep.into_iter().map(|i| all[i].clone()).collect()
}

impl Library {
    pub fn open(path: &Path) -> R<Library> {
        let db = Connection::open(path).map_err(e)?;
        db.busy_timeout(std::time::Duration::from_secs(20)).map_err(e)?;
        db.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA temp_store=MEMORY;
             CREATE TABLE IF NOT EXISTS docs(id INTEGER PRIMARY KEY, name TEXT NOT NULL, chars INTEGER NOT NULL, added INTEGER NOT NULL);
             CREATE TABLE IF NOT EXISTS articles(id INTEGER PRIMARY KEY, doc INTEGER NOT NULL, title TEXT NOT NULL, body BLOB NOT NULL);
             CREATE INDEX IF NOT EXISTS by_title ON articles(title COLLATE NOCASE);
             CREATE INDEX IF NOT EXISTS by_doc ON articles(doc) WHERE doc>0;
             CREATE TABLE IF NOT EXISTS parts(path TEXT PRIMARY KEY, sha TEXT NOT NULL);
             CREATE VIRTUAL TABLE IF NOT EXISTS fts USING fts5(title, body, content='', contentless_delete=1, tokenize='porter unicode61 remove_diacritics 2');",
        )
        .map_err(e)?;
        // the text as it was, for editing (added in version 0.2; fails harmlessly when already there)
        let _ = db.execute("ALTER TABLE docs ADD COLUMN body BLOB", []);
        Ok(Library { db })
    }

    pub fn has_encyclopedia(&self) -> bool {
        self.db.query_row("SELECT 1 FROM articles WHERE doc=0 LIMIT 1", [], |_| Ok(())).optional().ok().flatten().is_some()
    }
    /// The small encyclopedia that comes with the app, used until the big one arrives. Its articles are kept under -1.
    pub fn add_pocket(&mut self, gz: &[u8]) -> R<()> {
        if self.part_done("pocket") || self.has_encyclopedia() {
            return Ok(());
        }
        self.import("pocket", "1", gz, -1, &mut |_| false).map(|_| ())
    }
    pub fn drop_pocket(&mut self) -> R<()> {
        let tx = self.db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).map_err(e)?;
        tx.execute_batch("DELETE FROM fts WHERE rowid IN (SELECT id FROM articles WHERE doc=-1); DELETE FROM articles WHERE doc=-1; DELETE FROM parts WHERE path='pocket';").map_err(e)?;
        tx.commit().map_err(e)
    }
    /// The article that is about this topic: (id, title, text).
    pub fn about(&self, topic: &str) -> Option<(i64, String, String)> {
        let t = topic.trim().trim_end_matches(['?', '.', '!']);
        let w: Vec<&str> = t.split_whitespace().map(|x| x.trim_matches(|c: char| !c.is_alphanumeric())).filter(|x| !x.is_empty()).collect();
        let stop = |x: &str| STOP.contains(&format!(" {} ", x.to_lowercase()));
        let known = terms(t).len();
        let get = |id: i64| self.article(id).ok().map(|(a, b)| (id, a, b)).filter(|a| a.2.len() > 200);
        for n in (1..=5usize.min(w.len())).rev() {
            for i in 0..=w.len() - n {
                let g = &w[i..i + n];
                if stop(g[0]) || stop(g[n - 1]) || terms(&g.join(" ")).len() * 2 < known {
                    continue;
                }
                let name = g.join(" ");
                let one = name.strip_suffix("es").filter(|_| n == 1).map(str::to_string);
                let id = self.titled(&name).or_else(|| name.strip_suffix('s').and_then(|s| self.titled(s))).or_else(|| one.and_then(|s| self.titled(&s))).or_else(|| self.titled(&format!("The {name}")));
                if let Some(a) = id.and_then(get) {
                    return Some(a);
                }
            }
        }
        // otherwise a title that shares the main words
        let want: Vec<String> = terms(t).iter().map(|x| stem(x)).collect();
        self.ids(t, None, 6).into_iter().filter_map(get).find(|a| {
            let have: Vec<String> = terms(&a.1).iter().map(|x| stem(x)).collect();
            !have.is_empty() && have.iter().all(|x| want.contains(x)) && have.len() * 2 >= want.len()
        })
    }

    pub fn is_empty(&self) -> bool {
        self.db.query_row("SELECT 1 FROM articles LIMIT 1", [], |_| Ok(())).optional().ok().flatten().is_none()
    }
    pub fn part_done(&self, path: &str) -> bool {
        self.db.query_row("SELECT 1 FROM parts WHERE path=?", [path], |_| Ok(())).optional().ok().flatten().is_some()
    }

    /// Reads one downloaded piece of the encyclopedia: title line, body line, blank line.
    /// All or nothing, so an interruption never leaves half a piece behind.
    pub fn import_part(&mut self, path: &str, sha: &str, file: impl Read, step: &mut dyn FnMut(usize) -> bool) -> R<bool> {
        self.import(path, sha, file, 0, step)
    }
    fn import(&mut self, path: &str, sha: &str, file: impl Read, doc: i64, step: &mut dyn FnMut(usize) -> bool) -> R<bool> {
        let tx = self.db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).map_err(e)?;
        {
            let mut a = tx.prepare("INSERT INTO articles(doc,title,body) VALUES(?,?,?)").map_err(e)?;
            let mut f = tx.prepare("INSERT INTO fts(rowid,title,body) VALUES(?,?,?)").map_err(e)?;
            let mut lines = std::io::BufReader::with_capacity(1 << 20, flate2::read::MultiGzDecoder::new(file)).lines();
            let mut n = 0;
            while let Some(title) = lines.next() {
                let title = title.map_err(e)?;
                if title.trim().is_empty() {
                    continue;
                }
                let Some(body) = lines.next() else { break };
                let body = body.map_err(e)?;
                if body.len() < 60 {
                    continue;
                }
                a.execute(params![doc, title.trim(), pack(&body)]).map_err(e)?;
                f.execute(params![tx.last_insert_rowid(), title.trim(), body]).map_err(e)?;
                n += 1;
                if n % 500 == 0 && step(n) {
                    return Ok(false);
                }
            }
        }
        tx.execute("INSERT OR REPLACE INTO parts VALUES(?,?)", [path, sha]).map_err(e)?;
        tx.commit().map_err(e)?;
        Ok(true)
    }

    pub fn finish_import(&self) {
        let _ = self.db.execute_batch("INSERT INTO fts(fts) VALUES('optimize'); PRAGMA wal_checkpoint(TRUNCATE);");
    }

    pub fn remove_encyclopedia(&mut self) -> R<()> {
        let tx = self.db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).map_err(e)?;
        // Emptying the index and re-adding the few personal files is far quicker than
        // deleting hundreds of thousands of entries one at a time.
        tx.execute_batch("INSERT INTO fts(fts) VALUES('delete-all'); DELETE FROM articles WHERE doc<=0; DELETE FROM parts;").map_err(e)?;
        let mine: Vec<(i64, String, Vec<u8>)> = {
            let mut s = tx.prepare("SELECT id,title,body FROM articles").map_err(e)?;
            let v = s.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).map_err(e)?.flatten().collect();
            v
        };
        for (id, title, body) in mine {
            tx.execute("INSERT INTO fts(rowid,title,body) VALUES(?,?,?)", params![id, title, unpack(&body)]).map_err(e)?;
        }
        tx.commit().map_err(e)?;
        self.db.execute_batch("VACUUM; PRAGMA wal_checkpoint(TRUNCATE);").map_err(e)
    }

    pub fn add_doc(&mut self, name: &str, text: &str, now: i64) -> R<i64> {
        let tx = self.db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).map_err(e)?;
        tx.execute("INSERT INTO docs(name,chars,added,body) VALUES(?,?,?,?)", params![name, text.chars().count() as i64, now, pack(text)]).map_err(e)?;
        let doc = tx.last_insert_rowid();
        for c in chunks(text, 2400) {
            tx.execute("INSERT INTO articles(doc,title,body) VALUES(?,?,?)", params![doc, name, pack(&c)]).map_err(e)?;
            tx.execute("INSERT INTO fts(rowid,title,body) VALUES(?,?,?)", params![tx.last_insert_rowid(), name, if crate::hindi::has_deva(&c) { format!("{c} {}", crate::hindi::roman(&c)) } else { c }]).map_err(e)?;
        }
        tx.commit().map_err(e)?;
        Ok(doc)
    }

    pub fn remove_doc(&mut self, doc: i64) -> R<()> {
        let tx = self.db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).map_err(e)?;
        tx.execute("DELETE FROM fts WHERE rowid IN (SELECT id FROM articles WHERE doc=?1 AND doc>0)", [doc]).map_err(e)?;
        tx.execute("DELETE FROM articles WHERE doc=?1 AND doc>0", [doc]).map_err(e)?;
        tx.execute("DELETE FROM docs WHERE id=?", [doc]).map_err(e)?;
        tx.commit().map_err(e)
    }

    pub fn docs(&self) -> R<Vec<(i64, String, i64)>> {
        let mut s = self.db.prepare("SELECT id,name,chars FROM docs ORDER BY id DESC").map_err(e)?;
        let r = s.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).map_err(e)?.filter_map(Result::ok).collect();
        Ok(r)
    }

    pub fn doc_text(&self, doc: i64, limit: usize) -> R<String> {
        let whole: Option<Vec<u8>> = self.db.query_row("SELECT body FROM docs WHERE id=?", [doc], |r| r.get(0)).optional().map_err(e)?.flatten();
        if let Some(b) = whole {
            return Ok(unpack(&b));
        }
        let mut s = self.db.prepare("SELECT body FROM articles WHERE doc=? AND doc>0 ORDER BY id").map_err(e)?;
        let mut out = String::new();
        for b in s.query_map([doc], |r| r.get::<_, Vec<u8>>(0)).map_err(e)?.flatten() {
            out.push_str(&unpack(&b));
            out.push('\n');
            if out.len() > limit {
                break;
            }
        }
        Ok(out)
    }

    pub fn article(&self, id: i64) -> R<(String, String)> {
        self.db
            .query_row("SELECT title,body FROM articles WHERE id=?", [id], |r| Ok((r.get::<_, String>(0)?, unpack(&r.get::<_, Vec<u8>>(1)?))))
            .map_err(|_| "That article is no longer in your library.".to_string())
    }

    fn ids(&self, q: &str, docs: Option<&[i64]>, n: usize) -> Vec<i64> {
        let words = terms(q);
        if words.is_empty() {
            return vec![];
        }
        let any = words.iter().map(|w| format!("\"{w}\"")).collect::<Vec<_>>().join(" OR ");
        let only = docs.map(|d| format!("AND rowid IN (SELECT id FROM articles WHERE doc IN ({}))", d.iter().map(i64::to_string).collect::<Vec<_>>().join(","))).unwrap_or_default();
        let sql = format!("SELECT rowid FROM fts WHERE fts MATCH ? {only} ORDER BY bm25(fts, 3.0, 1.0) LIMIT {n}");
        let run = || -> rusqlite::Result<Vec<i64>> { self.db.prepare(&sql)?.query_map([any], |r| r.get(0))?.collect() };
        run().unwrap_or_default()
    }

    fn titled(&self, t: &str) -> Option<i64> {
        self.db
            .query_row("SELECT id FROM articles WHERE title=? COLLATE NOCASE ORDER BY length(body) DESC LIMIT 1", [t.trim()], |r| r.get(0))
            .optional()
            .ok()
            .flatten()
    }

    /// If the question names something the library has an article on, a short passage about it.
    /// Quick enough to do for every message, and it keeps a small model honest.
    pub fn quick_fact(&self, question: &str) -> Option<Passage> {
        let q = question.lines().next()?.trim_end_matches(['?', '.', '!', ' ']);
        let w: Vec<&str> = q.split_whitespace().map(|x| x.trim_matches(|c: char| !c.is_alphanumeric())).filter(|x| !x.is_empty()).collect();
        let low = q.to_lowercase();
        const ASKS: &[&str] = &["who ", "what ", "when ", "where ", "which ", "how ", "why ", "tell me about ", "explain ", "is ", "are ", "was ", "did ", "does ", "do ", "whose "];
        if w.len() < 2 || w.len() > 30 || !ASKS.iter().any(|a| low.starts_with(a)) {
            return None;
        }
        let stop = |x: &str| STOP.contains(&format!(" {} ", x.to_lowercase()));
        let mut best: Option<(f32, i64)> = None;
        for n in (1..=4usize.min(w.len())).rev() {
            for i in 0..=w.len() - n {
                let g = &w[i..i + n];
                if stop(g[0]) && g[0].to_lowercase() != "the" || stop(g[n - 1]) || i == 0 && n == 1 {
                    continue;
                }
                let named = g.iter().filter(|x| x.chars().next().is_some_and(char::is_uppercase)).count();
                // plain single words ("light", "best") are too vague unless the question is only about them
                let about = low.starts_with("what is ") || low.starts_with("what are ") || low.starts_with("tell me about ") || low.starts_with("explain ");
                if named == 0 && n == 1 && !(about && w.len() <= 5) {
                    continue;
                }
                let score = n as f32 + named as f32 + if i + n == w.len() { 0.5 } else { 0.0 };
                if best.is_some_and(|b| b.0 >= score) {
                    continue;
                }
                let name = g.join(" ");
                let id = self.titled(&name).or_else(|| name.strip_suffix('s').and_then(|s| self.titled(s))).or_else(|| name.strip_prefix("the ").and_then(|s| self.titled(s)));
                if let Some(id) = id {
                    best = Some((score, id));
                }
            }
        }
        let (title, body) = self.article(best?.1).ok()?;
        let text: String = best_chunks(&body, &terms(question), 2).join(" … ").chars().take(1100).collect();
        (text.len() > 80).then(|| Passage { article: best.unwrap().1, title, text })
    }

    /// Finds passages for a question. `queries` are article titles or phrases to try first.
    pub fn search(&self, question: &str, queries: &[String], docs: Option<&[i64]>, articles: usize) -> R<Vec<Passage>> {
        // Articles that several searches agree on, or that rank high in one, come first.
        let mut score: Vec<(f32, i64)> = vec![];
        let mut vote = |id: i64, w: f32| match score.iter_mut().find(|s| s.1 == id) {
            Some(s) => s.0 += w,
            None => score.push((w, id)),
        };
        for q in queries {
            if docs.is_none() {
                self.titled(q).into_iter().for_each(|id| vote(id, 1.0));
            }
            for (rank, id) in self.ids(q, docs, 4).into_iter().enumerate() {
                vote(id, 0.6 / (1.0 + rank as f32));
            }
        }
        for (rank, id) in self.ids(question, docs, 6).into_iter().enumerate() {
            vote(id, 1.0 / (1.0 + rank as f32 * 0.4));
        }
        score.sort_by(|a, b| b.0.total_cmp(&a.0));
        let picked = score.into_iter().take(articles).map(|s| s.1);
        let words = terms(&format!("{question} {}", queries.join(" ")));
        let per = if docs.is_some() { 3 } else { 2 };
        picked
            .map(|id| {
                let (title, body) = self.article(id)?;
                Ok(Passage { article: id, title, text: best_chunks(&body, &words, per).join(" … ") })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Library {
        let mut l = Library::open(Path::new(":memory:")).unwrap();
        let mut z = flate2::write::GzEncoder::new(Vec::new(), Compression::fast());
        for (t, b) in [
            ("Chlorophyll", "Chlorophyll is the green pigment in plants. It helps plants make food from sunlight in photosynthesis. In autumn it breaks down."),
            ("Leaf", "A leaf is a part of a plant. == Colour == In autumn leaves change colour because chlorophyll goes away and other pigments show."),
            ("Paris", "Paris is the capital city of France. It is on the river Seine and has about two million people."),
            ("Tiny", "too short"),
        ] {
            writeln!(z, "{t}\n{b}\n").unwrap();
        }
        let gz = z.finish().unwrap();
        assert!(l.import_part("p1", "s", &gz[..], &mut |_| false).unwrap());
        l
    }

    #[test]
    fn finds_articles_by_meaningful_words() {
        let l = sample();
        assert!(l.has_encyclopedia() && l.part_done("p1") && !l.part_done("p2"));
        let r = l.search("Why do leaves turn red in autumn?", &["Leaf".into()], None, 3).unwrap();
        assert_eq!(r[0].title, "Leaf");
        assert!(r[0].text.contains("autumn"));
        assert!(r.iter().all(|p| p.title != "Paris"));
        assert_eq!(l.search("capital of France", &[], None, 1).unwrap()[0].title, "Paris");
        assert!(l.search("the of and", &[], None, 3).unwrap().is_empty());
        // punctuation and search operators in a question are harmless
        assert!(l.search("\"Paris\" AND (NOT* : -x", &[], None, 3).is_ok());
    }

    #[test]
    fn best_match_comes_first_wherever_it_is_stored() {
        let mut l = Library::open(Path::new(":memory:")).unwrap();
        let mut z = flate2::write::GzEncoder::new(Vec::new(), Compression::fast());
        for i in 0..60 {
            writeln!(z, "Topic {i}\nA long article about topic {i} that mentions a volcano once and then talks about plenty of other things.\n").unwrap();
        }
        writeln!(z, "Volcano\nA volcano is a mountain where lava comes out. A volcano erupts when pressure builds up under it.\n").unwrap();
        for i in 60..200 {
            writeln!(z, "Topic {i}\nA long article about topic {i} with nothing to do with the question at all, only other things.\n").unwrap();
        }
        l.import_part("p", "s", &z.finish().unwrap()[..], &mut |_| false).unwrap();
        assert_eq!(l.search("what does a volcano do when it erupts", &[], None, 1).unwrap()[0].title, "Volcano");
    }

    #[test]
    fn quick_facts_need_a_clear_subject() {
        let l = sample();
        let t = |q: &str| l.quick_fact(q).map(|p| p.title);
        assert_eq!(t("What is the population of Paris?").as_deref(), Some("Paris"));
        assert_eq!(t("what is chlorophyll").as_deref(), Some("Chlorophyll"));
        assert_eq!(t("What are leafs?").as_deref(), Some("Leaf"));
        for q in ["Paris is nice", "What should I cook tonight?", "how do I turn over a new leaf with my boss at work", "hi", ""] {
            assert_eq!(t(q), None, "{q}");
        }
    }

    #[test]
    fn own_files_can_be_added_searched_and_removed() {
        let mut l = sample();
        let id = l.add_doc("lease.pdf", &format!("{} The deposit is 1200 euros and is returned within 30 days.", "Filler sentence here. ".repeat(400)), 0).unwrap();
        let r = l.search("how much is the deposit", &[], Some(&[id]), 3).unwrap();
        assert!(r[0].text.contains("1200 euros"), "{r:?}");
        l.remove_doc(id).unwrap();
        assert!(l.docs().unwrap().is_empty());
        assert!(l.search("deposit euros", &[], None, 3).unwrap().is_empty());
        l.add_doc("notes.txt", "The boiler code is 4417.", 0).unwrap();
        l.remove_encyclopedia().unwrap();
        assert!(!l.has_encyclopedia() && !l.part_done("p1"));
        assert!(l.search("Paris France", &[], None, 3).unwrap().is_empty());
        assert_eq!(l.search("boiler code", &[], None, 3).unwrap()[0].title, "notes.txt");
    }

    #[test]
    fn stopping_an_import_leaves_nothing_behind() {
        let mut l = Library::open(Path::new(":memory:")).unwrap();
        let mut z = flate2::write::GzEncoder::new(Vec::new(), Compression::fast());
        for i in 0..1200 {
            writeln!(z, "T{i}\n{}\n", "words in a body ".repeat(6)).unwrap();
        }
        let gz = z.finish().unwrap();
        assert!(!l.import_part("p", "s", &gz[..], &mut |n| n >= 1000).unwrap());
        assert!(l.is_empty() && !l.part_done("p"));
    }

    #[test]
    fn chunks_stay_within_size_and_lose_nothing() {
        let t = "One two three. ".repeat(300);
        let c = chunks(&t, 700);
        assert!(c.iter().all(|x| x.len() <= 700));
        assert_eq!(c.join(" ").matches("three").count(), 300);
        assert!(chunks(&"x".repeat(5000), 700).iter().all(|x| x.len() <= 1400));
    }
}
