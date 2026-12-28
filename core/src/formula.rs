//! Maths the way it is written by hand: fractions with a bar, tall integral signs with limits, roots and powers.
use crate::board::{width, Op};

#[derive(Clone, Debug, PartialEq)]
enum Bit {
    Text(String),
    Space,
    /// A sign standing between two things: + − = ×
    Sign(char),
    Group(char, Vec<Bit>),
    /// ∫ or a closing bracket, with its two limits
    Limits(char, Vec<Bit>, Vec<Bit>),
    Over(Vec<Bit>, Vec<Bit>),
    Root(Vec<Bit>),
    Up(Vec<Bit>),
    /// A determinant: rows between two bars
    Grid(Vec<Vec<Vec<Bit>>>),
}
use Bit::*;

const UP: &str = "⁰¹²³⁴⁵⁶⁷⁸⁹⁻⁺ⁿˣᵃ⁽⁾";
const UPS: &str = "0123456789−+nxa()";
const LOW: &str = "₀₁₂₃₄₅₆₇₈₉₋";
const LOWS: &str = "0123456789−";
fn plain(set: &str, to: &str, c: char) -> Option<char> {
    set.chars().position(|x| x == c).and_then(|i| to.chars().nth(i))
}
const NAMES: &[&str] = &["sin", "cos", "tan", "cot", "sec", "cosec", "log", "ln", "lim", "sin⁻¹", "cos⁻¹", "tan⁻¹", "sin²", "cos²", "tan²", "sec²"];
const UNITS: &[(&str, &str)] = &[("m", "s"), ("km", "h"), ("km", "s"), ("m", "s²"), ("g", "cm³"), ("kg", "m³"), ("J", "kg"), ("N", "m²"), ("and", "or")];

