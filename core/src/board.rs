//! The whiteboard: handwriting, stick drawings, charts and a little teacher, drawn stroke by stroke.
//!
//! A drawing is described in a few words, so a lesson file or a small model can write one:
//!   sun "sunlight" > leaf ^ "leaf"      pictures joined by an arrow; ^ happy, ! scared, ~ sad face
//!   a + b                               side by side
//!   blob:#f6c177 ^ "nucleus"            a round character in a colour
//!   =E = mc²                            a line of maths, large
//!   pie:3/4  count:3+2:apple  plot:x^2-4  shape:triangle:3,4,5  *STAMP*
use crate::{maths, video::Track};
use std::{cell::RefCell, collections::HashMap, io::Read, sync::OnceLock};
use tiny_skia::{Color, FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, PixmapPaint, Rect, Stroke, Transform};

pub const W: u32 = 720;
pub const H: u32 = 1280;
pub const INK: u32 = 0x22302d;
pub const TEAL: u32 = 0x0f6f63;
pub const RED: u32 = 0xc8402f;
pub const PAPER: u32 = 0xfcfdfb;
const SOFT: u32 = 0x5f6f6b;
/// Marker colours behind the drawings.
const TINTS: [u32; 6] = [0xffd97a, 0x9bdcc8, 0xf7b2a6, 0xaed3f5, 0xd3c1f2, 0xc6e39a];

pub fn rgb(c: u32, a: f32) -> Color {
    Color::from_rgba8((c >> 16) as u8, (c >> 8) as u8, c as u8, (a * 255.0) as u8)
}
fn paint(c: u32, a: f32) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(rgb(c, a));
    p.anti_alias = true;
    p
}

// ---------- line drawings ----------

struct Icon {
    name: &'static str,
    tags: Vec<&'static str>,
    strokes: Vec<Vec<(f32, f32)>>,
}
fn icons() -> &'static HashMap<&'static str, Icon> {
    static I: OnceLock<HashMap<&'static str, Icon>> = OnceLock::new();
    I.get_or_init(|| {
        let mut b = vec![];
        let _ = flate2::read::ZlibDecoder::new(&include_bytes!("../assets/icons.bin")[..]).read_to_end(&mut b);
        let b: &'static [u8] = b.leak();
        let mut m = HashMap::new();
        let mut i = 2;
        while i + 2 < b.len() {
            let n = u16::from_le_bytes([b[i], b[i + 1]]) as usize;
            let t = std::str::from_utf8(&b[i + 2..i + 2 + n]).unwrap_or("|");
            i += 2 + n;
            let k = b[i] as usize;
            i += 1;
            let mut strokes = vec![];
            for _ in 0..k {
                let c = b[i] as usize;
                strokes.push(b[i + 1..i + 1 + c * 2].chunks(2).map(|p| (p[0] as f32 / 240.0, p[1] as f32 / 240.0)).collect());
                i += 1 + c * 2;
            }
            let (name, tags) = t.split_once('|').unwrap_or((t, ""));
            m.insert(name, Icon { name, tags: tags.split(',').filter(|t| !t.is_empty()).collect(), strokes });
        }
        m
    })
}
pub fn has_icon(n: &str) -> bool {
    icons().contains_key(n)
}

/// Pictures for the things a sentence mentions.
pub fn suggest(text: &str, title: &str) -> String {
    const PLAIN: &[(&str, &str)] = &[
        ("king", "crown"), ("queen", "crown"), ("emperor", "crown"), ("president", "building"), ("government", "building"), ("country", "flag"), ("nation", "flag"), ("capital", "building"), ("city", "buildings"), ("town", "home"), ("people", "users"), ("person", "user"), ("man", "man"), ("woman", "woman"), ("child", "user"),
        ("children", "users"), ("war", "swords"), ("army", "shield"), ("soldiers", "shield"), ("battle", "swords"), ("earth", "world"), ("world", "world"), ("planet", "planet"), ("ocean", "ripple"), ("sea", "ripple"), ("river", "ripple"), ("water", "droplets"), ("rain", "cloud-rain"), ("ice", "snowflake"), ("snow", "snowflake"),
        ("fire", "flame"), ("heat", "flame"), ("hot", "flame"), ("cold", "snowflake"), ("light", "bulb"), ("energy", "bolt"), ("electricity", "bolt"), ("money", "coins"), ("trade", "coins"), ("gold", "coin"), ("rich", "coins"), ("food", "apple"), ("eat", "burger"), ("animal", "paw"), ("animals", "paw"), ("bird", "feather"), ("birds", "feather"),
        ("tree", "tree"), ("trees", "trees"), ("forest", "trees"), ("plant", "plant"), ("plants", "plant"), ("mountain", "mountain"), ("mountains", "mountain"), ("lava", "volcano"), ("volcano", "volcano"), ("volcanoes", "volcano"), ("blood", "droplet:red"), ("heart", "heart"), ("brain", "brain"), ("body", "man"), ("disease", "virus"), ("sick", "virus"),
        ("medicine", "pill"), ("doctor", "stethoscope"), ("hospital", "building-hospital"), ("music", "music"), ("song", "music"), ("songs", "music"), ("book", "book"), ("books", "books"), ("wrote", "pencil"), ("written", "pencil"), ("writer", "pencil"), ("language", "message"), ("speak", "message"), ("computer", "device-laptop"), ("internet", "world-www"),
        ("telephone", "phone"), ("ship", "ship"), ("ships", "ship"), ("boat", "sailboat"), ("aircraft", "plane"), ("airplane", "plane"), ("train", "train"), ("car", "car"), ("cars", "car"), ("star", "star"), ("stars", "stars"), ("sun", "sun"), ("moon", "moon"), ("space", "rocket"), ("science", "flask"), ("scientist", "microscope"), ("scientists", "microscope"),
        ("chemical", "flask"), ("acid", "flask"), ("atom", "atom"), ("atoms", "atom"), ("born", "baby-carriage"), ("died", "candle"), ("death", "candle"), ("church", "building-church"), ("god", "pray"), ("religion", "pray"), ("law", "gavel"), ("laws", "gavel"), ("court", "gavel"), ("school", "school"), ("university", "school"), ("art", "palette"), ("artist", "palette"),
        ("painting", "palette"), ("game", "dice"), ("games", "dice"), ("sport", "ball-football"), ("football", "ball-football"), ("cricket", "cricket"), ("team", "users"), ("gas", "cloud"), ("gases", "cloud"), ("air", "wind"), ("wind", "wind"), ("ground", "shovel"), ("soil", "seedling"), ("rock", "diamond"), ("rocks", "diamond"), ("metal", "weight"), ("tool", "tool"), ("tools", "tool"),
        ("machine", "settings"), ("factory", "building-factory"), ("temple", "building-pavilion"), ("century", "hourglass"), ("years", "calendar"), ("year", "calendar"), ("million", "chart-bar"), ("largest", "arrow-up"), ("number", "calculator"), ("numbers", "calculator"), ("ash", "cloud-storm"), ("crater", "volcano"), ("mammal", "dog"), ("mammals", "dog"), ("dinosaur", "dragon"), ("dinosaurs", "dragon"), ("film", "movie"), ("movies", "movie"),
        ("wheat", "wheat"), ("farming", "tractor"), ("farmers", "tractor"), ("invented", "bulb"), ("discovered", "telescope"), ("travel", "map"), ("map", "map"), ("time", "clock"), ("bone", "bone"), ("bones", "bone"), ("eye", "eye"), ("eyes", "eye"), ("lungs", "lungs"), ("skin", "man"), ("cell", "circles"), ("cells", "circles"), ("dna", "dna"), ("genes", "dna"), ("bacteria", "bug"), ("virus", "virus"), ("insects", "bug"), ("insect", "bug"), ("weapon", "bomb"), ("bomb", "bomb"),
    ];
    let mut out: Vec<(String, String)> = vec![];
    for w in text.split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 2) {
        let l = w.to_lowercase();
        let one = l.strip_suffix('s').unwrap_or(&l);
        let hit = PLAIN.iter().find(|p| p.0 == l).map(|p| p.1.to_string()).or_else(|| (l.len() > 3 && has_icon(&l)).then(|| l.clone())).or_else(|| (one.len() > 3 && has_icon(one)).then(|| one.to_string()));
        if let Some(i) = hit.filter(|i| has_icon(i.split(':').next().unwrap()) && !["even", "with", "focus", "label", "affiliate", "code", "send", "line", "point", "activity", "details", "world-www", "power", "social", "group", "note", "square", "circle", "category", "movie", "fall", "run", "status", "section"].contains(&i.as_str())) {
            if !out.iter().any(|o| o.0 == i) {
                out.push((i, l));
            }
        }
        if out.len() == 3 {
            break;
        }
    }
    if out.is_empty() {
        // tags are looser, so only ask for one
        for w in text.split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 4) {
            let l = w.to_lowercase();
            if let Some(i) = icons().values().filter(|i| i.tags.contains(&l.as_str())).min_by_key(|i| (i.name.len(), i.name)) {
                out.push((i.name.into(), l));
                break;
            }
        }
    }
    if out.is_empty() {
        let t: String = title.chars().take(16).collect();
        return format!("blob:#9bdcc8 ^ \"{t}\"");
    }
    out.iter().map(|(i, w)| format!("{i} \"{w}\"")).collect::<Vec<_>>().join(" + ")
}

