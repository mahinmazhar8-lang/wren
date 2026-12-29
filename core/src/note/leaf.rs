//! Pages for lesson films: the same handmade notes as in the PDF, written before the lesson starts, one idea to a
//! page with a real picture. Every word knows where it stands, so the pencil can go to it while it is explained.
use super::*;
use crate::pics::{self, Photo};

pub const LW: f32 = 720.0;
pub const LH: f32 = 1280.0;
const M: f32 = 18.0;

pub struct Word {
    /// Small letters, no commas.
    pub t: String,
    pub at: (f32, f32, f32, f32),
}
pub enum About {
    Cover,
    Point(usize),
    Exam(usize),
    /// The important points, from this one on.
    End(usize),
}
pub struct Leaf {
    pub px: Pixmap,
    pub about: About,
    pub words: Vec<Word>,
    /// Parts of the picture, by name.
    pub spots: Vec<(String, f32, f32)>,
    /// Where the picture lies: left, top, width, height.
    pub photo: Option<(f32, f32, f32, f32)>,
    /// Room for what the teacher writes by hand.
    pub note: Option<(f32, f32, f32)>,
    /// Where each answer or line to remember starts: a tick goes there.
    pub ticks: Vec<(f32, f32)>,
}

fn sheet() -> Pixmap {
    let mut p = Pixmap::new(LW as u32, LH as u32).unwrap();
    p.fill(rgb(0xfdfdff, 1.0));
    let mut y = 46.0;
    while y < LH {
        p.fill_rect(Rect::from_xywh(0.0, y, LW, 1.6).unwrap(), &paint(0xd3def5, 1.0), Transform::identity(), None);
        y += 44.0;
    }
    p
}
fn bare(s: &str) -> String {
    s.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()
}
/// Writes a text and remembers where each word went. Returns the height.
fn put(leaf: &mut Leaf, words: Vec<(String, bool)>, x: f32, y: f32, w: f32, first: f32) -> f32 {
    let r = rows(words, w, first);
    write(&mut leaf.px, &r, x, y, first);
    let gap = width(Pen::Body, " ", FS);
    for (i, row) in r.iter().enumerate() {
        let mut at = x + if i == 0 { first } else { 0.0 };
        for (s, _) in row {
            let k = width(Pen::Body, s, FS);
            let line = y + i as f32 * LEAD;
            leaf.words.push(Word { t: bare(s), at: (at, line - 28.0, at + k, line + 7.0) });
            at += k + gap;
        }
    }
    r.len() as f32 * LEAD
}
fn dot(px: &mut Pixmap, x: f32, y: f32) {
    let b = PathBuilder::from_circle(x, y, 7.0).unwrap();
    px.fill_path(&b, &paint(RED, 1.0), FillRule::Winding, Transform::identity(), None);
}
fn middle(px: &mut Pixmap, pen: Pen, s: &str, cx: f32, y: f32, size: f32, c: u32) {
    text(px, pen, s, cx - width(pen, s, size) / 2.0, y, size, c);
}
/// The strip at the top of every page but the first.
fn strip(px: &mut Pixmap, l: &Lesson, n: usize) {
    let s = if l.subject.is_empty() { "Notes" } else { &l.subject };
    text(px, Pen::Head, s, 24.0, 44.0, 28.0, PURPLE);
    let p = format!("Page {n}");
    let w = width(Pen::Body, &p, 28.0) + 28.0;
    framed(px, &round(LW - w - 18.0, 14.0, w, 40.0, [12.0, 9.0, 13.0, 10.0]), (0xffffff, 1.0), 0xe0499b, 2.5);
    text(px, Pen::Body, &p, LW - w - 4.0, 43.0, 28.0, PEN);
    let (a, b) = (24.0 + width(Pen::Head, s, 28.0) + 20.0, LW - w - 36.0);
    let mut fs = 32.0;
    while width(Pen::Head, &l.title, fs) > b - a && fs > 18.0 {
        fs -= 1.0;
    }
    let name = if l.from.is_empty() { &l.title } else { &l.from };
    middle(px, Pen::Head, name, (a + b) / 2.0, 44.0, fs.max(if l.from.is_empty() { 0.0 } else { 28.0 }), 0xc81e1e);
}
/// A real picture, stuck on the page with its name and who made it. Returns the height used.
fn photo(leaf: &mut Leaf, p: &Photo, x: f32, y: f32, w: f32, tall: f32) -> f32 {
    let Some(img) = p.pixels() else { return 0.0 };
    let (iw, ih) = (img.width() as f32, img.height() as f32);
    let k = (w / iw).min(tall / ih);
    let (dw, dh) = (iw * k, ih * k);
    let dx = x + (w - dw) / 2.0;
    framed(&mut leaf.px, &round(dx - 5.0, y - 5.0, dw + 10.0, dh + 10.0, [7.0, 5.0, 8.0, 6.0]), (0xffffff, 1.0), 0x8a94a6, 2.0);
    let q = PixmapPaint { quality: tiny_skia::FilterQuality::Bicubic, ..Default::default() };
    leaf.px.draw_pixmap(0, 0, img.as_ref(), &q, Transform::from_row(k, 0.0, 0.0, k, dx, y), None);
    if !p.credit.is_empty() {
        let mut c = format!("Photo: {}", p.credit);
        while width(Pen::Body, &c, 17.0) > w && c.len() > 12 {
            c.pop();
        }
        middle(&mut leaf.px, Pen::Body, &c, x + w / 2.0, y + dh + 24.0, 17.0, 0x7b8494);
    }
    leaf.photo = Some((dx, y, dw, dh));
    leaf.spots.extend(p.spots.iter().map(|s| (s.0.clone(), dx + s.1 * dw, y + s.2 * dh)));
    dh + 34.0
}
/// Coloured-pencil pictures in a row, for ideas without a photo.
pub(super) fn crayons(px: &mut Pixmap, vis: &str, x: f32, y: f32, w: f32, tall: f32) -> f32 {
    if drawn(vis) {
        let mut ops = vec![];
        let h = board::draw(vis, x, y, w, &mut ops);
        ops.iter().for_each(|o| { o.paint(px, 1.0); });
        return h;
    }
    let (pics, _) = split(vis);
    if pics.is_empty() {
        return 0.0;
    }
    let cell = w / pics.len() as f32;
    let size = (cell * 0.72).min(tall - 74.0).min(230.0);
    for (i, p) in pics.iter().enumerate() {
        let cx = x + cell * (i as f32 + 0.5);
        picture(px, &p.1, p.2, cx, y + size / 2.0, size);
        if i > 0 {
            middle(px, Pen::Head, if p.0 == '>' { "→" } else { "+" }, x + cell * i as f32, y + size / 2.0 + 16.0, 48.0, RED);
        }
        for (j, l) in wrap(Pen::Body, &p.3, 30.0, cell - 8.0).iter().take(2).enumerate() {
            middle(px, Pen::Body, l, cx, y + size + 32.0 + j as f32 * 30.0, 30.0, PURPLE);
        }
    }
    size + 74.0
}
pub(super) fn sentences(t: &str) -> Vec<String> {
    let mut o: Vec<String> = vec![];
    for s in crate::photo::sentences(t) {
        // "e.g." and one-word scraps stay with their neighbour
        match o.last_mut() {
            Some(l) if s.split_whitespace().count() < 3 => {
                l.push(' ');
                l.push_str(s.trim());
            }
            _ => o.push(s.trim().into()),
        }
    }
    o
}
fn new(about: About) -> Leaf {
    Leaf { px: sheet(), about, words: vec![], spots: vec![], photo: None, note: None, ticks: vec![] }
}