/// Is there anything here that a single line of letters shows badly?
pub fn needed(s: &str) -> bool {
    let words = s.split(|c: char| !c.is_ascii_alphabetic()).filter(|w| w.len() > 3).count();
    words < 6 && (s.contains(['∫', '√', 'ˣ']) || s.contains('^') || s.contains('|') && s.contains(';') || parse(s).iter().any(has_over))
}
fn has_over(b: &Bit) -> bool {
    match b { Over(..) | Grid(_) => true, Group(_, v) | Root(v) | Up(v) => v.iter().any(has_over), _ => false }
}
fn parse(s: &str) -> Vec<Bit> {
    let c: Vec<char> = s.chars().collect();
    let mut i = 0;
    seq(&c, &mut i, None)
}
fn closing(c: char) -> Option<char> {
    match c { '(' => Some(')'), '[' => Some(']'), '{' => Some('}'), _ => None }
}
fn limits(c: &[char], i: &mut usize) -> (Vec<Bit>, Vec<Bit>) {
    let mut lo = String::new();
    while let Some(d) = c.get(*i).and_then(|x| plain(LOW, LOWS, *x)) {
        lo.push(d);
        *i += 1;
    }
    let mut hi = vec![];
    if c.get(*i) == Some(&'^') {
        *i += 1;
        hi = power(c, i);
    } else {
        let mut t = String::new();
        while let Some(d) = c.get(*i).and_then(|x| plain(UP, UPS, *x)) {
            t.push(d);
            *i += 1;
        }
        if !t.is_empty() {
            hi = vec![Text(t)];
        }
    }
    (if lo.is_empty() { vec![] } else { vec![Text(lo)] }, hi)
}
/// What stands after ^: a bracket, which then isn't shown, or a run of letters.
fn power(c: &[char], i: &mut usize) -> Vec<Bit> {
    if c.get(*i) == Some(&'(') {
        *i += 1;
        return seq(c, i, Some(')'));
    }
    let mut t = String::new();
    while *i < c.len() && (c[*i].is_alphanumeric() || t.is_empty() && "−-".contains(c[*i])) {
        t.push(c[*i]);
        *i += 1;
    }
    vec![Text(t)]
}
fn seq(c: &[char], i: &mut usize, end: Option<char>) -> Vec<Bit> {
    let mut o: Vec<Bit> = vec![];
    while *i < c.len() {
        let x = c[*i];
        if Some(x) == end {
            *i += 1;
            break;
        }
        // e⁻³ˣ: a run of small letters is one power; x² and tan⁻¹ are fine as they are
        if plain(UP, UPS, x).is_some() {
            let run: String = c[*i..].iter().map_while(|x| plain(UP, UPS, *x)).collect();
            let n = run.chars().count();
            if (n > 1 || "nxa".contains(run.as_str())) && run != "−1" {
                *i += n;
                o.push(Up(vec![Text(run)]));
                continue;
            }
        }
        // |i j k ; 1 −1 1 ; 2 1 2|
        if x == '|' {
            if let Some(k) = c[*i + 1..].iter().position(|x| *x == '|') {
                let inside: String = c[*i + 1..*i + 1 + k].iter().collect();
                if inside.matches(';').count() > 0 {
                    *i += k + 2;
                    o.push(Grid(inside.split(';').map(|r| r.split_whitespace().map(parse).collect()).collect()));
                    continue;
                }
            }
        }
        *i += 1;
        if let Some(e) = closing(x) {
            let v = seq(c, i, Some(e));
            if x == '[' && c.get(*i).is_some_and(|n| plain(LOW, LOWS, *n).is_some()) {
                let (lo, hi) = limits(c, i);
                o.push(Group(x, v));
                o.push(Limits(']', lo, hi));
            } else {
                o.push(Group(x, v));
            }
        } else if x == '∫' {
            let (lo, hi) = limits(c, i);
            o.push(Limits('∫', lo, hi));
        } else if x == '√' {
            let v = if c.get(*i) == Some(&'(') { *i += 1; seq(c, i, Some(')')) } else {
                let mut t = String::new();
                while *i < c.len() && c[*i].is_alphanumeric() && !UP.contains(c[*i]) {
                    t.push(c[*i]);
                    *i += 1;
                }
                vec![Text(t)]
            };
            o.push(Root(v));
        } else if x == '^' {
            o.push(Up(power(c, i)));
        } else if x == ' ' {
            if o.last() != Some(&Space) {
                o.push(Space);
            }
        } else if x == '/' {
            // "a / b" is written with spaces when a line is meant, else a bar
            let top = numerator(&mut o);
            let from = *i;
            let under = denominator(c, i);
            if top.is_empty() || under.is_empty() {
                o.extend(top);
                o.push(Text("/".into()));
                *i = from;
                continue;
            }
            if let ([Text(a)], [Text(b)]) = (&top[..], &under[..]) {
                if UNITS.contains(&(a.as_str(), b.as_str())) || a.ends_with("km") && b == "h" {
                    o.push(Text(format!("{a}/{b}")));
                    continue;
                }
            }
            o.push(Over(bare(top), bare(under)));
        } else if "+−-=×÷·<>≤≥≈→,;:|".contains(x) {
            o.push(Sign(x));
        } else {
            match o.last_mut() {
                Some(Text(t)) => t.push(x),
                _ => o.push(Text(x.into())),
            }
        }
    }
    o
}
/// A bracket around a whole top or bottom isn't needed once there is a bar.
fn bare(mut v: Vec<Bit>) -> Vec<Bit> {
    if v.len() == 1 && matches!(v[0], Group('(', _)) {
        if let Some(Group(_, x)) = v.pop() {
            return x;
        }
    }
    v
}
fn solid(b: &Bit) -> bool {
    matches!(b, Text(_) | Group(..) | Root(_) | Up(_) | Over(..))
}
fn numerator(o: &mut Vec<Bit>) -> Vec<Bit> {
    let mut k = o.len();
    while k > 0 && solid(&o[k - 1]) {
        k -= 1;
    }
    // "sin x/…": the name belongs to it
    while k >= 2 && k < o.len() && o[k - 1] == Space && matches!(&o[k - 2], Text(t) if NAMES.iter().any(|n| t.ends_with(n))) {
        k -= 2;
        while k > 0 && solid(&o[k - 1]) {
            k -= 1;
        }
        // "x sin x/…"
        if k >= 2 && o[k - 1] == Space && matches!(&o[k - 2], Text(t) if t.chars().count() < 3 && t.chars().all(char::is_alphanumeric)) {
            k -= 2;
        }
    }
    o.split_off(k)
}
fn denominator(c: &[char], i: &mut usize) -> Vec<Bit> {
    let from = *i;
    let mut depth = 0;
    let mut j = *i;
    while j < c.len() {
        let x = c[j];
        if closing(x).is_some() {
            depth += 1;
        } else if ")]}".contains(x) {
            if depth == 0 {
                break;
            }
            depth -= 1;
        } else if depth == 0 && !(x.is_alphanumeric() || "√^.".contains(x) || UP.contains(x) || LOW.contains(x)) {
            break;
        }
        j += 1;
    }
    *i = j;
    let mut k = 0;
    let part: Vec<char> = c[from..j].to_vec();
    seq(&part, &mut k, None)
}