// ---------- handwriting ----------

struct Fonts {
    hand: ttf_parser::Face<'static>,
    signs: ttf_parser::Face<'static>,
}
fn fonts() -> &'static Fonts {
    static F: OnceLock<Fonts> = OnceLock::new();
    F.get_or_init(|| Fonts {
        hand: ttf_parser::Face::parse(include_bytes!("../assets/note.ttf"), 0).expect("font"),
        signs: ttf_parser::Face::parse(include_bytes!("../assets/symbols.ttf"), 0).expect("font"),
    })
}
struct Pen(PathBuilder);
impl ttf_parser::OutlineBuilder for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x, -y)
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x, -y)
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.0.quad_to(a, -b, x, -y)
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        self.0.cubic_to(a, -b, c, -d, x, -y)
    }
    fn close(&mut self) {
        self.0.close()
    }
}
/// The pen of the notes writes a little large for its size.
const HAND: f32 = 0.9;
type Glyph = (Option<Path>, f32);
thread_local!(static GLYPHS: RefCell<HashMap<char, Glyph>> = RefCell::new(HashMap::new()));
/// Outline at size 1, and how far to move on.
fn glyph<T>(c: char, f: impl FnOnce(&Glyph) -> T) -> T {
    GLYPHS.with(|g| {
        let mut g = g.borrow_mut();
        let e = g.entry(c).or_insert_with(|| {
            let fs = fonts();
            // small numbers above and below the line are made from the pen's own
            let (d, shrink, drop) = crate::note::small(c).map_or((match c { '’' | '‘' => '\'', '“' | '”' => '"', _ => c }, 1.0, 0.0), |(d, y)| (d, 0.62, y * HAND));
            let (face, id, k) = match fs.hand.glyph_index(d) {
                Some(i) => (&fs.hand, i, HAND * shrink),
                None => match fs.signs.glyph_index(c) {
                    Some(i) => (&fs.signs, i, 0.70),
                    None => return (None, if c == ' ' { 0.25 } else { 0.0 }),
                },
            };
            let s = k / face.units_per_em() as f32;
            let mut p = Pen(PathBuilder::new());
            face.outline_glyph(id, &mut p);
            (p.0.finish().and_then(|p| p.transform(Transform::from_scale(s, s).post_translate(0.0, drop))), face.glyph_hor_advance(id).unwrap_or(0) as f32 * s)
        });
        f(e)
    })
}
/// Can every letter of this be written with the fonts in the app?
pub fn writable(s: &str) -> bool {
    let bad = s.chars().filter(|c| c.is_alphabetic() && fonts().hand.glyph_index(*c).is_none() && fonts().signs.glyph_index(*c).is_none()).count();
    bad * 20 < s.chars().count().max(1)
}
pub fn width(s: &str, size: f32) -> f32 {
    s.chars().map(|c| glyph(c, |g| g.1)).sum::<f32>() * size
}
pub fn wrap(s: &str, size: f32, w: f32) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut cur = String::new();
    for word in s.split_whitespace() {
        let next = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
        if !cur.is_empty() && width(&next, size) > w {
            out.push(std::mem::replace(&mut cur, word.to_string()));
        } else {
            cur = next;
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}
fn letters(px: &mut Pixmap, s: &str, x: f32, y: f32, size: f32, c: u32, count: usize) -> f32 {
    let p = paint(c, 1.0);
    let mut x = x;
    for ch in s.chars().take(count) {
        x += glyph(ch, |g| {
            if let Some(path) = &g.0 {
                px.fill_path(path, &p, FillRule::Winding, Transform::from_row(size, 0.0, 0.0, size, x, y), None);
            }
            g.1 * size
        });
    }
    x
}

// ---------- things to draw ----------

#[derive(Clone, Debug)]
pub enum Op {
    Line { pts: Vec<(f32, f32)>, c: u32, w: f32, fill: Option<(u32, f32)> },
    Text { s: String, x: f32, y: f32, size: f32, c: u32 },
    /// Soft marker spot behind a drawing.
    Spot { x: f32, y: f32, r: f32, c: u32 },
    /// Highlighter bar.
    Bar { x: f32, y: f32, w: f32, h: f32, c: u32 },
}
impl Op {
    pub(crate) fn weight(&self) -> f32 {
        match self {
            Op::Line { pts, .. } => 14.0 + length(pts),
            Op::Text { s, size, .. } => 10.0 + s.chars().count() as f32 * size * 0.55,
            Op::Spot { .. } => 30.0,
            Op::Bar { .. } => 60.0,
        }
    }
    /// Draws the first `t` (0 to 1) of it and returns where the pen is.
    pub fn paint(&self, px: &mut Pixmap, t: f32) -> Option<(f32, f32)> {
        match self {
            Op::Line { pts, c, w, fill } => {
                let total = length(pts);
                let mut left = total * t;
                let mut b = PathBuilder::new();
                let mut at = pts[0];
                b.move_to(at.0, at.1);
                for p in pts.windows(2) {
                    let d = dist(p[0], p[1]);
                    if d <= left {
                        b.line_to(p[1].0, p[1].1);
                        left -= d;
                        at = p[1];
                    } else {
                        let k = left / d.max(0.001);
                        at = (p[0].0 + (p[1].0 - p[0].0) * k, p[0].1 + (p[1].1 - p[0].1) * k);
                        b.line_to(at.0, at.1);
                        break;
                    }
                }
                if let Some(path) = b.finish() {
                    if let (Some((f, a)), true) = (fill, t >= 1.0) {
                        px.fill_path(&path, &paint(*f, *a), FillRule::Winding, Transform::identity(), None);
                    }
                    let s = Stroke { width: *w, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
                    px.stroke_path(&path, &paint(*c, 1.0), &s, Transform::identity(), None);
                }
                Some(at)
            }
            Op::Text { s, x, y, size, c } => {
                let n = (s.chars().count() as f32 * t).ceil() as usize;
                let e = letters(px, s, *x, *y, *size, *c, n);
                Some((e, *y - size * 0.15))
            }
            Op::Spot { x, y, r, c } => {
                if let Some(p) = PathBuilder::from_circle(*x, *y, r * ease(t)) {
                    px.fill_path(&p, &paint(*c, 0.42), FillRule::Winding, Transform::identity(), None);
                }
                None
            }
            Op::Bar { x, y, w, h, c } => {
                if let Some(r) = Rect::from_xywh(*x, *y, (w * t).max(1.0), *h) {
                    px.fill_rect(r, &paint(*c, 0.45), Transform::identity(), None);
                }
                None
            }
        }
    }
    /// left, top, right, bottom
    pub(crate) fn bounds(&self) -> (f32, f32, f32, f32) {
        match self {
            Op::Line { pts, .. } => pts.iter().fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |r, p| (r.0.min(p.0), r.1.min(p.1), r.2.max(p.0), r.3.max(p.1))),
            Op::Text { s, x, y, size, .. } => (*x, y - size * 0.62, x + width(s, *size), y + size * 0.12),
            Op::Spot { x, y, r, .. } => (x - r, y - r, x + r, y + r),
            Op::Bar { x, y, w, h, .. } => (*x, *y, x + w, y + h),
        }
    }
    pub(crate) fn shift(&mut self, dx: f32, dy: f32) {
        match self {
            Op::Line { pts, .. } => pts.iter_mut().for_each(|p| {
                p.0 += dx;
                p.1 += dy
            }),
            Op::Text { x, y, .. } | Op::Spot { x, y, .. } | Op::Bar { x, y, .. } => {
                *x += dx;
                *y += dy
            }
        }
    }
}
fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}
fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}
fn length(p: &[(f32, f32)]) -> f32 {
    p.windows(2).map(|w| dist(w[0], w[1])).sum()
}
/// Lines drawn by hand are never quite straight.
fn wobble(pts: &[(f32, f32)], amount: f32, seed: u32) -> Vec<(f32, f32)> {
    let mut out = vec![];
    let mut s = seed.wrapping_mul(2654435761) | 1;
    let mut rnd = || {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        (s % 1000) as f32 / 500.0 - 1.0
    };
    for w in pts.windows(2) {
        let n = (dist(w[0], w[1]) / 22.0).ceil().max(1.0) as usize;
        for i in 0..n {
            let k = i as f32 / n as f32;
            let j = if i == 0 { 0.4 } else { 1.0 };
            out.push((w[0].0 + (w[1].0 - w[0].0) * k + rnd() * amount * j, w[0].1 + (w[1].1 - w[0].1) * k + rnd() * amount * j));
        }
    }
    if let Some(l) = pts.last() {
        out.push(*l);
    }
    out
}
fn line(pts: &[(f32, f32)], c: u32, w: f32) -> Op {
    Op::Line { pts: wobble(pts, w * 0.22, (pts[0].0 * 7.0 + pts[0].1 * 13.0) as u32), c, w, fill: None }
}
fn oval(x: f32, y: f32, rx: f32, ry: f32) -> Vec<(f32, f32)> {
    (0..=40).map(|i| {
        let a = i as f32 / 40.0 * std::f32::consts::TAU - 1.3;
        let k = 1.0 + (a * 3.0).sin() * 0.018;
        (x + a.cos() * rx * k, y + a.sin() * ry * k)
    }).collect()
}
pub fn centred(s: &str, cx: f32, y: f32, size: f32, c: u32) -> Op {
    Op::Text { s: s.into(), x: cx - width(s, size) / 2.0, y, size, c }
}
/// Two eyes and a mouth.
fn face(mood: char, x: f32, y: f32, r: f32, o: &mut Vec<Op>) {
    let w = (r * 0.09).max(2.5);
    let e = r * 0.32;
    for s in [-1.0, 1.0] {
        let big = if mood == '!' { 0.17 } else { 0.07 };
        let p = oval(x + s * e, y - r * 0.12, r * big, r * big * 1.2);
        o.push(Op::Line { pts: p, c: INK, w: w * 0.7, fill: Some(if mood == '!' { (0xffffff, 1.0) } else { (INK, 1.0) }) });
        if mood == '!' {
            o.push(Op::Line { pts: oval(x + s * e, y - r * 0.12, r * 0.05, r * 0.05), c: INK, w: w * 0.7, fill: Some((INK, 1.0)) });
        }
    }
    match mood {
        '!' => o.push(Op::Line { pts: oval(x, y + r * 0.4, r * 0.16, r * 0.22), c: INK, w: w * 0.8, fill: Some((INK, 1.0)) }),
        m => {
            let k = if m == '~' { -1.0 } else { 1.0 };
            o.push(Op::Line { pts: (0..=12).map(|i| { let t = i as f32 / 6.0 - 1.0; (x + t * r * 0.36, y + r * 0.36 + k * (1.0 - t * t) * r * 0.2 - k * r * 0.08) }).collect(), c: INK, w, fill: None });
        }
    }
}
fn person(x: f32, y: f32, h: f32, o: &mut Vec<Op>) {
    let r = h * 0.17;
    let w = (h * 0.026).max(3.0);
    let top = y - h / 2.0 + r;
    o.push(Op::Line { pts: oval(x, top, r, r), c: INK, w, fill: Some((0xffffff, 1.0)) });
    face('^', x, top, r, o);
    let (neck, hip) = (top + r, y + h * 0.18);
    o.push(line(&[(x, neck), (x, hip)], INK, w));
    o.push(line(&[(x - h * 0.2, neck + h * 0.2), (x, neck + h * 0.07), (x + h * 0.22, neck + h * 0.02)], INK, w));
    o.push(line(&[(x - h * 0.15, y + h / 2.0), (x, hip), (x + h * 0.15, y + h / 2.0)], INK, w));
}
fn tint(name: &str) -> u32 {
    TINTS[name.bytes().map(|b| b as usize).sum::<usize>() % TINTS.len()]
}
fn colour(c: &str) -> Option<u32> {
    match c {
        "red" => Some(RED),
        c => c.strip_prefix('#').and_then(|h| if h.len() == 3 { u32::from_str_radix(&h.chars().flat_map(|c| [c, c]).collect::<String>(), 16).ok() } else { u32::from_str_radix(h, 16).ok() }),
    }
}