fn cover(l: &Lesson, pic: Option<&Photo>) -> Leaf {
    let hi = l.lang.is_hi();
    let mut f = new(About::Cover);
    let sub = if l.subject.is_empty() { "Notes".to_string() } else { format!("{} notes", l.subject) };
    let w = width(Pen::Head, &sub, 32.0) + 48.0;
    framed(&mut f.px, &round(LW / 2.0 - w / 2.0, 26.0, w, 54.0, [22.0, 18.0, 24.0, 20.0]), (0xfff3a6, 1.0), 0xe0499b, 3.0);
    middle(&mut f.px, Pen::Head, &sub, LW / 2.0, 64.0, 32.0, PURPLE);
    let mut fs = 74.0;
    let mut t = wrap(Pen::Head, &l.title, fs, LW - 120.0);
    while (t.len() > 3 || t.iter().any(|s| width(Pen::Head, s, fs) > LW - 110.0)) && fs > 32.0 {
        fs -= 3.0;
        t = wrap(Pen::Head, &l.title, fs, LW - 120.0);
    }
    if t.len() > 1 {
        fs = fs.min(56.0);
    }
    let tw = t.iter().map(|s| width(Pen::Head, s, fs)).fold(0.0, f32::max) + 70.0;
    let th = t.len() as f32 * fs * 1.12 + 32.0;
    let ty = 100.0;
    framed(&mut f.px, &round(LW / 2.0 - tw / 2.0, ty, tw, th, [38.0, 46.0, 34.0, 48.0]), (0xffec5c, 1.0), 0xe0499b, 4.0);
    for (i, s) in t.iter().enumerate() {
        middle(&mut f.px, Pen::Head, s, LW / 2.0, ty + 16.0 + fs * (0.88 + i as f32 * 1.12), fs, 0xc81e1e);
    }
    let mut y = ty + th + 30.0;
    // what the chapter has, below the picture
    let keys: Vec<Vec<String>> = l.points.iter().map(|p| wrap(Pen::Body, &p.key, 38.0, LW - 170.0)).collect();
    let list = 72.0 + keys.iter().map(|k| k.len() as f32 * 44.0 + 6.0).sum::<f32>();
    let room = LH - 40.0 - list - y - 30.0;
    if let Some(p) = pic {
        y += photo(&mut f, p, 40.0, y, LW - 80.0, room.min(560.0)) + 12.0;
    } else {
        y += crayons(&mut f.px, l.points.iter().map(|p| p.vis.as_str()).find(|v| !v.is_empty() && !drawn(v)).unwrap_or(""), 40.0, y + 20.0, LW - 80.0, room.min(330.0)) + 30.0;
    }
    y += ((LH - 40.0 - list - y) * 0.4).clamp(0.0, 90.0);
    framed(&mut f.px, &round(M, y + 26.0, LW - 2.0 * M, list, [26.0, 20.0, 28.0, 18.0]), (0xf1f7ff, 0.9), 0x2a62c9, 4.0);
    label(&mut f.px, if hi { "Aaj kya padhenge" } else { "In this chapter" }, 42.0, y);
    let mut ly = y + 104.0;
    for (i, k) in keys.iter().enumerate() {
        let c = PathBuilder::from_circle(66.0, ly - 12.0, 21.0).unwrap();
        framed(&mut f.px, &c, (0xffd93b, 1.0), 0xc98a00, 2.5);
        middle(&mut f.px, Pen::Head, &(i + 1).to_string(), 66.0, ly - 2.0, 27.0, BLACK);
        f.ticks.push((100.0 + width(Pen::Body, &k[k.len() - 1], 38.0) + 26.0, ly + (k.len() as f32 - 1.0) * 44.0 - 12.0));
        for s in k {
            text(&mut f.px, Pen::Body, s, 100.0, ly, 38.0, PEN);
            ly += 44.0;
        }
        ly += 6.0;
    }
    f
}

