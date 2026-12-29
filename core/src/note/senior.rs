//! Proper notes: a plain exam notebook. Blue and black pen on ruled paper with a margin, labelled diagrams and
//! numbered headings, nothing in boxes. The pencil does the marking while it is explained.
use super::leaf::{About, Leaf, Word};
use super::*;
use crate::pics::{self, Photo};

const INK: u32 = 0x18181b;
const BLUE: u32 = 0x1b2f8f;
const EDGE: u32 = 0xd88a8a;

/// One sheet being written, from the top down.
struct Pad {
    leaf: Leaf,
    w: f32,
    h: f32,
    /// Size of the writing, and from line to line.
    fs: f32,
    lead: f32,
    left: f32,
    /// Kept free on the right, for ticks.
    right: f32,
    y: f32,
}
type Text = Vec<(String, bool)>;
impl Pad {
    fn new(about: About, w: f32, h: f32, fs: f32) -> Pad {
        let lead = (fs * 1.24).round();
        let left = (w * 0.085).round();
        let mut px = Pixmap::new(w as u32, h as u32).unwrap();
        px.fill(rgb(0xffffff, 1.0));
        let mut y = lead * 2.2;
        while y < h {
            px.fill_rect(Rect::from_xywh(0.0, y, w, 1.4).unwrap(), &paint(0xdde4f2, 1.0), Transform::identity(), None);
            y += lead;
        }
        px.fill_rect(Rect::from_xywh(left - 14.0, 0.0, 2.0, h).unwrap(), &paint(EDGE, 1.0), Transform::identity(), None);
        Pad { leaf: Leaf { px, about, words: vec![], spots: vec![], photo: None, note: None, ticks: vec![] }, w, h, fs, lead, left, right: 26.0, y: lead * 2.0 }
    }
    fn room(&self) -> f32 {
        self.w - self.left - self.right
    }
    fn free(&self) -> f32 {
        self.h - 30.0 - self.y
    }
    fn rule(&mut self, x: f32, y: f32, w: f32, c: u32, t: f32) {
        let mut b = PathBuilder::new();
        b.move_to(x, y);
        b.quad_to(x + w * 0.5, y + 1.6, x + w, y - 0.6);
        let s = Stroke { width: t, line_cap: LineCap::Round, ..Default::default() };
        self.leaf.px.stroke_path(&b.finish().unwrap(), &paint(c, 1.0), &s, Transform::identity(), None);
    }
    fn say(&mut self, pen: Pen, s: &str, x: f32, y: f32, fs: f32, c: u32) {
        text(&mut self.leaf.px, pen, s, x, y, fs, c);
    }
    /// The line at the top of a page.
    fn top(&mut self, l: &Lesson, n: usize) {
        let fs = self.fs * 0.82;
        let a = if l.class > 0 { format!("{}, Class {}", l.subject, l.class) } else { l.subject.clone() };
        let y = self.lead * 0.98;
        let left = self.left;
        self.say(Pen::Body, &a, left, y, fs, INK);
        let p = format!("Page {n}");
        let x = self.w - 24.0 - width(Pen::Body, &p, fs);
        self.say(Pen::Body, &p, x, y, fs, INK);
        let name = if l.from.is_empty() { l.title.clone() } else { l.from.clone() };
        let (from, to) = (left + width(Pen::Body, &a, fs) + 14.0, x - 14.0);
        let mut s = fs;
        while width(Pen::Body, &name, s) > to - from && s > 12.0 {
            s -= 1.0;
        }
        self.say(Pen::Body, &name, (from + to) / 2.0 - width(Pen::Body, &name, s) / 2.0, y, s, BLUE);
        let w = self.w;
        self.rule(0.0, self.lead * 1.25, w, INK, 1.8);
        self.y = self.lead * 2.35;
    }
    fn title(&mut self, s: &str, class: u8, subject: &str) {
        let mut fs = self.fs * 1.75;
        let room = self.room();
        let mut t = wrap(Pen::Head, s, fs, room - 30.0);
        while (t.len() > 2 || t.iter().any(|x| width(Pen::Head, x, fs) > room - 30.0)) && fs > self.fs {
            fs -= 2.0;
            t = wrap(Pen::Head, s, fs, room - 30.0);
        }
        let small = if class > 0 { format!("{subject}, Class {class}") } else { subject.to_string() };
        let cx = self.left + room / 2.0;
        let f2 = self.fs * 0.95;
        self.say(Pen::Body, &small, cx - width(Pen::Body, &small, f2) / 2.0, self.y, f2, INK);
        self.y += fs * 1.15;
        for x in t {
            let w = width(Pen::Head, &x, fs);
            self.say(Pen::Head, &x, cx - w / 2.0, self.y, fs, INK);
            self.rule(cx - w / 2.0 - 8.0, self.y + fs * 0.26, w + 16.0, BLUE, 3.0);
            self.y += fs * 1.25;
        }
        self.y += self.lead * 0.5;
    }
    fn head(&mut self, s: &str) {
        let mut fs = self.fs * 1.12;
        while width(Pen::Head, s, fs) > self.room() {
            fs -= 1.0;
        }
        let (x, y, w) = (self.left, self.y, width(Pen::Head, s, fs));
        self.say(Pen::Head, s, x, y, fs, INK);
        self.rule(x, y + fs * 0.24, w, INK, 2.2);
        self.y += self.lead * 1.3;
    }
    fn lay(&self, t: &Text, w: f32, first: f32) -> Vec<Text> {
        let gap = width(Pen::Body, " ", self.fs);
        let (mut o, mut x): (Vec<Text>, f32) = (vec![vec![]], first);
        for (s, on) in t {
            let k = width(Pen::Body, s, self.fs);
            if x + k > w && !o.last().unwrap().is_empty() {
                o.push(vec![]);
                x = 0.0;
            }
            x += k + gap;
            o.last_mut().unwrap().push((s.clone(), *on));
        }
        o
    }
    fn tall(&self, t: &Text, indent: f32) -> f32 {
        self.lay(t, self.room() - indent, 0.0).len() as f32 * self.lead
    }
    /// A text; the words that matter are in black among the blue.
    fn put(&mut self, t: &Text, indent: f32, first: f32, c: u32) {
        let gap = width(Pen::Body, " ", self.fs);
        for (i, row) in self.lay(t, self.room() - indent, first).into_iter().enumerate() {
            let mut x = self.left + indent + if i == 0 { first } else { 0.0 };
            for (s, on) in row {
                let k = width(Pen::Body, &s, self.fs);
                let (y, fs) = (self.y, self.fs);
                self.say(Pen::Body, &s, x, y, fs, if on { INK } else { c });
                if on {
                    // gone over twice, as one does with a word to learn
                    self.say(Pen::Body, &s, x + 0.9, y, fs, INK);
                }
                self.leaf.words.push(Word { t: s.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase(), at: (x, y - fs * 0.75, x + k, y + fs * 0.18) });
                x += k + gap;
            }
            self.y += self.lead;
        }
    }
    fn bullets(&mut self, items: &[Text]) {
        for t in items {
            let (x, y) = (self.left + 9.0, self.y - self.fs * 0.27);
            let b = PathBuilder::from_circle(x, y, self.fs * 0.12).unwrap();
            self.leaf.px.fill_path(&b, &paint(INK, 1.0), FillRule::Winding, Transform::identity(), None);
            self.put(t, self.fs * 0.85, 0.0, BLUE);
            self.y += self.fs * 0.12;
        }
    }
    fn photo_size(&self, p: &Photo, tall: f32) -> Option<(Pixmap, f32, f32, f32)> {
        let img = p.pixels()?;
        let k = ((self.room() - 8.0).min(700.0) / img.width() as f32).min(tall / img.height() as f32);
        let (w, h) = (img.width() as f32 * k, img.height() as f32 * k);
        Some((img, k, w, h))
    }
    fn photo(&mut self, p: &Photo, tall: f32, name: &str) {
        let Some((img, k, w, h)) = self.photo_size(p, tall) else { return };
        let (x, y) = (self.left + (self.room() - w) / 2.0, self.y - self.fs * 0.7);
        self.leaf.px.fill_rect(Rect::from_xywh(x - 6.0, y - 4.0, w + 12.0, h + 8.0).unwrap(), &paint(0xffffff, 1.0), Transform::identity(), None);
        let q = PixmapPaint { quality: tiny_skia::FilterQuality::Bicubic, ..Default::default() };
        self.leaf.px.draw_pixmap(0, 0, img.as_ref(), &q, Transform::from_row(k, 0.0, 0.0, k, x, y), None);
        self.leaf.photo = Some((x, y, w, h));
        self.leaf.spots.extend(p.spots.iter().map(|s| (s.0.clone(), x + s.1 * w, y + s.2 * h)));
        let f = self.fs * 0.78;
        let cx = self.left + self.room() / 2.0;
        self.say(Pen::Body, name, cx - width(Pen::Body, name, f) / 2.0, y + h + f * 1.25, f, INK);
        let c = p.credit.clone();
        let g = self.fs * 0.46;
        self.say(Pen::Body, &c, cx - width(Pen::Body, &c, g) / 2.0, y + h + f * 1.25 + g * 1.3, g, 0x8a90a0);
        self.y = y + h + f * 1.25 + g * 1.3 + self.lead * 1.25;
    }
    fn formula(&mut self, vis: &str) -> f32 {
        let Some(t) = vis.strip_prefix(['=', '!']) else { return 0.0 };
        let mut ops = vec![];
        let (x, w) = (self.left + 16.0, self.room() - 32.0);
        let plain = !t.lines().any(crate::formula::needed);
        let mut fs = self.fs * 1.12;
        let h = if plain {
            while t.lines().any(|l| width(Pen::Body, l.trim(), fs) > w) && fs > 15.0 {
                fs -= 1.0;
            }
            t.lines().count() as f32 * fs * 1.4 + 18.0
        } else {
            board::draw(vis, x, self.y - self.fs * 0.6, w, &mut ops)
        };
        let y = self.y - self.fs * 0.8;
        if plain {
            for (i, l) in t.lines().enumerate() {
                let l = l.trim();
                let cx = self.left + self.room() / 2.0 - width(Pen::Body, l, fs) / 2.0;
                self.say(Pen::Body, l, cx, y + 6.0 + fs * (1.0 + i as f32 * 1.4), fs, INK);
            }
        } else {
            ops.iter().for_each(|o| { o.paint(&mut self.leaf.px, 1.0); });
        }
        self.y = y + h + self.lead * 1.15;
        h
    }
    /// Question and answer, as in a test paper.
    fn question(&mut self, n: usize, ask: &Text, answer: &[Text], tick: bool) {
        let tag = format!("Q{n}.");
        let gap = width(Pen::Body, "Ans.", self.fs) + 14.0;
        let (x, y, fs) = (self.left, self.y, self.fs);
        self.say(Pen::Body, &tag, x, y, fs, INK);
        self.put(ask, gap, 0.0, INK);
        self.y += self.fs * 0.15;
        let y = self.y;
        self.say(Pen::Body, "Ans.", x, y, fs, INK);
        for t in answer {
            if tick {
                let at = (self.w - 30.0, self.y - fs * 0.3);
                self.leaf.ticks.push(at);
            }
            self.put(t, gap, 0.0, BLUE);
        }
        self.y += self.lead * 0.6;
    }
}