/// One picture centred at (x, y) in a box `size` high.
pub(crate) fn item(name: &str, mood: Option<char>, x: f32, y: f32, size: f32, o: &mut Vec<Op>) {
    let (base, arg) = name.split_once(':').unwrap_or((name, ""));
    let r = size / 2.0;
    match base {
        "person" => return person(x, y, size * 1.1, o),
        "pie" => {
            let (n, d) = arg.split_once('/').and_then(|(a, b)| Some((a.parse::<u32>().ok()?, b.parse::<u32>().ok()?.clamp(1, 16)))).unwrap_or((1, 2));
            let at = |k: f32, r: f32| {
                let a = k / d as f32 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                (x + a.cos() * r, y + a.sin() * r)
            };
            for k in 0..d.min(n) {
                let mut p = vec![(x, y)];
                p.extend((0..=8).map(|j| at(k as f32 + j as f32 / 8.0, r)));
                p.push((x, y));
                o.push(Op::Line { pts: p, c: INK, w: 3.5, fill: Some((0xffb84d, 0.85)) });
            }
            o.push(Op::Line { pts: (0..=48).map(|j| at(j as f32 / 48.0 * d as f32, r)).collect(), c: INK, w: 4.0, fill: None });
            for k in n..d {
                o.push(line(&[(x, y), at(k as f32, r)], INK, 3.0));
            }
            return;
        }
        "blob" => {
            let c = colour(arg).unwrap_or(0x9bdcc8);
            o.push(Op::Line { pts: oval(x, y, r * 1.05, r * 0.86), c: INK, w: 4.0, fill: Some((c, 0.85)) });
            face(mood.unwrap_or('^'), x, y, r * 0.86, o);
            return;
        }
        _ => {}
    }
    let Some(i) = icons().get(base) else {
        // unknown word: a little character
        o.push(Op::Line { pts: oval(x, y, r * 1.05, r * 0.86), c: INK, w: 4.0, fill: Some((tint(base), 0.8)) });
        face(mood.unwrap_or('^'), x, y, r * 0.86, o);
        return;
    };
    let c = colour(arg);
    o.push(Op::Spot { x, y: y + size * 0.03, r: r * 0.98, c: c.unwrap_or(tint(base)) });
    let k = size * 0.98;
    let mut s = i.strokes.clone();
    s.sort_by(|a, b| b.len().cmp(&a.len()));
    for p in s {
        let pts: Vec<(f32, f32)> = p.iter().map(|q| (x - k / 2.0 + q.0 * k, y - k / 2.0 + q.1 * k)).collect();
        o.push(Op::Line { pts, c: if arg == "red" { RED } else { INK }, w: (size * 0.036).max(3.5), fill: None });
    }
    if let Some(m) = mood {
        // a small face tag beside the drawing
        let (fx, fy, fr) = (x + r * 0.82, y - r * 0.72, r * 0.34);
        o.push(Op::Line { pts: oval(fx, fy, fr, fr), c: INK, w: 2.6, fill: Some((match m { '^' => 0xffe27a, '!' => 0xffb0a3, _ => 0xb9d5ee }, 1.0)) });
        face(m, fx, fy, fr, o);
    }
}
fn arrow(x0: f32, x1: f32, y: f32, o: &mut Vec<Op>) {
    let pts: Vec<(f32, f32)> = (0..=14).map(|i| { let t = i as f32 / 14.0; (x0 + (x1 - x0) * t, y - (t * std::f32::consts::PI).sin() * 9.0) }).collect();
    o.push(Op::Line { pts, c: RED, w: 4.0, fill: None });
    o.push(Op::Line { pts: vec![(x1 - 13.0, y - 14.0), (x1, y), (x1 - 13.0, y + 9.0)], c: RED, w: 4.0, fill: None });
}

/// Splits `sun "sunlight" > leaf ^ "leaf"` into its items, minding the quotes.
pub(crate) fn items(v: &str) -> Vec<(char, String, Option<char>, String)> {
    let mut out: Vec<(char, String, Option<char>, String)> = vec![];
    let mut sep = ' ';
    let mut cur = String::new();
    let mut quoted = false;
    let mut push = |sep: char, cur: &mut String| {
        let t = std::mem::take(cur);
        let (a, label) = match t.split_once('"') {
            Some((a, b)) => (a.to_string(), b.trim_end().trim_end_matches('"').to_string()),
            None => (t.clone(), String::new()),
        };
        let mut w = a.split_whitespace();
        let Some(name) = w.next() else { return };
        out.push((sep, name.to_string(), w.next().and_then(|m| m.chars().next()).filter(|c| "^!~".contains(*c)), label));
    };
    let c: Vec<char> = v.chars().collect();
    for i in 0..c.len() {
        if c[i] == '"' {
            quoted = !quoted;
        }
        if !quoted && (c[i] == '>' || c[i] == '+') && i > 0 && c[i - 1] == ' ' && c.get(i + 1).is_none_or(|x| *x == ' ') {
            push(sep, &mut cur);
            sep = c[i];
        } else {
            cur.push(c[i]);
        }
    }
    push(sep, &mut cur);
    out
}