fn point(l: &Lesson, marker: &Marker, i: usize, pic: Option<&Photo>, n: usize) -> Leaf {
    let p = &l.points[i];
    let col = BOXES[i % BOXES.len()];
    let mut f = new(About::Point(i));
    strip(&mut f.px, l, n);
    let inner = LW - 2.0 * M - 72.0;
    let bullets: Vec<_> = sentences(p.page()).iter().map(|s| marker.words(s)).collect();
    let text_h: f32 = bullets.iter().map(|b| rows(b.clone(), inner, 0.0).len() as f32 * LEAD + 10.0).sum();
    let eq = p.vis.strip_prefix(['=', '!']).map(str::trim);
    let hand = eq.filter(|t| !t.lines().any(crate::formula::needed)).map(|t| sums(t, inner));
    let eq_h = match (&hand, eq) { (Some(s), _) => s.0.len() as f32 * s.1 * 1.25 + 50.0, (None, Some(_)) => 190.0, _ => 0.0 };
    let note_h = if p.key_line.is_empty() { 0.0 } else { 178.0 };
    let top = 74.0;
    let room = LH - 26.0 - note_h - (top + 100.0) - text_h - eq_h - 40.0;
    // measured first, painted over the box after
    let mut y = top + 100.0;
    let mut art = new(About::Cover);
    let pic_h = match pic {
        Some(p) => photo(&mut art, p, M + 22.0, y - 6.0, LW - 2.0 * M - 44.0, room.clamp(180.0, 520.0)),
        None if eq.is_none() => crayons(&mut art.px, &p.vis, M + 22.0, y + 4.0, LW - 2.0 * M - 44.0, room.clamp(180.0, 330.0)),
        None => 0.0,
    };
    let spare = ((LH - 26.0 - note_h - y - pic_h - text_h - eq_h - 40.0) / 3.0).clamp(0.0, 40.0);
    let h = 100.0 + pic_h + eq_h + text_h + spare + 10.0;
    framed(&mut f.px, &round(M, top + 26.0, LW - 2.0 * M, h - 26.0, [26.0, 20.0, 28.0, 18.0]), (col.1, 0.9), col.0, 4.0);
    let mut head = format!("{}. {}", i + 1, p.key);
    while width(Pen::Head, &head, 34.0) > LW - 130.0 {
        head.pop();
    }
    label(&mut f.px, &head, M + 24.0, top);
    match pic {
        Some(p) => { photo(&mut f, p, M + 22.0, y - 6.0, LW - 2.0 * M - 44.0, room.clamp(180.0, 520.0)); }
        None if eq.is_none() => { crayons(&mut f.px, &p.vis, M + 22.0, y + 4.0, LW - 2.0 * M - 44.0, room.clamp(180.0, 330.0)); }
        None => {}
    }
    y += pic_h + spare;
    if let Some(s) = &hand {
        let sh = s.0.len() as f32 * s.1 * 1.25 + 26.0;
        framed(&mut f.px, &round(M + 20.0, y - 14.0, LW - 2.0 * M - 40.0, sh, [20.0, 26.0, 18.0, 24.0]), (0xe9fbe6, 1.0), 0x2a9a4c, 3.5);
        for (i, t) in s.0.iter().enumerate() {
            middle(&mut f.px, Pen::Head, t, LW / 2.0, y - 2.0 + s.1 * (0.92 + i as f32 * 1.25), s.1, 0x0b6b34);
        }
    } else if eq.is_some() {
        let mut ops = vec![];
        board::draw(&p.vis, M + 40.0, y - 10.0, inner - 20.0, &mut ops);
        ops.iter().for_each(|o| { o.paint(&mut f.px, 1.0); });
    }
    y += eq_h + 24.0;
    for b in bullets {
        dot(&mut f.px, M + 30.0, y - 12.0);
        y += put(&mut f, b, M + 50.0, y, inner, 0.0) + 10.0;
    }
    if note_h > 0.0 {
        let ny = (top + h + 40.0).min(LH - 26.0 - note_h + 30.0);
        // a paper slip, still empty
        framed(&mut f.px, &round(M + 10.0, ny, LW - 2.0 * M - 20.0, 132.0, [10.0, 6.0, 12.0, 7.0]), (0xfff7b8, 1.0), 0xd9b93a, 2.5);
        text(&mut f.px, Pen::Head, if l.lang.is_hi() { "Yaad rakhne ke liye:" } else { "To remember:" }, M + 30.0, ny + 36.0, 26.0, 0x9a7a10);
        f.note = Some((M + 30.0, ny + 48.0, LW - 2.0 * M - 60.0));
    }
    f
}