struct Bits {
    points: Vec<(String, Vec<Text>, String, Option<Photo>)>,
    asks: Vec<(Text, Vec<Text>)>,
    remember: Text,
}
fn bits(l: &Lesson) -> Bits {
    let marker = Marker::new(l);
    // every key word is marked, not only a few
    let words = |s: &str| marker.words(s);
    let plain = |s: &str| s.split_whitespace().map(|w| (w.to_string(), false)).collect::<Text>();
    Bits {
        points: l.points.iter().enumerate().map(|(i, p)| (p.key.clone(), leaf::sentences(p.page()).iter().map(|s| words(s)).collect(), p.vis.clone(), pics::of(l, i))).collect(),
        asks: l.quiz.iter().map(|q| {
            let (a, r, w) = q.page();
            let r = if r.ends_with(['.', '?', '!']) { r.to_string() } else { format!("{r}.") };
            (plain(a), std::iter::once(r).chain(leaf::sentences(w)).filter(|s| s.len() > 2).map(|s| words(&s)).collect())
        }).collect(),
        remember: words(&l.remember),
    }
}

/// Pages for a film: one idea on each.
pub fn leaves(l: &Lesson) -> Vec<Leaf> {
    let b = bits(l);
    let new = |a: About| Pad::new(a, leaf::LW, leaf::LH, 34.0);
    let mut v: Vec<Leaf> = vec![];
    if l.points.len() > 1 {
        let mut p = new(About::Cover);
        p.y = 70.0;
        p.title(&l.title, l.class, &l.subject);
        let list = b.points.len() as f32 * p.lead * 1.12 + p.lead * 2.6;
        if let Some(pic) = l.photos.iter().find(|p| p.0 == usize::MAX).map(|p| p.1.clone()).or_else(|| b.points.iter().filter_map(|p| p.3.clone()).find(|p| p.best)).or_else(|| b.points.iter().find_map(|p| p.3.clone())) {
            let tall = p.free() - list - 90.0;
            if tall > 150.0 {
                p.photo(&pic, tall.min(560.0), "");
            }
        }
        p.head("Contents");
        for (i, k) in b.points.iter().enumerate() {
            let t: Text = format!("{}.  {}", i + 1, k.0).split_whitespace().map(|w| (w.to_string(), false)).collect();
            let y = p.y;
            p.put(&t, 6.0, 0.0, BLUE);
            let x = p.leaf.words.last().map_or(0.0, |w| w.at.2);
            p.leaf.ticks.push((x + 26.0, y - 9.0));
            p.y += p.lead * 0.12;
        }
        v.push(p.leaf);
    }
    let asks = |v: &mut Vec<Leaf>| for (i, (a, t)) in b.asks.iter().enumerate() {
        let mut p = new(About::Exam(i));
        p.top(l, v.len() + 1);
        p.head("Important question");
        p.question(i + 1, a, t, true);
        v.push(p.leaf);
    };
    if l.points.len() == 1 {
        asks(&mut v);
    }
    for (i, (key, text, vis, pic)) in b.points.iter().enumerate() {
        let mut p = new(About::Point(i));
        p.top(l, v.len() + 1);
        p.head(&format!("{}. {key}", i + 1));
        let need: f32 = text.iter().map(|t| p.tall(t, p.fs * 0.85) + p.fs * 0.12).sum::<f32>() + if l.points[i].key_line.is_empty() { 0.0 } else { 150.0 };
        p.formula(vis);
        if let Some(f) = pic {
            let tall = (p.free() - need - 80.0).clamp(200.0, 600.0);
            p.photo(f, tall, &format!("Fig: {key}"));
        }
        if pic.is_none() && l.class < 9 && !vis.is_empty() && !drawn(vis) {
            let (x, y, w) = (p.left, p.y - 14.0, p.room());
            let tall = (p.free() - need).clamp(170.0, 300.0);
            let h = leaf::crayons(&mut p.leaf.px, vis, x, y, w, tall);
            p.y += h + 20.0;
        }
        p.bullets(text);
        if !l.points[i].key_line.is_empty() {
            let y = (p.y + 6.0).min(p.h - 128.0);
            let (x, w) = (p.left, p.room());
            p.say(Pen::Head, "Note:", x, y + 34.0, 32.0, 0xb3261e);
            p.leaf.note = Some((x + 86.0, y + 2.0, w - 90.0));
        }
        v.push(p.leaf);
    }
    if l.points.len() > 1 {
        asks(&mut v);
        let mut p = new(About::End(0));
        p.top(l, v.len() + 1);
        p.head("Important points");
        p.right = 56.0;
        let last = p.tall(&b.remember, 4.0) + p.lead * 2.2;
        for (i, (key, text, vis, _)) in b.points.iter().enumerate() {
            let mut t: Text = format!("{key}:").split_whitespace().map(|w| (w.to_string(), true)).collect();
            match vis.strip_prefix(['=', '!']).filter(|f| f.lines().count() == 1 && !f.contains(['∫', '√', '^'])) {
                Some(f) => t.extend(f.split_whitespace().map(|w| (w.to_string(), false))),
                None => t.extend(text.first().cloned().unwrap_or_default().into_iter().map(|w| (w.0, false))),
            }
            // the last page also has the line to remember
            let end = if i + 1 == b.points.len() { last } else { 0.0 };
            if p.tall(&t, 60.0) + 30.0 + end > p.free() {
                let mut q = new(About::End(i));
                q.top(l, v.len() + 2);
                q.head("Important points");
                q.right = 56.0;
                v.push(std::mem::replace(&mut p, q).leaf);
            }
            p.leaf.ticks.push((p.w - 30.0, p.y - 10.0));
            p.bullets(&[t]);
            p.y += p.lead * 0.25;
        }
        p.y += p.lead * 0.6;
        p.head("In one line");
        p.put(&b.remember, 4.0, 0.0, BLUE);
        v.push(p.leaf);
    }
    v
}