/// Draws a description into a strip that starts at (x, y) and is `w` wide. Returns the height used.
pub fn draw(vis: &str, x: f32, y: f32, w: f32, o: &mut Vec<Op>) -> f32 {
    let vis = vis.trim();
    if let Some(t) = vis.strip_prefix('•') {
        // key words, written while the teacher explains
        let l = wrap(t.trim(), 54.0, w - 44.0);
        o.push(Op::Line { pts: (0..=10).map(|i| { let a = i as f32 / 10.0 * std::f32::consts::TAU; (x + 14.0 + a.cos() * 8.0, y + 26.0 + a.sin() * 8.0) }).collect(), c: RED, w: 5.0, fill: Some((RED, 1.0)) });
        for (i, s) in l.iter().enumerate() {
            o.push(Op::Text { s: s.clone(), x: x + 40.0, y: y + 45.0 + i as f32 * 52.0, size: 54.0, c: INK });
        }
        let end = y + 58.0 + (l.len() as f32 - 1.0) * 52.0;
        o.push(line(&[(x + 40.0, end), (x + 40.0 + width(l.last().map_or("", |s| s), 54.0), end - 3.0)], RED, 4.0));
        return end - y + 14.0;
    }
    if let Some(t) = vis.strip_prefix('=') {
        return equation(t.trim(), x, y, w, 62.0, INK, o);
    }
    if let Some(t) = vis.strip_prefix('!') {
        // the answer, boxed
        let mut inner = vec![];
        let h = equation(t.trim(), x + 26.0, y + 20.0, w - 52.0, 70.0, TEAL, &mut inner) + 40.0;
        o.extend(inner);
        o.push(Op::Line { pts: wobble(&[(x + 4.0, y + 8.0), (x + w - 4.0, y + 4.0), (x + w - 6.0, y + h), (x + 6.0, y + h + 2.0), (x + 4.0, y + 8.0)], 1.6, 5), c: RED, w: 5.0, fill: None });
        return h + 10.0;
    }
    if let Some(t) = vis.strip_prefix("region:") {
        return region(t, x, y, w, o).unwrap_or(0.0);
    }
    if let Some(t) = vis.strip_prefix("figure:") {
        return in_a_sphere(t == "cone", x, y, w, o);
    }
    if let Some(t) = vis.strip_prefix("count:") {
        return counting(t, x, y, w, o);
    }
    if let Some(t) = vis.strip_prefix("plot:") {
        return plot(t, x, y, w, o);
    }
    if let Some(t) = vis.strip_prefix("shape:") {
        return shape(t, x, y, w, o);
    }
    // a stamp may stand between the pictures
    let (mut v, mut stamp) = (vis.to_string(), None);
    if let Some(a) = v.find('*') {
        if let Some(b) = v[a + 1..].find('*') {
            stamp = Some(v[a + 1..a + 1 + b].to_string());
            v = format!("{} {}", &v[..a], &v[a + b + 2..]);
        }
    }
    // "> =text" at the end is a line of its own
    let mut tail = None;
    if let Some(i) = v.find("> =").or(v.find("+ =")) {
        tail = Some(v[i + 3..].trim().to_string());
        v.truncate(i);
    }
    let it = items(&v);
    if it.is_empty() {
        return 0.0;
    }
    let n = it.len() as f32;
    let size = (w / (n * 1.42)).min(if n < 2.0 { 250.0 } else if n < 3.0 { 214.0 } else { 160.0 }).max(74.0);
    let gap = (w - n * size) / n;
    let cy = y + size / 2.0 + if stamp.is_some() { 58.0 } else { 10.0 };
    let mut low = 0f32;
    for (i, (sep, name, mood, label)) in it.iter().enumerate() {
        let cx = x + (size + gap) * (i as f32 + 0.5);
        if i > 0 {
            let (a, b) = (cx - size / 2.0 - gap + 8.0, cx - size / 2.0 - 8.0);
            if *sep == '>' {
                arrow(a, b.max(a + 26.0), cy, o);
            }
        }
        item(name, *mood, cx, cy, size, o);
        if !label.is_empty() {
            let mut fs = 38.0;
            let room = size + gap - 10.0;
            let mut l = wrap(label, fs, room);
            while (l.len() > 2 || l.iter().any(|s| width(s, fs) > room)) && fs > 24.0 {
                fs -= 2.0;
                l = wrap(label, fs, room);
            }
            for (j, s) in l.iter().enumerate() {
                o.push(centred(s, cx, cy + size / 2.0 + 34.0 + j as f32 * fs * 0.92, fs, SOFT));
                low = low.max(34.0 + j as f32 * fs * 0.92);
            }
        }
    }
    let mut h = cy - y + size / 2.0 + low + 14.0;
    if let Some(s) = stamp {
        let fs = 52.0;
        let sw = width(&s, fs);
        let (sx, sy) = ((x + w * 0.62 - sw / 2.0).min(x + w - sw - 20.0), y + 44.0);
        o.push(Op::Text { s, x: sx, y: sy, size: fs, c: RED });
        o.push(Op::Line { pts: vec![(sx - 14.0, sy - 40.0), (sx + sw + 14.0, sy - 46.0), (sx + sw + 16.0, sy + 14.0), (sx - 12.0, sy + 18.0), (sx - 14.0, sy - 40.0)], c: RED, w: 4.5, fill: None });
    }
    if let Some(t) = tail {
        h += equation(&t, x, y + h, w, 46.0, RED, o);
    }
    h
}

fn equation(t: &str, x: f32, y: f32, w: f32, max: f32, c: u32, o: &mut Vec<Op>) -> f32 {
    if t.contains('\n') {
        return t.lines().fold(0.0, |h, l| h + equation(l, x, y + h, w, max * 0.86, c, o));
    }
    if crate::formula::needed(t) {
        return crate::formula::write(t, x + 6.0, y, w - 8.0, max * 0.9, c, o);
    }
    let mut fs = max;
    // shrink a little before breaking the line
    while width(t, fs) > w && fs > max * 0.66 {
        fs -= 2.0;
    }
    let mut lines = vec![];
    for part in if width(t, fs) > w { t.split("   ").flat_map(|p| p.split(",  ")).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect::<Vec<_>>() } else { vec![t.to_string()] } {
        lines.extend(wrap(&part, fs, w));
    }
    while lines.iter().any(|l| width(l, fs) > w) && fs > 20.0 {
        fs -= 2.0;
    }
    for (i, l) in lines.iter().enumerate() {
        o.push(Op::Text { s: l.clone(), x: x + 6.0, y: y + fs * 0.85 + i as f32 * fs * 1.05, size: fs, c });
    }
    lines.len() as f32 * fs * 1.05 + 14.0
}

