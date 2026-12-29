//! Handmade notes: lined paper, a title cloud, coloured boxes with yellow labels, highlighted words
//! and coloured-pencil pictures. Everything is drawn here, so it needs no internet and no model.
pub mod leaf;
pub mod senior;
use crate::board::{self, rgb};
use crate::lesson::Lesson;
use std::{cell::RefCell, collections::HashMap, io::Read, sync::OnceLock};
use tiny_skia::{Color, FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, PixmapPaint, PremultipliedColorU8, Rect, Stroke, Transform};

const W: f32 = 1080.0;
const H: f32 = 1528.0;
const PEN: u32 = 0x1c2f9c;
const PURPLE: u32 = 0x7a1f8f;
const RED: u32 = 0xe23b3b;
const BLACK: u32 = 0x1b1b1b;
/// Border and paper of each box, in turn.
const BOXES: [(u32, u32); 5] = [(0xe0499b, 0xfff4fa), (0x2a62c9, 0xf1f7ff), (0xe08a1e, 0xfff9ed), (0x2a9a4c, 0xf2fff0), (0x7a3fc4, 0xf9f4ff)];

fn paint(c: u32, a: f32) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(rgb(c, a));
    p.anti_alias = true;
    p
}

// ---------- the two pens ----------

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Pen {
    Body,
    Head,
}
struct Out(PathBuilder);
impl ttf_parser::OutlineBuilder for Out {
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
fn faces() -> &'static [ttf_parser::Face<'static>; 3] {
    static F: OnceLock<[ttf_parser::Face<'static>; 3]> = OnceLock::new();
    F.get_or_init(|| {
        let f = |b: &'static [u8]| ttf_parser::Face::parse(b, 0).expect("font");
        [f(include_bytes!("../assets/note.ttf")), f(include_bytes!("../assets/head.ttf")), f(include_bytes!("../assets/symbols.ttf"))]
    })
}
type Glyph = (Option<Path>, f32);
thread_local!(static GLYPHS: RefCell<HashMap<(Pen, char), Glyph>> = RefCell::new(HashMap::new()));
/// Small letters above and below the line are made from the pen's own numbers, so they match.
pub(crate) fn small(c: char) -> Option<(char, f32)> {
    const DOWN: &str = "₀₁₂₃₄₅₆₇₈₉₊₋₌₍₎";
    const UP: &str = "⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻⁼⁽⁾ⁿˣ";
    const PLAIN: &str = "0123456789+-=()nx";
    let at = |s: &str| s.chars().position(|x| x == c).and_then(|i| PLAIN.chars().nth(i));
    at(DOWN).map(|c| (c, 0.16)).or_else(|| at(UP).map(|c| (c, -0.34)))
}
fn glyph<T>(pen: Pen, c: char, f: impl FnOnce(&Glyph) -> T) -> T {
    GLYPHS.with(|g| {
        let mut g = g.borrow_mut();
        let e = g.entry((pen, c)).or_insert_with(|| {
            let fs = faces();
            let own = &fs[pen as usize];
            let (d, shrink, drop) = match small(c) {
                Some((d, y)) => (d, 0.62, y),
                None => (match c { '’' | '‘' => '\'', '“' | '”' => '"', _ => c }, 1.0, 0.0),
            };
            let (face, id, k) = match own.glyph_index(d) {
                Some(i) => (own, i, 1.0),
                None => match fs[0].glyph_index(d).map(|i| (&fs[0], i, 1.0)).or_else(|| fs[2].glyph_index(d).map(|i| (&fs[2], i, 0.82))) {
                    Some(x) => x,
                    None => return (None, if c == ' ' { 0.25 } else { 0.0 }),
                },
            };
            let s = k * shrink / face.units_per_em() as f32;
            let mut p = Out(PathBuilder::new());
            face.outline_glyph(id, &mut p);
            (p.0.finish().and_then(|p| p.transform(Transform::from_scale(s, s).post_translate(0.0, drop))), face.glyph_hor_advance(id).unwrap_or(0) as f32 * s)
        });
        f(e)
    })
}
fn width(pen: Pen, s: &str, size: f32) -> f32 {
    s.chars().map(|c| glyph(pen, c, |g| g.1)).sum::<f32>() * size
}
fn text(px: &mut Pixmap, pen: Pen, s: &str, mut x: f32, y: f32, size: f32, c: u32) {
    let p = paint(c, 1.0);
    for ch in s.chars() {
        x += glyph(pen, ch, |g| {
            if let Some(path) = &g.0 {
                px.fill_path(path, &p, FillRule::Winding, Transform::from_row(size, 0.0, 0.0, size, x, y), None);
            }
            g.1 * size
        });
    }
}
fn wrap(pen: Pen, s: &str, size: f32, w: f32) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for word in s.split_whitespace() {
        match out.last_mut() {
            Some(l) if width(pen, l, size) + width(pen, " ", size) + width(pen, word, size) <= w => {
                l.push(' ');
                l.push_str(word);
            }
            _ => out.push(word.into()),
        }
    }
    out
}

// ---------- coloured-pencil pictures ----------

