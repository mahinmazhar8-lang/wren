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
const UNITS: &[(&str, &str)] = &[("m", "s"), ("km", "h"), ("km", "s"), ("m", "s²"), ("g", "cm³"), ("kg", "m³"), ("J", "kg"), ("N", "m²"), ("g", "mol"), ("mol", "L"), ("N", "m"), ("J", "kg°C"), ("and", "or")];

thread_local!(static SENTENCE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
/// How a unit is said after a number.
const SPOKEN: &[(&str, &str, &str)] = &[
    ("m", "मीटर", "metres"), ("cm", "सेंटीमीटर", "centimetres"), ("mm", "मिलीमीटर", "millimetres"), ("km", "किलोमीटर", "kilometres"),
    ("s", "सेकंड", "seconds"), ("min", "मिनट", "minutes"), ("h", "घंटे", "hours"), ("g", "ग्राम", "grams"), ("kg", "किलोग्राम", "kilograms"), ("mg", "मिलीग्राम", "milligrams"),
    ("N", "न्यूटन", "newtons"), ("kN", "किलोन्यूटन", "kilonewtons"), ("J", "जूल", "joules"), ("kJ", "किलोजूल", "kilojoules"), ("W", "वॉट", "watts"), ("kW", "किलोवॉट", "kilowatts"), ("V", "वोल्ट", "volts"), ("A", "एम्पियर", "amperes"), ("mA", "मिली एम्पियर", "milliamperes"),
    ("Ω", "ओम", "ohms"), ("C", "कूलॉम", "coulombs"), ("Hz", "हर्ट्ज़", "hertz"), ("kHz", "किलोहर्ट्ज़", "kilohertz"), ("Pa", "पास्कल", "pascals"), ("kPa", "किलोपास्कल", "kilopascals"), ("K", "केल्विन", "kelvin"), ("°C", "डिग्री सेल्सियस", "degrees Celsius"), ("T", "टेस्ला", "tesla"), ("F", "फैरड", "farads"),
    ("mol", "मोल", "moles"), ("L", "लीटर", "litres"), ("mL", "मिलीलीटर", "millilitres"), ("ml", "मिलीलीटर", "millilitres"),
    ("m/s", "मीटर पर सेकंड", "metres per second"), ("km/h", "किलोमीटर पर आवर", "kilometres per hour"), ("km/s", "किलोमीटर पर सेकंड", "kilometres per second"), ("m/s²", "मीटर पर सेकंड स्क्वेयर", "metres per second squared"), ("m/s^2", "मीटर पर सेकंड स्क्वेयर", "metres per second squared"),
    ("m²", "मीटर स्क्वेयर", "square metres"), ("cm²", "सेंटीमीटर स्क्वेयर", "square centimetres"), ("m³", "मीटर क्यूब", "cubic metres"), ("cm³", "सेंटीमीटर क्यूब", "cubic centimetres"),
    ("kg/m³", "किलोग्राम पर मीटर क्यूब", "kilograms per cubic metre"), ("g/cm³", "ग्राम पर सेंटीमीटर क्यूब", "grams per cubic centimetre"), ("g/mol", "ग्राम पर मोल", "grams per mole"), ("mol/L", "मोल पर लीटर", "moles per litre"),
    ("N/m", "न्यूटन पर मीटर", "newtons per metre"), ("J/kg", "जूल पर किलोग्राम", "joules per kilogram"), ("J/kg°C", "जूल पर किलोग्राम डिग्री सेल्सियस", "joules per kilogram degree Celsius"), ("N/m²", "न्यूटन पर मीटर स्क्वेयर", "newtons per square metre"),
];
/// Is the thing at k a unit: a number, a space, and then something known?
fn unit(v: &[Bit], k: usize) -> Option<Say> {
    let Text(t) = &v[k] else { return None };
    let t = t.trim_end_matches([',', '.', '?', ';']);
    let number = match v.get(k.checked_sub(2)?)? { Text(n) => n.starts_with(|c: char| c.is_ascii_digit()), Over(..) | Up(_) => true, _ => false };
    (number && matches!(v[k - 1], Space)).then_some(())?;
    SPOKEN.iter().find(|u| u.0 == t).map(|u| Say::Unit(u.1, u.2))
}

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
        // (4R/3)²: the power stands at the top of the bracket
        if "²³".contains(x) && matches!(o.last(), Some(Group(..))) {
            *i += 1;
            o.push(Up(vec![Text(if x == '²' { "2" } else { "3" }.into())]));
            continue;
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
            // sin x/(…) is all of sin x over something; tan π/4 is the tan of π/4
            let top = numerator(&mut o, c.get(*i) == Some(&'('));
            let from = *i;
            let under = denominator(c, i);
            if top.is_empty() || under.is_empty() {
                o.extend(top);
                o.push(Text("/".into()));
                *i = from;
                continue;
            }
            if let ([Text(a)], [Text(b)]) = (&top[..], &under[..]) {
                if UNITS.contains(&(a.as_str(), b.trim_end_matches(['.', '?']))) || a.ends_with("km") && b == "h" {
                    o.push(Text(format!("{a}/{b}")));
                    continue;
                }
            }
            o.push(Over(bare(top), bare(under)));
        } else if "+−-=×÷·<>≤≥≈≠→,;:|".contains(x) {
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
fn numerator(o: &mut Vec<Bit>, names: bool) -> Vec<Bit> {
    let mut k = o.len();
    while k > 0 && solid(&o[k - 1]) {
        k -= 1;
    }
    // "sin x/…": the name belongs to it
    while names && k >= 2 && k < o.len() && o[k - 1] == Space && matches!(&o[k - 2], Text(t) if NAMES.iter().any(|n| t.ends_with(n))) {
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

/// How a sign is read aloud.
#[derive(Clone, Debug, PartialEq)]
pub enum Say {
    /// Letters, a number or a word, read as it stands
    Word(String),
    /// A sign with a name of its own: "plus", "by", "integral"
    Name(&'static str),
    /// A unit behind a number, in Hindi and in English letters: "metre per second"
    Unit(&'static str, &'static str),
    /// Drawn without a word
    Quiet,
}
/// Something laid out: its width, how far it reaches above and below the line, and the pen strokes.
struct Laid {
    /// Which strokes belong together, what they are and how they are read: (first, end, written, spoken).
    toks: Vec<(usize, usize, String, Say)>,
    w: f32,
    up: f32,
    down: f32,
    ops: Vec<Op>,
}
fn text(s: &str, fs: f32, c: u32) -> Laid {
    Laid { toks: vec![], w: width(s, fs), up: fs * 0.72, down: fs * 0.22, ops: vec![Op::Text { s: s.into(), x: 0.0, y: 0.0, size: fs, c }] }
}
fn stroke(pts: &[(f32, f32)], c: u32, w: f32) -> Op {
    Op::Line { pts: pts.to_vec(), c, w, fill: None }
}
fn put(to: &mut Laid, mut b: Laid, dx: f32, dy: f32) {
    let n = to.ops.len();
    to.toks.extend(b.toks.drain(..).map(|(a, e, t, s)| (a + n, e + n, t, s)));
    for mut o in b.ops.drain(..) {
        o.shift(dx, dy);
        to.ops.push(o);
    }
    to.up = to.up.max(b.up - dy);
    to.down = to.down.max(b.down + dy);
}
/// The words a run of letters falls into: "2xy" is 2, x, y; "E₁" is E, 1; "sin²" is sin, squared.
fn pieces(t: &str) -> Vec<String> {
    let mut o: Vec<String> = vec![];
    let kind = |c: char| if c.is_ascii_digit() || c == '.' { 0 } else if LOW.contains(c) { 1 } else if UP.contains(c) { 2 } else if c.is_ascii_alphabetic() { 3 } else { 4 };
    let mut last = 9;
    for c in t.chars() {
        let k = kind(c);
        if k == last && k < 4 {
            o.last_mut().unwrap().push(c);
        } else {
            o.push(c.into());
        }
        last = k;
    }
    // letters that are no word are separate quantities
    o.into_iter().flat_map(|w| {
        let word = NAMES.contains(&w.as_str()) || w == "IF" || w == "dx" || w.len() > 3 || ["and", "the", "is", "of", "to", "at", "in", "on", "it", "for", "by", "red", "bag", "was", "one", "or", "from", "ka", "ki", "ke", "ko", "se", "me", "hai", "ho", "par", "aur", "kis", "kya", "ek", "do", "mai", "km", "cm", "kg", "th", "st", "nd", "rd", "AP", "GP", "HCF", "LCM", "log", "are", "an", "as", "its", "how", "two", "has", "if", "not", "sum", "sin", "cos", "tan", "cot", "sec", "II", "III", "find", "area", "max", "min", "that", "with"].contains(&w.to_lowercase().as_str());
        if w.chars().all(|c| c.is_ascii_alphabetic()) && w.len() > 1 && !word { w.chars().map(|c| c.to_string()).collect::<Vec<_>>() } else { vec![w] }
    }).collect()
}
fn said(w: &str) -> Say {
    match w {
        "²" => Say::Name("squared"),
        "³" => Say::Name("cubed"),
        "⁻¹" => Say::Name("inverse"),
        "′" => Say::Name("dash"),
        _ if w.chars().all(|c| LOW.contains(c)) => Say::Word(w.chars().filter_map(|c| plain(LOW, LOWS, c)).collect()),
        _ if w.chars().all(|c| UP.contains(c)) => Say::Word(format!("^{}", w.chars().filter_map(|c| plain(UP, UPS, c)).collect::<String>())),
        _ => Say::Word(w.into()),
    }
}
fn sign(c: char) -> Say {
    Say::Name(match c { '+' => "plus", '−' | '-' => "minus", '=' => "equal", '×' => "into", '÷' => "divided", '·' => "dot", '<' => "less", '>' => "greater", '≤' => "lesseq", '≥' => "greatereq", '≈' => "about", '≠' => "unequal", '→' => "so", _ => return Say::Quiet })
}
fn lay(v: &[Bit], fs: f32, c: u32) -> Laid {
    let mut o = Laid { toks: vec![], w: 0.0, up: fs * 0.72, down: fs * 0.2, ops: vec![] };
    for (k, b) in v.iter().enumerate() {
        let x = o.w;
        match b {
            Space => o.w += fs * 0.2,
            Text(t) if unit(v, k).is_some() => {
                let mut l = text(t, fs, c);
                l.toks = vec![(0, 1, t.clone(), unit(v, k).unwrap_or(Say::Quiet))];
                o.w += l.w;
                put(&mut o, l, x, 0.0);
            }
            // "car", "bus": in a sentence three letters with a vowel are a word, not c × a × r
            Text(t) if SENTENCE.with(|s| s.get()) && t.len() == 3 && t.chars().all(|c| c.is_ascii_alphabetic()) && t[1..].chars().all(|c| c.is_ascii_lowercase()) && t.to_lowercase().contains(['a', 'e', 'i', 'o', 'u']) && t != "abc" => {
                let mut l = text(t, fs, c);
                l.toks = vec![(0, 1, t.clone(), said(t))];
                o.w += l.w;
                put(&mut o, l, x, 0.0);
            }
            Text(t) => {
                for w in pieces(t) {
                    let mut l = text(&w, fs, c);
                    l.toks = vec![(0, 1, w.clone(), said(&w))];
                    let x = o.w;
                    o.w += l.w;
                    put(&mut o, l, x, 0.0);
                }
            }
            Sign(s) => {
                let mut l = text(&s.to_string(), fs, c);
                l.toks = vec![(0, 1, s.to_string(), sign(*s))];
                o.w += l.w;
                put(&mut o, l, x, 0.0);
            }
            Up(p) => {
                let mut l = lay(p, fs * 0.62, c);
                match &p[..] {
                    [Text(t)] if t == "2" || t == "3" => l.toks[0].3 = Say::Name(if t == "2" { "squared" } else { "cubed" }),
                    _ => l.toks.insert(0, (0, 0, "^".into(), Say::Name("power"))),
                }
                let lift = if matches!(v.iter().position(|q| std::ptr::eq(q, b)).and_then(|k| k.checked_sub(1)).map(|k| &v[k]), Some(Group(..))) { (o.up - fs * 0.45).max(fs * 0.42) } else { fs * 0.42 };
                o.w += l.w + 2.0;
                put(&mut o, l, x + 1.0, -lift);
            }
            Over(a, b) => {
                let k = if fs > 34.0 { 0.8 } else { 0.92 };
                let (a, b) = (lay(a, fs * k, c), lay(b, fs * k, c));
                // the bar between two fractions is the longest one
                let deep = a.toks.iter().chain(&b.toks).any(|t| t.2 == "/");
                let w = a.w.max(b.w) + fs * if deep { 0.9 } else { 0.3 };
                let bar = -fs * 0.26;
                let (aw, bw, ad, bu) = (a.w, b.w, a.down, b.up);
                o.w += w + fs * 0.12;
                let big = a.toks.len() > 2 || b.toks.len() > 2;
                put(&mut o, a, x + fs * 0.06 + (w - aw) / 2.0, bar - fs * 0.08 - ad);
                o.toks.push((o.ops.len(), o.ops.len() + 1, "/".into(), Say::Name(if big { "upon" } else { "by" })));
                o.ops.push(stroke(&[(x + fs * 0.06, bar), (x + fs * 0.06 + w * 0.5, bar - 1.5), (x + fs * 0.06 + w, bar)], c, (fs * 0.06).max(2.4)));
                put(&mut o, b, x + fs * 0.06 + (w - bw) / 2.0, bar + fs * 0.1 + bu);
            }
            Root(v) => {
                let l = lay(v, fs, c);
                let (h, d, w) = (l.up + fs * 0.1, l.down, l.w);
                let s = x + fs * 0.42;
                o.toks.push((o.ops.len(), o.ops.len() + 1, "√".into(), Say::Name("root")));
                o.ops.push(stroke(&[(x + 2.0, -fs * 0.25), (x + fs * 0.12, -fs * 0.32), (x + fs * 0.24, d * 0.8), (x + fs * 0.38, -h), (s + w + 4.0, -h - 1.0)], c, (fs * 0.06).max(2.4)));
                o.w += fs * 0.42 + w + fs * 0.1;
                o.up = o.up.max(h + 3.0);
                put(&mut o, l, s, 0.0);
            }
            Group(q, v) => {
                let l = lay(v, fs, c);
                // "(4R − 6h)" is said with its bracket, "f(x)" and "log(1 + x)" are not
                let sum = v.iter().any(|b| matches!(b, Sign('+' | '−' | '-')));
                let after = o.toks.last().map(|t| t.2.clone()).unwrap_or_default();
                let quiet = !sum || NAMES.contains(&after.as_str()) || o.toks.is_empty() || after == "⁻¹" || after == "=";
                let open = if quiet { Say::Quiet } else { Say::Name("bracket") };
                let e = closing(*q).unwrap_or(')');
                let tall = l.up + l.down > fs * 1.25;
                if !tall {
                    let mut a = text(&q.to_string(), fs, c);
                    a.toks = vec![(0, 1, q.to_string(), open)];
                    let aw = a.w;
                    put(&mut o, a, x, 0.0);
                    let w = l.w;
                    put(&mut o, l, x + aw, 0.0);
                    let mut b = text(&e.to_string(), fs, c);
                    b.toks = vec![(0, 1, e.to_string(), Say::Quiet)];
                    o.w += aw + w + b.w;
                    put(&mut o, b, x + aw + w, 0.0);
                } else {
                    // brackets as tall as what they hold
                    let (t, d, k) = (-l.up - 2.0, l.down + 2.0, fs * 0.2);
                    let curve = |x: f32, s: f32| -> Vec<(f32, f32)> {
                        if *q == '[' { vec![(x + s * k, t), (x, t), (x, d), (x + s * k, d)] } else { (0..=10).map(|i| { let a = i as f32 / 10.0; (x + s * k * (1.0 - (a * std::f32::consts::PI).sin()), t + (d - t) * a) }).collect() }
                    };
                    let w = l.w;
                    o.toks.push((o.ops.len(), o.ops.len() + 1, q.to_string(), open));
                    o.ops.push(stroke(&curve(x + 4.0, 1.0), c, (fs * 0.06).max(2.4)));
                    put(&mut o, l, x + k + 8.0, 0.0);
                    o.toks.push((o.ops.len(), o.ops.len() + 1, e.to_string(), Say::Quiet));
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
                    o.toks.push((o.ops.len(), o.ops.len() + 1, "|".into(), if e < x + 5.0 { Say::Name("determinant") } else { Say::Quiet }));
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
                let (lo, mut hi) = (lay(lo, fs * 0.56, c), lay(hi, fs * 0.56, c));
                if !lo.toks.is_empty() && !hi.toks.is_empty() {
                    hi.toks.insert(0, (0, 0, "to".into(), Say::Name("to")));
                    if let Some(t) = hi.toks.last_mut() {
                        if let Say::Word(w) = &mut t.3 {
                            w.push(',');
                        }
                    }
                }
                let (mut a, mut s) = (0.0, fs * 0.06);
                if *q == '∫' {
                    let (t, d) = (-fs * 1.05, fs * 0.42);
                    let m = x + fs * 0.24;
                    let pts: Vec<(f32, f32)> = vec![(m + fs * 0.2, t + fs * 0.1), (m + fs * 0.12, t), (m + fs * 0.03, t + fs * 0.12), (m, (t + d) / 2.0), (m - fs * 0.03, d - fs * 0.12), (m - fs * 0.12, d), (m - fs * 0.2, d - fs * 0.1)];
                    o.toks.push((o.ops.len(), o.ops.len() + 1, "∫".into(), Say::Name("integral")));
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
        // "I =" is never torn apart: the line is written smaller instead
        let stub = lay(out.last().unwrap(), fs, 0).w < w * 0.24 && out.len() == 1;
        if lay(&both, fs, 0).w > w && !out.last().unwrap().is_empty() && !stub {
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
        if matches!(b, Sign('=' | '+' | '−' | '→')) && piece.iter().any(|p| !matches!(p, Space | Sign(_))) {
            push(&mut out, &mut piece);
        }
        // a question in words may also break between words
        let comma = matches!(&b, Space) && matches!(piece.last(), Some(Sign(',' | ';')));
        let word = comma || matches!(&b, Space) && matches!(piece.last(), Some(Text(t)) if t.chars().count() > 3 && t.chars().all(|c| c.is_ascii_alphabetic()) && !NAMES.contains(&t.as_str()));
        if word {
            push(&mut out, &mut piece);
        }
        piece.push(b);
    }
    push(&mut out, &mut piece);
    out
}
/// One thing the pencil writes, with the word that belongs to it.
#[derive(Clone)]
pub struct Tok {
    pub ops: Vec<Op>,
    pub text: String,
    pub say: Say,
    /// left, top, right, bottom
    pub at: (f32, f32, f32, f32),
}
/// A line of maths or words, laid out from (x, y) down, in the order it is written and said. Also the height used.
pub fn dictate(t: &str, x: f32, y: f32, w: f32, max: f32, c: u32) -> (Vec<Tok>, f32) {
    let mut v = parse(t.trim());
    if t.contains('→') {
        // 2 C in a reaction is two atoms, not coulombs
        let near: Vec<bool> = (0..v.len()).map(|i| i > 0 && i + 1 < v.len() && matches!((&v[i - 1], &v[i], &v[i + 1]), (Text(a), Space, Text(b)) if a.chars().all(|c| c.is_ascii_digit()) && b.starts_with(|c: char| c.is_ascii_uppercase()))).collect();
        let mut i = 0;
        v.retain(|_| { i += 1; !near[i - 1] });
    }
    let wordy = t.split(|c: char| !c.is_ascii_alphabetic()).filter(|w| w.len() > 3).count() > 4;
    SENTENCE.with(|s| s.set(wordy));
    let mut fs = if wordy { max * 0.74 } else { max };
    while !wordy && lay(&v, fs, c).w > w && fs > max * 0.74 {
        fs -= 2.0;
    }
    let mut l = lines(v.clone(), fs, w);
    while l.iter().any(|l| lay(l, fs, c).w > w) && fs > 24.0 {
        fs -= 2.0;
        l = lines(v.clone(), fs, w);
    }
    let mut out = vec![];
    let mut at = y;
    for l in l {
        let mut b = lay(&l, fs, c);
        at += b.up + fs * 0.12;
        b.ops.iter_mut().for_each(|o| o.shift(x, at));
        for (i, j, text, say) in b.toks {
            let ops: Vec<Op> = b.ops[i..j].to_vec();
            let mut r = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
            for o in &ops {
                let q = o.bounds();
                r = (r.0.min(q.0), r.1.min(q.1), r.2.max(q.2), r.3.max(q.3));
            }
            // Al + O₂ gives Al₂O₃
            let say = if text == "→" && t.contains(['₂', '₃', '₄']) { Say::Unit("गिव्स", "gives") } else { say };
            out.push(Tok { ops, text, say, at: r });
        }
        at += b.down + fs * 0.16;
    }
    SENTENCE.with(|s| s.set(false));
    (out, at - y + 12.0)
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
        assert_eq!(parse("tan π/4"), vec![Text("tan".into()), Space, Over(t("π"), t("4"))]);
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