fn exam(l: &Lesson, marker: &Marker, i: usize, n: usize) -> Leaf {
    let q = &l.quiz[i];
    let hi = l.lang.is_hi();
    let mut f = new(About::Exam(i));
    strip(&mut f.px, l, n);
    let (ask, right, why) = q.page();
    let inner = LW - 2.0 * M - 72.0;
    let qw: Vec<(String, bool)> = format!("Q{}. {ask}", i + 1).split_whitespace().map(|w| (w.to_string(), true)).collect();
    let lines: Vec<_> = std::iter::once(right.to_string()).chain(sentences(why)).filter(|s| !s.is_empty()).map(|s| marker.words(&s)).collect();
    let h = 110.0 + rows(qw.clone(), inner + 20.0, 0.0).len() as f32 * LEAD + 70.0 + lines.iter().map(|b| rows(b.clone(), inner, 0.0).len() as f32 * LEAD + 12.0).sum::<f32>();
    let col = BOXES[(i + 1) % BOXES.len()];
    let top = 84.0;
    framed(&mut f.px, &round(M, top + 26.0, LW - 2.0 * M, h, [26.0, 20.0, 28.0, 18.0]), (col.1, 0.9), col.0, 4.0);
    label(&mut f.px, if hi { "Exam mein aane wala sawaal" } else { "Exam question" }, M + 24.0, top);
    let mut y = top + 112.0;
    y += put(&mut f, qw, M + 28.0, y, inner + 20.0, 0.0) + 20.0;
    framed(&mut f.px, &round(M + 24.0, y - 34.0, 112.0, 46.0, [9.0, 10.0, 8.0, 11.0]), (0xffc1e3, 1.0), 0xe0499b, 2.5);
    text(&mut f.px, Pen::Head, "Answer", M + 36.0, y - 1.0, 28.0, PURPLE);
    y += 50.0;
    for b in lines {
        dot(&mut f.px, M + 30.0, y - 12.0);
        f.ticks.push((LW - M - 34.0, y - 10.0));
        y += put(&mut f, b, M + 50.0, y, inner - 24.0, 0.0) + 12.0;
    }
    f
}