struct Shape {
    c: [u8; 4],
    even_odd: bool,
    path: Path,
}
type Place = HashMap<&'static str, (usize, usize)>;
fn pack() -> &'static (Vec<u8>, Place) {
    static P: OnceLock<(Vec<u8>, Place)> = OnceLock::new();
    P.get_or_init(|| {
        let mut b = vec![];
        let _ = flate2::read::ZlibDecoder::new(&include_bytes!("../assets/crayons.bin")[..]).read_to_end(&mut b);
        let all: Vec<&'static str> = include_str!("../assets/crayons.txt").split_whitespace().collect();
        let mut m = HashMap::new();
        let mut i = 2;
        for n in all {
            let k = b[i] as usize;
            i += 1 + k;
            let len = u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as usize;
            i += 4;
            m.insert(n, (i, len));
            i += len;
        }
        (b, m)
    })
}
fn shapes(name: &str) -> Option<Vec<Shape>> {
    let (b, m) = pack();
    let &(at, len) = m.get(name)?;
    let b = b.get(at..at + len)?;
    let mut i = 1;
    let mut out = vec![];
    for _ in 0..b[0] {
        let c = [b[i], b[i + 1], b[i + 2], b[i + 3]];
        let even_odd = b[i + 4] == 1;
        let n = u16::from_le_bytes([b[i + 5], b[i + 6]]) as usize;
        let cmds = &b[i + 7..i + 7 + n];
        i += 7 + n;
        let mut pt = || {
            let v = |k: usize| u16::from_le_bytes([b[i + k], b[i + k + 1]]) as f32 / 65535.0 * 36.0;
            let p = (v(0), v(2));
            i += 4;
            p
        };
        let mut p = PathBuilder::new();
        for c in cmds {
            match c {
                0 => { let a = pt(); p.move_to(a.0, a.1) }
                1 => { let a = pt(); p.line_to(a.0, a.1) }
                2 => { let (a, b, c) = (pt(), pt(), pt()); p.cubic_to(a.0, a.1, b.0, b.1, c.0, c.1) }
                _ => p.close(),
            }
        }
        if let Some(path) = p.finish() {
            out.push(Shape { c, even_odd, path });
        }
    }
    Some(out)
}

/// Smooth random numbers from 0 to 1.
fn noise(x: f32, y: f32, seed: u32) -> f32 {
    let h = |x: i32, y: i32| {
        let mut n = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263) ^ seed.wrapping_mul(2246822519);
        n = (n ^ (n >> 13)).wrapping_mul(1274126177);
        ((n ^ (n >> 16)) & 0xffff) as f32 / 65535.0
    };
    let (i, j) = (x.floor(), y.floor());
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (s(x - i), s(y - j));
    let (i, j) = (i as i32, j as i32);
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    mix(mix(h(i, j), h(i + 1, j), u), mix(h(i, j + 1), h(i + 1, j + 1), u), v)
}

/// One picture as if coloured in by hand: a dark uneven outline and streaks where the paper shows through.
fn crayon(name: &str, size: f32) -> Option<Pixmap> {
    let sh = shapes(name)?;
    let n = size.round() as u32;
    let mut flat = Pixmap::new(n, n)?;
    let k = size / 36.0;
    for s in &sh {
        let mut p = Paint::default();
        p.set_color(Color::from_rgba8(s.c[0], s.c[1], s.c[2], s.c[3]));
        p.anti_alias = true;
        flat.fill_path(&s.path, &p, if s.even_odd { FillRule::EvenOdd } else { FillRule::Winding }, Transform::from_scale(k, k), None);
    }
    let src: Vec<PremultipliedColorU8> = flat.pixels().to_vec();
    let at = |x: f32, y: f32| -> PremultipliedColorU8 {
        let (x, y) = (x.round() as i32, y.round() as i32);
        if x < 0 || y < 0 || x >= n as i32 || y >= n as i32 { PremultipliedColorU8::TRANSPARENT } else { src[(y * n as i32 + x) as usize] }
    };
    let r = (size / 62.0).max(1.4);
    let ring: Vec<(f32, f32)> = (0..12).map(|i| { let a = i as f32 / 12.0 * std::f32::consts::TAU; (a.cos() * r, a.sin() * r) }).collect();
    let seed = name.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let mut out = Pixmap::new(n, n)?;
    let o = out.pixels_mut();
    for y in 0..n {
        for x in 0..n {
            let (fx, fy) = (x as f32, y as f32);
            // a hand that isn't quite steady
            let (dx, dy) = ((noise(fx / 9.0, fy / 9.0, seed) - 0.5) * size / 55.0, (noise(fx / 9.0, fy / 9.0, seed + 1) - 0.5) * size / 55.0);
            let (sx, sy) = (fx + dx, fy + dy);
            let p = at(sx, sy);
            let a = p.alpha() as f32 / 255.0;
            let edge = ring.iter().map(|d| at(sx + d.0, sy + d.1).alpha()).max().unwrap_or(0).max(p.alpha()) as f32 / 255.0;
            // slanting pencil streaks
            let (u, v) = (fx + fy * 0.35, fy - fx * 0.35);
            let streak = ((noise(u / 34.0, v / 2.3, seed + 2) - 0.46) * 2.6).clamp(0.0, 0.62) * a;
            let grain = 0.94 + 0.12 * noise(fx / 1.6, fy / 1.6, seed + 3);
            let mix = |c: u8, ink: f32| {
                let col = (c as f32 / 255.0 * grain).min(a);
                let lit = col + (a - col) * streak;
                (lit + ink * (edge - a).max(0.0)) * 255.0
            };
            let al = (edge * 255.0).round() as u8;
            let q = |v: f32| (v.round() as u8).min(al);
            o[(y * n + x) as usize] = PremultipliedColorU8::from_rgba(q(mix(p.red(), 0.16)), q(mix(p.green(), 0.15)), q(mix(p.blue(), 0.26)), al).unwrap_or(PremultipliedColorU8::TRANSPARENT);
        }
    }
    Some(out)
}