/// The graph of a linear programme: "a,b,c;…|x,y,label;…" are the lines ax + by = c and the corners.
fn region(t: &str, x: f32, y: f32, w: f32, o: &mut Vec<Op>) -> Option<f32> {
    let list = |s: &str| -> Vec<Vec<f32>> { s.split(';').map(|p| p.split(',').filter_map(|v| v.parse().ok()).collect()).collect() };
    let (l, c) = t.split_once('|')?;
    let (l, mut c) = (list(l), list(c));
    c.retain(|p| p.len() == 2);
    let cuts = l.iter().filter(|p| p.len() == 3).flat_map(|p| [p[2] / p[0], p[2] / p[1]]).filter(|v| v.is_finite());
    let most = cuts.chain(c.iter().flatten().copied()).fold(1.0f32, f32::max) * 1.14;
    let size = 330.0f32.min(w * 0.6);
    let (ox, oy) = (x + (w - size) / 2.0, y + size + 14.0);
    let at = |a: f32, b: f32| (ox + a / most * size, oy - b / most * size);
    // the corners in order round their middle
    let n = c.len() as f32;
    let (mx, my) = (c.iter().map(|p| p[0]).sum::<f32>() / n, c.iter().map(|p| p[1]).sum::<f32>() / n);
    c.sort_by(|a, b| (a[1] - my).atan2(a[0] - mx).total_cmp(&(b[1] - my).atan2(b[0] - mx)));
    arrow(ox - 14.0, ox + size + 16.0, oy, o);
    o.push(Op::Line { pts: vec![(ox, oy + 12.0), (ox, oy - size - 10.0)], c: RED, w: 4.0, fill: None });
    o.push(Op::Line { pts: vec![(ox - 9.0, oy - size + 3.0), (ox, oy - size - 10.0), (ox + 9.0, oy - size + 3.0)], c: RED, w: 4.0, fill: None });
    o.push(Op::Text { s: "x".into(), x: ox + size + 22.0, y: oy + 12.0, size: 34.0, c: INK });
    o.push(Op::Text { s: "y".into(), x: ox - 30.0, y: oy - size + 6.0, size: 34.0, c: INK });
    for (k, p) in l.iter().filter(|p| p.len() == 3).enumerate() {
        let (a, b) = if p[2] == 0.0 { ((0.0, 0.0), if p[0].abs() > p[1].abs() { (-p[1] / p[0] * most, most) } else { (most, -p[0] / p[1] * most) }) } else { ((p[2] / p[0], 0.0), (0.0, p[2] / p[1])) };
        if [a.0, a.1, b.0, b.1].iter().all(|v| v.is_finite() && *v >= -0.01) {
            o.push(Op::Line { pts: wobble(&[at(a.0, a.1), at(b.0, b.1)], 1.0, k as u32 + 3), c: if k % 2 == 0 { TEAL } else { 0x2a62c9 }, w: 4.0, fill: None });
        }
    }
    let mut p: Vec<(f32, f32)> = c.iter().map(|p| at(p[0], p[1])).collect();
    p.push(p[0]);
    o.push(Op::Line { pts: p, c: 0xe0a100, w: 3.0, fill: Some((0xffd97a, 0.75)) });
    for p in &c {
        let (a, b) = at(p[0], p[1]);
        o.push(Op::Line { pts: (0..=8).map(|i| { let t = i as f32 / 8.0 * std::f32::consts::TAU; (a + t.cos() * 6.0, b + t.sin() * 6.0) }).collect(), c: RED, w: 4.0, fill: Some((RED, 1.0)) });
        let whole = p.iter().all(|v| (v - v.round()).abs() < 1e-4);
        if whole {
            let below = p[1] == 0.0;
            let s = format!("({}, {})", p[0].round(), p[1].round());
            let tw = width(&s, 30.0);
            o.push(Op::Text { x: if below { a - tw / 2.0 } else if p[0] == 0.0 { a - tw - 12.0 } else { a + 12.0 }, y: if below { b + 34.0 } else { b - 6.0 }, s, size: 30.0, c: INK });
        }
    }
    Some(size + 58.0)
}
/// A cone or a cylinder inside a sphere, cut through the middle, with its lengths named.
fn in_a_sphere(cone: bool, x: f32, y: f32, w: f32, o: &mut Vec<Op>) -> f32 {
    let r = 150.0;
    let (cx, cy) = (x + w / 2.0, y + r + 12.0);
    let ring = |cx: f32, cy: f32, a: f32, b: f32| -> Vec<(f32, f32)> { (0..=36).map(|i| { let t = i as f32 / 36.0 * std::f32::consts::TAU; (cx + a * t.cos(), cy + b * t.sin()) }).collect() };
    o.push(Op::Line { pts: ring(cx, cy, r, r), c: INK, w: 4.5, fill: Some((0xaed3f5, 0.35)) });
    let mut names = vec![];
    let mut name = |s: &str, x: f32, y: f32| names.push(Op::Text { s: s.into(), x, y, size: 38.0, c: RED });
    let l = |a: (f32, f32), b: (f32, f32), c: u32| Op::Line { pts: vec![a, b], c, w: 4.0, fill: None };
    if cone {
        // height 4R/3: the base is R/3 below the centre
        let (d, b) = (r / 3.0, r * (8f32 / 9.0).sqrt());
        name("R", cx + b * 0.42, cy - 2.0);
        name("r", cx - b * 0.55, cy + d + 38.0);
        name("h", cx - 30.0, cy - 40.0);
        o.push(Op::Line { pts: vec![(cx, cy - r), (cx + b, cy + d), (cx - b, cy + d), (cx, cy - r)], c: TEAL, w: 5.0, fill: Some((0xffd97a, 0.55)) });
        o.push(Op::Line { pts: ring(cx, cy + d, b, 16.0), c: TEAL, w: 3.0, fill: None });
        o.push(l((cx, cy - r), (cx, cy + d), INK));
        o.push(l((cx, cy), (cx + b, cy + d), RED));
    } else {
        let (d, b) = (r / 3f32.sqrt(), r * (2f32 / 3.0).sqrt());
        name("R", cx + b * 0.3, cy + d * 0.2);
        name("r", cx - b * 0.55, cy + d + 42.0);
        name("h", cx - 30.0, cy - 30.0);
        o.push(Op::Line { pts: vec![(cx - b, cy - d), (cx + b, cy - d), (cx + b, cy + d), (cx - b, cy + d), (cx - b, cy - d)], c: TEAL, w: 5.0, fill: Some((0xffd97a, 0.55)) });
        o.push(l((cx, cy - d), (cx, cy + d), INK));
        o.push(l((cx, cy), (cx + b, cy + d), RED));
    }
    o.push(Op::Line { pts: ring(cx, cy, 5.0, 5.0), c: RED, w: 4.0, fill: Some((RED, 1.0)) });
    o.extend(names);
    r * 2.0 + 30.0
}

/// 3+2, 5-2 or 3*4 with real things to count.
fn counting(t: &str, x: f32, y: f32, w: f32, o: &mut Vec<Op>) -> f32 {
    let (sum, what) = t.split_once(':').unwrap_or((t, "apple"));
    let Some(i) = sum.find(['+', '-', '*']) else { return 0.0 };
    let (Ok(a), Ok(b)) = (sum[..i].parse::<usize>(), sum[i + 1..].parse::<usize>()) else { return 0.0 };
    let op = sum.as_bytes()[i] as char;
    let small = |x: f32, y: f32, s: f32, o: &mut Vec<Op>| {
        let mut v = vec![];
        item(what, None, x, y, s, &mut v);
        o.extend(v);
    };
    let total = match op { '+' => a + b, '-' => a, _ => a * b };
    let per = if op == '*' { b.max(1) } else { 8.min(total.max(1)) };
    let s = (w / (per as f32 + if op == '*' { 1.0 } else { 0.6 })).min(72.0);
    let mut row = 0;
    if op == '*' {
        for g in 0..a.min(12) {
            for j in 0..b {
                small(x + s * (j as f32 + 0.9), y + s * (g as f32 + 0.6), s * 0.86, o);
            }
        }
        row = a.min(12);
    } else {
        for k in 0..total {
            let (cx, cy) = (x + s * ((k % per) as f32 + 0.7), y + s * ((k / per) as f32 + 0.6));
            small(cx, cy, s * 0.86, o);
            row = k / per + 1;
        }
        for k in 0..total {
            let (cx, cy) = (x + s * ((k % per) as f32 + 0.7), y + s * ((k / per) as f32 + 0.6));
            if op == '-' && k >= a - b.min(a) {
                o.push(line(&[(cx - s * 0.36, cy - s * 0.36), (cx + s * 0.36, cy + s * 0.36)], RED, 6.0));
                o.push(line(&[(cx + s * 0.36, cy - s * 0.36), (cx - s * 0.36, cy + s * 0.36)], RED, 6.0));
            }
            if op == '+' && k + 1 == a && b > 0 {
                o.push(line(&[(cx + s * 0.5, cy - s * 0.4), (cx + s * 0.5, cy + s * 0.4)], TEAL, 4.0));
            }
        }
    }
    let r = match op { '+' => a + b, '-' => a - b.min(a), _ => a * b };
    let h = row as f32 * s + 12.0;
    h + equation(&format!("{a} {} {b} = {r}", match op { '+' => '+', '-' => '−', _ => '×' }), x, y + h, w, 58.0, TEAL, o)
}