/// The whole chapter as an answer to learn, the line to remember, and the exam tip.
fn end(l: &Lesson, marker: &Marker, n: usize) -> Leaf {
    let hi = l.lang.is_hi();
    let mut f = new(About::End(0));
    strip(&mut f.px, l, n);
    let inner = LW - 2.0 * M - 72.0;
    let mut y = 78.0;
    let mut block = |f: &mut Leaf, head: &str, items: Vec<Vec<(String, bool)>>, col: (u32, u32), tick: bool| {
        let h = 82.0 + items.iter().map(|b| rows(b.clone(), inner - 16.0, 0.0).len() as f32 * LEAD + 8.0).sum::<f32>();
        if y + h + 20.0 > LH - 14.0 {
            return;
        }
        framed(&mut f.px, &round(M, y + 26.0, LW - 2.0 * M, h, [26.0, 20.0, 28.0, 18.0]), (col.1, 0.9), col.0, 4.0);
        label(&mut f.px, head, M + 24.0, y);
        let mut ly = y + 108.0;
        for b in items {
            dot(&mut f.px, M + 30.0, ly - 12.0);
            if tick {
                f.ticks.push((LW - M - 32.0, ly - 10.0));
            }
            ly += put(f, b, M + 50.0, ly, inner - 16.0, 0.0) + 8.0;
        }
        y += h + 40.0;
    };
    let short: Vec<Vec<(String, bool)>> = l.points.iter().map(|p| {
        let s = sentences(p.page()).into_iter().next().unwrap_or_default();
        marker.words(&if s.to_lowercase().contains(&p.key.to_lowercase()) { s } else { format!("{}: {s}", p.key) })
    }).collect();
    let one = |s: &str| vec![marker.words(s)];
    if !l.remember.is_empty() {
        block(&mut f, if hi { "Yaad rakho" } else { "Remember" }, one(&l.remember), BOXES[2], false);
    }
    block(&mut f, if hi { "Answer aise likho" } else { "Write it like this" }, short, BOXES[1], true);
    if !l.tip.0.is_empty() {
        block(&mut f, "Exam tip", one(&l.tip.0), BOXES[0], false);
    }
    f
}

pub fn leaves(l: &Lesson) -> Vec<Leaf> {
    if l.notebook() {
        return senior::leaves(l);
    }
    let marker = Marker::new(l);
    let pic = |i: usize| pics::of(l, i);
    let first = l.photos.iter().find(|p| p.0 == usize::MAX).map(|p| p.1.clone()).or_else(|| (0..l.points.len()).find_map(|i| pic(i).filter(|p| p.best))).or_else(|| (0..l.points.len()).find_map(pic));
    let mut v = vec![];
    // one question: straight to it
    if l.points.len() > 1 {
        v.push(cover(l, first.as_ref()));
    } else {
        v.push(exam(l, &marker, 0, 1));
    }
    for i in 0..l.points.len() {
        let n = v.len() + 1;
        v.push(point(l, &marker, i, pic(i).as_ref(), n));
    }
    let n = v.len() + 1;
    if l.points.len() == 1 {
        return v;
    }
    v.push(end(l, &marker, n));
    for i in 0..l.quiz.len().min(3) {
        let n = v.len() + 1;
        v.push(exam(l, &marker, i, n));
    }
    v
}