/// The board's line drawings by the name of their coloured picture.
fn coloured(icon: &str) -> Option<&'static str> {
    let (name, arg) = icon.split_once(':').unwrap_or((icon, ""));
    const SAME: &[(&str, &str)] = &[
        ("sun", "sun-with-face"), ("leaf", "herb"), ("plant", "potted-plant"), ("plant-2", "potted-plant"), ("seedling", "seedling"), ("tree", "deciduous-tree"), ("trees", "evergreen-tree"), ("flower", "sunflower"), ("wheat", "sheaf-of-rice"), ("salad", "green-salad"), ("grain", "beans"), ("apple", "red-apple"), ("burger", "hamburger"), ("meat", "meat-on-bone"), ("egg", "egg"), ("egg-cracked", "cooking"), ("cheese", "cheese-wedge"), ("cake", "birthday-cake"), ("soup", "pot-of-food"), ("cherry", "cherries"), ("carrot", "carrot"), ("bread", "bread"), ("fish", "fish"), ("milk", "glass-of-milk"), ("salt", "salt"), ("coffee", "hot-beverage"), ("bowl", "steaming-bowl"), ("acorn", "chestnut"), ("bottle", "baby-bottle"), ("glass-full", "cup-with-straw"), ("chef-hat", "cook"),
        ("cloud", "cloud"), ("cloud-rain", "cloud-with-rain"), ("cloud-storm", "cloud-with-lightning-and-rain"), ("wind", "wind-face"), ("steam", "dashing-away"), ("snowflake", "snowflake"), ("droplet", "droplet"), ("droplets", "sweat-droplets"), ("flood", "water-wave"), ("ripple", "water-wave"), ("wave-sine", "water-wave"), ("iceberg", "ice"), ("flame", "fire"), ("campfire", "fire"), ("bubble", "bubbles"), ("beach", "beach-with-umbrella"), ("mountain", "snow-capped-mountain"), ("volcano", "volcano"), ("rainbow", "rainbow"), ("umbrella", "umbrella-with-rain-drops"), ("temperature", "thermometer"), ("thermometer", "thermometer"),
        ("moon", "crescent-moon"), ("star", "star"), ("stars", "sparkles"), ("planet", "ringed-planet"), ("world", "globe-showing-asia-australia"), ("world-www", "globe-with-meridians"), ("globe", "globe-showing-asia-australia"), ("galaxy", "milky-way"), ("rocket", "rocket"), ("meteor", "comet"), ("satellite", "satellite"), ("telescope", "telescope"), ("orbit", "ringed-planet"),
        ("heart", "anatomical-heart"), ("heartbeat", "beating-heart"), ("hearts", "two-hearts"), ("lungs", "lungs"), ("brain", "brain"), ("dental", "tooth"), ("bone", "bone"), ("eye", "eye"), ("ear", "ear"), ("nose", "nose"), ("dna", "dna"), ("virus", "microbe"), ("bacteria", "microbe"), ("bug", "bug"), ("vaccine", "syringe"), ("pill", "pill"), ("bandage", "adhesive-bandage"), ("stethoscope", "stethoscope"), ("muscle-bicep", "flexed-biceps"), ("muscle", "flexed-biceps"), ("poo", "pile-of-poo"), ("skull", "skull"), ("hand-stop", "raised-hand"), ("walk", "person-walking"), ("run", "person-running"), ("yoga", "person-in-lotus-position"), ("stretching", "person-cartwheeling"),
        ("user", "boy"), ("users", "busts-in-silhouette"), ("friends", "people-hugging"), ("man", "person"), ("woman", "woman-student"), ("baby-carriage", "baby"), ("chalkboard-teacher", "teacher"), ("mood-happy", "grinning-face-with-big-eyes"), ("mood-smile", "slightly-smiling-face"), ("mood-sad", "crying-face"), ("mood-angry", "angry-face"), ("eye-closed", "sleeping-face"), ("peace", "peace-symbol"),
        ("bolt", "high-voltage"), ("battery", "battery"), ("battery-1", "low-battery"), ("battery-2", "battery"), ("plug", "electric-plug"), ("bulb", "light-bulb"), ("bulb-off", "light-bulb"), ("magnet", "magnet"), ("atom", "atom-symbol"), ("atom-2", "atom-symbol"), ("flask", "test-tube"), ("flask-2", "alembic"), ("microscope", "microscope"), ("settings", "gear"), ("tool", "wrench"), ("bell", "bell"), ("spring", "dna"), ("prism", "rainbow"), ("solar-panel", "sun"), ("radioactive", "radioactive"), ("speakerphone", "megaphone"), ("music", "musical-notes"), ("gauge", "stopwatch"), ("metronome", "stopwatch"), ("flashlight", "flashlight"), ("candle", "candle"), ("mirror", "mirror"), ("cpu", "computer-disk"), ("windmill", "wind-chime"),
        ("car", "automobile"), ("bike", "bicycle"), ("train", "locomotive"), ("plane", "airplane"), ("ship", "ship"), ("sailboat", "sailboat"), ("tank", "tractor"), ("tractor", "tractor"), ("road", "motorway"), ("traffic-lights", "level-slider"), ("crane", "building-construction"), ("anchor", "anchor"), ("ice-skating", "ice-skate"), ("horse-toy", "horse-face"), ("wheel", "wheel"),
        ("home", "house"), ("home-heart", "house-with-garden"), ("building", "office-building"), ("buildings", "cityscape"), ("building-castle", "castle"), ("building-church", "church"), ("building-factory", "factory"), ("building-hospital", "hospital"), ("building-pavilion", "hindu-temple"), ("building-bank", "classical-building"), ("building-monument", "classical-building"), ("wall", "brick"), ("school", "school"), ("pyramid", "desert"), ("fence", "construction"), ("stairs", "ladder"), ("theater", "performing-arts"),
        ("coin", "coin"), ("coins", "money-bag"), ("wallet", "purse"), ("cash", "dollar-banknote"), ("pig-money", "money-bag"), ("chart-bar", "bar-chart"), ("scale", "balance-scale"), ("weight", "person-lifting-weights"), ("gift", "wrapped-gift"), ("shirt", "t-shirt"), ("shoe", "running-shoe"), ("hanger", "coat"), ("box", "package"), ("package", "package"), ("packages", "package"),
        ("crown", "crown"), ("sword", "crossed-swords"), ("swords", "crossed-swords"), ("shield", "shield"), ("bomb", "bomb"), ("helmet", "military-helmet"), ("flag", "triangular-flag"), ("gavel", "judge"), ("map", "world-map"), ("map-pin", "round-pushpin"), ("compass", "compass"), ("ankh", "scroll"), ("script", "scroll"), ("writing", "writing-hand"), ("writing-sign", "writing-hand"), ("pencil", "pencil"), ("book", "open-book"), ("books", "books"), ("news", "newspaper"), ("message", "speech-balloon"), ("palette", "artist-palette"), ("brush", "paintbrush"), ("camera", "camera"), ("photo", "framed-picture"), ("movie", "clapper-board"), ("trophy", "trophy"), ("medal", "sports-medal"), ("calendar", "calendar"), ("clock", "alarm-clock"), ("hourglass", "hourglass-not-done"), ("calculator", "abacus"), ("ruler", "straight-ruler"), ("ruler-2", "triangular-ruler"), ("puzzle", "puzzle-piece"), ("dice", "game-die"), ("olympics", "sports-medal"), ("ball-football", "soccer-ball"), ("ball", "soccer-ball"), ("cricket", "cricket-game"), ("bath", "bathtub"), ("desk", "chair"), ("hammer", "hammer"), ("shovel", "pick"), ("lock", "locked"), ("key", "key"), ("link", "link"), ("recycle", "recycling-symbol"), ("search", "magnifying-glass-tilted-left"), ("question-mark", "red-question-mark"), ("alert-triangle", "warning"), ("ban", "prohibited"), ("circle-x", "cross-mark"), ("checks", "check-mark-button"), ("bad", "thumbs-down"), ("okay", "ok-hand"), ("starburst", "collision"),
        ("device-laptop", "laptop"), ("device-mobile", "mobile-phone"), ("device-gamepad", "video-game"), ("phone", "telephone-receiver"), ("server", "desktop-computer"), ("code", "technologist"), ("robot", "robot"), ("nut", "nut-and-bolt"), ("dog", "dog-face"), ("cat", "cat-face"), ("feather", "feather"), ("paw", "paw-prints"), ("butterfly", "butterfly"), ("diamond", "gem-stone"), ("pig", "pig-face"), ("deer", "deer"), ("dragon", "sauropod"),
    ];
    match (name, arg) {
        ("droplet", "red") => return Some("drop-of-blood"),
        ("heart", _) if arg.is_empty() => return Some("anatomical-heart"),
        ("circle", "red") => return Some("red-circle"),
        ("circle", "blue") => return Some("blue-circle"),
        ("circle", "green") => return Some("green-circle"),
        ("circle" | "blob" | "plot" | "pie" | "shape" | "person" | "count", _) => return None,
        _ => {}
    }
    let m = &pack().1;
    let hit = SAME.iter().find(|s| s.0 == name).map(|s| s.1).unwrap_or(name);
    m.get_key_value(hit).map(|k| *k.0)
}