/// Something laid out: its width, how far it reaches above and below the line, and the pen strokes.
struct Laid {
    w: f32,
    up: f32,
    down: f32,
    ops: Vec<Op>,
}
fn text(s: &str, fs: f32, c: u32) -> Laid {
    Laid { w: width(s, fs), up: fs * 0.72, down: fs * 0.22, ops: vec![Op::Text { s: s.into(), x: 0.0, y: 0.0, size: fs, c }] }
}
fn stroke(pts: &[(f32, f32)], c: u32, w: f32) -> Op {
    Op::Line { pts: pts.to_vec(), c, w, fill: None }
}
fn put(to: &mut Laid, mut b: Laid, dx: f32, dy: f32) {
    for mut o in b.ops.drain(..) {
        o.shift(dx, dy);
        to.ops.push(o);
    }
    to.up = to.up.max(b.up - dy);
    to.down = to.down.max(b.down + dy);
}
fn lay(v: &[Bit], fs: f32, c: u32) -> Laid {
    let mut o = Laid { w: 0.0, up: fs * 0.72, down: fs * 0.2, ops: vec![] };
    for b in v {
        let x = o.w;
        match b {
            Space => o.w += fs * 0.2,
            Text(t) => {
                let l = text(t, fs, c);
                o.w += l.w;
                put(&mut o, l, x, 0.0);
            }
            Sign(s) => {
                let l = text(&s.to_string(), fs, c);
                o.w += l.w;
                put(&mut o, l, x, 0.0);
            }
            Up(p) => {
                let l = lay(p, fs * 0.62, c);
                o.w += l.w + 2.0;
                put(&mut o, l, x + 1.0, -fs * 0.42);
            }
            Over(a, b) => {
                let k = if fs > 34.0 { 0.8 } else { 0.92 };
                let (a, b) = (lay(a, fs * k, c), lay(b, fs * k, c));
                let w = a.w.max(b.w) + fs * 0.3;
                let bar = -fs * 0.26;
                let (aw, bw, ad, bu) = (a.w, b.w, a.down, b.up);
                o.w += w + fs * 0.12;
                put(&mut o, a, x + fs * 0.06 + (w - aw) / 2.0, bar - fs * 0.08 - ad);
                o.ops.push(stroke(&[(x + fs * 0.06, bar), (x + fs * 0.06 + w * 0.5, bar - 1.5), (x + fs * 0.06 + w, bar)], c, (fs * 0.06).max(2.4)));
                put(&mut o, b, x + fs * 0.06 + (w - bw) / 2.0, bar + fs * 0.1 + bu);
            }
            Root(v) => {
                let l = lay(v, fs, c);
                let (h, d, w) = (l.up + fs * 0.1, l.down, l.w);
                let s = x + fs * 0.42;
                o.ops.push(stroke(&[(x + 2.0, -fs * 0.25), (x + fs * 0.12, -fs * 0.32), (x + fs * 0.24, d * 0.8), (x + fs * 0.38, -h), (s + w + 4.0, -h - 1.0)], c, (fs * 0.06).max(2.4)));
                o.w += fs * 0.42 + w + fs * 0.1;
                o.up = o.up.max(h + 3.0);
                put(&mut o, l, s, 0.0);
            }
            Group(q, v) => {
                let l = lay(v, fs, c);
                let e = closing(*q).unwrap_or(')');
                let tall = l.up + l.down > fs * 1.25;
                if !tall {
                    let a = text(&q.to_string(), fs, c);
                    let aw = a.w;
                    put(&mut o, a, x, 0.0);
                    let w = l.w;
                    put(&mut o, l, x + aw, 0.0);
                    let b = text(&e.to_string(), fs, c);
                    o.w += aw + w + b.w;
                    put(&mut o, b, x + aw + w, 0.0);
                } else {
                    // brackets as tall as what they hold
                    let (t, d, k) = (-l.up - 2.0, l.down + 2.0, fs * 0.2);
                    let curve = |x: f32, s: f32| -> Vec<(f32, f32)> {
                        if *q == '[' { vec![(x + s * k, t), (x, t), (x, d), (x + s * k, d)] } else { (0..=10).map(|i| { let a = i as f32 / 10.0; (x + s * k * (1.0 - (a * std::f32::consts::PI).sin()), t + (d - t) * a) }).collect() }
                    };
                    let w = l.w;
                    o.ops.push(stroke(&curve(x + 4.0, 1.0), c, (fs * 0.06).max(2.4)));
                    put(&mut o, l, x + k + 8.0, 0.0);
                    o.ops.push(stroke(&curve(x + w + k * 2.0 + 12.0, -1.0), c, (fs * 0.06).max(2.4)));
                    o.w += w + k * 2.0 + 18.0;
                    o.up = o.up.max(-t);
                    o.down = o.down.max(d);
                }
            }
            Grid(rows) => {
                let cells: Vec<Vec<Laid>> = rows.iter().map(|r| r.iter().map(|b| lay(b, fs * 0.86, c)).collect()).collect();
                let cols = cells.iter().map(Vec::len).max().unwrap_or(0);
                let wide: Vec<f32> = (0..cols).map(|k| cells.iter().filter_map(|r| r.get(k)).map(|l| l.w).fold(fs * 0.4, f32::max)).collect();
                let (step, n) = (fs * 1.02, cells.len() as f32);
                let top = -fs * 0.26 - n * step / 2.0;
                let total: f32 = wide.iter().map(|w| w + fs * 0.45).sum::<f32>() + fs * 0.1;
                for e in [x + 4.0, x + total + 8.0] {
                    o.ops.push(stroke(&[(e, top), (e + 1.0, top + n * step)], c, (fs * 0.06).max(2.4)));
                }
                for (j, r) in cells.into_iter().enumerate() {
                    let mut cx = x + fs * 0.36;
                    for (k, l) in r.into_iter().enumerate() {
                        let w = l.w;
                        put(&mut o, l, cx + (wide[k] - w) / 2.0, top + (j as f32 + 0.76) * step);
                        cx += wide[k] + fs * 0.45;
                    }
                }
                o.up = o.up.max(-top);
                o.down = o.down.max(top + n * step);
                o.w += total + 16.0;
            }
            Limits(q, lo, hi) => {
                let (lo, hi) = (lay(lo, fs * 0.56, c), lay(hi, fs * 0.56, c));
                let (mut a, mut s) = (0.0, fs * 0.06);
                if *q == '∫' {
                    let (t, d) = (-fs * 1.05, fs * 0.42);
                    let m = x + fs * 0.24;
                    let pts: Vec<(f32, f32)> = vec![(m + fs * 0.2, t + fs * 0.1), (m + fs * 0.12, t), (m + fs * 0.03, t + fs * 0.12), (m, (t + d) / 2.0), (m - fs * 0.03, d - fs * 0.12), (m - fs * 0.12, d), (m - fs * 0.2, d - fs * 0.1)];
                    o.ops.push(stroke(&smooth(&pts), c, (fs * 0.07).max(3.0)));
                    o.up = o.up.max(-t);
                    o.down = o.down.max(d);
                    a = fs * 0.46;
                    s = fs * 0.12;
                }
                let w = lo.w.max(hi.w);
                let (lu, hd) = (lo.up, hi.down);
                put(&mut o, lo, x + a - if *q == '∫' { fs * 0.1 } else { 0.0 }, fs * 0.42 - fs * 0.02 + lu * 0.2);
                put(&mut o, hi, x + a + fs * 0.04, -fs * 0.8 - hd * 0.1);
                o.w += a + w + s;
            }
        }
    }
    o
}
fn smooth(p: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut o = vec![];
    for i in 0..p.len() - 1 {
        let g = |k: isize| p[(i as isize + k).clamp(0, p.len() as isize - 1) as usize];
        let (a, b, c, d) = (g(-1), g(0), g(1), g(2));
        for s in 0..6 {
            let t = s as f32 / 6.0;
            let f = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
            o.push((f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1)));
        }
    }
    o.push(p[p.len() - 1]);
    o
}
/// A line too long for the board is broken before a sign.
fn lines(v: Vec<Bit>, fs: f32, w: f32) -> Vec<Vec<Bit>> {
    let mut out: Vec<Vec<Bit>> = vec![vec![]];
    let mut piece: Vec<Bit> = vec![];
    let push = |out: &mut Vec<Vec<Bit>>, piece: &mut Vec<Bit>| {
        let mut both = out.last().unwrap().clone();
        both.extend(piece.iter().cloned());
        if lay(&both, fs, 0).w > w && !out.last().unwrap().is_empty() {
            while piece.first() == Some(&Space) {
                piece.remove(0);
            }
            out.push(std::mem::take(piece));
        } else {
            *out.last_mut().unwrap() = both;
            piece.clear();
        }
    };
    for b in v {
        if matches!(b, Sign('=' | '+' | '−' | ',' | ';' | '→' | ':')) && !piece.is_empty() {
            push(&mut out, &mut piece);
        }
        // a question in words may also break between words
        let word = matches!(&b, Space) && matches!(piece.last(), Some(Text(t)) if t.chars().count() > 3 && t.chars().all(|c| c.is_ascii_alphabetic()) && !NAMES.contains(&t.as_str()));
        if word {
            push(&mut out, &mut piece);
        }
        piece.push(b);
    }
    push(&mut out, &mut piece);
    out
}
/// Writes one line of maths from (x, y) down. Returns the height used.
pub fn write(t: &str, x: f32, y: f32, w: f32, max: f32, c: u32, o: &mut Vec<Op>) -> f32 {
    let v = parse(t.trim());
    let mut fs = max;
    while lay(&v, fs, c).w > w && fs > max * 0.72 {
        fs -= 2.0;
    }
    let mut l = lines(v.clone(), fs, w);
    while l.iter().any(|l| lay(l, fs, c).w > w) && fs > 22.0 {
        fs -= 2.0;
        l = lines(v.clone(), fs, w);
    }
    let mut at = y;
    for l in l {
        let b = lay(&l, fs, c);
        at += b.up + fs * 0.12;
        for mut p in b.ops {
            p.shift(x, at);
            o.push(p);
        }
        at += b.down + fs * 0.1;
    }
    at - y + 10.0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_tops_and_bottoms() {
        let t = |s: &str| vec![Text(s.into())];
        assert_eq!(parse("1/2"), vec![Over(t("1"), t("2"))]);
        assert!(matches!(&parse("I = sin x/(sin x + cos x)")[4], Over(a, b) if a.len() == 3 && b.len() == 9));
        assert!(matches!(&parse("∫₀^(π/4) log 2 dx")[0], Limits('∫', a, b) if *a == t("0") && matches!(b[0], Over(..))));
        assert_eq!(parse("10 m/s"), vec![Text("10".into()), Space, Text("m/s".into())]);
        assert!(needed("I = ∫ x dx") && needed("3/4 + 1/4 = 1") && !needed("2x + 3 = 7") && !needed("speed = 10 m/s"));
        // never wider than the board
        for s in ["I = ∫₀^(π/4) log 2 dx − ∫₀^(π/4) log(1 + tan x) dx", "= (1/2 × 5/11) / (1/2 × 3/7 + 1/2 × 5/11)", "√(a² − x²)/(x + √(b² − x²))"] {
            let mut o = vec![];
            assert!(write(s, 0.0, 0.0, 632.0, 62.0, 0, &mut o) > 40.0);
            for p in o {
                if let Op::Text { s, x, size, .. } = p {
                    assert!(x + width(&s, size) < 640.0);
                }
            }
        }
    }
}