fn plot(t: &str, x: f32, y: f32, w: f32, o: &mut Vec<Op>) -> f32 {
    let (t, label) = t.split_once('"').map_or((t, ""), |(a, b)| (a.trim(), b.trim_end_matches('"')));
    let (f, pts) = t.split_once(':').unwrap_or((t, ""));
    let Some(e) = maths::read(f).map(|t| t.e()) else { return 0.0 };
    let pts: Vec<(f64, f64)> = pts.split(';').filter_map(|p| p.split_once(',')).filter_map(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).collect();
    let (mut lo, mut hi) = (-4.0f64, 4.0f64);
    if !pts.is_empty() {
        let (a, b) = (pts.iter().map(|p| p.0).fold(f64::MAX, f64::min), pts.iter().map(|p| p.0).fold(f64::MIN, f64::max));
        let pad = ((b - a) * 0.6).max(2.0);
        (lo, hi) = (a - pad, b + pad);
    }
    let h = 250.0f32;
    let v: Vec<(f64, f64)> = (0..=90).map(|i| lo + (hi - lo) * i as f64 / 90.0).map(|a| (a, e.at('x', a))).filter(|p| p.1.is_finite()).collect();
    if v.len() < 5 {
        return 0.0;
    }
    let mut ys: Vec<f64> = v.iter().map(|p| p.1).collect();
    ys.sort_by(f64::total_cmp);
    let (mut a, mut b) = (ys[ys.len() / 12].min(0.0), ys[ys.len() - 1 - ys.len() / 6].max(0.0));
    for p in &pts {
        a = a.min(p.1);
        b = b.max(p.1);
    }
    let pad = ((b - a) * 0.12).max(0.5);
    (a, b) = (a - pad, b + pad);
    let pw = w.min(520.0);
    let x = x + (w - pw) / 2.0;
    let sx = |p: f64| x + ((p - lo) / (hi - lo)) as f32 * pw;
    let sy = |p: f64| y + 8.0 + h - ((p - a) / (b - a)) as f32 * h;
    o.push(line(&[(x, sy(0.0)), (x + pw, sy(0.0))], SOFT, 3.0));
    if lo < 0.0 && hi > 0.0 {
        o.push(line(&[(sx(0.0), y + 8.0 + h), (sx(0.0), y + 8.0)], SOFT, 3.0));
    }
    let mut run: Vec<(f32, f32)> = vec![];
    for p in v.iter().map(|p| (sx(p.0), sy(p.1))).chain([(0.0, -1e9)]) {
        if p.1 >= y && p.1 <= y + h + 16.0 {
            run.push(p);
        } else if run.len() > 1 {
            o.push(Op::Line { pts: std::mem::take(&mut run), c: TEAL, w: 6.0, fill: None });
        } else {
            run.clear();
        }
    }
    for p in pts.iter().take(4) {
        let (cx, cy) = (sx(p.0), sy(p.1));
        o.push(Op::Line { pts: oval(cx, cy, 8.0, 8.0), c: RED, w: 3.0, fill: Some((RED, 1.0)) });
        let s = if p.1 == 0.0 { maths::num((p.0 * 100.0).round() / 100.0) } else { format!("({}, {})", maths::num((p.0 * 100.0).round() / 100.0), maths::num((p.1 * 100.0).round() / 100.0)) };
        o.push(Op::Text { x: (cx + 12.0).min(x + pw - width(&s, 36.0)), s, y: cy + 36.0, size: 36.0, c: RED });
    }
    if !label.is_empty() {
        o.push(centred(label, x + pw / 2.0, y + h + 48.0, 38.0, SOFT));
        return h + 64.0;
    }
    h + 40.0
}

fn shape(t: &str, x: f32, y: f32, w: f32, o: &mut Vec<Op>) -> f32 {
    let (k, l) = t.split_once(':').unwrap_or((t, ""));
    let l: Vec<&str> = l.split(',').map(str::trim).collect();
    let g = |i: usize| l.get(i).copied().unwrap_or("");
    let cx = x + w / 2.0;
    let fs = 42.0;
    match k {
        "circle" => {
            let r = 105.0;
            o.push(Op::Line { pts: oval(cx, y + r + 8.0, r, r), c: INK, w: 5.0, fill: Some((0xaed3f5, 0.4)) });
            o.push(line(&[(cx, y + r + 8.0), (cx + r, y + r + 8.0)], RED, 4.5));
            o.push(centred(g(0), cx + r / 2.0, y + r - 4.0, fs, RED));
            2.0 * r + 30.0
        }
        "rectangle" => {
            let same = g(0) == g(1);
            let (a, b) = if same { (190.0, 190.0) } else { (320.0, 170.0) };
            let (l0, t0) = (cx - a / 2.0, y + 10.0);
            o.push(Op::Line { pts: wobble(&[(l0, t0), (l0 + a, t0), (l0 + a, t0 + b), (l0, t0 + b), (l0, t0)], 1.2, 3), c: INK, w: 5.0, fill: Some((0xc6e39a, 0.4)) });
            o.push(centred(g(0), cx, t0 + b + 40.0, fs, RED));
            o.push(Op::Text { s: g(1).into(), x: l0 + a + 14.0, y: t0 + b / 2.0 + 12.0, size: fs, c: RED });
            b + 64.0
        }
        _ => {
            let (a, b) = (290.0, 190.0);
            let (l0, t0) = (cx - a / 2.0, y + 10.0);
            o.push(Op::Line { pts: wobble(&[(l0, t0 + b), (l0 + a, t0 + b), (l0 + a, t0), (l0, t0 + b)], 1.2, 9), c: INK, w: 5.0, fill: Some((0xffd97a, 0.4)) });
            o.push(line(&[(l0 + a - 26.0, t0 + b), (l0 + a - 26.0, t0 + b - 26.0), (l0 + a, t0 + b - 26.0)], INK, 3.0));
            o.push(centred(g(0), cx, t0 + b + 40.0, fs, RED));
            let s = g(1);
            o.push(Op::Text { s: s.into(), x: (l0 + a + 14.0).min(x + w - width(s, fs)), y: t0 + b / 2.0 + 12.0, size: fs, c: RED });
            let s = g(2);
            o.push(Op::Text { s: s.into(), x: (cx - 50.0 - width(s, fs)).max(x), y: t0 + b / 2.0 - 10.0, size: fs, c: RED });
            b + 64.0
        }
    }
}

// ---------- the moving board ----------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Host {
    Wren,
    Caveman,
}
/// One thing the teacher says, and what goes on the board meanwhile.
#[derive(Clone, Debug, Default)]
pub struct Beat {
    pub say: String,
    pub head: String,
    pub vis: String,
    /// Laugh after this line.
    pub joke: bool,
    /// Seconds to wait afterwards, so the viewer can think.
    pub pause: f32,
    /// More is said about this straight away.
    pub follows: bool,
}

struct Timed {
    op: Op,
    from: f32,
    to: f32,
}
struct Page {
    from: f32,
    ops: Vec<Timed>,
}
pub struct Film {
    host: Host,
    beats: Vec<(Beat, f32, f32)>, // start, end of speech
    pages: Vec<Page>,
    pub seconds: f32,
    /// Loudness of the voice, 50 values a second.
    mouth: Vec<f32>,
    /// A worked question has a sheet of paper instead of a board.
    lecture: Option<crate::lecture::Lecture>,
}
impl Film {
    pub fn on_paper(l: crate::lecture::Lecture) -> Film {
        Film { host: Host::Wren, beats: vec![], pages: vec![], seconds: l.seconds(), mouth: vec![], lecture: Some(l) }
    }
}

const LEFT: f32 = 44.0;
const TOP: f32 = 196.0;
const FLOOR: f32 = 1010.0;

/// Lays the lesson out on as many boards as it needs. `spans` says when each line is spoken.
pub fn film(title: &str, note: &str, beats: Vec<Beat>, spans: &[(f32, f32)], seconds: f32, host: Host, mouth: Vec<f32>) -> Film {
    let wide = W as f32 - 2.0 * LEFT;
    let head = |o: &mut Vec<Op>| {
        let mut fs = 74.0;
        let mut l = wrap(title, fs, wide);
        while l.len() > 1 && fs > 46.0 {
            fs -= 4.0;
            l = wrap(title, fs, wide);
        }
        l.truncate(2);
        for (i, s) in l.iter().enumerate() {
            o.push(Op::Text { s: s.clone(), x: LEFT, y: 86.0 + i as f32 * fs * 0.86, size: fs, c: INK });
        }
        let y = 104.0 + (l.len() as f32 - 1.0) * fs * 0.86;
        let long = l.iter().map(|s| width(s, fs)).fold(0.0, f32::max);
        o.push(line(&[(LEFT, y), (LEFT + long.min(wide), y - 4.0)], TEAL, 5.0));
        if !note.is_empty() {
            o.push(Op::Text { s: note.into(), x: LEFT, y: y + 38.0, size: 38.0, c: RED });
        }
    };
    let mut pages: Vec<Page> = vec![];
    let mut y = TOP;
    let mut first = vec![];
    head(&mut first);
    let total: f32 = first.iter().map(Op::weight).sum();
    let open = spans.first().map_or(2.0, |s| (s.1 - s.0) * 0.95);
    let mut at = 0.15;
    let timed: Vec<Timed> = first.clone().into_iter().map(|op| {
        let d = op.weight() / total * open;
        at += d;
        Timed { op, from: at - d, to: at }
    }).collect();
    pages.push(Page { from: 0.0, ops: timed });
    for (b, s) in beats.iter().zip(spans) {
        if b.vis.is_empty() && b.head.is_empty() {
            continue;
        }
        let mut o = vec![];
        let mut h = 0.0;
        if !b.head.is_empty() {
            let l = wrap(&b.head, 50.0, wide);
            for (i, t) in l.iter().take(3).enumerate() {
                o.push(Op::Text { s: t.clone(), x: LEFT, y: 40.0 + i as f32 * 48.0, size: 50.0, c: TEAL });
            }
            h = l.len().min(3) as f32 * 48.0 + 14.0;
        }
        h += draw(&b.vis, LEFT, h, wide, &mut o) + 22.0;
        // the words that go with a drawing stay on its board
        let room = if b.vis.starts_with('•') { FLOOR + 6.0 } else { FLOOR - if b.follows { 130.0 } else { 0.0 } };
        if y + h > room && y > TOP {
            let mut again = vec![];
            head(&mut again);
            pages.push(Page { from: s.0, ops: again.into_iter().map(|op| Timed { op, from: s.0 - 1.0, to: s.0 - 0.9 }).collect() });
            y = TOP;
        }
        o.iter_mut().for_each(|p| p.shift(0.0, y));
        y += h;
        let total: f32 = o.iter().map(Op::weight).sum::<f32>().max(1.0);
        // the pencil keeps moving for as long as the voice explains
        let span = ((s.1 - s.0) * 0.95).max(0.6);
        let mut at = s.0 + 0.08;
        let p = pages.last_mut().unwrap();
        for op in o {
            let d = op.weight() / total * span;
            p.ops.push(Timed { op, from: at, to: at + d });
            at += d;
        }
    }
    Film { host, beats: beats.into_iter().zip(spans).map(|(b, s)| (b, s.0, s.1)).collect(), pages, seconds, mouth, lecture: None }
}