// ---------- the page ----------

fn paper() -> Pixmap {
    let mut p = Pixmap::new(W as u32, H as u32).unwrap();
    p.fill(rgb(0xfdfdff, 1.0));
    let mut y = 46.0;
    while y < H {
        p.fill_rect(Rect::from_xywh(0.0, y, W, 2.0).unwrap(), &paint(0xc9d6f2, 1.0), Transform::identity(), None);
        y += 48.0;
    }
    p
}
/// A box with four slightly different corners, as drawn by hand.
fn round(x: f32, y: f32, w: f32, h: f32, r: [f32; 4]) -> Path {
    let mut p = PathBuilder::new();
    let k = 0.45;
    p.move_to(x + r[0], y);
    p.line_to(x + w - r[1], y);
    p.cubic_to(x + w - r[1] * k, y, x + w, y + r[1] * k, x + w, y + r[1]);
    p.line_to(x + w, y + h - r[2]);
    p.cubic_to(x + w, y + h - r[2] * k, x + w - r[2] * k, y + h, x + w - r[2], y + h);
    p.line_to(x + r[3], y + h);
    p.cubic_to(x + r[3] * k, y + h, x, y + h - r[3] * k, x, y + h - r[3]);
    p.line_to(x, y + r[0]);
    p.cubic_to(x, y + r[0] * k, x + r[0] * k, y, x + r[0], y);
    p.close();
    p.finish().unwrap()
}
fn framed(px: &mut Pixmap, path: &Path, fill: (u32, f32), line: u32, w: f32) {
    px.fill_path(path, &paint(fill.0, fill.1), FillRule::Winding, Transform::identity(), None);
    px.stroke_path(path, &paint(line, 1.0), &Stroke { width: w, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() }, Transform::identity(), None);
}
/// The yellow label on the edge of a box.
fn label(px: &mut Pixmap, s: &str, x: f32, y: f32) {
    let w = width(Pen::Head, s, 34.0) + 46.0;
    framed(px, &round(x, y, w, 52.0, [12.0, 16.0, 11.0, 17.0]), (0xffd93b, 1.0), 0xc98a00, 3.0);
    text(px, Pen::Head, s, x + 23.0, y + 38.0, 34.0, BLACK);
}
fn stick(px: &mut Pixmap, art: &Pixmap, x: f32, y: f32) {
    px.draw_pixmap(x.round() as i32, y.round() as i32, art.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
}
fn picture(px: &mut Pixmap, icon: &str, mood: Option<char>, cx: f32, cy: f32, size: f32) {
    if let Some(art) = coloured(icon).and_then(|n| crayon(n, size)) {
        stick(px, &art, cx - size / 2.0, cy - size / 2.0);
        return;
    }
    // no coloured picture of this: the board's own drawing, on a spot of colour
    let mut ops = vec![];
    board::item(icon, mood, cx, cy, size * 0.8, &mut ops);
    for o in ops {
        o.paint(px, 1.0);
    }
}

/// The words of a lesson worth writing at the side of a film, best ones first.
pub fn key_words(l: &Lesson) -> Vec<String> {
    const PLAIN: &[&str] = &["water", "paani", "blood", "money", "light", "plant", "plants", "house", "people", "friend", "school", "always", "never", "nothing", "first", "every", "bahar", "andar", "upar", "neeche", "khana", "cheez", "wapas", "kabhi", "hamesha"];
    let mut v: Vec<String> = l.quiz.iter().map(|q| q.right.clone()).chain(l.points.iter().flat_map(|p| p.vis.split('"').skip(1).step_by(2).map(String::from).collect::<Vec<_>>())).chain(l.points.iter().map(|p| p.key.clone())).collect();
    // scientific names inside the text: long words from English
    for t in l.points.iter().flat_map(|p| [&p.more, &p.say]) {
        v.extend(t.split(|c: char| !c.is_alphabetic()).filter(|w| w.len() > 7 && ["tion", "sis", "phyll", "cose", "zyme", "gen", "tein", "cule", "ments", "ity", "ance", "ium", "logy", "graph", "ture", "cess", "force", "meter", "stomata"].iter().any(|e| w.to_lowercase().ends_with(e))).map(String::from));
    }
    let mut seen = std::collections::HashSet::new();
    v.retain(|w| {
        let n = w.chars().count();
        (5..22).contains(&n) && w.split_whitespace().count() < 3 && !w.contains([':', '=']) && !PLAIN.contains(&w.to_lowercase().as_str()) && w.chars().next().is_some_and(char::is_alphabetic) && seen.insert(w.to_lowercase())
    });
    v.sort_by_key(|w| std::cmp::Reverse(w.len()));
    v.into_iter().map(|w| crate::lesson::first_up(&w)).collect()
}
/// Words worth a highlighter: names used in the drawings and the quiz, amounts, and the long special words.
struct Marker(Vec<String>);
impl Marker {
    fn new(l: &Lesson) -> Marker {
        let mut v: Vec<String> = vec![];
        let mut add = |s: &str| {
            let s = s.trim().trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
            if s.chars().count() > 2 && s.split_whitespace().count() < 4 && !v.contains(&s) {
                v.push(s);
            }
        };
        l.title.split_whitespace().filter(|w| w.len() > 4).for_each(&mut add);
        for q in &l.quiz {
            add(&q.right);
            q.wrong.iter().for_each(|o| add(o));
        }
        for p in &l.points {
            p.vis.split('"').skip(1).step_by(2).for_each(&mut add);
        }
        v.sort_by_key(|s| std::cmp::Reverse(s.len()));
        Marker(v)
    }
    /// The words of a text, and which to mark. Not more than about one in four, or nothing stands out.
    fn words(&self, s: &str) -> Vec<(String, bool)> {
        let w: Vec<String> = s.split_whitespace().map(String::from).collect();
        let bare: Vec<String> = w.iter().map(|x| x.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()).collect();
        let most = (w.len() / 4).max(1);
        let mut on = vec![false; w.len()];
        let mut used = 0;
        for t in &self.0 {
            let k: Vec<&str> = t.split_whitespace().collect();
            if used + k.len() > most {
                continue;
            }
            if let Some(i) = (0..(bare.len() + 1).saturating_sub(k.len())).find(|&i| !on[i] && k.iter().enumerate().all(|(j, x)| bare[i + j] == *x || bare[i + j].strip_suffix('s') == Some(x))) {
                on[i..i + k.len()].fill(true);
                used += k.len();
            }
        }
        const DULL: &[&str] = &["because", "through", "different", "important", "something", "sometimes", "together", "everything", "without", "another", "between", "usually", "actually", "always", "around", "lagbhag", "kyunki", "matlab", "hamesha", "however", "becomes", "instead", "example"];
        // nothing matched: the longest real word
        if used == 0 {
            if let Some(i) = (0..w.len()).filter(|&i| bare[i].chars().count() > 6 && !DULL.contains(&bare[i].as_str())).max_by_key(|&i| bare[i].chars().count()) {
                on[i] = true;
            }
        }
        w.into_iter().zip(on).collect()
    }
}

const FS: f32 = 37.0;
const LEAD: f32 = 44.0;
type Row = Vec<(String, bool)>;
fn rows(words: Vec<(String, bool)>, w: f32, first: f32) -> Vec<Row> {
    let mut out: Vec<Row> = vec![vec![]];
    let mut x = first;
    let gap = width(Pen::Body, " ", FS);
    for (s, on) in words {
        let k = width(Pen::Body, &s, FS);
        if x + k > w && !out.last().unwrap().is_empty() {
            out.push(vec![]);
            x = 0.0;
        }
        x += k + gap;
        out.last_mut().unwrap().push((s, on));
    }
    out
}
fn write(px: &mut Pixmap, rows: &[Row], x: f32, y: f32, first: f32) {
    let gap = width(Pen::Body, " ", FS);
    for (i, r) in rows.iter().enumerate() {
        let y = y + i as f32 * LEAD;
        let at: Vec<(f32, f32)> = r.iter().scan(x + if i == 0 { first } else { 0.0 }, |p, (s, _)| { let k = width(Pen::Body, s, FS); let a = *p; *p += k + gap; Some((a, k)) }).collect();
        // neighbours share one stroke of the highlighter
        let mut j = 0;
        while j < r.len() {
            if r[j].1 {
                let from = j;
                while j + 1 < r.len() && r[j + 1].1 {
                    j += 1;
                }
                let end = r[j].0.trim_end_matches(['.', ',', ';', ':', '!', '?']);
                let b = at[j].0 + width(Pen::Body, end, FS);
                let p = round(at[from].0 - 5.0, y - 30.0, b - at[from].0 + 10.0, 38.0, [6.0, 8.0, 5.0, 8.0]);
                px.fill_path(&p, &paint(0xffe94a, 1.0), FillRule::Winding, Transform::identity(), None);
            }
            j += 1;
        }
        for ((s, _), (x, _)) in r.iter().zip(&at) {
            text(px, Pen::Body, s, *x, y, FS, PEN);
        }
    }
}

/// One thing on the page. `half`: it may stand beside another.
enum Block {
    Point { head: String, text: Vec<(String, bool)>, more: String, vis: String },
    Ask { head: String, items: Vec<(String, Vec<(String, bool)>, Option<&'static str>)>, from: usize },
}
fn drawn(vis: &str) -> bool {
    vis.starts_with(['=', '!']) || ["plot:", "shape:", "count:"].iter().any(|k| vis.starts_with(k))
}
/// The pictures of a row and the big "=" line that may follow them.
fn split(vis: &str) -> (Vec<(char, String, Option<char>, String)>, Option<String>) {
    let v = { let mut v = vis.to_string(); if let Some(a) = v.find('*') { if let Some(b) = v[a + 1..].find('*') { v.replace_range(a..a + b + 2, ""); } } v };
    let cut = v.find("> =").or(v.find("+ =")).map(|i| (v[..i].to_string(), v[i + 3..].trim().to_string()));
    match cut {
        Some((a, b)) => (board::items(&a), Some(b)),
        None => (board::items(&v), None),
    }
}
struct Sum(Vec<String>, f32);
fn sums(t: &str, w: f32) -> Sum {
    let mut fs = 48.0;
    let mut l: Vec<String>;
    loop {
        l = t.lines().flat_map(|x| wrap(Pen::Head, x, fs, w)).collect();
        if (l.len() <= t.lines().count() && l.iter().all(|x| width(Pen::Head, x, fs) <= w)) || fs < 34.0 {
            return Sum(l, fs);
        }
        fs -= 2.0;
    }
}

impl Block {
    /// Draws the block (or only measures it) and returns its height, label included.
    fn show(&self, mut px: Option<&mut Pixmap>, x: f32, y: f32, w: f32, tall: Option<f32>, col: (u32, u32)) -> f32 {
        let top = y + 26.0;
        let inner = w - 44.0;
        match self {
            Block::Point { head, text: t, more, vis } => {
                let (pics, tail) = if drawn(vis) || vis.is_empty() { (vec![], None) } else { split(vis) };
                let beside = pics.len() == 1 && tail.is_none();
                let art = if w < 700.0 { 112.0 } else { 130.0 };
                let room = inner - 34.0 - if beside { art + 20.0 } else { 0.0 };
                let r = rows(t.clone(), room, 0.0);
                // the second bullet: a few words to remember it by
                let m = if more.is_empty() { vec![] } else { rows(more.split_whitespace().map(|w| (w.to_string(), true)).collect(), room, 0.0) };
                let mut h = 72.0 + (r.len() + m.len()) as f32 * LEAD + if m.is_empty() { 0.0 } else { 8.0 };
                let eq = vis.strip_prefix(['=', '!']).map(str::trim).filter(|t| !t.lines().any(crate::formula::needed)).map(String::from).or(tail);
                let s = eq.as_ref().map(|t| sums(t, inner - 40.0));
                let labels: Vec<Vec<String>> = pics.iter().map(|p| wrap(Pen::Body, &p.3, 30.0, inner / pics.len().max(1) as f32 - 8.0)).collect();
                let flow = pics.len() > 1 || (pics.len() == 1 && !beside);
                let cell = inner / pics.len().max(1) as f32;
                let size = (cell * 0.66).min(124.0);
                let flow_h = if flow { size + 8.0 + labels.iter().map(Vec::len).max().unwrap_or(0) as f32 * 31.0 + 12.0 } else { 0.0 };
                if beside {
                    h = h.max(64.0 + art + if pics[0].3.is_empty() { 0.0 } else { 34.0 * labels[0].len().min(2) as f32 });
                }
                let flow_y = h;
                h += flow_h;
                let mut ops = vec![];
                let mut draw_h = 0.0;
                if drawn(vis) && s.is_none() {
                    draw_h = board::draw(vis, 0.0, 0.0, inner.min(760.0), &mut ops);
                    h += draw_h;
                }
                let sum_y = h;
                if let Some(s) = &s {
                    h += s.0.len() as f32 * s.1 * 1.25 + 44.0;
                }
                h += 6.0;
                let full = tall.unwrap_or(h).max(h);
                if let Some(px) = px.as_mut() {
                    framed(px, &round(x, top, w, full - 26.0, [26.0, 20.0, 28.0, 18.0]), (col.1, 0.86), col.0, 4.0);
                    label(px, head, x + 24.0, y);
                    let b = PathBuilder::from_circle(x + 34.0, y + 91.0, 7.5).unwrap();
                    px.fill_path(&b, &paint(RED, 1.0), FillRule::Winding, Transform::identity(), None);
                    write(px, &r, x + 54.0, y + 104.0, 0.0);
                    if !m.is_empty() {
                        let y = y + 8.0 + r.len() as f32 * LEAD;
                        let b = PathBuilder::from_circle(x + 34.0, y + 91.0, 7.5).unwrap();
                        px.fill_path(&b, &paint(RED, 1.0), FillRule::Winding, Transform::identity(), None);
                        write(px, &m, x + 54.0, y + 104.0, 0.0);
                    }
                    if beside {
                        let cx = x + w - 24.0 - art / 2.0;
                        picture(px, &pics[0].1, pics[0].2, cx, y + 58.0 + art / 2.0, art);
                        for (i, l) in wrap(Pen::Body, &pics[0].3, 28.0, art + 30.0).iter().take(2).enumerate() {
                            text(px, Pen::Body, l, cx - width(Pen::Body, l, 28.0) / 2.0, y + 86.0 + art + i as f32 * 28.0, 28.0, PURPLE);
                        }
                    }
                    if flow {
                        for (i, p) in pics.iter().enumerate() {
                            let (cx, cy) = (x + 22.0 + cell * (i as f32 + 0.5), y + flow_y + size / 2.0);
                            picture(px, &p.1, p.2, cx, cy, size);
                            if i > 0 {
                                let s = if p.0 == '>' { "→" } else { "+" };
                                text(px, Pen::Head, s, x + 22.0 + cell * i as f32 - width(Pen::Head, s, 52.0) / 2.0, cy + 18.0, 52.0, RED);
                            }
                            for (j, l) in labels[i].iter().enumerate() {
                                text(px, Pen::Body, l, cx - width(Pen::Body, l, 30.0) / 2.0, y + flow_y + size + 32.0 + j as f32 * 31.0, 30.0, PURPLE);
                            }
                        }
                    }
                    if draw_h > 0.0 {
                        let dx = x + 22.0 + (inner - inner.min(760.0)) / 2.0;
                        for mut o in ops {
                            o.shift(dx, y + sum_y - draw_h);
                            o.paint(px, 1.0);
                        }
                    }
                    if let Some(s) = s {
                        let (sy, sh) = (y + sum_y + 4.0, s.0.len() as f32 * s.1 * 1.25 + 26.0);
                        let boxed = vis.starts_with('!');
                        framed(px, &round(x + 20.0, sy, w - 40.0, sh, [20.0, 26.0, 18.0, 24.0]), (if boxed { 0xffec5c } else { 0xe9fbe6 }, 1.0), if boxed { 0xe0499b } else { 0x2a9a4c }, 3.5);
                        for (i, l) in s.0.iter().enumerate() {
                            text(px, Pen::Head, l, x + w / 2.0 - width(Pen::Head, l, s.1) / 2.0, sy + 12.0 + s.1 * (0.92 + i as f32 * 1.25), s.1, if boxed { 0xc81e1e } else { 0x0b6b34 });
                        }
                    }
                }
                full
            }
            Block::Ask { head, items, from } => {
                let mut h = 66.0;
                let art = 104.0;
                let tag = width(Pen::Body, "Ans", FS) + 32.0;
                let laid: Vec<_> = items.iter().map(|(q, a, p)| {
                    let room = inner - 64.0 - if p.is_some() { art + 16.0 } else { 0.0 };
                    let q = rows(q.split_whitespace().map(|w| (w.to_string(), true)).collect(), room, 0.0);
                    let a = rows(a.clone(), room, tag);
                    let k = ((q.len() + a.len()) as f32 * LEAD + 18.0).max(if p.is_some() { art + 8.0 } else { 0.0 });
                    (q, a, *p, k)
                }).collect();
                let total = h + laid.iter().map(|l| l.3).sum::<f32>() + 14.0;
                if let Some(px) = px.as_mut() {
                    framed(px, &round(x, top, w, total - 26.0, [26.0, 20.0, 28.0, 18.0]), (col.1, 0.86), col.0, 4.0);
                    label(px, head, x + 24.0, y);
                    for (i, (q, a, p, k)) in laid.into_iter().enumerate() {
                        let y0 = y + h + 34.0;
                        let c = PathBuilder::from_circle(x + 46.0, y0 - 11.0, 23.0).unwrap();
                        framed(px, &c, (0xffd93b, 1.0), 0xc98a00, 3.0);
                        let n = (from + i + 1).to_string();
                        text(px, Pen::Head, &n, x + 46.0 - width(Pen::Head, &n, 29.0) / 2.0, y0 - 1.0, 29.0, BLACK);
                        write(px, &q, x + 84.0, y0, 0.0);
                        let ya = y0 + q.len() as f32 * LEAD + 3.0;
                        framed(px, &round(x + 82.0, ya - 32.0, tag - 12.0, 41.0, [9.0, 10.0, 8.0, 11.0]), (0xffc1e3, 1.0), 0xe0499b, 2.5);
                        text(px, Pen::Body, "Ans", x + 92.0, ya, FS, PURPLE);
                        write(px, &a, x + 84.0, ya, tag);
                        if let Some(art_) = p.and_then(|p| crayon(p, art)) {
                            stick(px, &art_, x + w - 24.0 - art, y0 - 34.0);
                        }
                        h += k;
                    }
                }
                total
            }
        }
    }
    /// May it share a row with its neighbour?
    fn narrow(&self) -> bool {
        match self {
            Block::Point { text, vis, more, .. } => text.iter().map(|w| w.0.len() + 1).sum::<usize>() + more.len() < 130 && (vis.is_empty() || !drawn(vis) && { let (p, t) = split(vis); p.len() < 3 && t.is_none() && !["pie", "plot"].iter().any(|k| vis.starts_with(k)) }),
            _ => false,
        }
    }
}

/// All the pages for a lesson, ready to save as pictures or a PDF.
pub fn pages(l: &Lesson, points: Vec<(String, String, String, String)>, asks: &[(String, String)]) -> Vec<Pixmap> {
    let hi = l.lang.is_hi();
    let marker = Marker::new(l);
    let mut out = vec![paper()];
    let mut y = header(out.last_mut().unwrap(), l);
    let mut blocks: Vec<Block> = points.into_iter().map(|(head, t, more, vis)| Block::Point { head, text: marker.words(&t), more, vis }).collect();
    if !asks.is_empty() {
        let mut seen: Vec<&'static str> = vec![];
        let items = asks.iter().map(|(q, a)| {
            let p = art_for(&format!("{a} {q}")).filter(|p| !seen.contains(p));
            seen.extend(p);
            (q.clone(), marker.words(a), p)
        }).collect();
        blocks.push(Block::Ask { head: if hi { "Sawaal aur jawab" } else { "Questions and answers" }.into(), items, from: 0 });
    }
    let mut ends = vec![];
    if !l.remember.is_empty() {
        ends.push(Block::Point { head: if hi { "Yaad rakho" } else { "Remember" }.into(), text: marker.words(&l.remember), more: String::new(), vis: String::new() });
    }
    if !l.tip.1.is_empty() {
        ends.push(Block::Point { head: "Exam tip".into(), text: marker.words(&l.tip.1), more: String::new(), vis: String::new() });
    } else if !l.joke.is_empty() && !l.worked {
        ends.push(Block::Point { head: if hi { "Thoda has lo" } else { "Smile break" }.into(), text: l.joke.split_whitespace().map(|w| (w.to_string(), false)).collect(), more: String::new(), vis: String::new() });
    }
    blocks.extend(ends);
    let (left, full, gap) = (24.0, W - 48.0, 20.0);
    let half = (full - gap) / 2.0;
    // rows of one or two boxes, then rows into pages, then the spare room shared out between the rows
    let mut lines: Vec<(usize, bool, f32)> = vec![];
    let mut i = 0;
    while i < blocks.len() {
        let two = i + 1 < blocks.len() && blocks[i].narrow() && blocks[i + 1].narrow();
        let h = if two { blocks[i].show(None, 0.0, 0.0, half, None, BOXES[0]).max(blocks[i + 1].show(None, 0.0, 0.0, half, None, BOXES[0])) } else { blocks[i].show(None, 0.0, 0.0, full, None, BOXES[0]) };
        lines.push((i, two, h));
        i += 1 + two as usize;
    }
    const GAP: f32 = 16.0;
    let mut turn = 0;
    let mut k = 0;
    while k < lines.len() {
        let mut n = 0;
        let mut used = y;
        while k + n < lines.len() && (used + lines[k + n].2 <= H - 24.0 || n == 0 && y < 100.0) {
            used += lines[k + n].2 + GAP;
            n += 1;
        }
        // never leave a single row alone on the last page
        if n > 2 && k + n + 1 == lines.len() {
            n -= 1;
            used -= lines[k + n].2 + GAP;
        }
        let spare = if n > 0 { ((H - 24.0 - used + GAP) / n as f32).clamp(0.0, if k + n < lines.len() { 60.0 } else { 26.0 }) } else { 0.0 };
        for &(i, two, h) in &lines[k..k + n] {
            let px = out.last_mut().unwrap();
            let c = |t: usize| BOXES[t % BOXES.len()];
            y += spare * 0.5;
            if two {
                blocks[i].show(Some(px), left, y, half, Some(h), c(turn));
                blocks[i + 1].show(Some(px), left + half + gap, y, half, Some(h), c(turn + 1));
            } else {
                blocks[i].show(Some(px), left, y, full, None, c(turn));
            }
            turn += 1 + two as usize;
            y += h + GAP + spare * 0.5;
        }
        k += n;
        if k < lines.len() {
            out.push(paper());
            y = 30.0;
        }
    }
    out
}

/// The first coloured picture for something a sentence mentions.
fn art_for(s: &str) -> Option<&'static str> {
    board::items(&board::suggest(s, "")).iter().find_map(|p| coloured(&p.1))
}

fn header(px: &mut Pixmap, l: &Lesson) -> f32 {
    // the subject, in a cloud
    let sub: Vec<String> = if l.subject.is_empty() { vec!["My".into(), "Notes".into()] } else { let mut v = wrap(Pen::Body, &l.subject, 32.0, 130.0); v.truncate(2); v.push("Notes".into()); v };
    let cw = sub.iter().map(|s| width(Pen::Body, s, 32.0)).fold(100.0, f32::max) + 56.0;
    framed(px, &round(24.0, 34.0, cw, 134.0, [76.0, 66.0, 80.0, 62.0]), (0xfff3a6, 1.0), 0xe0499b, 4.0);
    let y0 = 101.0 - (sub.len() as f32 - 1.0) * 17.0 + 10.0;
    for (i, s) in sub.iter().enumerate() {
        text(px, Pen::Body, s, 24.0 + cw / 2.0 - width(Pen::Body, s, 32.0) / 2.0, y0 + i as f32 * 34.0, 32.0, PURPLE);
    }
    // a picture of the topic
    let art = art_for(&l.title).or_else(|| l.points.iter().flat_map(|p| if drawn(&p.vis) { vec![] } else { split(&p.vis).0 }).find_map(|p| coloured(&p.1))).unwrap_or("open-book");
    if let Some(a) = crayon(art, 150.0) {
        stick(px, &a, W - 24.0 - 150.0, 26.0);
    }
    // the title between them
    let (a, b) = (24.0 + cw + 28.0, W - 24.0 - 150.0 - 24.0);
    let mut fs = 66.0;
    let mut t = wrap(Pen::Head, &l.title, fs, b - a - 70.0);
    while (t.len() > 2 || t.iter().any(|s| width(Pen::Head, s, fs) > b - a - 70.0)) && fs > 30.0 {
        fs -= 3.0;
        t = wrap(Pen::Head, &l.title, fs, b - a - 70.0);
    }
    if t.len() == 2 && fs > 50.0 {
        fs = 50.0;
    }
    let tw = t.iter().map(|s| width(Pen::Head, s, fs)).fold(0.0, f32::max) + 76.0;
    let th = t.len() as f32 * fs * 1.12 + 32.0;
    let (tx, ty) = ((a + b) / 2.0 - tw / 2.0, 101.0 - th / 2.0);
    px.fill_path(&round(tx - 8.0, ty - 8.0, tw + 16.0, th + 16.0, [44.0, 52.0, 40.0, 54.0]), &paint(0xfffbe0, 1.0), FillRule::Winding, Transform::identity(), None);
    framed(px, &round(tx, ty, tw, th, [38.0, 46.0, 34.0, 48.0]), (0xffec5c, 1.0), 0xe0499b, 4.0);
    for (i, s) in t.iter().enumerate() {
        text(px, Pen::Head, s, tx + tw / 2.0 - width(Pen::Head, s, fs) / 2.0, ty + 16.0 + fs * (0.88 + i as f32 * 1.12), fs, 0xc81e1e);
    }
    let mut y = (ty + th).max(168.0) + 46.0;
    for s in wrap(Pen::Body, &l.hook, 34.0, W - 120.0).iter().take(3) {
        text(px, Pen::Body, s, W / 2.0 - width(Pen::Body, s, 34.0) / 2.0, y, 34.0, PEN);
        y += 40.0;
    }
    y - 22.0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn has_a_coloured_picture_for_most_things() {
        let mut miss: Vec<String> = vec![];
        let mut all = 0;
        for (t, _) in crate::lesson::titles() {
            let l = crate::lesson::find(t).unwrap();
            for p in &l.points {
                if !drawn(&p.vis) {
                    for i in split(&p.vis).0 {
                        all += 1;
                        if coloured(&i.1).is_none() {
                            miss.push(i.1);
                        }
                    }
                }
            }
        }
        // look at them: NOTES=folder cargo test --release coloured
        if let Ok(d) = std::env::var("NOTES") {
            for (t, hi) in [("Photosynthesis", false), ("Digestion", true), ("Pythagoras", false), ("Electricity", true)] {
                let l = crate::lesson::find_for(t, if hi { crate::hindi::Lang::Hinglish } else { crate::hindi::Lang::English }).unwrap();
                for (i, p) in crate::tutor::note_pages(&l, crate::lesson::Style::Normal).iter().enumerate() {
                    std::fs::write(format!("{d}/{t}-{i}.png"), p).unwrap();
                }
            }
        }
        miss.sort();
        miss.dedup();
        println!("{} of {all} different things without a picture: {miss:?}", miss.len());
        assert!(miss.len() * 6 < all);
        for n in pack().1.keys() {
            assert!(shapes(n).is_some_and(|s| !s.is_empty()), "{n}");
        }
    }
}