/// The same notes as sheets for a PDF, several ideas to a page.
pub fn pages(l: &Lesson) -> Vec<Pixmap> {
    let b = bits(l);
    let new = || Pad::new(About::Cover, W, H, 34.0);
    let mut out: Vec<Pixmap> = vec![];
    let mut p = new();
    p.y = 84.0;
    p.title(&l.title, l.class, &l.subject);
    let turn = |p: &mut Pad, out: &mut Vec<Pixmap>| {
        let mut q = new();
        q.top(l, out.len() + 2);
        out.push(std::mem::replace(p, q).leaf.px);
    };
    for (i, (key, text, vis, pic)) in b.points.iter().enumerate() {
        let note = &l.points[i].key_line;
        let words: f32 = text.iter().map(|t| p.tall(t, 32.0) + 5.0).sum::<f32>() + if note.is_empty() { 0.0 } else { p.lead * 1.1 };
        let eq = if vis.starts_with(['=', '!']) { 130.0 } else { 0.0 };
        // a smaller diagram is better than half an empty page
        let mut size: f32 = 345.0;
        while let Some(h) = pic.as_ref().and_then(|f| p.photo_size(f, size)).map(|s| s.3 + 108.0) {
            if p.lead * 1.3 + words + h + eq <= p.free() {
                break;
            }
            size -= 20.0;
            if size < 215.0 {
                turn(&mut p, &mut out);
                size = 345.0;
                break;
            }
        }
        if pic.is_none() && p.lead * 1.3 + words + eq > p.free() {
            turn(&mut p, &mut out);
        }
        p.head(&format!("{}. {key}", i + 1));
        p.formula(vis);
        if let Some(f) = pic {
            p.photo(f, size, &format!("Fig: {key}"));
        }
        p.bullets(text);
        if !note.is_empty() {
            let mut t: Text = vec![("Note:".into(), true)];
            t.extend(note.split_whitespace().map(|w| (w.to_string(), false)));
            p.put(&t, 32.0, 0.0, 0xb3261e);
        }
        p.y += p.lead * 0.7;
    }
    let mut first = true;
    for (i, (a, t)) in b.asks.iter().enumerate() {
        let need = p.tall(a, 80.0) + t.iter().map(|t| p.tall(t, 80.0)).sum::<f32>() + p.lead * if first { 2.2 } else { 1.0 };
        if need > p.free() {
            turn(&mut p, &mut out);
        }
        if first {
            p.head("Important questions");
            first = false;
        }
        p.question(i + 1, a, t, false);
    }
    if b.points.len() > 1 {
        let items: Vec<Text> = b.points.iter().map(|(k, text, ..)| {
            let mut t: Text = format!("{k}:").split_whitespace().map(|w| (w.to_string(), true)).collect();
            t.extend(text.first().cloned().unwrap_or_default().into_iter().map(|w| (w.0, false)));
            t
        }).collect();
        let need = items.iter().map(|t| p.tall(t, 32.0) + 5.0).sum::<f32>() + p.tall(&b.remember, 0.0) + p.lead * 3.0;
        if need > p.free() {
            turn(&mut p, &mut out);
        }
        p.head("Important points");
        p.bullets(&items);
        p.y += p.lead * 0.4;
        p.put(&b.remember, 0.0, 0.0, 0xb3261e);
    }
    out.push(p.leaf.px);
    out
}