/// Draws frames in order. Finished strokes are kept, so each frame only pays for what moves.
pub struct Painter<'a> {
    film: &'a Film,
    page: usize,
    base: Pixmap,
    done: usize,
    frame: Pixmap,
    caption: (usize, usize),
    words: Pixmap,
    /// The teacher as last drawn, and when. It moves twelve times a second, like hand-drawn cartoons do.
    host: Pixmap,
    host_at: i32,
    slate: crate::lecture::Slate,
}
const STRIP: u32 = 236;
/// The corner the teacher stands in.
const CORNER: (u32, u32, f32) = (360, 280, H as f32 - 280.0);

impl<'a> Painter<'a> {
    pub fn new(film: &'a Film) -> Painter<'a> {
        let mut base = Pixmap::new(W, H).unwrap();
        base.fill(rgb(PAPER, 1.0));
        Painter { film, page: 0, frame: base.clone(), base, done: 0, caption: (usize::MAX, 0), words: Pixmap::new(W, STRIP).unwrap(), host: Pixmap::new(CORNER.0, CORNER.1).unwrap(), host_at: -1, slate: Default::default() }
    }
    pub fn frame(&mut self, t: f32) -> &Pixmap {
        let f = self.film;
        if let Some(l) = &f.lecture {
            return self.slate.frame(l, t);
        }
        while self.page + 1 < f.pages.len() && f.pages[self.page + 1].from <= t {
            self.page += 1;
            self.done = 0;
            self.base.fill(rgb(PAPER, 1.0));
        }
        let ops = &f.pages[self.page].ops;
        while self.done < ops.len() && ops[self.done].to <= t {
            ops[self.done].op.paint(&mut self.base, 1.0);
            self.done += 1;
        }
        self.frame.data_mut().copy_from_slice(self.base.data());
        let mut pen = None;
        if let Some(o) = ops.get(self.done).filter(|o| o.from <= t) {
            pen = o.op.paint(&mut self.frame, ((t - o.from) / (o.to - o.from).max(0.001)).clamp(0.02, 1.0));
        }
        // a fresh page slides in
        if self.page > 0 && t - f.pages[self.page].from < 0.25 {
            let k = 1.0 - (t - f.pages[self.page].from) / 0.25;
            if let Some(r) = Rect::from_xywh(0.0, 0.0, W as f32 * k, FLOOR) {
                self.frame.fill_rect(r, &paint(0xe3eeea, 1.0), Transform::identity(), None);
            }
        }
        if let Some((x, y)) = pen {
            pencil(&mut self.frame, x, y);
        }
        self.speech(t);
        let step = (t * 12.0 + 0.01) as i32;
        if self.host_at != step {
            self.host_at = step;
            let t = step as f32 / 12.0;
            // the loudest moment of the step, so quick syllables still open the mouth
            let k = (t * 50.0) as usize;
            let loud = (k..k + 4).filter_map(|i| f.mouth.get(i)).copied().fold(0.0, f32::max);
            let laugh = f.beats.iter().any(|b| b.0.joke && t > b.2 && t < b.2 + 1.3);
            self.host.fill(Color::TRANSPARENT);
            host(&mut self.host, f.host, t, loud, laugh);
        }
        self.frame.draw_pixmap(0, CORNER.2 as i32, self.host.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        // how far along we are
        if let Some(r) = Rect::from_xywh(0.0, H as f32 - 8.0, W as f32 * (t / f.seconds).clamp(0.001, 1.0), 8.0) {
            self.frame.fill_rect(r, &paint(TEAL, 1.0), Transform::identity(), None);
        }
        &self.frame
    }
    /// The line being spoken, with the current word marked.
    fn speech(&mut self, t: f32) {
        let f = self.film;
        let Some((i, (b, s, e))) = f.beats.iter().enumerate().rev().find(|(_, b)| b.1 <= t) else { return };
        let all: Vec<&str> = b.say.split_whitespace().collect();
        let long: usize = all.iter().map(|w| w.chars().count() + 1).sum();
        let mut left = ((t - s) / (e - s).max(0.1)).clamp(0.0, 1.0) * long as f32;
        let mut now = 0;
        for (k, w) in all.iter().enumerate() {
            now = k;
            left -= w.chars().count() as f32 + 1.0;
            if left < 0.0 {
                break;
            }
        }
        if self.caption != (i, now) {
            self.caption = (i, now);
            self.words.fill(Color::TRANSPARENT);
            // show about two lines at a time, the ones around the current word
            let (fs, w) = (45.0, W as f32 - 200.0 - 30.0);
            let mut lines: Vec<Vec<usize>> = vec![vec![]];
            let mut x = 0.0;
            for (k, wd) in all.iter().enumerate() {
                let ww = width(wd, fs) + fs * 0.26;
                if x + ww > w && !lines.last().unwrap().is_empty() {
                    lines.push(vec![]);
                    x = 0.0;
                }
                x += ww;
                lines.last_mut().unwrap().push(k);
            }
            let on = lines.iter().position(|l| l.contains(&now)).unwrap_or(0);
            let from = on / 3 * 3;
            let shown = &lines[from..(from + 3).min(lines.len())];
            let top = (STRIP as f32 - shown.len() as f32 * fs * 1.04) / 2.0;
            for (r, l) in shown.iter().enumerate() {
                let y = top + fs * 0.8 + r as f32 * fs * 1.04;
                let mut x = 200.0;
                for k in l {
                    let ww = width(all[*k], fs);
                    if *k == now {
                        if let Some(r) = Rect::from_xywh(x - 5.0, y - fs * 0.72, ww + 10.0, fs * 0.98) {
                            self.words.fill_rect(r, &paint(0xffd97a, 0.75), Transform::identity(), None);
                        }
                    }
                    letters(&mut self.words, all[*k], x, y, fs, if *k <= now { INK } else { 0x93a19d }, 99);
                    x += ww + fs * 0.26;
                }
            }
        }
        self.frame.draw_pixmap(0, (H - STRIP - 14) as i32, self.words.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }
}

fn pencil(px: &mut Pixmap, x: f32, y: f32) {
    let at = |a: f32, b: f32| (x + a * 0.8 + b * 0.6, y - a * 0.75 + b * 0.62);
    let poly = |p: &[(f32, f32)]| {
        let mut b = PathBuilder::new();
        b.move_to(p[0].0, p[0].1);
        p[1..].iter().for_each(|q| b.line_to(q.0, q.1));
        b.close();
        b.finish()
    };
    for (p, c) in [(vec![at(16.0, -7.0), at(70.0, -7.0), at(70.0, 7.0), at(16.0, 7.0)], 0xf2a93b), (vec![at(0.0, 0.0), at(16.0, -7.0), at(16.0, 7.0)], 0xf3d9b1), (vec![at(0.0, 0.0), at(6.0, -2.6), at(6.0, 2.6)], INK), (vec![at(70.0, -7.0), at(80.0, -7.0), at(80.0, 7.0), at(70.0, 7.0)], 0xe58b86)] {
        if let Some(p) = poly(&p) {
            px.fill_path(&p, &paint(c, 1.0), FillRule::Winding, Transform::identity(), None);
        }
    }
}

/// The teacher in the corner. The mouth follows the voice.
fn host(px: &mut Pixmap, who: Host, t: f32, loud: f32, laugh: bool) {
    let bob = if laugh { (t * 22.0).sin() * 7.0 } else { (t * 2.6).sin() * 3.0 - loud * 5.0 };
    let (x, y) = (104.0, 1146.0 - CORNER.2 + bob);
    let blink = (t % 3.7) < 0.13 || laugh;
    let mut o: Vec<Op> = vec![];
    let l = |p: Vec<(f32, f32)>, c: u32, w: f32| Op::Line { pts: p, c, w, fill: None };
    let f = |p: Vec<(f32, f32)>, c: u32, w: f32, fc: u32| Op::Line { pts: p, c, w, fill: Some((fc, 1.0)) };
    let eye = |x: f32, y: f32, r: f32| if blink { l(vec![(x - r, y), (x, y - r * 0.7), (x + r, y)], INK, 4.0) } else { f(oval(x, y, r * 0.75, r), INK, 1.5, INK) };
    let wave = (t * 5.0).sin() * (6.0 + loud * 14.0);
    match who {
        Host::Caveman => {
            // club, body in a spotted skin, wild hair, beard
            o.push(l(vec![(x + 58.0, y + 46.0), (x + 74.0, y - 4.0 - wave)], INK, 9.0));
            o.push(f(oval(x + 80.0, y - 34.0 - wave, 15.0, 30.0), INK, 4.0, 0xa9743f));
            o.push(f(vec![(x - 38.0, y + 40.0), (x + 38.0, y + 34.0), (x + 50.0, y + 104.0), (x - 50.0, y + 104.0), (x - 38.0, y + 40.0)], INK, 4.5, 0xe9a34a));
            for (a, b) in [(-20.0, 62.0), (16.0, 70.0), (-4.0, 88.0), (30.0, 90.0)] {
                o.push(f(oval(x + a, y + b, 6.0, 5.0), INK, 1.0, 0x5b3a1c));
            }
            o.push(l(vec![(x + 38.0, y + 48.0), (x + 60.0, y + 44.0)], INK, 5.0));
            o.push(l(vec![(x - 38.0, y + 50.0), (x - 64.0, y + 66.0 + wave * 0.4)], INK, 5.0));
            let spikes: Vec<(f32, f32)> = (0..=22).map(|i| { let a = i as f32 / 22.0 * 4.4 + 2.45; let r = if i % 2 == 0 { 64.0 } else { 50.0 }; (x + a.cos() * r, y - 8.0 + a.sin() * r) }).collect();
            o.push(f(spikes, INK, 4.0, 0x4a2f1b));
            o.push(f(oval(x, y, 43.0, 42.0), INK, 4.5, 0xf6cfa6));
            let beard: Vec<(f32, f32)> = (0..=16).map(|i| { let a = i as f32 / 16.0 * std::f32::consts::PI; let r = if i % 2 == 0 { 50.0 } else { 41.0 }; (x + a.cos() * r, y + 8.0 + a.sin() * r) }).collect();
            o.push(f(beard, INK, 3.5, 0x4a2f1b));
            o.push(l(vec![(x - 27.0, y - 20.0 - loud * 5.0), (x + 27.0, y - 20.0 - loud * 5.0)], 0x4a2f1b, 9.0));
            o.push(eye(x - 14.0, y - 6.0, 6.0));
            o.push(eye(x + 14.0, y - 6.0, 6.0));
            o.push(f(oval(x, y + 5.0, 7.0, 5.0), INK, 2.5, 0xeab487));
            let m = 3.0 + if laugh { 13.0 } else { loud * 15.0 };
            o.push(f(oval(x, y + 23.0, 14.0, m), INK, 2.5, 0x8d2f2a));
        }
        Host::Wren => {
            // the app's own bird, with glasses
            o.push(l(vec![(x - 12.0, y + 62.0), (x - 14.0, y + 94.0), (x - 26.0, y + 98.0)], INK, 4.5));
            o.push(l(vec![(x + 14.0, y + 62.0), (x + 14.0, y + 94.0), (x + 2.0, y + 98.0)], INK, 4.5));
            o.push(f(vec![(x - 44.0, y + 10.0), (x - 78.0, y - 44.0 - wave * 0.4), (x - 58.0, y - 48.0 - wave * 0.4), (x - 30.0, y - 14.0)], INK, 4.5, 0x0b5a50));
            o.push(f(oval(x, y + 10.0, 56.0, 58.0), INK, 5.0, 0x2fa391));
            o.push(f(oval(x + 10.0, y + 30.0, 32.0, 33.0), 0xe9f7f2, 1.0, 0xe9f7f2));
            let w = wave * 1.1;
            o.push(f(vec![(x - 40.0, y + 8.0), (x - 62.0 - w * 0.4, y + 44.0 - w), (x - 44.0, y + 54.0 - w * 0.4), (x - 18.0, y + 34.0), (x - 40.0, y + 8.0)], INK, 4.5, 0x187a6c));
            for s in [0.0, 36.0] {
                o.push(f(oval(x + 2.0 + s, y - 14.0, 17.0, 17.0), INK, 3.5, 0xffffff));
            }
            o.push(eye(x + 6.0, y - 13.0, 6.5));
            o.push(eye(x + 40.0, y - 13.0, 6.5));
            let g = 2.0 + if laugh { 16.0 } else { loud * 17.0 };
            o.push(f(vec![(x + 48.0, y + 2.0), (x + 80.0, y + 8.0 - g * 0.3), (x + 50.0, y + 12.0), (x + 48.0, y + 2.0)], INK, 3.0, 0xf5a524));
            o.push(f(vec![(x + 48.0, y + 12.0), (x + 72.0, y + 12.0 + g), (x + 46.0, y + 20.0 + g * 0.2), (x + 48.0, y + 12.0)], INK, 3.0, 0xe0901a));
            o.push(l(vec![(x + 6.0, y - 48.0), (x + 2.0, y - 66.0), (x + 14.0, y - 58.0)], INK, 4.0));
        }
    }
    for p in o {
        p.paint(px, 1.0);
    }
    if laugh {
        letters(px, "HA HA!", x + 52.0, y - 62.0, 48.0, RED, 9);
    }
}

// ---------- still pictures ----------

pub fn png(px: &Pixmap) -> Vec<u8> {
    let mut out = vec![];
    let mut e = png::Encoder::new(&mut out, px.width(), px.height());
    e.set_color(png::ColorType::Rgb);
    e.set_depth(png::BitDepth::Eight);
    e.set_compression(png::Compression::Default);
    e.set_filter(png::FilterType::Up);
    let rgb: Vec<u8> = px.pixels().iter().flat_map(|p| { let c = p.demultiply(); [c.red(), c.green(), c.blue()] }).collect();
    if let Ok(mut w) = e.write_header() {
        let _ = w.write_image_data(&rgb);
    }
    out
}
/// One drawing on white, for a slide.
pub fn picture(vis: &str, w: u32, h: u32) -> Pixmap {
    let mut o = vec![];
    let used = draw(vis, 20.0, 0.0, 640.0, &mut o).max(60.0);
    let k = (w as f32 / 680.0).min(h as f32 / (used + 20.0));
    let mut big = Pixmap::new(680, (used + 20.0).ceil() as u32).unwrap();
    big.fill(rgb(0xffffff, 1.0));
    let mut px = Pixmap::new(w, h).unwrap();
    px.fill(rgb(0xffffff, 1.0));
    // drawn large first, so lines stay crisp after scaling
    let mut fine = Pixmap::new(1360, ((used + 20.0) * 2.0).ceil() as u32).unwrap();
    fine.fill(rgb(0xffffff, 1.0));
    let _ = big;
    for p in &o {
        scaled(p, 2.0, 0.0, 10.0).paint(&mut fine, 1.0);
    }
    let q = PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() };
    px.draw_pixmap(0, 0, fine.as_ref(), &q, Transform::from_row(k / 2.0, 0.0, 0.0, k / 2.0, (w as f32 - 680.0 * k) / 2.0, (h as f32 - (used + 20.0) * k) / 2.0), None);
    px
}
fn scaled(o: &Op, k: f32, dx: f32, dy: f32) -> Op {
    match o {
        Op::Line { pts, c, w, fill } => Op::Line { pts: pts.iter().map(|p| ((p.0 + dx) * k, (p.1 + dy) * k)).collect(), c: *c, w: w * k, fill: *fill },
        Op::Text { s, x, y, size, c } => Op::Text { s: s.clone(), x: (x + dx) * k, y: (y + dy) * k, size: size * k, c: *c },
        Op::Spot { x, y, r, c } => Op::Spot { x: (x + dx) * k, y: (y + dy) * k, r: r * k, c: *c },
        Op::Bar { x, y, w, h, c } => Op::Bar { x: (x + dx) * k, y: (y + dy) * k, w: w * k, h: h * k, c: *c },
    }
}

/// Loudness for the mouth, 50 values a second, 0 to 1.
pub fn mouth(t: &Track) -> Vec<f32> {
    let n = t.rate as usize / 50;
    let v: Vec<f32> = t.pcm.chunks(n.max(1)).map(|c| (c.iter().map(|s| (*s as f32 / 32768.0).powi(2)).sum::<f32>() / c.len() as f32).sqrt()).collect();
    let top = v.iter().copied().fold(0.02, f32::max);
    v.windows(3).map(|w| ((w[0] + w[1] + w[2]) / 3.0 / top * 1.5).min(1.0)).collect()
}
