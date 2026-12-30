//! Reads a school question, works it out exactly and explains every step. No AI model involved.
//! If it isn't sure what is being asked it returns None, and the chat model answers instead.
use crate::{maths::*, science};

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Step {
    /// What we do and why, in words.
    pub say: String,
    /// The line of maths it leads to.
    pub show: String,
    /// The reason, or what students get wrong here.
    pub why: String,
    /// A figure to draw while the reason is told: `region:` or `figure:`, see `board::draw`.
    pub draw: String,
}
pub fn st(say: impl Into<String>, show: impl Into<String>) -> Step {
    Step { say: say.into(), show: show.into(), why: String::new(), draw: String::new() }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub enum Pic {
    #[default]
    None,
    /// Things to count: 3 apples + 2 apples
    Count(u32, char, u32),
    /// A curve with marked points.
    Plot(E1, Vec<(f64, f64)>),
    /// n of d slices
    Pie(u32, u32),
    /// triangle, circle, rectangle… with side labels
    Shape(&'static str, Vec<String>),
}
/// A function of x, kept as an expression.
#[derive(Clone, Debug, PartialEq)]
pub struct E1(pub E);

#[derive(Clone, Debug, Default)]
pub struct Solved {
    pub title: String,
    pub topic: &'static str,
    pub steps: Vec<Step>,
    pub answer: String,
    pub check: String,
    /// The simplest way to remember this kind of question.
    pub tip: &'static str,
    pub pic: Pic,
    /// What was asked, for the board.
    pub question: String,
    /// How to see which method to use.
    pub idea: String,
    /// The mistake most people make.
    pub trap: String,
    /// Made by the method for exactly this kind of question.
    pub of: bool,
    /// One to try alone, and its answer.
    pub practice: (String, String),
}
fn done(topic: &'static str, title: impl Into<String>, steps: Vec<Step>, answer: impl Into<String>, tip: &'static str) -> Option<Solved> {
    Some(Solved { title: title.into(), topic, steps, answer: answer.into(), tip, ..Default::default() })
}

pub fn solve(question: &str) -> Option<Solved> {
    let q = question.trim();
    if q.len() > 900 || !q.chars().any(|c| c.is_ascii_digit() || "=∫√^".contains(c)) && !mathy_words(q) {
        return science::facts(q);
    }
    // The engine stops itself with a panic when numbers get out of hand; that only means "not solved".
    static QUIET: std::sync::Once = std::sync::Once::new();
    thread_local!(static WORKING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
    QUIET.call_once(|| {
        let usual = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |i| {
            if !WORKING.with(|w| w.get()) {
                usual(i)
            }
        }));
    });
    WORKING.with(|w| w.set(true));
    let r = std::panic::catch_unwind(|| inner(q)).ok().flatten();
    WORKING.with(|w| w.set(false));
    // a proof, a reason or a number of places isn't answered by working out a number that stands in the question
    let more = crate::rational::asks_more(q);
    r.filter(|s| !(more && !s.of && ["Numbers", "Algebra"].contains(&s.topic))).filter(|s| !s.answer.contains("undefined") && !s.answer.contains("NaN")).map(|mut s| {
        if !s.of {
            s = crate::twelve::write_out(s);
        }
        if q.chars().count() < 330 {
            s.question = crate::photo::plain(q).trim().trim_end_matches("solve karo").trim().replace(">=", "≥").replace("<=", "≤").replace(" - ", " − ").replace("-->", "→").replace("->", "→");
            if s.topic.starts_with("Chem") {
                s.question = science::low_digits(&s.question);
            }
        }
        s
    })
}
fn mathy_words(q: &str) -> bool {
    let l = q.to_lowercase();
    ["dice", " die ", "differential", "volume", "derivative", "differentiate", "integrate", "integral", "factor", "expand", "simplify", "limit of", "balance", "atomic", "molar mass", "electron config", "sin", "cos", "tan", "arrangements", "-->", "->"].iter().any(|w| l.contains(w))
}

/// Amounts described by comparing them ("4 more than its width") need an equation, not a formula.
pub fn compares(l: &str) -> bool {
    let l = format!(" {} ", l.to_lowercase().replace([',', '.', '?'], " "));
    [
        " more than ", " less than ", " longer than ", " shorter than ", " greater than ", " times as ", " times the ", " twice ", " double ", " thrice ", " older ", " younger ", " as many ", " as much ", " each other ", " towards ", " opposite direction", " same direction", " remaining ", " exactly ", " at least ", " at most ",
        " independent", " respectively", " other ", " another ", " increases by ", " decreases by ", " is increased ", " is decreased ", " doubles", " halves", " doubled", " halved", " what factor", " in terms of ", " ratio ",
    ]
    .iter()
    .any(|w| l.contains(w))
}

fn inner(q: &str) -> Option<Solved> {
    if let Some(s) = crate::rational::solve(q) {
        return Some(s);
    }
    let q = &crate::twelve::limits_last(q);
    let q = q.as_str();
    let low = words_to_signs(q);
    let l = low.as_str();
    if let Some(s) = crate::twelve::solve(q, l) {
        return Some(s);
    }
    // unsolved ones must not fall through to a rule that reads only half the question
    let low = q.to_lowercase();
    let slope = low.split_once("dy/dx").and_then(|(_, r)| r.split_once('=')).is_some_and(|(l, _)| l.contains('y'));
    if slope || any(&low, &["differential equation", "shortest distance", "subject to"]) && !l.contains("distance between the points") {
        return None;
    }
    if any(&low, &["∫", "integral of", "integrate "]) {
        return calculus(l);
    }
    if let Some(s) = ladder(l).or_else(|| scaled_determinant(q)).or_else(|| direction(q)).or_else(|| train(l)).or_else(|| profit(q)) {
        return Some(s);
    }
    // |A| is a determinant here, not "the size of A"
    if any(l, &["matrix", "matrices", "determinant"]) {
        return matrices(l);
    }
    chemistry_first(q)
        .or_else(|| calculus(l))
        .or_else(|| matrices(l))
        .or_else(|| statistics(l))
        .or_else(|| counting(l))
        .or_else(|| sequences(l))
        .or_else(|| whole_numbers(l))
        .or_else(|| coordinates(l))
        .or_else(|| half_life(l))
        .or_else(|| if compares(q) || l.contains("half-life") || l.split_whitespace().count() > 45 { None } else { percent(l) })
        .or_else(|| science::convert(l))
        .or_else(|| if compares(q) && !q.to_lowercase().contains("right triangle") { None } else { science::formula(q) })
        .or_else(|| number_stories(l))
        .or_else(|| systems(l))
        .or_else(|| algebra_verbs(l))
        .or_else(|| equation(l))
        .or_else(|| if compares(q) { None } else { proportion(l) })
        .or_else(|| if compares(&q.to_lowercase().replace(" another ", " ").replace("at least", "")) || story_trap(q) { None } else { story(l) })
        .or_else(|| arithmetic(l))
        .or_else(|| science::facts(q))
}
fn chemistry_first(q: &str) -> Option<Solved> {
    science::chemistry(q)
}

// ---------- finding the maths inside a sentence ----------

fn words_to_signs(q: &str) -> String {
    let mut s = format!(" {} ", q.replace('\n', " ").to_lowercase()).replace(" divided by ", " ÷ ");
    s = tidy(&s);
    for (a, b) in [
        (" what's ", " what is "), ("whats ", "what is "), (" the square root of ", " sqrt "), (" square root of ", " sqrt "), (" the cube root of ", " cbrt "), (" cube root of ", " cbrt "), (" root over ", " sqrt "),
        (" squared", "^2"), (" cubed", "^3"), (" to the power of ", "^"), (" to the power ", "^"), (" raised to the power of ", "^"), (" raised to ", "^"), (" multiplied by ", " * "), (" times ", " * "),
        (" divided by ", " / "), (" plus ", " + "), (" minus ", " - "), (" is equal to ", " = "), (" equals to ", " = "), (" equals ", " = "), (" equal to ", " = "), (" per cent", "%"), (" percent", "%"), ("percentage", "percent"),
        (" degrees", "°"), (" degree", "°"), (" theta", " θ"), (" natural log of ", " ln "), (" sine ", " sin "), (" cosine ", " cos "), (" tangent of ", " tan "), (" sin of ", " sin "), (" cos of ", " cos "), (" tan of ", " tan "),
        (" log base ", " log_"), ("factorial", "!"), (" x ", " x "),
    ] {
        s = s.replace(a, b);
    }
    // "3 x 4" between numbers means times
    let w: Vec<&str> = s.split_whitespace().collect();
    let numy = |t: &str| t.chars().all(|c| c.is_ascii_digit() || c == '.') && !t.is_empty();
    let mut o: Vec<String> = vec![];
    for (i, t) in w.iter().enumerate() {
        if *t == "x" && i > 0 && numy(w[i - 1]) && w.get(i + 1).is_some_and(|n| numy(n.trim_end_matches(['?', '.', '=', ',']))) {
            o.push("*".into());
        } else if t.contains('x') && t.split('x').count() == 2 && t.split('x').all(|p| numy(p.trim_end_matches(['?', '=']))) {
            o.push(t.replace('x', "*")); // 12x4
        } else {
            o.push(t.to_string());
        }
    }
    o.join(" ")
}

/// Is this word part of a formula rather than of the sentence?
fn is_maths(w: &str) -> bool {
    let t = w.trim_matches(|c| "?.,;:!".contains(c));
    if t.is_empty() {
        return false;
    }
    // "km/h" is a unit, not k times m over h
    let bare = t.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
    if bare.chars().count() > 1 && science::is_unit(bare) {
        return false;
    }
    let letters: String = t.chars().filter(|c| c.is_alphabetic()).collect();
    if letters.len() <= 1 {
        return true;
    }
    let mut left = t.to_string();
    for f in ["arcsin", "arccos", "arctan", "cosec", "sqrt", "cbrt", "sin", "cos", "tan", "sec", "csc", "cot", "log", "ln", "exp", "pi", "dx", "dy", "dt"] {
        left = left.replace(f, "#");
    }
    if left.contains('#') && !left.chars().any(char::is_alphabetic) {
        return true;
    }
    // "2xy+3" yes, "for" no
    let run = left.split(|c: char| !c.is_alphabetic()).map(|r| r.chars().count()).max().unwrap_or(0);
    let signs = t.chars().any(|c| c.is_ascii_digit() || "+-*/^=()".contains(c));
    run <= 2 && signs && !t.ends_with("th") && !["1st", "2nd", "3rd"].contains(&t) || left.contains('#') && run <= 1
}

/// The longest stretch of the message that is all maths.
fn formula_in(s: &str) -> Option<String> {
    let w: Vec<&str> = s.split_whitespace().collect();
    let mut best: Option<String> = None;
    let mut i = 0;
    while i < w.len() {
        if !is_maths(w[i]) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < w.len() && is_maths(w[j]) {
            j += 1;
            if w[j - 1].ends_with([',', ';', '?', ':']) {
                break;
            }
        }
        // drop stray articles at the edges: "a", "i"
        let (mut a, mut b) = (i, j);
        while a < b && ["a", "i"].contains(&w[a]) && a + 1 < b && is_maths(w[a + 1]) && !w[a + 1].starts_with(['+', '-', '*', '/', '=', '^']) || a < b && ["=", "*", "/", ":"].contains(&w[a]) {
            a += 1;
        }
        while b > a && ["a", "i", "="].contains(&w[b - 1].trim_matches('?')) && b - a > 1 && !w[b - 2].ends_with(['=', '+', '-', '*', '/']) {
            b -= 1;
        }
        let t = w[a..b].join(" ").trim_matches(|c: char| "?.,;: ".contains(c)).to_string();
        if t.len() > best.as_ref().map_or(0, |x| x.len()) && t.chars().any(|c| c.is_alphanumeric()) {
            best = Some(t);
        }
        i = j.max(i + 1);
    }
    best
}
pub(crate) fn after<'a>(s: &'a str, keys: &[&str]) -> Option<&'a str> {
    keys.iter().filter_map(|k| s.find(k).map(|i| &s[i + k.len()..])).next()
}
pub(crate) fn any(s: &str, keys: &[&str]) -> bool {
    keys.iter().any(|k| s.contains(k))
}
/// All plain numbers, in order. A minus only counts when it touches the number and follows a space or bracket.
pub fn numbers(s: &str) -> Vec<Rat> {
    let c: Vec<char> = s.chars().collect();
    let (mut i, mut o) = (0, vec![]);
    while i < c.len() {
        if c[i].is_ascii_digit() || c[i] == '.' && c.get(i + 1).is_some_and(char::is_ascii_digit) {
            let a = i;
            while i < c.len() && (c[i].is_ascii_digit() || c[i] == '.' && c.get(i + 1).is_some_and(char::is_ascii_digit)) {
                i += 1;
            }
            let before = a.checked_sub(1).map(|k| c[k]);
            let m = before == Some('-') && (a < 2 || !c[a - 2].is_alphanumeric() && c[a - 2] != ')');
            if before.is_some_and(char::is_alphabetic) {
                continue; // H2, x1
            }
            if let Some(mut q) = Rat::parse(&c[a..i].iter().collect::<String>()) {
                // 3/4 as one number
                if c.get(i) == Some(&'/') && c.get(i + 1).is_some_and(char::is_ascii_digit) {
                    let b = i + 1;
                    let mut j = b;
                    while j < c.len() && c[j].is_ascii_digit() {
                        j += 1;
                    }
                    if let Some(d) = Rat::parse(&c[b..j].iter().collect::<String>()).filter(|d| d.n != 0) {
                        q = q / d;
                        i = j;
                    }
                }
                o.push(if m { -q } else { q });
            }
        } else {
            i += 1;
        }
    }
    o
}
pub(crate) fn var_of(e: &E) -> Option<char> {
    let mut v = vec![];
    e.vars(&mut v);
    ['x', 'y', 'z', 't', 'n'].into_iter().find(|c| v.contains(c)).or(v.first().copied())
}
/// "= 3/4 (0.75)"
pub fn both(e: &E) -> String {
    let s = show(e);
    let x = e.f();
    match e {
        E::N(q) if q.is_int() => s,
        E::N(q) => match q.decimal() {
            Some(d) if q.d > 12 || q.d == 10 => d,
            Some(d) => format!("{s} = {d}"),
            None => format!("{s} ≈ {}", num(x)),
        },
        _ if x.is_finite() => format!("{s} ≈ {}", num(x)),
        _ => s,
    }
}
pub fn nice(q: Rat) -> String {
    q.decimal().filter(|_| q.d > 12 || q.d == 10 || q.d == 5).unwrap_or(q.nice())
}

// ---------- calculus ----------

fn calculus(l: &str) -> Option<Solved> {
    // in Indian school books "log" in calculus is the natural one
    let l = &if any(l, &["log_", "base", "log10"]) { l.to_string() } else { l.replace("log ", "ln ").replace("log(", "ln(").replace("log|", "ln|") };
    let l = l.as_str();
    let deriv = any(l, &["derivative", "differentiate", "d/dx", "dy/dx", "differential of"]);
    // "definite integrals" is a topic, not "the integral of s"
    if any(l, &["integrals", "derivatives"]) && !l.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    let integral = any(l, &["integrate", "integral", "antiderivative", "∫", "area under"]);
    if any(l, &["limit of", "lim ", "limit "]) && l.contains("->") | l.contains('→') | any(l, &["approaches", "tends to", "goes to"]) {
        return limit(l);
    }
    let strip = |s: &str| {
        let mut s = s.to_string();
        for w in ["d/dx", "dy/dx", "with respect to x", "with respect to t", "w.r.t x", "w.r.t. x", "wrt x", "∫", "f(x) =", "f(x)=", "y =", "y=", " dx", " dt", "the function", "second", "third"] {
            s = s.replace(w, " ");
        }
        s
    };
    if integral {
        let body = after(l, &["∫", "integral of", "integrate", "antiderivative of", "area under", "integral"])?;
        // limits: "from 0 to 3", "between 0 and 3", "∫_0^3"
        let (mut body, mut ends) = (body.to_string(), None);
        for (a, b) in [(" from ", " to "), (" between ", " and ")] {
            if let Some((f, r)) = body.clone().rsplit_once(a) {
                if let Some((lo, hi)) = r.split_once(b) {
                    let clean = |s: &str| read(s.replace("x =", "").replace("x=", "").trim_matches(|c: char| "?., ".contains(c))).map(|t| t.e());
                    if let (Some(lo), Some(hi)) = (clean(lo), clean(hi)) {
                        ends = Some((lo, hi));
                        body = f.to_string();
                    }
                }
            }
        }
        if let Some(r) = body.trim_start().strip_prefix('_') {
            let (lo, r) = r.split_once('^')?;
            let (hi, f) = r.split_once(' ')?;
            ends = Some((read(lo)?.e(), read(hi)?.e()));
            body = f.to_string();
        }
        let f = formula_in(&strip(&body)).and_then(|s| read(&s))?.e();
        let c = var_of(&f).unwrap_or('x');
        if let Some(s) = ends.as_ref().and_then(|(lo, hi)| crate::twelve::famous(&f, lo, hi)) {
            return Some(s);
        }
        let (g, rules) = integrate(&f, c)?;
        let method = crate::twelve::working(&f, c);
        let mut steps = vec![st("This is what we need to integrate.", format!("∫ {} d{c}", paren(&f)))];
        if let Some((w, _)) = &method {
            steps.extend(w.clone());
            steps.push(st("Put everything together.", format!("F({c}) = {}", show(&g))));
        } else {
            if rules.contains(&"partial fractions") || rules.contains(&"completing the square") || matches!(f, E::Pow(..) | E::Mul(..)) && expand(&f) != f {
                steps.push(st("Rewrite it so each part is easy.", format!("Use {}", rules.join(", then "))));
            }
            if let E::Add(v) = &expand(&f) {
                if v.len() < 6 && rules.iter().all(|r| ["power rule", "constant rule", "log rule", "exponential rule", "trig rule"].contains(r)) {
                    for t in sorted(v) {
                        if let Some((i, r)) = integrate(&t, c) {
                            steps.push(st(format!("Integrate {} on its own ({}).", show(&t), r.first().unwrap_or(&"power rule")), format!("∫ {} d{c} = {}", show(&t), show(&i))));
                        }
                    }
                } else {
                    steps.push(st(format!("Use the {}.", rules.join(", then the ")), format!("F({c}) = {}", show(&g))));
                }
            } else {
                steps.push(st(rule_note(&rules), format!("F({c}) = {}", show(&g))));
            }
        }
        let tip = "Integrating is the opposite of differentiating. Differentiate your answer: you should get the question back.";
        return match ends {
            None => {
                steps.push(st("Add C, because any constant disappears when you differentiate.", format!("{} + C", show(&g))));
                let mut s = done("Calculus", format!("Integrate {}", show(&f)), steps, format!("{} + C", show(&g)), tip)?;
                s.check = format!("Differentiating {} gives back {}.", show(&g), show(&f));
                crate::twelve::teach(&mut s, method.map(|m| m.1));
                Some(s)
            }
            Some((lo, hi)) => {
                // never integrate across a point where the curve blows up
                let (a, b) = (lo.f(), hi.f());
                if (0..=200).any(|i| !f.at(c, a + (b - a) * (i as f64 + 0.013) / 201.0).is_finite()) || !g.at(c, a).is_finite() || !g.at(c, b).is_finite() {
                    return None;
                }
                let (u, d) = (g.sub(c, &hi), g.sub(c, &lo));
                let v = expand(&sub_(u.clone(), d.clone()));
                let simpson: f64 = (0..2000).map(|i| f.at(c, a + (b - a) * (i as f64 + 0.5) / 2000.0)).sum::<f64>() * (b - a) / 2000.0;
                if (simpson - v.f()).abs() > 1e-3 * (1.0 + v.f().abs()) {
                    return None;
                }
                steps.push(st(format!("Put in the top limit, {}.", show(&hi)), format!("F({}) = {}", show(&hi), show(&u))));
                steps.push(st(format!("Put in the bottom limit, {}.", show(&lo)), format!("F({}) = {}", show(&lo), show(&d))));
                steps.push(st("Take the bottom away from the top.", format!("{} − {} = {}", show(&u), if show(&d).starts_with('−') || matches!(d, E::Add(_)) { format!("({})", show(&d)) } else { show(&d) }, show(&v))));
                let mut s = done("Calculus", format!("∫ {} from {} to {}", show(&f), show(&lo), show(&hi)), steps, both(&v), "Top limit minus bottom limit gives the area under the curve.")?;
                s.pic = Pic::Plot(E1(f), vec![(a, 0.0), (b, 0.0)]);
                crate::twelve::teach(&mut s, method.map(|m| m.1));
                Some(s)
            }
        };
    }
    if deriv {
        let order = if any(l, &["second derivative", "d^2y", "2nd derivative"]) { 2 } else if l.contains("third derivative") { 3 } else { 1 };
        let body = after(l, &["derivative of", "differentiate", "d/dx", "dy/dx of", "dy/dx if", "dy/dx", "differential of", "derivative"])?;
        let (body, at) = match body.rsplit_once(" at ") {
            Some((f, p)) => (f, numbers(p).first().copied()),
            None => (body, None),
        };
        let f = formula_in(&strip(body)).and_then(|s| read(&s))?.e();
        let c = var_of(&f)?;
        let mut steps = vec![st("Start with the function.", format!("y = {}", show(&f)))];
        let mut g = f.clone();
        for k in 1..=order {
            if let (E::Add(v), true) = (&g, k == 1) {
                for t in sorted(v).iter().take(6) {
                    steps.push(st(format!("Differentiate {} ({}).", show(t), diff_rule(t, c)), format!("d/d{c} {} = {}", paren(t), show(&neat(&diff(t, c), c)))));
                }
            } else {
                steps.push(st(format!("Use the {}.", diff_rule(&g, c)), diff_line(&g, c)));
            }
            g = neat(&diff(&g, c), c);
        }
        let name = ["", "dy/dx", "d²y/dx²", "d³y/dx³"][order].replace('x', &c.to_string());
        steps.push(st("Put the parts together.", format!("{name} = {}", show(&g))));
        let mut answer = format!("{name} = {}", show(&g));
        if let Some(p) = at {
            let y = g.sub(c, &E::N(p));
            steps.push(st(format!("Put in {c} = {}.", nice(p)), format!("{name} = {}", show(&y))));
            answer = format!("At {c} = {}, {name} = {}", nice(p), both(&y));
        }
        let mut s = done("Calculus", format!("Differentiate {}", show(&f)), steps, answer, "Power rule: bring the power down in front, then make the power one smaller.")?;
        if poly(&f, c).is_some_and(|p| p.len() <= 5) {
            s.pic = Pic::Plot(E1(f.sub(c, &v('x'))), vec![]);
        }
        return Some(s);
    }
    None
}
pub(crate) fn paren(e: &E) -> String {
    if matches!(e, E::Add(_)) { format!("({})", show(e)) } else { show(e) }
}
fn sorted(v: &[E]) -> Vec<E> {
    // the order they are written in
    let whole = show(&E::Add(v.to_vec()));
    let mut o = v.to_vec();
    o.sort_by_key(|t| whole.find(show(t).trim_start_matches('−')).unwrap_or(999));
    o
}
fn rule_note(r: &[&str]) -> String {
    match r {
        [] => "Integrate.".into(),
        r => format!("Use the {}.", r.join(", then the ").replace("the substitution", "substitution (let u be the inside part)").replace("the integration by parts", "integration by parts: ∫u dv = uv − ∫v du").replace("the partial fractions", "partial fractions").replace("the completing", "completing")),
    }
    .replace("Use the substitution", "Use substitution")
    .replace("Use the integration", "Use integration")
    .replace("Use the partial", "Use partial")
    .replace("Use the completing", "Use completing")
}
fn diff_rule(t: &E, c: char) -> &'static str {
    match t {
        t if !t.has(c) => "a constant has no slope",
        E::Mul(v) if v.iter().filter(|x| x.has(c)).count() > 1 => {
            if v.iter().any(|x| matches!(x, E::Pow(_, k) if matches!(&**k, E::N(q) if q.n < 0))) { "quotient rule" } else { "product rule" }
        }
        E::Mul(v) => v.iter().find(|x| x.has(c)).map_or("power rule", |x| diff_rule(x, c)),
        E::Pow(b, k) if !k.has(c) => if **b == v(c) { "power rule" } else { "chain rule" },
        E::Pow(b, k) => if **k == v(c) && matches!(**b, E::Eu) { "eˣ stays the same" } else { "chain rule" },
        E::F(_, a) => if **a == v(c) { "standard derivative" } else { "chain rule" },
        _ => "power rule",
    }
}
fn diff_line(g: &E, c: char) -> String {
    if let E::Mul(v) = g {
        let (k, f): (Vec<E>, Vec<E>) = v.iter().cloned().partition(|x| !x.has(c));
        if f.len() == 2 && !f.iter().any(|x| matches!(x, E::Pow(_, k) if matches!(&**k, E::N(q) if q.n < 0))) {
            let lead = if k.is_empty() { String::new() } else { format!("{}·", show(&mul(k))) };
            return format!("{lead}[({})′·{} + {}·({})′]", show(&f[0]), paren(&f[1]), paren(&f[0]), show(&f[1]));
        }
    }
    match g {
        E::F(f, a) if **a != v(c) => format!("outside: {}(u), inside: u = {}, u′ = {}", f.name(), show(a), show(&diff(a, c))),
        E::Pow(b, k) if !k.has(c) && **b != v(c) => format!("outside: u{}, inside: u = {}, u′ = {}", sup(&show(k)).unwrap_or(format!("^({})", show(k))), show(b), show(&diff(b, c))),
        _ => show(&neat(&diff(g, c), c)),
    }
}
/// The shortest of a few equal ways to write it.
fn neat(e: &E, c: char) -> E {
    let mut o = vec![e.clone(), expand(e), cancel(e, c)];
    o.retain(|x| same(x, e, c) || x == e);
    o.into_iter().min_by_key(|x| (show(x).chars().count(), 0)).unwrap()
}

fn limit(l: &str) -> Option<Solved> {
    let s = l.replace('→', "->").replace(" approaches ", " -> ").replace(" tends to ", " -> ").replace(" goes to ", " -> ").replace("infinity", "∞").replace(" inf ", " ∞ ");
    let (a, b) = s.split_once("->")?;
    let c = a.trim_end().chars().last().filter(|c| c.is_alphabetic())?;
    let to = b.split_whitespace().next()?.trim_matches(|c| "?.,)".contains(c)).to_string();
    let rest = b.trim_start().get(to.len()..)?.to_string();
    // "lim x->0 f" or "limit of f as x -> 0"
    let cut = a.trim_end().trim_end_matches(c).trim_end().trim_end_matches(['(', '_']).trim_end();
    let body = if formula_in(&rest).is_some_and(|f| f.contains(c)) { rest } else { cut.trim_end_matches(" as").trim_end_matches(" when").replace("limit of", " ").replace("lim", " ") };
    let f = formula_in(&body).and_then(|s| read(&s))?.e();
    let title = format!("Limit of {} as {c} → {to}", show(&f));
    let tip = "Try putting the number in first. If you get 0/0, simplify and try again.";
    if to.contains('∞') {
        let s = if to.starts_with('-') { -1.0 } else { 1.0 };
        if let Some((p, q)) = ratio(&f, c) {
            let (i, j) = (p.len(), q.len());
            let k = *p.last().unwrap() / *q.last().unwrap();
            let steps = vec![
                st("Look only at the highest power on top and on the bottom. The rest becomes tiny.", format!("{} / {}", show(&from_poly(&top(&p), c)), show(&from_poly(&top(&q), c)))),
                st(if i == j { "Same power, so divide the numbers in front." } else if i < j { "The bottom grows faster, so the fraction shrinks to 0." } else { "The top grows faster, so it never stops growing." }, if i == j { nice(k) } else if i < j { "0".into() } else { "∞".into() }),
            ];
            let up = (k.n > 0) == (s > 0.0 || (i - j.min(i)) % 2 == 0);
            return done("Calculus", title, steps, if i == j { nice(k) } else if i < j { "0".into() } else if up { "∞".to_string() } else { "−∞".into() }, "At infinity only the biggest powers matter.");
        }
        let (x, y) = (f.at(c, s * 1e5), f.at(c, s * 1e7));
        if x.is_finite() && y.is_finite() && (x - y).abs() < 1e-3 * (1.0 + y.abs()) {
            let k = known(y);
            return done("Calculus", title, vec![st("Try bigger and bigger numbers and watch where it settles.", format!("{}, {}, …", num(f.at(c, s * 100.0)), num(x)))], k, tip);
        }
        return None;
    }
    let p = read(&to)?.e();
    let x = p.f();
    let direct = f.at(c, x);
    if direct.is_finite() {
        let y = f.sub(c, &p);
        return done("Calculus", title, vec![st(format!("Nothing breaks at {c} = {to}, so just put it in."), format!("{} = {}", show(&f), show(&y)))], both(&y), tip);
    }
    let (lo, hi) = (f.at(c, x - 1e-5), f.at(c, x + 1e-5));
    let mut steps = vec![st(format!("Putting in {c} = {to} gives 0/0 or something undefined, so we can't stop there."), show(&f))];
    if let Some((a, b)) = ratio(&f, c) {
        let g = pgcd(&a, &b);
        if g.len() > 1 {
            steps.push(st("Factorise the top and the bottom.", format!("{} / {}", factored(&a, c), factored(&b, c))));
            let r = cancel(&f, c);
            steps.push(st("Cancel what is the same.", show(&r)));
            let y = r.at(c, x);
            if y.is_finite() {
                let e = r.sub(c, &p);
                steps.push(st(format!("Now put in {c} = {to}."), show(&e)));
                return done("Calculus", title, steps, both(&e), tip);
            }
        }
    }
    if lo.is_finite() && hi.is_finite() && (lo - hi).abs() < 1e-3 * (1.0 + hi.abs()) {
        let e = 1e-4;
        let y = (f.at(c, x - e) + f.at(c, x + e)) / 2.0;
        // L'Hôpital where top and bottom both go to 0
        if let E::Mul(v) = &f {
            let (d, t): (Vec<E>, Vec<E>) = v.iter().cloned().partition(|x| matches!(x, E::Pow(_, k) if matches!(&**k, E::N(q) if q.n < 0)));
            let (mut t, mut d) = (mul(t), pow(mul(d), n(-1)));
            for _ in 0..4 {
                if t.at(c, x).abs() > 1e-9 || d.at(c, x).abs() > 1e-9 {
                    break;
                }
                (t, d) = (diff(&t, c), diff(&d, c));
                steps.push(st("Both top and bottom go to 0, so differentiate each one (L'Hôpital's rule).", format!("{} / {}", paren(&t), paren(&d))));
            }
            let z = t.at(c, x) / d.at(c, x);
            if steps.len() > 1 && (z - y).abs() < 1e-3 * (1.0 + y.abs()) {
                let e = div(t.sub(c, &p), d.sub(c, &p));
                steps.push(st(format!("Now put in {c} = {to}."), show(&e)));
                return done("Calculus", title, steps, both(&e), tip);
            }
        }
        steps.push(st("Come very close from both sides.", format!("{} and {}", num(lo), num(hi))));
        return done("Calculus", title, steps, known(y), tip);
    }
    if lo.abs() > 1e3 && hi.abs() > 1e3 {
        steps.push(st("Come very close from both sides: it blows up.", format!("left {}∞, right {}∞", if lo < 0.0 { "−" } else { "+" }, if hi < 0.0 { "−" } else { "+" })));
        return done("Calculus", title, steps, if (lo > 0.0) == (hi > 0.0) { if lo > 0.0 { "∞" } else { "−∞" } } else { "The limit does not exist (the two sides disagree)" }, tip);
    }
    None
}
fn top(p: &[Rat]) -> Vec<Rat> {
    let mut v = vec![int(0); p.len()];
    *v.last_mut().unwrap() = *p.last().unwrap();
    v
}
/// Names a number we recognise, such as e or 1/2.
fn known(y: f64) -> String {
    for (k, s) in [(std::f64::consts::E, "e"), (std::f64::consts::PI, "π"), (std::f64::consts::FRAC_PI_2, "π/2"), (1.0 / std::f64::consts::E, "1/e")] {
        if (y - k).abs() < 1e-3 {
            return format!("{s} ≈ {}", num(k));
        }
    }
    for d in 1..=12 {
        let k = (y * d as f64).round();
        if (y * d as f64 - k).abs() < 1e-3 {
            return r(k as i128, d).nice();
        }
    }
    format!("≈ {}", num(y))
}

// ---------- equations ----------

/// Every way an equation in one unknown can end.
pub struct Roots {
    pub steps: Vec<Step>,
    pub found: Vec<E>,
    /// Used instead of the list when there is something else to say.
    pub note: String,
    pub quadratic: Option<Vec<Rat>>,
}

pub fn solve_for(a: &E, b: &E, c: char) -> Option<Roots> {
    let eq = |a: &E, b: &E| format!("{} = {}", show(a), show(b));
    let mut steps = vec![];
    let whole = sub_(a.clone(), b.clone());
    if let (Some(p), Some(q)) = (poly(a, c), poly(b, c)) {
        let (ea, eb) = (from_poly(&p, c), from_poly(&q, c));
        if ea != *a || eb != *b {
            steps.push(st("Multiply out the brackets and tidy up.", eq(&ea, &eb)));
        }
        let get = |p: &[Rat], i: usize| p.get(i).copied().unwrap_or(int(0));
        let d: Vec<Rat> = (0..p.len().max(q.len())).map(|i| get(&p, i) - get(&q, i)).collect();
        let d = poly(&from_poly(&d, c), c)?;
        match d.len() {
            1 => {
                let yes = d[0].n == 0;
                return Some(Roots { steps, found: vec![], note: if yes { format!("True for every {c}") } else { "No solution: the two sides can never be equal".into() }, quadratic: None });
            }
            2 => {
                let (mut l, mut rr) = (p.clone(), q.clone());
                l.resize(2, int(0));
                rr.resize(2, int(0));
                // keep the letter where there is more of it
                if l[1] < rr[1] {
                    std::mem::swap(&mut l, &mut rr);
                    steps.push(st("Swap the sides so the bigger letter part is on the left.", eq(&from_poly(&l, c), &from_poly(&rr, c))));
                }
                if rr[1].n != 0 {
                    let t = mul(vec![E::N(rr[1].abs()), v(c)]);
                    l[1] = l[1] - rr[1];
                    let up = rr[1].n < 0;
                    rr[1] = int(0);
                    steps.push(st(format!("{} {} {} both sides.", if up { "Add" } else { "Take" }, show(&t), if up { "to" } else { "away from" }), eq(&from_poly(&l, c), &from_poly(&rr, c))));
                }
                if l[0].n != 0 {
                    let up = l[0].n < 0;
                    let k = nice(l[0].abs());
                    rr[0] = rr[0] - l[0];
                    l[0] = int(0);
                    steps.push(st(format!("{} {k} {} both sides.", if up { "Add" } else { "Take" }, if up { "to" } else { "away from" }), eq(&from_poly(&l, c), &from_poly(&rr, c))));
                }
                let x = rr[0] / l[1];
                if l[1] != int(1) {
                    let say = if l[1].n == 1 { format!("Multiply both sides by {}.", l[1].d) } else { format!("Divide both sides by {}.", nice(l[1])) };
                    steps.push(st(say, format!("{c} = {}", nice(x))));
                }
                return Some(Roots { steps, found: vec![E::N(x)], note: String::new(), quadratic: None });
            }
            _ => {}
        }
        let (_, w) = primitive(&d);
        let z: Vec<Rat> = w.into_iter().map(int).collect();
        let line = format!("{} = 0", show(&from_poly(&z, c)));
        // x² = 49
        if z.len() == 3 && z[1].n == 0 {
            let k = -z[0] / z[2];
            steps.push(st(format!("Get {c}² on its own."), format!("{c}² = {}", nice(k))));
            if k.n < 0 {
                let im = show(&pow(E::N(-k), half()));
                steps.push(st("No real number squared is negative.", format!("{c} = ±{}i", if im == "1" { String::new() } else { im.clone() })));
                return Some(Roots { steps, found: vec![], note: format!("No real solution. With complex numbers: {c} = ±{}i", if im == "1" { String::new() } else { im }), quadratic: Some(z) });
            }
            let s = pow(E::N(k), half());
            steps.push(st("Take the square root of both sides. Remember plus and minus.", format!("{c} = ±{}", show(&s))));
            let found = if k.n == 0 { vec![s] } else { vec![neg(s.clone()), s] };
            return Some(Roots { steps, found, note: String::new(), quadratic: Some(z) });
        }
        if !(q.len() == 1 && q[0].n == 0 && z == p) {
            steps.push(st("Move everything to one side, so the other side is 0.", line));
        }
        let (roots, rest) = rational_roots(&z);
        let f = factored(&z, c);
        if !roots.is_empty() && rest.len() == 1 {
            if z.len() == 3 {
                let (a, b, k) = (z[2], z[1], z[0]);
                if a == int(1) && k.n != 0 {
                    let (m, n_) = (-roots[0], -roots[1]);
                    steps.push(st(format!("Find two numbers that multiply to {} and add to {}: {} and {}.", nice(k), nice(b), nice(m), nice(n_)), format!("{f} = 0")));
                } else {
                    steps.push(st("Factorise.", format!("{f} = 0")));
                }
            } else {
                steps.push(st(format!("Try small numbers: {c} = {} makes it 0. Divide it out and factorise.", nice(roots[0])), format!("{f} = 0")));
            }
            let mut u = roots;
            u.dedup();
            steps.push(st("If a product is 0, one of its parts must be 0.", u.iter().map(|q| format!("{c} = {}", nice(*q))).collect::<Vec<_>>().join("  or  ")));
            return Some(Roots { steps, found: u.into_iter().map(E::N).collect(), note: String::new(), quadratic: (z.len() == 3).then_some(z) });
        }
        let mut found: Vec<E> = roots.iter().map(|q| E::N(*q)).collect();
        if !roots.is_empty() {
            steps.push(st(format!("Try small numbers: {c} = {} works, so factorise.", nice(roots[0])), format!("{f} = 0")));
        }
        if rest.len() == 3 {
            let (a, b, k) = (rest[2], rest[1], rest[0]);
            let (_, w) = primitive(&[k, b, a]);
            let (a, b, k) = (int(w[2]), int(w[1]), int(w[0]));
            let disc = b * b - int(4) * a * k;
            let br = |q: Rat| if q.n < 0 { format!("({})", nice(q)) } else { nice(q) };
            steps.push(st(format!("It doesn't factorise nicely, so use the formula {c} = (−b ± √(b² − 4ac)) / 2a."), format!("a = {}, b = {}, c = {}", nice(a), nice(b), nice(k))));
            steps.push(st("Work out the part under the root first.", format!("b² − 4ac = {}² − 4·{}·{} = {}", br(b), br(a), br(k), nice(disc))));
            if disc.n < 0 {
                let re = E::N(-b / (int(2) * a));
                let im = mul(vec![pow(E::N(-disc), half()), E::N(int(1) / (int(2) * a))]);
                let im = show(&im);
                let im = if im == "1" { "i".to_string() } else if let Some((x, y)) = im.split_once('/') { format!("{}i/{y}", if x == "1" { "" } else { x }) } else { format!("{im}i") };
                let both = format!("{c} = {}± {im}", if re == n(0) { String::new() } else { format!("{} ", show(&re)) });
                steps.push(st("It is negative, so there is no real root.", both.clone()));
                if found.is_empty() {
                    return Some(Roots { steps, found: vec![], note: format!("No real solution. With complex numbers: {both}"), quadratic: Some(rest) });
                }
            } else {
                let s = pow(E::N(disc), half());
                let two = E::N(int(1) / (int(2) * a));
                for sg in [-1, 1] {
                    found.push(expand(&mul(vec![two.clone(), add(vec![E::N(-b), mul(vec![n(sg), s.clone()])])])));
                }
                steps.push(st("Put the numbers in.", format!("{c} = ({} ± {}) / {}", nice(-b), show(&s), nice(int(2) * a))));
            }
            found.sort_by(|a, b| a.f().total_cmp(&b.f()));
            return Some(Roots { steps, found, note: String::new(), quadratic: (z.len() == 3).then_some(z) });
        }
    } else if let Some((p, q)) = ratio(&whole, c) {
        // letters in a denominator
        if q.len() > 1 {
            let g = pgcd(&p, &q);
            let _ = g;
            steps.push(st("Multiply both sides by the bottoms to clear the fractions.", format!("{} = 0", show(&from_poly(&primitive(&p).1.iter().map(|x| int(*x)).collect::<Vec<_>>(), c)))));
            let rr = solve_for(&from_poly(&p, c), &n(0), c)?;
            steps.extend(rr.steps);
            let (ok, bad): (Vec<E>, Vec<E>) = rr.found.into_iter().partition(|x| from_poly(&q, c).at(c, x.f()).abs() > 1e-9);
            if !bad.is_empty() {
                steps.push(st("Throw away any answer that makes a bottom 0.", bad.iter().map(|x| format!("{c} = {} is not allowed", show(x))).collect::<Vec<_>>().join(", ")));
            }
            let note = if ok.is_empty() { if rr.note.is_empty() { "No solution".into() } else { rr.note } } else { String::new() };
            return Some(Roots { steps, found: ok, note, quadratic: None });
        }
    }
    // undo what was done to the letter, one thing at a time
    let (l, rr) = if a.has(c) { (a.clone(), b.clone()) } else { (b.clone(), a.clone()) };
    if l.count(c) == 1 && !rr.has(c) {
        if let Some(f) = peel(l, rr, c, &mut steps) {
            let ok: Vec<E> = f.into_iter().filter(|x| {
                let mut w = vec![];
                x.vars(&mut w);
                !w.is_empty() || (whole.at(c, x.f())).abs() < 1e-6 * (1.0 + a.at(c, x.f()).abs())
            }).collect();
            let note = if ok.is_empty() { "No real solution".into() } else { String::new() };
            return Some(Roots { steps, found: ok, note, quadratic: None });
        }
    }
    let mut w = vec![];
    whole.vars(&mut w);
    if w.len() > 1 {
        return collect_letter(a, b, c, steps);
    }
    // equations no formula can open: close in on the answer
    let trig = format!("{whole:?}").contains("Sin") || format!("{whole:?}").contains("Cos") || format!("{whole:?}").contains("Tan");
    let (lo, hi) = if trig { (0.0, std::f64::consts::TAU) } else { (-60.0, 60.0) };
    let mut found = vec![];
    let k = 24_000;
    let at = |i: usize| lo + (hi - lo) * (i as f64 + 0.37) / k as f64;
    for i in 0..k {
        let (mut x, mut y) = (at(i), at(i + 1));
        let (fx, fy) = (whole.at(c, x), whole.at(c, y));
        if fx.is_finite() && fy.is_finite() && fx.signum() != fy.signum() {
            for _ in 0..80 {
                let m = (x + y) / 2.0;
                if whole.at(c, m).signum() == fx.signum() { x = m } else { y = m }
            }
            if whole.at(c, x).abs() < 1e-6 {
                found.push(x);
            }
        }
    }
    if found.is_empty() || found.len() > 8 {
        return None;
    }
    steps.push(st("There is no neat formula for this one. Try a value, see if it is too big or too small, and close in.", found.iter().map(|x| format!("{c} ≈ {}", num(*x))).collect::<Vec<_>>().join(", ")));
    Some(Roots { steps, found: vec![], note: found.iter().map(|x| {
        let s = known(*x);
        format!("{c} {}", if s.starts_with('≈') { s } else { format!("= {s}") })
    }).collect::<Vec<_>>().join("  or  ") + if trig { "  (between 0 and 2π)" } else { "" }, quadratic: None })
}
/// ax + b = cx + d with other letters around: gather and divide.
fn collect_letter(a: &E, b: &E, c: char, mut steps: Vec<Step>) -> Option<Roots> {
    let w = expand(&sub_(a.clone(), b.clone()));
    let k = expand(&diff(&w, c));
    if k.has(c) || k == n(0) {
        return None;
    }
    let m = expand(&neg(w.sub(c, &n(0))));
    steps.push(st(format!("Put everything with {c} on the left and the rest on the right."), format!("{} = {}", show(&mul(vec![k.clone(), v(c)])), show(&m))));
    let x = div(m, k.clone());
    steps.push(st(format!("Divide both sides by {}.", show(&k)), format!("{c} = {}", show(&x))));
    Some(Roots { steps, found: vec![x], note: String::new(), quadratic: None })
}

fn peel(mut l: E, rr: E, c: char, steps: &mut Vec<Step>) -> Option<Vec<E>> {
    let mut right = vec![rr];
    for _ in 0..12 {
        if l == v(c) {
            return Some(right);
        }
        let say;
        match l.clone() {
            E::Add(t) => {
                let (keep, rest): (Vec<E>, Vec<E>) = t.into_iter().partition(|x| x.has(c));
                let k = add(rest);
                let s = show(&k);
                say = match s.strip_prefix('−') {
                    Some(p) if !matches!(k, E::Add(_)) => format!("Add {p} to both sides."),
                    _ => format!("Take {s} away from both sides."),
                };
                right = right.iter().map(|x| sub_(x.clone(), k.clone())).collect();
                l = add(keep);
            }
            E::Mul(t) => {
                let (keep, rest): (Vec<E>, Vec<E>) = t.into_iter().partition(|x| x.has(c));
                let k = mul(rest);
                if k == n(1) {
                    return None;
                }
                let inv = pow(k.clone(), n(-1));
                say = if show(&k).starts_with("1/") || matches!(k, E::N(q) if q.n == 1) { format!("Multiply both sides by {}.", show(&inv)) } else { format!("Divide both sides by {}.", show(&k)) };
                right = right.iter().map(|x| mul(vec![x.clone(), inv.clone()])).collect();
                l = mul(keep);
            }
            E::Pow(b, k) if b.has(c) => {
                let E::N(q) = *k else { return None };
                let inv = int(1) / q;
                let even = q.n % 2 == 0;
                say = if q == int(2) { "Take the square root of both sides.".into() } else if q == r(1, 2) { "Square both sides.".into() } else if q == int(-1) { "Turn both sides upside down.".into() } else if q == int(3) { "Take the cube root of both sides.".into() } else { format!("Raise both sides to the power {}.", nice(inv)) };
                right = right.iter().flat_map(|x| {
                    let y = pow(x.clone(), E::N(inv));
                    if even && y != n(0) { vec![neg(y.clone()), y] } else { vec![y] }
                }).collect();
                l = *b;
            }
            E::Pow(b, k) => {
                let whole = if let E::N(q) = &*b { q.is_int() && q.n > 1 } else { false };
                let f = match &*b {
                    E::N(q) if whole => Fun::Log(q.n),
                    _ => Fun::Ln,
                };
                right = right.iter().map(|x| {
                    let y = fun(f, x.clone());
                    // log₂ 7 has no neat value: write it with ln
                    match (&y, &*b) {
                        (E::F(Fun::Log(_), _), _) => div(fun(Fun::Ln, x.clone()), fun(Fun::Ln, (*b).clone())),
                        (_, E::Eu) | (_, _) if whole || *b == E::Eu => y,
                        _ => div(y, fun(Fun::Ln, (*b).clone())),
                    }
                }).collect();
                say = if *b == E::Eu { "Take the natural log (ln) of both sides.".into() } else { format!("Ask: {} to what power gives that? Take logs.", show(&b)) };
                l = *k;
            }
            E::F(f, a) => {
                let (pi, two) = (E::Pi, mul(vec![n(2), E::Pi]));
                let turn = |v: Vec<E>| v;
                say = match f {
                    Fun::Ln => "Undo ln: make both sides a power of e.".into(),
                    Fun::Log(b) => format!("Undo the log: make both sides a power of {b}."),
                    Fun::Abs => "What is inside can be plus or minus.".into(),
                    _ => format!("Use inverse {}. Between 0° and 360° there can be two answers.", f.name()),
                };
                right = right.iter().flat_map(|x| {
                    let e = |g| fun(g, x.clone());
                    let y = x.f();
                    turn(match f {
                        Fun::Ln => vec![pow(E::Eu, x.clone())],
                        Fun::Log(b) => vec![pow(n(b), x.clone())],
                        Fun::Abs => if y < 0.0 { vec![] } else { vec![neg(x.clone()), x.clone()] },
                        Fun::Sin if y.abs() <= 1.0 => { let p = e(Fun::Asin); if y < 0.0 { vec![sub_(pi.clone(), p.clone()), add(vec![two.clone(), p])] } else { vec![p.clone(), sub_(pi.clone(), p)] } }
                        Fun::Cos if y.abs() <= 1.0 => { let p = e(Fun::Acos); vec![p.clone(), sub_(two.clone(), p)] }
                        Fun::Tan => { let p = e(Fun::Atan); if y < 0.0 { vec![add(vec![pi.clone(), p.clone()]), add(vec![two.clone(), p])] } else { vec![p.clone(), add(vec![pi.clone(), p])] } }
                        _ => vec![],
                    })
                }).collect();
                right.dedup();
                l = *a;
            }
            _ => return None,
        }
        if right.is_empty() {
            return Some(vec![]);
        }
        let line = right.iter().map(|x| format!("{} = {}", show(&l), show(x))).collect::<Vec<_>>().join("  or  ");
        steps.push(st(say, line));
    }
    None
}

/// The numbers that solve an equation with one letter in it.
pub fn roots(l: &str) -> Option<Vec<f64>> {
    std::panic::catch_unwind(|| {
        let (a, b) = l.split_once('=')?;
        let (a, b) = (read(a)?.e(), read(b)?.e());
        let mut v = vec![];
        a.vars(&mut v);
        b.vars(&mut v);
        v.dedup();
        let c = *v.first()?;
        if v.iter().any(|x| *x != c) {
            return None;
        }
        // "x = 7" is already the answer
        let done = |x: &E, y: &E| matches!(x, E::V(k) if *k == c) && !y.has(c);
        if done(&a, &b) {
            return Some(vec![b.f()]);
        }
        let r: Vec<f64> = solve_for(&a, &b, c)?.found.iter().map(|x| x.f()).collect();
        r.iter().all(|x| x.is_finite()).then_some(r)
    }).ok().flatten()
}
fn equation(l: &str) -> Option<Solved> {
    for (sign, flip) in [("<=", "≥"), (">=", "≤"), ("<", ">"), (">", "<")] {
        if l.contains(sign) {
            return inequality(l, sign, flip);
        }
    }
    if !l.contains('=') {
        return None;
    }
    let f = formula_in(l).filter(|f| f.contains('='))?;
    let (a, b) = f.split_once('=')?;
    let (a, b) = (read(a)?, read(b)?);
    let (ta, tb) = (a.to_string(), b.to_string());
    let (a, b) = (a.e(), b.e());
    let mut vars = vec![];
    a.vars(&mut vars);
    b.vars(&mut vars);
    let asked = after(l, &["solve for ", "find ", "make ", "value of ", "in terms of "]).and_then(|r| r.trim_start().trim_start_matches("the value of ").chars().next()).filter(|c| vars.contains(c) && after(l, &[&format!("solve for {c}"), &format!("find {c}"), &format!("make {c}"), &format!("value of {c}")]).is_some());
    if vars.is_empty() {
        return None;
    }
    let c = asked.or_else(|| (vars.len() == 1).then(|| vars[0]))?;
    let rr = solve_for(&a, &b, c)?;
    let mut steps = vec![st("Write down the equation.", format!("{ta} = {tb}"))];
    steps.extend(rr.steps);
    let pick: Vec<String> = rr.found.iter().map(|x| {
        let mut w = vec![];
        x.vars(&mut w);
        let trig = l.contains("sin") || l.contains("cos") || l.contains("tan");
        let deg = trig && w.is_empty() && !l.contains("rad");
        if deg { format!("{} ({}°)", show(x), num((x.f().to_degrees() * 1e4).round() / 1e4)) } else if w.is_empty() { both(x) } else { show(x) }
    }).collect();
    let answer = if rr.note.is_empty() { pick.iter().map(|x| format!("{c} = {x}")).collect::<Vec<_>>().join("  or  ") } else { rr.note.clone() };
    let quad = rr.quadratic.is_some();
    let mut s = done("Algebra", format!("Solve {ta} = {tb}"), steps, answer, if quad { "Quadratic? Make one side 0, factorise, then set each bracket to 0." } else { "Whatever you do to one side, do to the other side too." })?;
    if vars.len() == 1 {
        if let Some(x) = rr.found.first() {
            let (p, q) = (a.at(c, x.f()), b.at(c, x.f()));
            if (p - q).abs() > 1e-6 * (1.0 + p.abs()) {
                return None;
            }
            s.check = format!("Put {c} = {} back in: left side {}, right side {}. They match.", show(x), num(p), num(q));
        }
    }
    if let Some(q) = rr.quadratic {
        let pts = rr.found.iter().map(|x| (x.f(), 0.0)).collect();
        s.pic = Pic::Plot(E1(from_poly(&q, 'x')), pts);
    }
    Some(s)
}

fn inequality(l: &str, sign: &str, flip: &str) -> Option<Solved> {
    let mark = match sign { "<=" => "≤", ">=" => "≥", s => s };
    let f = formula_in(l).filter(|f| f.contains(sign))?;
    let (a, b) = f.split_once(sign)?;
    if b.contains(['<', '>', '=']) {
        return None;
    }
    let (a, b) = (read(a)?.e(), read(b)?.e());
    let d = sub_(a.clone(), b.clone());
    let c = var_of(&d)?;
    let p = poly(&d, c)?;
    let mut steps = vec![st("Write it down.", format!("{} {mark} {}", show(&a), show(&b)))];
    if p.len() == 2 {
        let rr = -p[0];
        steps.push(st("Put the letter on the left and the numbers on the right.", format!("{} {mark} {}", show(&mul(vec![E::N(p[1]), v(c)])), nice(rr))));
        let x = rr / p[1];
        let m = if p[1].n < 0 { flip } else { mark };
        if p[1] != int(1) {
            steps.push(st(if p[1].n < 0 { format!("Divide by {}. Dividing by a negative number turns the sign around.", nice(p[1])) } else { format!("Divide both sides by {}.", nice(p[1])) }, format!("{c} {m} {}", nice(x))));
        }
        return done("Algebra", format!("Solve {} {mark} {}", show(&a), show(&b)), steps, format!("{c} {m} {}", both(&E::N(x))), "Solve it like an equation, but flip the sign when you multiply or divide by a negative.");
    }
    if p.len() == 3 {
        let rr = solve_for(&from_poly(&p, c), &n(0), c)?;
        steps.push(st("Move everything to one side.", format!("{} {mark} 0", show(&from_poly(&p, c)))));
        let up = p[2].n > 0;
        let less = mark == "<" || mark == "≤";
        let eq = mark == "≤" || mark == "≥";
        if rr.found.len() < 2 {
            let above = p[2].n > 0;
            if !rr.found.is_empty() {
                return None;
            }
            steps.push(st("It never crosses 0, so it always has the same sign.", if above { "always positive" } else { "always negative" }));
            return done("Algebra", format!("Solve {} {mark} {}", show(&a), show(&b)), steps, if above != less { format!("True for every {c}") } else { "No solution".into() }, "Sketch the curve: above the line is positive, below is negative.");
        }
        let (x, y) = (show(&rr.found[0]), show(&rr.found[1]));
        steps.push(st("Find where it is exactly 0.", format!("{c} = {x} and {c} = {y}")));
        steps.push(st(format!("The curve opens {}, so between these it is {}.", if up { "upwards" } else { "downwards" }, if up { "negative" } else { "positive" }), String::new()));
        let (lt, gt) = if eq { ("≤", "≥") } else { ("<", ">") };
        let ans = if up == less { format!("{x} {lt} {c} {lt} {y}") } else { format!("{c} {lt} {x}  or  {c} {gt} {y}") };
        let mut s = done("Algebra", format!("Solve {} {mark} {}", show(&a), show(&b)), steps, ans, "Find the zeros, then sketch the curve to see where it is above or below 0.")?;
        s.pic = Pic::Plot(E1(from_poly(&p, 'x')), rr.found.iter().map(|x| (x.f(), 0.0)).collect());
        return Some(s);
    }
    None
}

fn systems(l: &str) -> Option<Solved> {
    if l.matches('=').count() < 2 {
        return None;
    }
    let s = l.replace(" and ", " ; ").replace(['\n', ','], " ; ");
    let eqs: Vec<(E, E)> = s.split(';').filter_map(|p| {
        let f = formula_in(p)?;
        let (a, b) = f.split_once('=')?;
        Some((read(a)?.e(), read(b)?.e()))
    }).collect();
    let mut vars = vec![];
    for (a, b) in &eqs {
        a.vars(&mut vars);
        b.vars(&mut vars);
    }
    vars.sort();
    let k = vars.len();
    if !(2..=4).contains(&k) || eqs.len() != k {
        return None;
    }
    let line = |row: &[Rat]| format!("{} = {}", show(&add((0..k).map(|j| mul(vec![E::N(row[j]), v(vars[j])])).collect())), nice(row[k]));
    let mut m: Vec<Vec<Rat>> = vec![];
    let mut linear = true;
    for (a, b) in &eqs {
        let d = expand(&sub_(a.clone(), b.clone()));
        let mut row: Vec<Rat> = vec![];
        for c in &vars {
            match diff(&d, *c) {
                E::N(q) => row.push(q),
                _ => { linear = false; row.push(int(0)) }
            }
        }
        let z = vars.iter().fold(d, |d, c| d.sub(*c, &n(0)));
        let E::N(q) = z else { return None };
        row.push(-q);
        m.push(row);
    }
    let mut steps: Vec<Step> = vec![];
    if !linear {
        // one straight line and one curve: substitute
        if k != 2 {
            return None;
        }
        for i in 0..2 {
            for (c, o) in [(vars[0], vars[1]), (vars[1], vars[0])] {
                let d = expand(&sub_(eqs[i].0.clone(), eqs[i].1.clone()));
                let q = diff(&d, c);
                if !matches!(q, E::N(_)) || q == n(0) {
                    continue;
                }
                let y = expand(&div(neg(d.sub(c, &n(0))), q));
                if poly(&y, o).is_none_or(|p| p.len() > 2) {
                    continue;
                }
                let (a, b) = (eqs[1 - i].0.sub(c, &y), eqs[1 - i].1.sub(c, &y));
                let rr = solve_for(&expand(&a), &expand(&b), o)?;
                steps.push(st(format!("Use the simpler equation to write {c} with {o}."), format!("{c} = {}", show(&y))));
                steps.push(st("Put that into the other equation.", format!("{} = {}", show(&a), show(&b))));
                steps.extend(rr.steps);
                if rr.found.is_empty() {
                    return done("Algebra", "Solve the pair of equations", steps, rr.note, "Replace one letter so only one is left.");
                }
                let ans: Vec<String> = rr.found.iter().map(|x| format!("{o} = {}, {c} = {}", show(x), show(&expand(&y.sub(o, x))))).collect();
                steps.push(st(format!("Put each {o} back to get {c}."), ans.join("  or  ")));
                return done("Algebra", "Solve the pair of equations", steps, ans.join("  or  "), "Replace one letter so only one is left.");
            }
        }
        return None;
    }
    let start = m.clone();
    steps.push(st("Write the equations neatly.", m.iter().map(|r| line(r)).collect::<Vec<_>>().join("   and   ")));
    if k == 2 {
        let (a, b) = (m[0][1], m[1][1]);
        let det = m[0][0] * b - m[1][0] * a;
        if det.n == 0 {
            let same = m[0][0] * m[1][2] == m[1][0] * m[0][2] && a * m[1][2] == b * m[0][2];
            return done("Algebra", "Solve the pair of equations", steps, if same { "Endless solutions: both equations are the same line" } else { "No solution: the lines are parallel" }, "Two lines cross once, never, or everywhere.");
        }
        let (x, y) = (vars[0], vars[1]);
        let (vx, vy) = ((m[0][2] * b - m[1][2] * a) / det, (m[0][0] * m[1][2] - m[1][0] * m[0][2]) / det);
        if a.n != 0 && b.n != 0 {
            // scale so the y parts match
            let g = if a.is_int() && b.is_int() { int(gcd(a.n, b.n)) } else { int(1) };
            let (p, q) = ((b / g).abs(), (a / g).abs());
            let up: Vec<Rat> = m[0].iter().map(|z| *z * p).collect();
            let lo: Vec<Rat> = m[1].iter().map(|z| *z * q).collect();
            if p != int(1) || q != int(1) {
                steps.push(st(format!("Make the {y} parts the same size: multiply the first by {} and the second by {}.", nice(p), nice(q)), format!("{}   and   {}", line(&up), line(&lo))));
            }
            let sum = (up[1] + lo[1]).n == 0;
            let one: Vec<Rat> = up.iter().zip(&lo).map(|(z, w)| if sum { *z + *w } else { *z - *w }).collect();
            steps.push(st(format!("{} them and {y} disappears.", if sum { "Add" } else { "Subtract" }), line(&one)));
            if one[0] != int(1) {
                steps.push(st(format!("Divide by {}.", nice(one[0])), format!("{x} = {}", nice(vx))));
            }
            let back = if m[0][1].abs() <= m[1][1].abs() { 0 } else { 1 };
            steps.push(st(format!("Put {x} = {} back into an equation.", nice(vx)), format!("{} = {}", show(&add(vec![E::N(m[back][0] * vx), mul(vec![E::N(m[back][1]), v(y)])])), nice(m[back][2]))));
            steps.push(st(format!("Solve for {y}."), format!("{y} = {}", nice(vy))));
        } else {
            steps.push(st("One equation has a single letter. Solve it, then put it in the other.", format!("{x} = {}, {y} = {}", nice(vx), nice(vy))));
        }
        let mut s = done("Algebra", "Solve the pair of equations", steps, format!("{x} = {}, {y} = {}", nice(vx), nice(vy)), "Make one letter disappear by adding or subtracting the equations.")?;
        s.check = format!("Both equations are true with {x} = {} and {y} = {}.", nice(vx), nice(vy));
        return Some(s);
    }
    for i in 0..k {
        let p = (i..k).find(|j| m[*j][i].n != 0)?;
        m.swap(i, p);
        let d = m[i][i];
        m[i].iter_mut().for_each(|z| *z = *z / d);
        for j in 0..k {
            if j != i && m[j][i].n != 0 {
                let f = m[j][i];
                for c in 0..=k {
                    m[j][c] = m[j][c] - f * m[i][c];
                }
            }
        }
        steps.push(st(format!("Use one equation to remove {} from the others.", vars[i]), m.iter().map(|r| line(r)).collect::<Vec<_>>().join(";  ")));
    }
    let ans: Vec<String> = (0..k).map(|i| format!("{} = {}", vars[i], nice(m[i][k]))).collect();
    for r in &start {
        let t = (0..k).fold(int(0), |a, j| a + r[j] * m[j][k]);
        if t != r[k] {
            return None;
        }
    }
    let mut s = done("Algebra", format!("Solve {k} equations"), steps, ans.join(", "), "Remove one letter at a time until only one is left.")?;
    s.check = "All the equations are true with these values.".into();
    Some(s)
}

fn algebra_verbs(l: &str) -> Option<Solved> {
    if l.contains('=') {
        return None;
    }
    let f = formula_in(l)?;
    let t = read(&f)?;
    let e = t.e();
    let c = var_of(&e)?;
    let title = |v: &str| format!("{v} {t}");
    if any(l, &["factor", "zeros of", "roots of"]) {
        if any(l, &["zeros", "roots"]) {
            return equation(&format!("solve {f} = 0"));
        }
        let mut vars = vec![];
        e.vars(&mut vars);
        if vars.len() > 1 {
            // a² − b² with letters
            if let E::Add(t) = &expand(&e) {
                if t.len() == 2 {
                    let rt = |x: &E| { let s = pow(x.clone(), half()); let s = root_letters(&s); (expand(&pow(s.clone(), n(2))) == *x).then_some(s) };
                    let (p, m): (Vec<&E>, Vec<&E>) = t.iter().partition(|x| !show(x).starts_with('−'));
                    if let ([p], [m]) = (&p[..], &m[..]) {
                        if let (Some(a), Some(b)) = (rt(p), rt(&neg((*m).clone()))) {
                            let ans = format!("({} − {})({} + {})", show(&a), show(&b), show(&a), show(&b));
                            return done("Algebra", title("Factorise"), vec![st("This is one square minus another square.", format!("({})² − ({})²", show(&a), show(&b))), st("Use a² − b² = (a − b)(a + b).", ans.clone())], ans, "Square minus square always splits into (a − b)(a + b).");
                        }
                    }
                }
            }
            return None;
        }
        let p = poly(&e, c)?;
        let ans = factored(&p, c);
        let mut steps = vec![st("Start here.", show(&from_poly(&p, c)))];
        let (k, w) = primitive(&p);
        if k.abs() != int(1) {
            steps.push(st(format!("Every part shares {}. Take it outside.", nice(k)), format!("{}({})", nice(k), show(&from_poly(&w.iter().map(|x| int(*x)).collect::<Vec<_>>(), c)))));
        }
        if w.len() == 3 {
            let (roots, _) = rational_roots(&w.iter().map(|x| int(*x)).collect::<Vec<_>>());
            if roots.len() == 2 {
                let (m, o) = (roots[0], roots[1]);
                let prod = w[2] * w[0];
                let pair = (-m * int(w[2]), -o * int(w[2]));
                steps.push(st(format!("Find two numbers that multiply to {} and add to {}.", nice(int(prod)), nice(int(w[1]))), format!("{} and {}", nice(pair.0), nice(pair.1))));
            }
        }
        steps.push(st("Write it as brackets multiplied together.", ans.clone()));
        let mut s = done("Algebra", title("Factorise"), steps, ans.clone(), "Factorising is un-multiplying. Multiply your brackets to check.")?;
        if !ans.contains('(') || ans == show(&from_poly(&p, c)) || ans == format!("({})", show(&from_poly(&p, c))) {
            s.answer = format!("{} can't be split using whole numbers or fractions", show(&from_poly(&p, c)));
        }
        return Some(s);
    }
    if any(l, &["complete the square", "completing the square", "vertex", "turning point", "minimum of", "maximum of"]) {
        let p = poly(&e, c).filter(|p| p.len() == 3)?;
        let h = -p[1] / (int(2) * p[2]);
        let k = peval(&p, h);
        let sq = mul(vec![E::N(p[2]), pow(sub_(v(c), E::N(h)), n(2))]);
        let ans = match k.n { 0 => show(&sq), x if x < 0 => format!("{} − {}", show(&sq), nice(-k)), _ => format!("{} + {}", show(&sq), nice(k)) };
        let steps = vec![st("Halve the number in front of the letter (after dividing by the first number).", format!("half of {} is {}", nice(p[1] / p[2]), nice(-h))), st("Write the square, then fix the number at the end.", ans.clone())];
        let mut s = done("Algebra", title("Complete the square:"), steps, format!("{ans}. The turning point is ({}, {}), a {}", nice(h), nice(k), if p[2].n > 0 { "minimum" } else { "maximum" }), "Halve it, square it, fix it.")?;
        s.pic = Pic::Plot(E1(from_poly(&p, 'x')), vec![(h.f(), k.f())]);
        return Some(s);
    }
    if any(l, &["expand", "multiply out", "open the bracket", "simplify", "reduce"]) || t.ops() > 1 && any(l, &["what is", "calculate", "work out", "evaluate"]) {
        let x = if any(l, &["expand", "multiply"]) { expand(&e) } else {
            let mut o = vec![e.clone(), expand(&e)];
            let mut vars = vec![];
            e.vars(&mut vars);
            if vars.len() == 1 { o.push(cancel(&e, c)); }
            o.into_iter().min_by_key(|x| show(x).chars().count())?
        };
        let mut steps = vec![st("Start here.", t.to_string())];
        if let (E::Mul(_) | E::Pow(..), true) = (&e, matches!(x, E::Add(_))) {
            steps.push(st("Multiply every part of one bracket by every part of the other.", raw_expand(&t).unwrap_or_else(|| show(&x))));
        }
        if let Some((a, b)) = ratio(&e, c) {
            if b.len() > 1 {
                steps.push(st("Factorise the top and the bottom, then cancel what matches.", format!("{} / {}", factored(&a, c), factored(&b, c))));
            }
        }
        steps.push(st("Add the parts that are alike.", show(&x)));
        return done("Algebra", title(if l.contains("expand") { "Expand" } else { "Simplify" }), steps, show(&x), "Only add things that are alike: x with x, x² with x².");
    }
    None
}
fn root_letters(e: &E) -> E {
    match e {
        E::Pow(b, k) => match (&**b, &**k) {
            (E::Pow(x, i), E::N(_)) => pow((**x).clone(), mul(vec![(**i).clone(), (**k).clone()])),
            (E::Mul(v), _) => mul(v.iter().map(|x| root_letters(&E::Pow(x.clone().into(), k.clone()))).collect()),
            _ => e.clone(),
        },
        E::Mul(v) => mul(v.iter().map(root_letters).collect()),
        x => x.clone(),
    }
}
fn raw_expand(t: &T) -> Option<String> {
    let T::Bin('·' | '*', a, b) = t else { return None };
    let parts = |e: E| if let E::Add(v) = e { sorted(&v) } else { vec![e] };
    let (a, b) = (parts(expand(&a.e())), parts(expand(&b.e())));
    let all: Vec<String> = a.iter().flat_map(|x| b.iter().map(move |y| show(&mul(vec![x.clone(), y.clone()])))).collect();
    let mut s = all[0].clone();
    for x in &all[1..] {
        match x.strip_prefix('−') {
            Some(p) => s += &format!(" − {p}"),
            None => s += &format!(" + {x}"),
        }
    }
    (all.len() <= 9).then_some(s)
}

// ---------- numbers ----------

/// Works out plain arithmetic one operation at a time, in the right order.
pub fn arithmetic(l: &str) -> Option<Solved> {
    // a sum inside a long text that asks for something else is not the answer to it
    let prose = l.split_whitespace().filter(|w| { let b = w.trim_matches(|c: char| !c.is_alphanumeric()); b.len() > 2 && b.chars().all(char::is_alphabetic) && !["what", "the", "value", "find", "calculate", "compute", "evaluate", "simplify", "solve", "work", "out", "please", "result", "answer", "and", "how", "much", "tell", "sum", "exact", "exactly", "its", "with", "steps", "show", "karo", "hai", "kya", "kitna", "hoga", "nikalo", "nikaalo", "batao", "following", "expression", "using", "bodmas"].contains(&b) && !is_maths(b) }).count();
    if prose > 3 {
        return None;
    }
    let f = formula_in(l)?;
    let f = f.trim_end_matches(['=', ' ']).to_string();
    if f.contains('=') {
        return None;
    }
    let t = read(&f)?;
    if t.ops() == 0 {
        return None;
    }
    // "sin 30" in school means degrees
    let mut note = "";
    let mut t = t;
    if !f.contains('°') && !f.contains("pi") && !l.contains("rad") {
        let u = degrees(&t);
        if u != t {
            note = " (using degrees)";
            t = u;
        }
    }
    let e = t.e();
    if !e.f().is_finite() {
        let mut v = vec![];
        e.vars(&mut v);
        if !v.is_empty() {
            return None;
        }
        // √−9 = 3i
        if let E::Pow(b, k) = &e {
            if let (E::N(q), true) = (&**b, **k == half()) {
                let s = show(&pow(E::N(-*q), half()));
                return done("Numbers", format!("Work out {t}"), vec![st("No ordinary number squared is negative, so use i, where i² = −1.", format!("√({}) = √{} × i", nice(*q), nice(-*q)))], format!("{}i", if s == "1" { "" } else { &s }), "i is the square root of −1.");
            }
        }
        return None;
    }
    let mut steps = vec![];
    if t.plain() {
        let mut cur = t.clone();
        for _ in 0..24 {
            let Some((say, next)) = reduce(&cur) else { break };
            steps.push(st(say, next.to_string()));
            cur = next;
        }
    }
    if steps.is_empty() {
        steps.push(st("Work it out.", format!("{t} = {}", show(&e))));
    }
    let deci = f.contains('.');
    let ans = match &e {
        E::N(q) if deci => q.decimal().unwrap_or(both(&e)),
        _ => both(&e),
    };
    let mut s = done("Numbers", format!("Work out {t}{note}"), steps, ans, "Brackets first, then powers, then × and ÷, then + and −.")?;
    if let T::Bin(o, a, b) = &t {
        if let (T::Num(x), T::Num(y)) = (&**a, &**b) {
            let small = |q: &Rat| q.is_int() && (0..=12).contains(&q.n);
            if small(x) && small(y) && "+-*".contains(*o) && !(*o == '-' && x < y) && !(*o == '*' && x.n * y.n > 48) {
                s.pic = Pic::Count(x.n as u32, *o, y.n as u32);
                s.tip = match o { '+' => "Start at the bigger number and count on.", '-' => "Start at the first number and count back.", _ => "Times means groups of. 3 × 4 is 3 groups of 4." };
            }
        }
    }
    if let (E::N(q), Pic::None) = (&e, &s.pic) {
        if q.n > 0 && q.n < q.d && q.d <= 12 {
            s.pic = Pic::Pie(q.n as u32, q.d as u32);
        }
    }
    Some(s)
}
fn degrees(t: &T) -> T {
    match t {
        T::Fn(f @ (Fun::Sin | Fun::Cos | Fun::Tan | Fun::Sec | Fun::Csc | Fun::Cot), a) => match &**a {
            T::Num(q) if q.abs() >= int(7) => T::Fn(*f, T::Bin('·', a.clone(), T::Bin('/', T::Const('π').into(), T::Num(int(180)).into()).into()).into()),
            _ => t.clone(),
        },
        T::Bin(o, a, b) => T::Bin(*o, degrees(a).into(), degrees(b).into()),
        T::Neg(a) => T::Neg(degrees(a).into()),
        T::Root(a, k) => T::Root(degrees(a).into(), *k),
        x => x.clone(),
    }
}
fn is_frac(t: &T) -> Option<Rat> {
    match t {
        T::Bin('/', a, b) => match (&**a, &**b) {
            (T::Num(x), T::Num(y)) if x.is_int() && y.is_int() && y.n != 0 => Some(*x / *y),
            _ => None,
        },
        T::Num(q) => Some(*q),
        _ => None,
    }
}
/// Does the next operation: innermost brackets, then powers, × ÷, + −.
fn reduce(t: &T) -> Option<(String, T)> {
    // fractions added or multiplied as whole things
    if let T::Bin(o @ ('+' | '-' | '*' | '/'), a, b) = t {
        if let (Some(x), Some(y)) = (is_frac(a), is_frac(b)) {
            if (x.d > 1 || y.d > 1) && x.decimal().is_none_or(|_| matches!(**a, T::Bin(..)) || matches!(**a, T::Num(q) if q.is_int())) {
                let z = match o { '+' => x + y, '-' => x - y, '*' => x * y, _ => x / y };
                let l = x.d / gcd(x.d, y.d) * y.d;
                let say = match o {
                    '+' | '-' if x.d != y.d => format!("Make the bottoms the same ({l}): {}/{l} {} {}/{l}. Then {} the tops.", x.n * (l / x.d), if *o == '+' { '+' } else { '−' }, y.n * (l / y.d), if *o == '+' { "add" } else { "subtract" }),
                    '+' | '-' => format!("The bottoms match, so just {} the tops.", if *o == '+' { "add" } else { "subtract" }),
                    '*' => "Multiply top by top and bottom by bottom, then simplify.".into(),
                    _ => format!("Dividing by a fraction? Flip it and multiply: {} × {}.", x.nice(), (int(1) / y).nice()),
                };
                return Some((say, T::Num(z)));
            }
        }
    }
    let go = |o: &char, a: &T, b: &T| -> Option<(String, T)> {
        if let Some((s, x)) = reduce_paren(a) {
            return Some((s, T::Bin(*o, x.into(), b.clone().into())));
        }
        if let Some((s, x)) = reduce_paren(b) {
            return Some((s, T::Bin(*o, a.clone().into(), x.into())));
        }
        None
    };
    match t {
        T::Neg(a) => match &**a {
            T::Num(q) => Some(("Make it negative.".into(), T::Num(-*q))),
            a => reduce(a).map(|(s, x)| (s, T::Neg(x.into()))),
        },
        T::Bin(o, a, b) => {
            if let Some(x) = go(o, a, b) {
                return Some(x);
            }
            if let Some((s, x)) = reduce(a) {
                return Some((s, T::Bin(*o, x.into(), b.clone())));
            }
            if let Some((s, x)) = reduce(b) {
                return Some((s, T::Bin(*o, a.clone(), x.into())));
            }
            let (T::Num(x), T::Num(y)) = (&**a, &**b) else { return None };
            let z = T::Bin(*o, a.clone(), b.clone()).e();
            let E::N(z) = z else { return None };
            let d = |q: &Rat| q.decimal().unwrap_or(q.nice());
            let sign = match o { '+' => '+', '-' => '−', '/' => '÷', _ => '×' };
            let say = if *o == '^' {
                let k = y.n;
                if y.is_int() && (2..=5).contains(&k) { format!("{}{} means {}.", d(x), sup(&k.to_string()).unwrap(), vec![d(x); k as usize].join(" × ")) } else { format!("Work out the power: {}.", d(&z)) }
            } else {
                format!("{} {sign} {} = {}", d(x), d(y), d(&z))
            };
            Some((say, T::Num(z)))
        }
        _ => None,
    }
}
fn reduce_paren(t: &T) -> Option<(String, T)> {
    // only goes in when this side is a bracket's worth of + or −
    if matches!(t, T::Bin('+' | '-', ..)) { reduce(t) } else { None }
}

fn percent(l: &str) -> Option<Solved> {
    if !l.contains('%') && !l.contains("percent") && !(l.contains("cost price") || l.contains("selling price") || l.contains("bought for") && l.contains("sold for")) || any(l, &["interest", "solution", "yield"]) {
        return None;
    }
    let v = numbers(l);
    let d = |q: Rat| q.decimal().unwrap_or_else(|| both(&E::N(q)));
    let tip = "Percent means out of 100. 15% is 15 for every 100.";
    let money = any(l, &["price", "cost", "sold", "bought", "discount", "sale", "$", "rs", "€", "£", "₹"]);
    if v.len() == 2 {
        let pct = l.find('%').map(|i| numbers(&l[..i]).last().copied()).unwrap_or(None);
        let (a, b) = (v[0], v[1]);
        if any(l, &["what %", "what%", "what percent", "how many %", "as a percent", "as a %", "what percentage"]) {
            // "30 is what percent of 120", "what percent of 120 is 30"
            let (part, whole) = if l.find(" of ").is_some_and(|i| numbers(&l[i..]).first() == Some(&b)) || l.contains("out of") || l.contains("as a") { (a, b) } else { (b, a) };
            if whole.n == 0 {
                return None;
            }
            let x = part / whole * int(100);
            return done("Percentages", format!("{} as a percent of {}", d(part), d(whole)), vec![st("Write the part over the whole.", format!("{}/{}", d(part), d(whole))), st("Multiply by 100.", format!("{}/{} × 100 = {}", d(part), d(whole), d(x)))], format!("{}%", d(x)), tip);
        }
        if any(l, &["profit", "loss"]) && !l.contains('%') || l.contains("cost price") && l.contains("selling price") && pct.is_none() || l.contains("bought") && l.contains("sold") && pct.is_none() {
            let (cp, sp) = if l.find("sell").or(l.find("sold")).unwrap_or(9999) < l.find("cost").or(l.find("bought")).unwrap_or(0) { (b, a) } else { (a, b) };
            let g = sp - cp;
            let w = if g.n >= 0 { "Profit" } else { "Loss" };
            let p = g.abs() / cp * int(100);
            return done("Percentages", format!("{w} from {} to {}", d(cp), d(sp)), vec![st(format!("{w} is the difference between the two prices."), format!("{} − {} = {}", d(cp.max(sp)), d(cp.min(sp)), d(g.abs()))), st("Compare it with what was paid at the start.", format!("{}/{} × 100 = {}%", d(g.abs()), d(cp), d(p)))], format!("{w} of {}, which is {}%", d(g.abs()), d(p)), "Always compare with the cost price.");
        }
        if any(l, &["increase of", "changed from", "change from", "increased from", "decreased from", "rose from", "fell from", "went from"]) && pct.is_none() {
            let x = (b - a) / a * int(100);
            return done("Percentages", format!("Percent change from {} to {}", d(a), d(b)), vec![st("Find the change.", format!("{} − {} = {}", d(b), d(a), d(b - a))), st("Divide by where it started, times 100.", format!("{}/{} × 100 = {}", d(b - a), d(a), d(x)))], format!("{}% {}", d(x.abs()), if x.n >= 0 { "increase" } else { "decrease" }), "Change divided by start, times 100.");
        }
        let p = pct?;
        let w = if v[0] == p { v[1] } else { v[0] };
        let part = p / int(100) * w;
        let one = st(format!("{}% means {} out of 100.", d(p), d(p)), format!("{}/100 × {} = {}", d(p), d(w), d(part)));
        let up = any(l, &["increase", "more", "tax", "vat", "gst", "tip", "raise", "profit", "markup", "mark up"]);
        let down = any(l, &["decrease", "discount", "off", "less", "reduce", "loss", "sale"]);
        if any(l, &["is", "are"]) && any(l, &["% of what", "of what number", "find the number", "of a number is"]) {
            let x = w * int(100) / p;
            return done("Percentages", format!("{} is {}% of what?", d(w), d(p)), vec![st("Find 1% first.", format!("{} ÷ {} = {}", d(w), d(p), d(w / p))), st("Then take 100 of them.", format!("{} × 100 = {}", d(w / p), d(x)))], d(x), "Find 1%, then multiply by 100.");
        }
        if up || down {
            if down && up && !l.contains("discount") {
                return None;
            }
            let x = if down { w - part } else { w + part };
            return done("Percentages", format!("{} {} {}%", d(w), if down { "take away" } else { "plus" }, d(p)), vec![one, st(if down { "Take it away." } else { "Add it on." }, format!("{} {} {} = {}", d(w), if down { '−' } else { '+' }, d(part), d(x)))], if money { format!("{} (the {} is {})", d(x), if down { "discount" } else { "extra" }, d(part)) } else { d(x) }, tip);
        }
        if l.contains(" of ") {
            return done("Percentages", format!("{}% of {}", d(p), d(w)), vec![one], d(part), tip);
        }
    }
    None
}

fn half_life(l: &str) -> Option<Solved> {
    if !any(l, &["half-life", "half life"]) || !any(l, &["left", "remain"]) {
        return None;
    }
    let t: Vec<(Rat, &str)> = science::times(l);
    let [(a, u), (b, w)] = t[..] else { return None };
    if u != w || a.n <= 0 {
        return None;
    }
    // "half-life of 6 hours … after 24 hours"
    let (h, all) = if l.find("half").unwrap_or(0) < l.find("after").unwrap_or(9999) { (a, b) } else { (b, a) };
    let k = all / h;
    if !k.is_int() || !(1..=30).contains(&k.n) {
        return None;
    }
    let left = r(1, 2).powi(k.n);
    let start = numbers(l).into_iter().find(|q| *q != a && *q != b);
    let mut steps = vec![st("How many half-lives fit in the time?", format!("{} ÷ {} = {}", nice(all), nice(h), k.n)), st("Halve it that many times.", format!("(1/2){} = {}", sup(&k.n.to_string())?, left.nice()))];
    let ans = match start.filter(|_| !any(l, &["percent", "%", "fraction"])) {
        Some(s) => {
            let x = s * left;
            steps.push(st("Multiply by the amount at the start.", format!("{} × {} = {}", nice(s), left.nice(), num(x.f()))));
            format!("{} left", num(x.f()))
        }
        None => format!("{} left, which is {}%", left.nice(), num(left.f() * 100.0)),
    };
    done("Physics: nuclear", "Half-life", steps, ans, "Every half-life, cut what is left in half.")
}

fn whole_numbers(l: &str) -> Option<Solved> {
    let v = numbers(l);
    let all_int = !v.is_empty() && v.iter().all(|q| q.is_int() && q.n > 0);
    let list = |x: &[i128]| x.iter().map(|k| k.to_string()).collect::<Vec<_>>().join(", ");
    let primes = |mut k: i128| {
        let mut o = vec![];
        let mut p = 2;
        while p * p <= k {
            while k % p == 0 {
                o.push(p);
                k /= p;
            }
            p += 1;
        }
        if k > 1 {
            o.push(k);
        }
        o
    };
    let powers = |f: &[i128]| {
        let mut o: Vec<(i128, usize)> = vec![];
        for p in f {
            match o.last_mut() {
                Some(x) if x.0 == *p => x.1 += 1,
                _ => o.push((*p, 1)),
            }
        }
        o.into_iter().map(|(p, k)| if k > 1 { format!("{p}{}", sup(&k.to_string()).unwrap()) } else { p.to_string() }).collect::<Vec<_>>().join(" × ")
    };
    if all_int && v.iter().all(|q| q.n < 1_000_000_000_000) {
        let k: Vec<i128> = v.iter().map(|q| q.n).collect();
        let hcf = any(l, &["hcf", "gcd", "gcf", "highest common", "greatest common", "largest common"]);
        let lcm = any(l, &["lcm", "lowest common", "least common", "smallest common"]);
        if (hcf || lcm) && k.len() >= 2 {
            let steps: Vec<Step> = k.iter().map(|x| st(format!("Break {x} into primes."), format!("{x} = {}", powers(&primes(*x))))).collect();
            let g = k.iter().fold(0, |a, b| gcd(a, *b));
            let m = k.iter().fold(1, |a, b| a / gcd(a, *b) * b);
            let mut steps = steps;
            let mut ans = vec![];
            if hcf {
                steps.push(st("Multiply the primes that ALL of them share.", format!("HCF = {g}")));
                ans.push(format!("HCF = {g}"));
            }
            if lcm {
                steps.push(st("Take the most of every prime that appears.", format!("LCM = {m}")));
                ans.push(format!("LCM = {m}"));
            }
            return done("Numbers", format!("{} of {}", if hcf && lcm { "HCF and LCM" } else if hcf { "HCF" } else { "LCM" }, list(&k)), steps, ans.join(", "), "HCF: what they share. LCM: the first place their times tables meet.");
        }
        if k.len() == 1 {
            let x = k[0];
            if any(l, &["prime factor", "product of primes", "factorize", "factorise", "factor tree"]) && !l.contains('x') {
                let f = primes(x);
                let mut steps = vec![];
                let mut c = x;
                for p in &f {
                    steps.push(st(format!("Divide by the smallest prime that fits, {p}."), format!("{c} ÷ {p} = {}", c / p)));
                    c /= p;
                }
                return done("Numbers", format!("Prime factors of {x}"), steps, format!("{x} = {}", powers(&f)), "Keep dividing by 2, 3, 5, 7… until you reach 1.");
            }
            if l.contains("prime") && any(l, &["is ", "check", "whether"]) {
                let f = primes(x);
                let yes = f.len() == 1;
                return done("Numbers", format!("Is {x} prime?"), vec![if yes { st(format!("Try dividing by every prime up to √{x} ≈ {}. None fits.", num((x as f64).sqrt().floor())), format!("only 1 × {x}")) } else { st(format!("{} divides it.", f.first().copied().unwrap_or(1)), if x == 1 { "1 has only one factor".into() } else { format!("{x} = {}", powers(&f)) }) }], if yes { format!("Yes, {x} is prime") } else { format!("No, {x} is not prime") }, "A prime has exactly two factors: 1 and itself.");
            }
            if any(l, &["factors of", "divisors of"]) && x < 10_000_000 {
                let f: Vec<i128> = (1..=((x as f64).sqrt() as i128)).filter(|i| x % i == 0).collect();
                let mut a = f.clone();
                a.extend(f.iter().rev().map(|i| x / i).filter(|i| !f.contains(i)));
                return done("Numbers", format!("Factors of {x}"), vec![st("Find pairs that multiply to it.", f.iter().take(8).map(|i| format!("{i} × {}", x / i)).collect::<Vec<_>>().join(",  "))], list(&a), "Factors come in pairs.");
            }
            if any(l, &["to binary", "in binary", "into binary"]) {
                let b = format!("{x:b}");
                let mut steps = vec![];
                let mut c = x;
                while c > 0 && steps.len() < 14 {
                    steps.push(st(format!("{c} ÷ 2"), format!("{} remainder {}", c / 2, c % 2)));
                    c /= 2;
                }
                steps.push(st("Read the remainders from the bottom up.", b.clone()));
                return done("Computing", format!("{x} in binary"), steps, b, "Keep halving and write down the remainders.");
            }
            if any(l, &["from binary", "binary to decimal", "to decimal", "in decimal"]) && l.contains("binary") {
                let s = x.to_string();
                let y = i128::from_str_radix(&s, 2).ok()?;
                let parts: Vec<String> = s.chars().rev().enumerate().filter(|c| c.1 == '1').map(|(i, _)| (1i128 << i).to_string()).collect();
                return done("Computing", format!("Binary {s} as a normal number"), vec![st("Each place is worth double: 1, 2, 4, 8, 16…  Add the places that have a 1.", parts.iter().rev().cloned().collect::<Vec<_>>().join(" + "))], y.to_string(), "Places in binary: 1, 2, 4, 8, 16…");
            }
            if l.contains("roman") && x < 4000 {
                let (mut c, mut o) = (x, String::new());
                for (k, s) in [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] {
                    while c >= k {
                        o += s;
                        c -= k;
                    }
                }
                return done("Numbers", format!("{x} in Roman numerals"), vec![st("Take the biggest piece that fits, again and again.", o.clone())], o, "I=1, V=5, X=10, L=50, C=100, D=500, M=1000.");
            }
        }
        if any(l, &["table of", "times table", "multiplication table"]) && k.len() == 1 && k[0] <= 100 {
            let x = k[0];
            return done("Numbers", format!("{x} times table"), (1..=10).map(|i| st("", format!("{x} × {i} = {}", x * i))).collect(), format!("{x}, {}, {} … {}", 2 * x, 3 * x, 10 * x), "Each line is just the last one plus the number again.");
        }
        if any(l, &["remainder"]) && k.len() == 2 {
            let (a, b) = (k[0], k[1]);
            return done("Numbers", format!("{a} ÷ {b}"), vec![st(format!("How many {b}s fit in {a}?"), format!("{b} × {} = {}", a / b, a / b * b)), st("What is left over?", format!("{a} − {} = {}", a / b * b, a % b))], format!("{} remainder {}", a / b, a % b), "Remainder is what is left when you can't share any more.");
        }
    }
    if l.contains("ratio") && v.len() == 3 && any(l, &["divide", "share", "split"]) {
        let (t, a, b) = if l.find("ratio")? < l.find(&v[0].nice()).unwrap_or(0) { (v[2], v[0], v[1]) } else { (v[0], v[1], v[2]) };
        let one = t / (a + b);
        return done("Ratio", format!("Share {} in the ratio {}:{}", nice(t), nice(a), nice(b)), vec![st("Add the parts.", format!("{} + {} = {}", nice(a), nice(b), nice(a + b))), st("Find what one part is worth.", format!("{} ÷ {} = {}", nice(t), nice(a + b), nice(one))), st("Multiply back.", format!("{} × {} = {},   {} × {} = {}", nice(a), nice(one), nice(a * one), nice(b), nice(one), nice(b * one)))], format!("{} and {}", nice(a * one), nice(b * one)), "Add the parts, find one part, multiply.");
    }
    if format!(" {l}").contains(" round ") && (1..=2).contains(&v.len()) && any(l, &["nearest", "decimal", "tenth", "hundred", "place", "whole", "round off", "round to", "round up"]) {
        let x = v[0];
        let p = if l.contains("thousand") { int(1000) } else if l.contains("hundredth") || l.contains("2 decimal") { r(1, 100) } else if l.contains("tenth") || l.contains("1 decimal") { r(1, 10) } else if l.contains("hundred") { int(100) } else if l.contains("ten") || l.contains("nearest 10") { int(10) } else { int(1) };
        let y = (x / p + r(1, 2)).n.div_euclid((x / p + r(1, 2)).d);
        let y = int(y) * p;
        let d = |q: Rat| q.decimal().unwrap_or(q.nice());
        return done("Numbers", format!("Round {}", d(x)), vec![st("Look at the next digit. 5 or more goes up, 4 or less stays.", d(y))], d(y), "Five or more, raise the score. Four or less, let it rest.");
    }
    None
}

fn statistics(l: &str) -> Option<Solved> {
    let want = |k: &[&str]| any(l, k);
    let (mean, med, mode, range, sd, var) = (want(&["mean", "average"]), want(&["median"]), want(&["mode of", "mode,", "mode and", "the mode"]), want(&["range of", "the range", "range,", "and range"]), want(&["standard deviation", "std dev"]), want(&["variance"]));
    if !(mean || med || mode || range || sd || var) || any(l, &["speed", "velocity", "mean by", "meaning", "x =", "km", "mph", "m/s"]) || l.contains('=') {
        return None;
    }
    let mut v = numbers(l);
    if v.len() < 2 || v.len() > 60 {
        return None;
    }
    let d = |q: Rat| q.decimal().unwrap_or_else(|| both(&E::N(q)));
    let k = int(v.len() as i128);
    let sum = v.iter().fold(int(0), |a, b| a + *b);
    let m = sum / k;
    let (mut steps, mut ans) = (vec![], vec![]);
    let title = v.iter().map(|q| d(*q)).collect::<Vec<_>>().join(", ");
    if mean || sd || var {
        steps.push(st("Add all the numbers.", format!("{} = {}", v.iter().map(|q| d(*q)).collect::<Vec<_>>().join(" + "), d(sum))));
        steps.push(st(format!("Divide by how many there are ({}).", nice(k)), format!("{} ÷ {} = {}", d(sum), nice(k), d(m))));
        if mean {
            ans.push(format!("mean = {}", d(m)));
        }
    }
    v.sort();
    if med {
        let h = v.len() / 2;
        let x = if v.len() % 2 == 1 { v[h] } else { (v[h - 1] + v[h]) / int(2) };
        steps.push(st("Put them in order and find the middle.", v.iter().map(|q| d(*q)).collect::<Vec<_>>().join(", ")));
        if v.len() % 2 == 0 {
            steps.push(st("Two numbers are in the middle, so go halfway between them.", format!("({} + {}) ÷ 2 = {}", d(v[h - 1]), d(v[h]), d(x))));
        }
        ans.push(format!("median = {}", d(x)));
    }
    if mode {
        let c = |q: &Rat| v.iter().filter(|x| *x == q).count();
        let top = v.iter().map(c).max()?;
        let mut o: Vec<Rat> = v.iter().filter(|q| c(q) == top).copied().collect();
        o.dedup();
        steps.push(st("Find the number that shows up most.", if top == 1 { "every number appears once".into() } else { format!("{} appears {top} times", o.iter().map(|q| d(*q)).collect::<Vec<_>>().join(" and ")) }));
        ans.push(if top == 1 { "no mode".into() } else { format!("mode = {}", o.iter().map(|q| d(*q)).collect::<Vec<_>>().join(" and ")) });
    }
    if range {
        let x = *v.last()? - v[0];
        steps.push(st("Biggest take away smallest.", format!("{} − {} = {}", d(*v.last()?), d(v[0]), d(x))));
        ans.push(format!("range = {}", d(x)));
    }
    if sd || var {
        let sample = l.contains("sample");
        let sq = v.iter().fold(int(0), |a, b| a + (*b - m) * (*b - m));
        let q = sq / if sample { k - int(1) } else { k };
        steps.push(st("Find how far each number is from the mean, square it, and add them up.", format!("sum of squares = {}", d(sq))));
        steps.push(st(if sample { "Divide by one less than how many there are (sample)." } else { "Divide by how many there are." }, format!("variance = {}", d(q))));
        if var {
            ans.push(format!("variance = {}", d(q)));
        }
        if sd {
            let s = pow(E::N(q), half());
            steps.push(st("Take the square root.", format!("√{} = {}", d(q), num(s.f()))));
            ans.push(format!("standard deviation = {}", both(&s)));
        }
    }
    done("Statistics", title, steps, ans.join(", "), "Mean: share equally. Median: the middle. Mode: the most common.")
}

fn choose(a: i128, b: i128) -> i128 {
    (0..b.min(a - b)).fold(1, |x, i| x * (a - i) / (i + 1))
}
fn counting(l: &str) -> Option<Solved> {
    let v = numbers(l);
    let c: Vec<char> = l.chars().collect();
    // 10C3, 10P3
    for (i, ch) in c.iter().enumerate() {
        if (*ch == 'c' || *ch == 'p') && i > 0 && c[i - 1].is_ascii_digit() && c.get(i + 1).is_some_and(char::is_ascii_digit) {
            let a: String = c[..i].iter().rev().take_while(|x| x.is_ascii_digit()).collect::<Vec<_>>().into_iter().rev().collect();
            let b: String = c[i + 1..].iter().take_while(|x| x.is_ascii_digit()).collect();
            return pick(a.parse().ok()?, b.parse().ok()?, *ch == 'p', format!("{a}{}{b}", ch.to_uppercase()));
        }
    }
    if let Some(r_) = after(l, &["arrangements of the letters in the word ", "arrangements of the letters of ", "arrange the letters of ", "arrange the letters in ", "letters in the word ", "letters of the word ", "arrangements of "]) {
        let w: String = r_.split_whitespace().find(|w| !["the", "word", "in", "of", "letters"].contains(w))?.chars().filter(|c| c.is_alphabetic()).collect();
        if (2..=20).contains(&w.len()) && numbers(r_).is_empty() {
            let mut u: Vec<char> = w.chars().collect();
            u.sort();
            let k = u.len() as i128;
            u.dedup();
            let reps: Vec<(char, i128)> = u.iter().map(|x| (*x, w.chars().filter(|y| y == x).count() as i128)).filter(|x| x.1 > 1).collect();
            let den = reps.iter().fold(1, |a, x| a * fact(x.1));
            let x = fact(k) / den;
            let mut steps = vec![st(format!("There are {k} letters."), format!("{k}! = {}", fact(k)))];
            if !reps.is_empty() {
                steps.push(st(format!("Some repeat ({}), so divide by their factorials.", reps.iter().map(|x| format!("{} ×{}", x.0.to_uppercase(), x.1)).collect::<Vec<_>>().join(", ")), format!("{k}! ÷ {} = {x}", reps.iter().map(|x| format!("{}!", x.1)).collect::<Vec<_>>().join(" ÷ "))));
            }
            return done("Counting", format!("Arrange {}", w.to_uppercase()), steps, format!("{x} ways"), "All letters factorial, divided by the factorial of each repeat.");
        }
    }
    if any(l, &["how many ways", "in how many", "number of ways", "combinations", "permutations"]) && v.len() == 2 && v.iter().all(|q| q.is_int() && q.n > 0) {
        let (a, b) = (v[0].n.max(v[1].n), v[0].n.min(v[1].n));
        let order = any(l, &["arrange", "permutation", "order", "first, second", "president", "seated", "queue", "row", "rank"]);
        return pick(a, b, order, if order { format!("Arrange {b} out of {a}") } else { format!("Choose {b} from {a}") });
    }
    if any(l, &["how many ways", "in how many"]) && any(l, &["arrange", "seated", "line up", "stand in", "queue", "sit"]) && v.len() == 1 && v[0].is_int() {
        let k = v[0].n;
        let round = any(l, &["round table", "circle", "circular"]);
        let x = fact(if round { k - 1 } else { k });
        return done("Counting", format!("Arrange {k} things"), vec![st(if round { "Around a circle, fix one person, then arrange the rest.".into() } else { format!("{k} choices for the first place, {} for the next, and so on.", k - 1) }, format!("{}! = {x}", if round { k - 1 } else { k }))], format!("{x} ways"), "Each place has one choice fewer than the last.");
    }
    if l.contains("probab") || l.contains("chance") {
        let p = |q: Rat, steps: Vec<Step>| done("Probability", "Find the probability", steps, format!("{} ≈ {}%", q.nice(), num((q.f() * 10000.0).round() / 100.0)), "Probability = the ways you want ÷ all the ways.");
        if any(l, &["coin", "toss", "flip"]) && v.len() == 2 && any(l, &["head", "tail"]) {
            let (k, m) = (v[0].n.min(v[1].n), v[0].n.max(v[1].n));
            let all = 1i128 << m.min(60);
            let least = l.contains("at least");
            let ways: i128 = if least { (k..=m).map(|i| choose(m, i)).sum() } else if l.contains("at most") { (0..=k).map(|i| choose(m, i)).sum() } else { choose(m, k) };
            return p(r(ways, all), vec![st(format!("Each toss has 2 results, so {m} tosses have 2{} results.", sup(&m.to_string())?), all.to_string()), st("Count the ones we want.", ways.to_string()), st("Divide.", format!("{ways}/{all} = {}", r(ways, all).nice()))]);
        }
        if any(l, &["two dice", "2 dice", "pair of dice"]) && any(l, &["sum", "total"]) {
            let s = v.last()?.n;
            let w = (1..=6).flat_map(|a| (1..=6).map(move |b| (a, b))).filter(|(a, b)| a + b == s).collect::<Vec<_>>();
            let k = w.len() as i128;
            return p(r(k, 36), vec![st("Two dice can land in 6 × 6 ways.", "36"), st(format!("Pairs that add to {s}:"), w.iter().map(|x| format!("({},{})", x.0, x.1)).collect::<Vec<_>>().join(" ")), st("Divide.", format!("{k}/36 = {}", r(k, 36).nice()))]);
        }
        if any(l, &["die", "dice"]) && v.len() <= 1 {
            let (k, w) = if l.contains("even") { (3, "2, 4, 6") } else if l.contains("odd") { (3, "1, 3, 5") } else if l.contains("prime") { (3, "2, 3, 5") } else if v.len() == 1 && any(l, &["greater than", "more than"]) { (6 - v[0].n, "the bigger numbers") } else if v.len() == 1 && l.contains("less than") { (v[0].n - 1, "the smaller numbers") } else if v.len() == 1 { (1, "just that number") } else { return None };
            return p(r(k, 6), vec![st("A die has 6 faces.", "6"), st(format!("The ones we want: {w}."), k.to_string()), st("Divide.", format!("{k}/6 = {}", r(k, 6).nice()))]);
        }
        // "a bag has 3 red and 5 blue balls, probability of red"
        let col = ["red", "blue", "green", "white", "black", "yellow", "orange", "purple", "pink", "brown"];
        let w: Vec<&str> = l.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
        let bag: Vec<(&str, i128)> = w.windows(2).filter(|p| col.contains(&p[1])).filter_map(|p| p[0].parse().ok().map(|k| (p[1], k))).collect();
        if bag.len() >= 2 {
            let i = l.find("probab").or(l.find("chance"))?;
            let ask = col.iter().find(|c| l[i..].contains(**c)).or_else(|| col.iter().find(|c| l.rsplit('.').next().unwrap_or("").contains(**c)))?;
            let all: i128 = bag.iter().map(|b| b.1).sum();
            let k = bag.iter().find(|b| b.0 == *ask)?.1;
            if any(l, &["two ", "both", "without replacement", "second"]) {
                return None;
            }
            let k = if any(&l[i..], &["not "]) { all - k } else { k };
            return p(r(k, all), vec![st("Count everything in the bag.", bag.iter().map(|b| b.1.to_string()).collect::<Vec<_>>().join(" + ") + &format!(" = {all}")), st("Count the ones we want.", k.to_string()), st("Divide.", format!("{k}/{all}{}", if gcd(k, all) > 1 { format!(" = {}", r(k, all).nice()) } else { String::new() }))]);
        }
    }
    None
}
fn pick(a: i128, b: i128, order: bool, title: String) -> Option<Solved> {
    if b > a || a > 60 || b < 0 {
        return None;
    }
    let perm: i128 = ((a - b + 1)..=a).fold(1, |x, y| x.checked_mul(y).expect("too big"));
    let row = ((a - b + 1)..=a).rev().map(|x| x.to_string()).collect::<Vec<_>>();
    let mut steps = vec![st(format!("{a} choices, then {}, and so on, {b} times.", a - 1), format!("{} = {perm}", if row.len() > 8 { format!("{a} × … × {}", a - b + 1) } else { row.join(" × ") }))];
    if order {
        return done("Counting", title, steps, perm.to_string(), "Order matters? Just multiply the choices.");
    }
    let x = choose(a, b);
    steps.push(st(format!("The order doesn't matter, so divide by {b}! = {}.", fact(b)), format!("{perm} ÷ {} = {x}", fact(b))));
    done("Counting", title, steps, x.to_string(), "Order doesn't matter? Multiply the choices, then divide by the repeats.")
}

fn sequences(l: &str) -> Option<Solved> {
    let term = after(l, &["next number", "next term", "next two", "next three", "nth term", "n-th term", "general term"]).is_some();
    let w: Vec<&str> = l.split_whitespace().collect();
    let nth = w.iter().find_map(|x| ["th", "st", "nd", "rd"].iter().find_map(|s| x.strip_suffix(s)).and_then(|d| d.parse::<i128>().ok()));
    let summing = any(l, &["sum of the first", "sum of first", "sum to infinity", "infinite sum"]);
    if !(term || summing || nth.is_some() && l.contains("term")) {
        return None;
    }
    // the list itself: numbers separated by commas
    let run = l.split(|c: char| !(c.is_ascii_digit() || " ,.-/".contains(c))).filter(|s| s.matches(',').count() >= 2).max_by_key(|s| s.len())?;
    let v: Vec<Rat> = run.split(',').filter_map(|p| numbers(p).first().copied()).collect();
    if v.len() < 3 {
        return None;
    }
    let count = if summing { after(l, &["first"]).and_then(|r| numbers(r).first().map(|q| q.n)) } else { None };
    let d = v[1] - v[0];
    let (ap, gp) = (v.windows(2).all(|p| p[1] - p[0] == d), v[0].n != 0 && v[1].n != 0 && v.windows(2).all(|p| p[0].n != 0 && p[1] / p[0] == v[1] / v[0]));
    let a = v[0];
    let title = format!("{}, …", v.iter().map(|q| nice(*q)).collect::<Vec<_>>().join(", "));
    let br = |q: Rat| if q.n < 0 { format!("({})", nice(q)) } else { nice(q) };
    if ap {
        let mut steps = vec![st("Take each number from the next one. The jump is always the same.", format!("d = {} − {} = {}", nice(v[1]), br(v[0]), nice(d)))];
        let gen = add(vec![E::N(a - d), mul(vec![E::N(d), v_('n')])]);
        steps.push(st("Use: first number + (n − 1) × jump.", format!("aₙ = {} + (n − 1) × {} = {}", nice(a), br(d), show(&gen))));
        let at = |k: i128| a + int(k - 1) * d;
        if let Some(k) = count {
            let s = int(k) * (a + at(k)) / int(2);
            steps.push(st(format!("Find the last number, number {k}."), format!("{} + {} × {} = {}", nice(a), k - 1, br(d), nice(at(k)))));
            steps.push(st("Sum = how many ÷ 2 × (first + last).", format!("{k}/2 × ({} + {}) = {}", nice(a), br(at(k)), nice(s))));
            return done("Sequences", title, steps, format!("Sum = {}", nice(s)), "First plus last, times how many, divided by 2.");
        }
        let ans = match nth {
            Some(k) => {
                steps.push(st(format!("Put in n = {k}."), format!("{} + {} × {} = {}", nice(a), k - 1, br(d), nice(at(k)))));
                nice(at(k))
            }
            None if any(l, &["nth", "n-th", "general"]) => format!("aₙ = {}", show(&gen)),
            None => nice(at(v.len() as i128 + 1)),
        };
        return done("Sequences", title, steps, ans, "Same jump every time: first + (n − 1) × jump.");
    }
    if gp {
        let q = v[1] / v[0];
        let mut steps = vec![st("Divide each number by the one before. It is always the same.", format!("r = {} ÷ {} = {}", nice(v[1]), br(v[0]), nice(q)))];
        if any(l, &["infinity", "infinite"]) {
            if q.abs() >= int(1) {
                return done("Sequences", title, steps, "It grows forever, so there is no sum", "Only works when r is between −1 and 1.");
            }
            let s = a / (int(1) - q);
            steps.push(st("The numbers shrink, so use first ÷ (1 − r).", format!("{} ÷ (1 − {}) = {}", nice(a), br(q), nice(s))));
            return done("Sequences", title, steps, format!("Sum = {}", nice(s)), "First ÷ (1 − r), only when r is between −1 and 1.");
        }
        if let Some(k) = count {
            let s = a * (q.powi(k) - int(1)) / (q - int(1));
            steps.push(st("Use: first × (rⁿ − 1) ÷ (r − 1).", format!("{} × ({}{} − 1) ÷ {} = {}", nice(a), br(q), sup(&k.to_string())?, br(q - int(1)), nice(s))));
            return done("Sequences", title, steps, format!("Sum = {}", nice(s)), "First × (rⁿ − 1) ÷ (r − 1).");
        }
        let k = nth.unwrap_or(v.len() as i128 + 1);
        let ans = if any(l, &["nth term", "n-th", "general"]) { format!("aₙ = {} × {}^(n−1)", nice(a), br(q)) } else {
            let y = a * q.powi(k - 1);
            steps.push(st(format!("Multiply {} times.", k - 1), format!("{} × {}{} = {}", nice(a), br(q), sup(&(k - 1).to_string())?, nice(y))));
            nice(y)
        };
        return done("Sequences", title, steps, ans, "Same times every step: first × r^(n − 1).");
    }
    if term {
        if v.windows(3).all(|p| p[0] + p[1] == p[2]) {
            let y = v[v.len() - 1] + v[v.len() - 2];
            return done("Sequences", title, vec![st("Each number is the two before it added together (Fibonacci style).", format!("{} + {} = {}", nice(v[v.len() - 2]), nice(v[v.len() - 1]), nice(y)))], nice(y), "Add the last two.");
        }
        let dd: Vec<Rat> = v.windows(2).map(|p| p[1] - p[0]).collect();
        let e = dd[1] - dd[0];
        if v.len() >= 4 && dd.windows(2).all(|p| p[1] - p[0] == e) {
            let nx = *dd.last()? + e;
            let y = *v.last()? + nx;
            let qa = e / int(2);
            let qb = dd[0] - int(3) * qa;
            let gen = from_poly(&[a - qa - qb, qb, qa], 'n');
            let steps = vec![st("Look at the jumps.", dd.iter().map(|q| nice(*q)).collect::<Vec<_>>().join(", ")), st(format!("The jumps grow by {} each time, so the next jump is {}.", nice(e), nice(nx)), format!("{} + {} = {}", nice(*v.last()?), br(nx), nice(y)))];
            return done("Sequences", title, steps, if any(l, &["nth", "general"]) { format!("aₙ = {}", show(&gen)) } else { nice(y) }, "If the jumps change, look at the jumps of the jumps.");
        }
    }
    None
}
fn v_(c: char) -> E {
    E::V(c)
}

/// Bought for one price, sold for another: the profit or loss, and its percent.
fn profit(q: &str) -> Option<Solved> {
    let l = q.to_lowercase().replace("rs.", " ").replace(['₹', ','], " ").replace("rs ", " ");
    let l = l.replace("  ", " ");
    if !any(&l, &["profit", "loss", "gain"]) || !any(&l, &["percent", "per cent", "%"]) || l.chars().any(|c| c == '%') && l.split('%').next()?.trim_end().ends_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let buy = ["buys", "bought", "cost price", "purchased", "buying"].iter().filter_map(|k| l.find(k)).min()?;
    let sell = ["sells", "sold", "selling price", "selling"].iter().filter_map(|k| l.find(k)).min()?;
    let n: Vec<Rat> = numbers(&l);
    let [a, b] = n[..] else { return None };
    if any(&l, &["dozen", "each", "repair", "overhead", "transport", "spends", "discount", "marked", "per kg"]) || a.f() <= 0.0 || b.f() <= 0.0 {
        return None;
    }
    let (cp, sp) = if buy < sell { (a, b) } else { (b, a) };
    if cp == sp {
        return None;
    }
    let up = sp.f() > cp.f();
    let d = (sp - cp).abs();
    let p = d * int(100) / cp;
    let word = if up { "profit" } else { "loss" };
    let ans = if p.is_int() { format!("{}%", nice(p)) } else if p.decimal().is_some_and(|d| d.len() < 8) { format!("{}%", p.decimal()?) } else { format!("{}% ≈ {}%", nice(p), num((p.f() * 100.0).round() / 100.0)) };
    done("Percentages", if up { "Profit percent" } else { "Loss percent" }, vec![
        if up { st("Selling price is more, so it is a profit.", format!("{} − {} = {}", nice(sp), nice(cp), nice(d))) } else { st("Selling price is less, so it is a loss.", format!("{} − {} = {}", nice(cp), nice(sp), nice(d))) },
        st("Divide by the cost price and multiply by 100.", format!("{} ÷ {} × 100 = {}", nice(d), nice(cp), ans)),
    ], format!("{ans} {word}"), "Profit and loss percent are always on the cost price.")
}
/// A train passing a pole, a platform or a bridge: it has to cover its own length too.
fn train(l: &str) -> Option<Solved> {
    let l = &l.replace(['−', ','], " ");
    if !l.contains("train") || any(l, &["another", "two trains", "opposite", "same direction", "find its length", "length of the train", "find the length", "find the speed", "what is the speed", "speed of the train in", "walking", "running at the rate", "overtake"]) || !any(l, &["how long", "time", "how many seconds"]) {
        return None;
    }
    let w: Vec<&str> = l.split_whitespace().collect();
    let num_before = |unit: &[&str]| -> Vec<Rat> {
        w.windows(2).filter(|p| unit.contains(&p[1].trim_end_matches(['.', '?']))).filter_map(|p| Rat::parse(p[0])).collect()
    };
    let m = num_before(&["m", "metre", "metres", "meter", "meters"]);
    let (kmh, ms) = (num_before(&["km/h", "kmph", "km/hr", "kmph."]), num_before(&["m/s"]));
    let v = match (&kmh[..], &ms[..]) { ([k], []) => *k * crate::maths::r(5, 18), ([], [s]) => *s, _ => return None };
    let long = any(l, &["platform", "bridge", "tunnel"]);
    let point = any(l, &["pole", "post", "tree", "man standing", "person standing", "signal"]);
    let d = match (&m[..], long, point) { ([a], false, true) => *a, ([a, b], true, false) => *a + *b, _ => return None };
    if v.f() <= 0.0 {
        return None;
    }
    let t = d / v;
    let mut steps = vec![];
    if let [k] = kmh[..] {
        steps.push(st("Change km/h to m/s: multiply by 5/18.", format!("{} × 5/18 = {} m/s", nice(k), nice(v))));
    }
    steps.push(if long { st("The train must cover its own length and the length of the platform or bridge.", format!("{} + {} = {} m", nice(m[0]), nice(m[1]), nice(d))) } else { st("To pass a pole, the train covers just its own length.", format!("distance = {} m", nice(d))) });
    steps.push(st("Time is distance divided by speed.", format!("{} ÷ {} = {}", nice(d), nice(v), nice(t))));
    done("Word problems", "Train", steps, format!("{} s", both_rat(t)), "Pole: own length. Platform: own length plus platform.")
}
fn both_rat(t: Rat) -> String {
    if t.is_int() { nice(t) } else { format!("{} ≈ {}", nice(t), crate::maths::num((t.f() * 100.0).round() / 100.0)) }
}
/// A ladder against a wall: the ladder is always the longest side.
fn ladder(l: &str) -> Option<Solved> {
    if !l.contains("ladder") || !any(l, &["wall", "window", "building", "pole", "ground"]) || any(l, &["angle", "°", "slid", "slip", "pull", "moved", "ratio", "sin", "cos", "tan"]) {
        return None;
    }
    let n: Vec<Rat> = numbers(l);
    let [a, b] = n[..] else { return None };
    // the number nearest to the word is its length: "a ladder 10 m long", "a 10 m long ladder"
    let at = l.find("ladder")?;
    let (pa, pb) = (l.find(&nice(a))?, l.rfind(&nice(b))?);
    let long = if pa.abs_diff(at) <= pb.abs_diff(at) { (a, b) } else { (b, a) };
    // "how long is the ladder?" gives both short sides instead
    if any(l, &["length of the ladder", "long is the ladder", "how long a ladder", "long should the ladder"]) {
        let c = (a * a + b * b).f().sqrt();
        let whole = (c - c.round()).abs() < 1e-9;
        let v = if whole { format!("{}", c.round()) } else { format!("√{} ≈ {:.2}", nice(a * a + b * b), c) };
        return done("Geometry", "Ladder and wall", vec![st("The ladder is the longest side of a right triangle.", "ladder² = height² + distance²"), st("Put the numbers in.", format!("{}² + {}² = {}", nice(a), nice(b), nice(a * a + b * b)))], v, "The ladder is always the longest side.");
    }
    let (c, s) = long;
    if c.f() <= s.f() {
        return None;
    }
    let sq = c * c - s * s;
    let r = sq.f().sqrt();
    let v = if (r - r.round()).abs() < 1e-9 { format!("{}", r.round()) } else { format!("√{} ≈ {r:.2}", nice(sq)) };
    let unit = if l.contains(" cm") { " cm" } else if l.contains(" ft") || l.contains("feet") { " ft" } else { " m" };
    done("Geometry", "Ladder and wall", vec![
        st("The ladder is the longest side of a right triangle.", "ladder² = height² + distance²"),
        st("Put the numbers in.", format!("{}² − {}² = {}", nice(c), nice(s), nice(sq))),
        st("Take the square root.", format!("√{} = {v}{unit}", nice(sq))),
    ], format!("{v}{unit}"), "The ladder is always the longest side.")
}
/// Direction ratios and cosines of a line such as (1 − x)/0 = y = z. A 0 under a bracket there is not a division.
fn direction(q: &str) -> Option<Solved> {
    let low = q.to_lowercase().replace('−', "-");
    let ratios = low.contains("direction ratio");
    if !low.contains("line") || !(ratios || low.contains("direction co")) {
        return None;
    }
    let s: String = low.chars().filter(|c| !c.is_whitespace()).collect();
    // from the first bracket or letter of the equation to its end
    let mut d: [Option<(i128, i128)>; 3] = [None; 3];
    let parts: Vec<&str> = s.split('=').collect();
    if parts.len() != 3 {
        return None;
    }
    for p in parts {
        let (k, c) = ['x', 'y', 'z'].iter().enumerate().find_map(|(k, c)| p.char_indices().filter(|(i, x)| x == c && !p[..*i].ends_with(|a: char| a.is_alphabetic()) && !p[i + 1..].starts_with(|a: char| a.is_alphabetic() && a != 'a')).last().map(|(i, _)| (k, i)))?;
        let before = &p[..c];
        let digits: String = before.chars().rev().take_while(char::is_ascii_digit).collect::<String>().chars().rev().collect();
        let sign = before[..before.len() - digits.len()].ends_with('-');
        let coef = if digits.is_empty() { 1 } else { digits.parse::<i128>().ok()? } * if sign { -1 } else { 1 };
        let under = p[c + 1..].split_once('/').map_or(Some(1), |(_, u)| {
            let u = u.trim_start_matches('(');
            let n: String = u.chars().enumerate().take_while(|(i, c)| c.is_ascii_digit() || *i == 0 && *c == '-').map(|x| x.1).collect();
            n.parse::<i128>().ok()
        })?;
        d[k] = Some((under, coef));
    }
    let d = [d[0]?, d[1]?, d[2]?];
    if d.iter().any(|x| x.1 == 0) {
        return None;
    }
    // under/coef for each, made whole
    let m: i128 = d.iter().map(|x| x.1.abs()).product();
    let mut n: Vec<i128> = d.iter().map(|x| x.0 * m / x.1).collect();
    let g = n.iter().fold(0, |a, b| crate::maths::gcd(a, *b)).abs().max(1);
    n.iter_mut().for_each(|x| *x /= g);
    let sq: i128 = n.iter().map(|x| x * x).sum();
    if sq == 0 {
        return None;
    }
    let list = |v: &[String]| v.join(", ");
    let r = list(&n.iter().map(|x| nice(int(*x))).collect::<Vec<_>>());
    let root = (sq as f64).sqrt();
    let whole = root.fract() == 0.0;
    let cos = list(&n.iter().map(|x| if *x == 0 { "0".into() } else if whole { nice(crate::maths::r(*x, root as i128)) } else { format!("{}/√{sq}", nice(int(*x))) }).collect::<Vec<_>>());
    let mut steps = vec![st("Write each part so that x, y and z stand alone with a plus sign. The numbers underneath are the direction ratios.", format!("direction ratios: {r}")), ];
    if ratios {
        return done("Vectors", "Direction ratios", steps, r, "The numbers under x, y and z are the direction ratios.");
    }
    steps.push(st("Find the length.", format!("√({}) = √{sq}", n.iter().map(|x| format!("{}²", if *x < 0 { format!("({})", nice(int(*x))) } else { x.to_string() })).collect::<Vec<_>>().join(" + "))));
    steps.push(st("Divide each one by the length.", cos.clone()));
    done("Vectors", "Direction cosines", steps, format!("{cos} (or all with the opposite sign)"), "A 0 underneath means that direction ratio is 0. It is not a division.")
}
/// "A is a 3 × 3 matrix and |A| = 5, find |2A|": every row is multiplied, so the number comes out once for each row.
fn scaled_determinant(q: &str) -> Option<Solved> {
    let s: String = q.replace(['×', 'X', '*'], "x").replace("−", "-").chars().filter(|c| !c.is_whitespace()).collect();
    let low = s.to_lowercase();
    if !any(&low, &["matrix", "order"]) {
        return None;
    }
    let n = (2..=4).find(|n| low.contains(&format!("{n}x{n}")) || low.contains(&format!("order{n}")))?;
    let i = low.find("|a|=")?;
    let d: i128 = low[i + 4..].chars().enumerate().take_while(|(k, c)| c.is_ascii_digit() || *k == 0 && *c == '-').map(|x| x.1).collect::<String>().parse().ok()?;
    let j = low.match_indices("a|").find_map(|(j, _)| {
        let h = low[..j].rfind('|')?;
        low[h + 1..j].parse::<i128>().ok()
    })?;
    let p = j.checked_pow(n as u32)?;
    done("Matrices", "Determinant", vec![
        st("Every one of the {} rows is multiplied.".replace("{}", &n.to_string()).as_str(), format!("|{j}A| = {j}{} × |A|", crate::maths::sup(&n.to_string())?)),
        st("Put the numbers in.", format!("{p} × {d} = {}", p * d)),
    ], format!("{}", p * d), "|kA| = kⁿ|A| for an n × n matrix.")
}

fn matrices(l: &str) -> Option<Solved> {
    if !l.contains("[[") && !any(l, &["matrix", "determinant"]) {
        return None;
    }
    let read_m = |s: &str| -> Option<Vec<Vec<Rat>>> {
        let rows: Vec<Vec<Rat>> = s.split(if s.contains("],") || s.contains("]") { ']' } else { ';' }).map(numbers).filter(|r| !r.is_empty()).collect();
        let k = rows.first()?.len();
        (rows.iter().all(|r| r.len() == k) && k <= 4 && rows.len() <= 4).then_some(rows)
    };
    let row = |m: &[Vec<Rat>]| m.iter().map(|r| format!("[{}]", r.iter().map(|q| nice(*q)).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join(" ");
    let mats: Vec<Vec<Vec<Rat>>> = l.split("]]").filter_map(|p| p.find("[[").and_then(|i| read_m(&p[i..]))).collect();
    let m = mats.first().cloned().or_else(|| after(l, &["matrix", "determinant of", "determinant"]).and_then(read_m))?;
    if m.len() < 2 && !l.contains("[[") {
        return None; // a lone number is not a matrix
    }
    let det = |m: &[Vec<Rat>]| -> Rat {
        fn d(m: &[Vec<Rat>]) -> Rat {
            if m.len() == 1 {
                return m[0][0];
            }
            (0..m.len()).fold(int(0), |a, j| {
                let s: Vec<Vec<Rat>> = m[1..].iter().map(|r| r.iter().enumerate().filter(|(i, _)| *i != j).map(|x| *x.1).collect()).collect();
                a + m[0][j] * d(&s) * int(if j % 2 == 0 { 1 } else { -1 })
            })
        }
        d(m)
    };
    let square = m.len() == m[0].len();
    if mats.len() == 2 && any(l, &["multiply", "*", "product"]) {
        let b = &mats[1];
        if m[0].len() != b.len() {
            return done("Matrices", "Multiply the matrices", vec![st("Columns of the first must match rows of the second.", format!("{} ≠ {}", m[0].len(), b.len()))], "They can't be multiplied", "Row times column.");
        }
        let p: Vec<Vec<Rat>> = m.iter().map(|r| (0..b[0].len()).map(|j| r.iter().zip(b).fold(int(0), |a, (x, y)| a + *x * y[j])).collect()).collect();
        let first = m[0].iter().zip(b).map(|(x, y)| format!("{}×{}", nice(*x), nice(y[0]))).collect::<Vec<_>>().join(" + ");
        return done("Matrices", "Multiply the matrices", vec![st("Row times column. The top-left number is:", format!("{first} = {}", nice(p[0][0]))), st("Do the same for every place.", row(&p))], row(&p), "Row times column, add as you go.");
    }
    if !square {
        return None;
    }
    let d = det(&m);
    let mut steps = vec![st("The matrix:", row(&m))];
    if m.len() == 2 {
        steps.push(st("Multiply down the slope, then take away the other slope: ad − bc.", format!("{}×{} − {}×{} = {}", nice(m[0][0]), nice(m[1][1]), nice(m[0][1]), nice(m[1][0]), nice(d))));
    } else {
        steps.push(st("Go along the top row. Each number times the smaller determinant left when you cover its row and column, with signs + − +.", format!("det = {}", nice(d))));
    }
    if l.contains("inverse") {
        if d.n == 0 {
            return done("Matrices", "Inverse", steps, "No inverse, because the determinant is 0", "Determinant 0 means no inverse.");
        }
        let k = m.len();
        let mut a: Vec<Vec<Rat>> = m.iter().enumerate().map(|(i, r)| r.iter().copied().chain((0..k).map(|j| int((i == j) as i128))).collect()).collect();
        for i in 0..k {
            let p = (i..k).find(|j| a[*j][i].n != 0)?;
            a.swap(i, p);
            let q = a[i][i];
            a[i].iter_mut().for_each(|x| *x = *x / q);
            for j in 0..k {
                if j != i {
                    let f = a[j][i];
                    for c in 0..2 * k {
                        a[j][c] = a[j][c] - f * a[i][c];
                    }
                }
            }
        }
        let inv: Vec<Vec<Rat>> = a.iter().map(|r| r[k..].to_vec()).collect();
        steps.push(st(if k == 2 { "Swap the corners, change the signs of the other two, divide by the determinant." } else { "Row-reduce with the identity matrix beside it." }, row(&inv)));
        return done("Matrices", "Inverse", steps, row(&inv), "Swap, change signs, divide by the determinant.");
    }
    if l.contains("eigenvalue") && m.len() == 2 {
        let tr = m[0][0] + m[1][1];
        let p = from_poly(&[d, -tr, int(1)], 'λ');
        steps.push(st("Use λ² − (sum of the main diagonal)·λ + determinant = 0.", format!("{} = 0", show(&p))));
        let rr = solve_for(&p, &n(0), 'λ')?;
        steps.extend(rr.steps);
        let ans = if rr.note.is_empty() { rr.found.iter().map(|x| format!("λ = {}", both(x))).collect::<Vec<_>>().join("  or  ") } else { rr.note };
        return done("Matrices", "Eigenvalues", steps, ans, "Sum of the diagonal, determinant, then a quadratic.");
    }
    if any(l, &["determinant", "det"]) {
        return done("Matrices", "Determinant", steps, nice(d), "For 2×2: ad − bc.");
    }
    None
}

fn coordinates(l: &str) -> Option<Solved> {
    // pairs such as (1, 2)
    let mut pts: Vec<Vec<Rat>> = vec![];
    for p in l.split('(').skip(1) {
        if let Some((a, _)) = p.split_once(')') {
            if a.contains(',') {
                let v = a.split(',').map(|x| read(x).map(|t| t.e())).collect::<Option<Vec<E>>>().unwrap_or_default();
                let v: Vec<Rat> = v.into_iter().filter_map(|e| if let E::N(q) = e { Some(q) } else { None }).collect();
                if v.len() >= 2 {
                    pts.push(v);
                }
            }
        }
    }
    let br = |q: Rat| if q.n < 0 { format!("({})", nice(q)) } else { nice(q) };
    let name = |p: &[Rat]| format!("({})", p.iter().map(|q| nice(*q)).collect::<Vec<_>>().join(", "));
    if any(l, &["magnitude", "length of vector", "length of the vector"]) && pts.len() == 1 {
        let s = pts[0].iter().fold(int(0), |a, q| a + *q * *q);
        return done("Vectors", format!("Length of {}", name(&pts[0])), vec![st("Square each part and add.", format!("{} = {}", pts[0].iter().map(|q| format!("{}²", br(*q))).collect::<Vec<_>>().join(" + "), nice(s))), st("Take the square root.", format!("√{} = {}", nice(s), show(&pow(E::N(s), half()))))], both(&pow(E::N(s), half())), "It is just Pythagoras.");
    }
    if pts.len() != 2 || pts[0].len() != pts[1].len() {
        return None;
    }
    let (a, b) = (&pts[0], &pts[1]);
    if any(l, &["dot product", "scalar product", " . ", "angle between"]) {
        let d = a.iter().zip(b).fold(int(0), |s, (x, y)| s + *x * *y);
        let mut steps = vec![st("Multiply matching parts and add.", format!("{} = {}", a.iter().zip(b).map(|(x, y)| format!("{}×{}", br(*x), br(*y))).collect::<Vec<_>>().join(" + "), nice(d)))];
        if l.contains("angle") {
            let len = |p: &[Rat]| p.iter().map(|q| q.f() * q.f()).sum::<f64>().sqrt();
            let c = d.f() / len(a) / len(b);
            steps.push(st("Divide by both lengths to get cos of the angle.", format!("cos θ = {}", num(c))));
            return done("Vectors", "Angle between vectors", steps, format!("θ ≈ {}°", num((c.acos().to_degrees() * 100.0).round() / 100.0)), "cos θ = dot product ÷ (length × length).");
        }
        return done("Vectors", "Dot product", steps, nice(d), "Match, multiply, add. If it is 0, they are at right angles.");
    }
    if l.contains("cross product") && a.len() == 3 {
        let c = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        return done("Vectors", "Cross product", vec![st("Cover each column in turn and cross-multiply the other two.", format!("({}×{} − {}×{}, …)", br(a[1]), br(b[2]), br(a[2]), br(b[1])))], name(&c), "The answer points at right angles to both.");
    }
    if a.len() != 2 {
        return None;
    }
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let title = |t: &str| format!("{t} {} and {}", name(a), name(b));
    if l.contains("distance") {
        let s = dx * dx + dy * dy;
        let e = pow(E::N(s), half());
        let mut o = done("Geometry", title("Distance between"), vec![st("How far across, and how far up?", format!("{} − {} = {},   {} − {} = {}", nice(b[0]), br(a[0]), nice(dx), nice(b[1]), br(a[1]), nice(dy))), st("Use Pythagoras.", format!("√({}² + {}²) = √{} = {}", br(dx), br(dy), nice(s), show(&e)))], both(&e), "Across squared plus up squared, then square root.")?;
        o.pic = Pic::Shape("triangle", vec![nice(dx.abs()), nice(dy.abs()), show(&e)]);
        return Some(o);
    }
    if any(l, &["midpoint", "mid point", "middle point"]) {
        let m = [(a[0] + b[0]) / int(2), (a[1] + b[1]) / int(2)];
        return done("Geometry", title("Midpoint of"), vec![st("Average the x values and average the y values.", format!("(({} + {})/2, ({} + {})/2)", nice(a[0]), br(b[0]), nice(a[1]), br(b[1])))], name(&m), "The middle is just the average.");
    }
    if any(l, &["slope", "gradient", "line through", "line passing", "equation of the line", "equation of line"]) {
        if dx.n == 0 {
            return done("Geometry", title("Line through"), vec![st("The x values are the same, so the line goes straight up.", format!("x = {}", nice(a[0])))], format!("x = {} (no slope)", nice(a[0])), "Slope is up divided by across.");
        }
        let m = dy / dx;
        let k = a[1] - m * a[0];
        let line = format!("y = {}", show(&from_poly(&[k, m], 'x')));
        let mut steps = vec![st("Slope = up ÷ across.", format!("m = ({} − {}) / ({} − {}) = {}", nice(b[1]), br(a[1]), nice(b[0]), br(a[0]), nice(m)))];
        let only = any(l, &["slope", "gradient"]) && !l.contains("equation");
        if !only {
            steps.push(st("Put one point into y = mx + c to find c.", format!("{} = {} × {} + c,  c = {}", nice(a[1]), br(m), br(a[0]), nice(k))));
        }
        let mut s = done("Geometry", title("Line through"), steps, if only { format!("slope = {}", nice(m)) } else { line }, "Slope is up divided by across.")?;
        s.pic = Pic::Plot(E1(from_poly(&[k, m], 'x')), vec![(a[0].f(), a[1].f()), (b[0].f(), b[1].f())]);
        return Some(s);
    }
    None
}

// ---------- word problems ----------

/// "Three consecutive numbers add to 72", "5 more than twice a number is 17".
fn number_stories(l: &str) -> Option<Solved> {
    let v = numbers(l);
    let word = |s: &str| ["", "one", "two", "three", "four", "five"].iter().position(|w| *w == s).map(|i| i as i128);
    if l.contains("consecutive") {
        let i = l.find("consecutive")?;
        let k = l[..i].split_whitespace().rev().find_map(|w| word(w).or(w.parse().ok()))?;
        let step = if any(l, &["even", "odd"]) { 2 } else { 1 };
        let s = v.iter().rev().find(|q| q.n != k || v.len() == 1)?;
        if !(2..=5).contains(&k) || !any(l, &["sum", "add", "total"]) {
            return None;
        }
        let extra = step * k * (k - 1) / 2;
        let x = (*s - int(extra)) / int(k);
        let bad = !x.is_int() || l.contains("even") && x.n % 2 != 0 || l.contains("odd") && x.n % 2 == 0;
        let all: Vec<String> = (0..k).map(|j| if j == 0 { "x".into() } else { format!("(x + {})", j * step) }).collect();
        let steps = vec![st("Call the first number x. The next ones follow on.", all.join(", ")), st("Add them up.", format!("{k}x + {extra} = {}", nice(*s))), st(format!("Take away {extra}, then divide by {k}."), format!("x = {}", nice(x)))];
        return done("Algebra", format!("{k} numbers in a row that add to {}", nice(*s)), steps, if bad { "There are no such numbers".into() } else { (0..k).map(|j| (x.n + j * step).to_string()).collect::<Vec<_>>().join(", ") }, "Call the first one x and build the others from it.");
    }
    if l.contains("sum of two numbers") && l.contains("difference") && v.len() == 2 {
        let (s, d) = (v[0], v[1]);
        let (x, y) = ((s + d) / int(2), (s - d) / int(2));
        return done("Algebra", "Two numbers from their sum and difference", vec![st("Call them x and y.", format!("x + y = {},   x − y = {}", nice(s), nice(d))), st("Add the two lines: y disappears.", format!("2x = {}", nice(s + d))), st("Halve it, then find y.", format!("x = {}, y = {}", nice(x), nice(y)))], format!("{} and {}", nice(x), nice(y)), "Sum plus difference, halved, gives the bigger one.");
    }
    if any(l, &["a number", "certain number", "the number"]) && any(l, &[" is ", " = ", " gives ", "result is"]) && !l.contains('%') {
        let mut s = format!(" {l} ");
        for (a, b) in [
            ("i think of a number", ""), ("when ", ""), ("if ", ""), ("twice a number", "2*x"), ("double a number", "2*x"), ("thrice a number", "3*x"), ("triple a number", "3*x"), ("half of a number", "x/2"), ("half a number", "x/2"), ("one third of a number", "x/3"),
            ("a certain number", "x"), ("a number", "x"), ("the number", "x"), (" the result is ", " = "), (" gives ", " = "), (" is ", " = "), (" is added to ", " + "), (" added to ", " + "), (" increased by ", " + "), (" decreased by ", " - "),
            (" subtracted from ", " <- "), (" less than ", " <- "), (" more than ", " + "), (" find ", " . "), (" what ", " . "),
        ] {
            s = s.replace(a, b);
        }
        let s = s.split(['.', '?']).find(|p| p.contains('=') && p.contains('x'))?.trim().trim_end_matches(',').to_string();
        let (a, b) = s.split_once('=')?;
        let a = match a.split_once("<-") { Some((p, q)) => format!("({q}) - ({p})"), None => a.to_string() };
        let (a, b) = (read(a.trim())?.e(), read(b.trim().trim_end_matches(','))?.e());
        if !a.has('x') {
            return None;
        }
        let rr = solve_for(&a, &b, 'x')?;
        let mut steps = vec![st("Call the number x and write the story as an equation.", format!("{} = {}", show(&a), show(&b)))];
        steps.extend(rr.steps);
        let ans = rr.found.iter().map(show).collect::<Vec<_>>().join(" or ");
        return (!ans.is_empty()).then(|| done("Algebra", "Find the number", steps, ans, "Turn the words into an equation, then solve it.")).flatten();
    }
    None
}

/// "3 pens cost 45, how much do 7 cost?" and "6 men take 10 days, how long do 4 men take?"
fn proportion(l: &str) -> Option<Solved> {
    if l.contains('=') || l.contains('%') {
        return None;
    }
    let s = l.replace(['$', '₹', '€', '£'], " ").replace(" rs.", " ").replace(" rs ", " ").replace([',', '?'], " ").replace(". ", " . ");
    let w: Vec<&str> = s.split_whitespace().map(|x| x.trim_end_matches('.')).collect();
    let root = |x: &str| x.trim_end_matches('s').to_string();
    const NOT: &[&str] = &["for", "at", "in", "and", "of", "cost", "costs", "is", "to", "the", "a", "per", "each", "more", "", "take", "takes", "how", "what", "if", "then", "using", "use"];
    let n: Vec<(Rat, String)> = w.iter().enumerate().filter_map(|(i, x)| {
        let q = Rat::parse(x)?;
        let after = w.get(i + 1).copied().unwrap_or("");
        Some((q, if NOT.contains(&after) { String::new() } else { root(after) }))
    }).collect();
    if n.len() != 3 || n.iter().any(|x| x.0.n <= 0) || !any(l, &["how much", "how many", "how long", "how far", "find", "what is", "what will", "cost of", "price of"]) {
        return None;
    }
    let price = any(l, &["cost", "price", "sell", "buy", "pay", "worth", "for "]);
    // which two numbers count the same thing?
    let (a, c, b, thing) = if !n[0].1.is_empty() && n[0].1 == n[2].1 { (0, 2, 1, n[0].1.clone()) } else if !n[1].1.is_empty() && n[1].1 == n[2].1 { (1, 2, 0, n[1].1.clone()) } else if l.contains(" at ") && price && n[0].1.is_empty() && !n[2].1.is_empty() { (0, 2, 1, n[2].1.clone()) } else { return None };
    let (x, y, k) = (n[a].0, n[c].0, n[b].0);
    if n[b].1 == thing || any(l, &["left", "remain", "altogether", "in all", "each", "speed", "average", "ratio", "older", "younger", "age"]) {
        return None;
    }
    let d = |q: Rat| q.decimal().unwrap_or_else(|| both(&E::N(q)));
    let time = ["day", "hour", "minute", "week", "month", "hr"].contains(&n[b].1.as_str());
    let crew = ["men", "man", "worker", "people", "person", "machine", "pump", "tap", "painter", "farmer", "women", "labourer", "laborer", "builder", "printer", "horse", "cow", "student", "pipe"].contains(&thing.as_str());
    let unit = if n[b].1.is_empty() || ["find", "calculate", "work", "and"].contains(&n[b].1.as_str()) { String::new() } else { format!(" {}s", n[b].1) };
    let things = if thing.ends_with("en") || thing == "people" { thing.clone() } else { format!("{thing}s") };
    if time && crew {
        let all = x * k;
        return done("Ratio", format!("{} {things} instead of {}", d(y), d(x)), vec![st(format!("Find the whole job: {} {things} for {}{unit}.", d(x), d(k)), format!("{} × {} = {}", d(x), d(k), d(all))), st(format!("Share it between {} {things}.", d(y)), format!("{} ÷ {} = {}", d(all), d(y), d(all / y)))], format!("{}{unit}", d(all / y)), "More hands, less time: multiply first, then divide.");
    }
    if crew && !price {
        return None;
    }
    let one = k / x;
    done("Ratio", format!("From {} {things} to {}", d(x), d(y)), vec![st(format!("Find the value of just one {thing}."), format!("{} ÷ {} = {}", d(k), d(x), d(one))), st(format!("Multiply by {}.", d(y)), format!("{} × {} = {}", d(one), d(y), d(one * y)))], format!("{}{unit}", d(one * y)), "Find one first. Then you can find any number of them.")
}

/// A question about amounts that this engine couldn't work out, so an answer to it needs checking.
pub fn looks_like_a_sum(q: &str) -> bool {
    let l = q.to_lowercase();
    numbers(&l).len() >= 2 && any(&l, &["how much", "how many", "how long", "how far", "how fast", "find", "calculate", "what is", "solve", "probability", "total", "ratio", "percent", "%", "area", "volume", "speed", "work out", "determine", "prove"])
}

/// One particular question to work out, and not a topic to explain.
pub fn is_a_task(q: &str) -> bool {
    let l = q.to_lowercase();
    let n = l.chars().filter(char::is_ascii_digit).count();
    any(&l, &["∫", "dy/dx", "evaluate", "maximise z", "minimise z"]) || l.contains('=') && n > 1 || n > 1 && any(&l, &["find ", "solve", "calculate", "prove that", "show that", "integrate", "differentiate"])
}
/// Worth a slower, more careful model.
pub fn is_hard(q: &str) -> bool {
    let l = q.to_lowercase();
    looks_like_a_sum(q) || any(&l, &["prove", "derive", "proof", "theorem", "eigen", "integral", "differential equation", "matrix", "probability", "quantum", "relativity", "entropy", "thermodynamic", "optimi", "step by step", "why is it that", "logic puzzle", "phd", "olympiad", "jee", "mcat", "calculate"])
}
fn story_trap(q: &str) -> bool {
    let l = q.to_lowercase();
    q.split_whitespace().count() > 40 || any(&l, &["probab", "percent", "%", "average", "speed", "per hour", "km", "area", "perimeter", "sum of", "half", "third", "quarter", "remainder", "ways", "years ago", "years old", " age", "square", "angle", "pack of", "dozen"])
}

/// Short stories for the first grades: having, giving, sharing.
fn story(l: &str) -> Option<Solved> {
    if l.contains('=') || l.contains('%') || !l.contains("how many") && !l.contains("how much") {
        return None;
    }
    // small numbers are often written out
    let mut s = format!(" {} ", l.replace(['.', ',', '?'], " "));
    for (i, w) in ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"].iter().enumerate().skip(2) {
        s = s.replace(&format!(" {w} "), &format!(" {i} "));
    }
    let v = numbers(&s);
    if !(2..=3).contains(&v.len()) || v.iter().any(|q| q.n < 0) {
        return None;
    }
    let ask = &s[s.find("how m")?..];
    let story = &s[..s.find("how m")?];
    let has = |k: &[&str]| k.iter().any(|w| story.contains(&format!(" {w} ")));
    let away = has(&["gives", "gave", "give", "eats", "ate", "eat", "loses", "lost", "sells", "sold", "spends", "spent", "uses", "used", "leave", "left", "flew", "fly", "broke", "break", "takes", "took", "died", "fell", "popped", "removed"]);
    let more = has(&["more", "gets", "got", "buys", "bought", "finds", "found", "picks", "adds", "added", "receives", "received", "join", "joined", "came", "come", "another", "earns", "earned"]) || any(ask, &["altogether", "in all", "in total", " total"]);
    let each = has(&["each", "every", "per"]) || any(ask, &[" each ", " per "]);
    let share = has(&["shared", "shares", "share", "divided", "divides", "split", "splits", "equally", "among", "between"]);
    let compare = any(ask, &["how many more", "how much more", "how many fewer"]);
    let d = |q: Rat| q.decimal().unwrap_or(q.nice());
    let (a, b) = (v[0], v[1]);
    let thing = ask.split_whitespace().nth(2).filter(|w| w.chars().all(char::is_alphabetic) && !["does", "do", "did", "are", "is", "will", "more", "money", "each"].contains(w)).unwrap_or("");
    let one = |o: char, x: Rat, say: &str, tip: &'static str| {
        let z = match o { '+' => a + b, '−' => a - b, '×' => a * b, _ => a / b };
        let _ = x;
        let mut s = done("Word problems", "Story problem", vec![st(format!("The story starts with {}.", d(a)), d(a)), st(say, format!("{} {o} {} = {}", d(a), d(b), d(z)))], format!("{} {thing}", d(z)).trim().to_string(), tip)?;
        if a.is_int() && b.is_int() && a.n <= 12 && b.n <= 12 && o != '÷' && z.n <= 48 && z.n >= 0 {
            s.pic = Pic::Count(a.n as u32, if o == '−' { '-' } else if o == '×' { '*' } else { '+' }, b.n as u32);
        }
        Some(s)
    };
    if v.len() == 3 {
        if away != more && !each && !share && !compare {
            let z = if away { a - b - v[2] } else { a + b + v[2] };
            let o = if away { '−' } else { '+' };
            return if z.n < 0 { None } else { done("Word problems", "Story problem", vec![st(format!("Start with {}, then follow the story.", d(a)), format!("{} {o} {} {o} {} = {}", d(a), d(b), d(v[2]), d(z)))], format!("{} {thing}", d(z)).trim().to_string(), "Going away: take away. Coming in: add.") };
        }
        if away && more && !each && !share {
            // which happens first?
            let verbs = |k: &[&str]| k.iter().filter_map(|w| story.find(&format!(" {w} "))).min().unwrap_or(9999);
            let (i, j) = (verbs(&["gives", "gave", "eats", "ate", "loses", "lost", "sells", "sold", "spends", "spent", "uses", "used"]), verbs(&["more", "gets", "got", "buys", "bought", "finds", "found", "another", "receives"]));
            let z = if i < j { a - b + v[2] } else { a + b - v[2] };
            let (o, p) = if i < j { ('−', '+') } else { ('+', '−') };
            return if z.n < 0 { None } else { done("Word problems", "Story problem", vec![st("Follow the story one step at a time.", format!("{} {o} {} {p} {} = {}", d(a), d(b), d(v[2]), d(z)))], format!("{} {thing}", d(z)).trim().to_string(), "Going away: take away. Coming in: add.") };
        }
        return None;
    }
    if compare && !each {
        return if a >= b { one('−', a, "How many more? Take the smaller from the bigger.", "How many more means take away.") } else { None };
    }
    if share && !away && b.n != 0 && (a / b).is_int() {
        return one('÷', a, "Sharing equally means divide.", "Sharing equally? Divide.");
    }
    if each && !share && !away && !more || each && any(ask, &["altogether", "in all", "in total"]) {
        return one('×', a, "The same number in every group means multiply.", "Equal groups? Multiply.");
    }
    if away && !each && !share && a >= b {
        return one('−', a, "Some go away, so take away.", "Going away: take away.");
    }
    if more && !away && !each && !share {
        return one('+', a, "More come in, so add.", "Coming in: add.");
    }
    None
}

/// How a line of maths is read out loud.
pub fn spoken(s: &str) -> String {
    let mut o = String::new();
    let ch: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < ch.len() {
        let c = ch[i];
        const UP: &str = "⁰¹²³⁴⁵⁶⁷⁸⁹";
        const LOW: &str = "₀₁₂₃₄₅₆₇₈₉";
        if UP.contains(c) || c == '⁻' || c == 'ˣ' || c == 'ⁿ' {
            let mut t = String::new();
            while i < ch.len() && (UP.contains(ch[i]) || "⁻ˣⁿ⁺⁽⁾".contains(ch[i])) {
                t += &match ch[i] {
                    '⁻' => "minus ".into(),
                    'ˣ' => " x".into(),
                    'ⁿ' => " n".into(),
                    '⁺' => " plus ".into(),
                    '⁽' | '⁾' => String::new(),
                    x => UP.chars().position(|y| y == x).unwrap().to_string(),
                };
                i += 1;
            }
            o += &match t.as_str() { "2" => " squared".into(), "3" => " cubed".into(), "minus 1" if o.ends_with("sin") || o.ends_with("cos") || o.ends_with("tan") => " inverse".into(), t => format!(" to the power {t}") };
            o.push(' ');
            continue;
        }
        if let Some(d) = LOW.chars().position(|x| x == c) {
            o += &format!("{}{d}", if i > 0 && LOW.contains(ch[i - 1]) { "" } else { " " });
            i += 1;
            continue;
        }
        let num_next = ch.get(i + 1).is_some_and(|c| c.is_ascii_digit());
        o += &match c {
            '−' => if i + 1 < ch.len() && ch[i + 1] == ' ' { " minus ".into() } else { " minus ".to_string() },
            '×' | '·' => " times ".into(),
            '÷' => " divided by ".into(),
            '/' => " over ".into(),
            '=' => " equals ".into(),
            '+' => " plus ".into(),
            '√' => " the square root of ".into(),
            '∛' => " the cube root of ".into(),
            '±' => " plus or minus ".into(),
            '≈' => " is about ".into(),
            '≤' => " is less than or equal to ".into(),
            '≥' => " is greater than or equal to ".into(),
            '<' => " is less than ".into(),
            '>' => " is greater than ".into(),
            '≠' => " is not equal to ".into(),
            '°' => " degrees ".into(),
            'π' => " pie ".into(),
            'θ' => " theta ".into(),
            '∞' => " infinity ".into(),
            '→' => " gives ".into(),
            '⇌' => " is in balance with ".into(),
            '∫' => " the integral of ".into(),
            '%' => " percent ".into(),
            '′' => " prime ".into(),
            '²' => " squared ".into(),
            '(' | ')' | '[' | ']' | '{' | '}' | '|' => ", ".into(),
            '^' => " to the power ".into(),
            '…' => " and so on ".into(),
            c if c.is_ascii_digit() && i > 0 && ch[i - 1].is_alphabetic() => format!(" {c}"),
            c if c.is_alphabetic() && i > 0 && ch[i - 1].is_ascii_digit() => format!(" {c}"),
            c if c == '.' && num_next => ".".into(),
            c => c.to_string(),
        };
        i += 1;
    }
    let o = o.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut o = o.replace(" ,", ",").replace(",,", ",").replace(", ,", ",").replace("equals,", "equals").replace("plus,", "plus").replace("times,", "times").replace("minus,", "minus");
    while o.starts_with(',') {
        o = o[1..].trim_start().to_string();
    }
    o.trim_end_matches(',').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn a(q: &str) -> String {
        solve(q).map(|s| s.answer).unwrap_or("-".into())
    }

    #[test]
    fn answers() {
        let mut bad = vec![];
        for (q, want) in [
            // grades 1 to 5
            ("7 + 5", "12"), ("what is 9 times 7?", "63"), ("12 x 4", "48"), ("100 - 37 = ?", "63"), ("Calculate 2 + 3 * 4", "14"), ("(2+3)*4", "20"), ("1/2 + 1/3", "5/6 ≈ 0.833333"), ("3/4 ÷ 1/2", "3/2 = 1.5"), ("0.1 + 0.2", "0.3"),
            ("Sara has 5 apples. She gives 2 to Ali. How many apples are left?", "3 apples"), ("Tom has 8 marbles and buys 4 more. How many marbles does he have altogether?", "12 marbles"),
            ("There are 6 bags with 4 sweets in each. How many sweets altogether?", "24 sweets"), ("12 cookies are shared equally among 3 children. How many cookies does each child get?", "4 cookies"),
            ("round 3.468 to 2 decimal places", "3.47"), ("What is the remainder when 47 is divided by 5", "9 remainder 2"), ("write 2024 in roman numerals", "MMXXIV"),
            // grades 6 to 8
            ("LCM of 12 and 18", "LCM = 36"), ("HCF of 24, 36 and 60", "HCF = 12"), ("prime factors of 360", "360 = 2³ × 3² × 5"), ("is 97 a prime number?", "Yes, 97 is prime"), ("factors of 28", "1, 2, 4, 7, 14, 28"),
            ("what is 15% of 240", "36"), ("30 is what percent of 120", "25%"), ("a $80 shirt has a 25% discount. what is the price?", "60 (the discount is 20)"), ("cost price is 200 and selling price is 250. find the profit", "Profit of 50, which is 25%"),
            ("mean of 4, 8, 15, 16, 23, 42", "mean = 18"), ("find the median of 3, 9, 1, 7", "median = 5"), ("solve 2x + 3 = 7", "x = 2"), ("5x - 4 = 2x + 11", "x = 5"), ("3(x-2) = 12", "x = 6"), ("x/4 + 2 = 5", "x = 12"),
            ("A shop sells pens at 3 for 45. How much do 7 pens cost?", "105"), ("If 5 notebooks cost $20, find the cost of 8 notebooks", "32"), ("6 men can build a wall in 10 days. How long will 4 men take?", "15 days"), ("A car uses 5 litres for 60 km. How many litres for 150 km?", "12.5 litres"),
            ("If the half-life of a drug is 6 hours, what percent of it is left after 24 hours?", "1/16 left, which is 6.25%"), ("eigenvalues of [[2,1],[1,2]]", "λ = 1  or  λ = 3"),
            ("divide 60 in the ratio 2:3", "24 and 36"), ("convert 25 to binary", "11001"),
            // grades 9 to 10
            ("solve x^2 - 5x + 6 = 0", "x = 2  or  x = 3"), ("x² = 49", "x = −7  or  x = 7"), ("solve 2x^2 + 3x - 5 = 0", "x = −5/2 = −2.5  or  x = 1"), ("x^2 + x + 1 = 0", "No real solution. With complex numbers: x = −1/2 ± √3i/2"),
            ("x + y = 10, x - y = 4", "x = 7, y = 3"), ("solve 2x + 3y = 12 and 3x - y = 7", "x = 3, y = 2"), ("factorise x^2 + 7x + 12", "(x + 3)(x + 4)"), ("expand (x+2)(x-3)", "x² − x − 6"), ("simplify 3x + 2x - x", "4x"),
            ("2x + 1 > 7", "x > 3"), ("solve -3x + 1 <= 10", "x ≥ −3"), ("x^2 - 4 < 0", "−2 < x < 2"), ("sin 30", "1/2 = 0.5"), ("tan 45°", "1"), ("distance between (1,2) and (4,6)", "5"), ("equation of the line through (1,2) and (3,8)", "y = 3x − 1"),
            ("10th term of 3, 7, 11, 15", "39"), ("sum of the first 20 terms of 2, 5, 8", "Sum = 610"), ("next number in 2, 6, 18, 54", "162"), ("the next number in 1, 4, 9, 16", "25"), ("three consecutive numbers add up to 72", "23, 24, 25"),
            ("5 more than twice a number is 17", "6"), ("probability of getting 3 heads in 5 tosses", "5/16 ≈ 31.25%"),
            // grades 11 to 12
            ("derivative of x^3 - 4x", "dy/dx = 3x² − 4"), ("differentiate x^2 sin x", "dy/dx = x² cos x + 2x sin x"), ("differentiate x^2 at x = 3", "At x = 3, dy/dx = 6"), ("integrate 3x^2 + 2x", "x³ + x² + C"), ("integrate x^2 from 0 to 3", "9"),
            ("∫ x e^x dx", "xeˣ − eˣ + C"), ("limit of sin(x)/x as x approaches 0", "1"), ("lim x->2 (x^2-4)/(x-2)", "4"), ("limit of (3x^2+1)/(x^2-5) as x -> infinity", "3"), ("10C3", "120"), ("how many ways can you choose 3 people from 10", "120"),
            ("arrangements of the letters in the word MISSISSIPPI", "34650 ways"), ("determinant of [[1,2],[3,4]]", "−2"), ("If A is a 3 × 3 matrix and |A| = 5, find |2A|.", "40"), ("A train 150 m long is running at 54 km/h. How long will it take to cross a pole?", "10 s"), ("A shopkeeper buys a chair for ₹800 and sells it for ₹920. Find the profit per cent.", "15% profit"), ("A man bought a cycle for Rs 1200 and sold it for Rs 1080. Find his loss percent.", "10% loss"), ("A train 120 m long passes a platform 180 m long at 72 km/h. How much time does it take?", "15 s"), ("Direction cosines of line (1-x)/0 = y = z are", "0, 1/√2, 1/√2 (or all with the opposite sign)"), ("Find the direction ratios of the line (x - 1)/2 = (y + 3)/(-4) = (5 - z)/3", "2, −4, −3"), ("A ladder 10 m long reaches a window 8 m above the ground. How far is the foot of the ladder from the wall?", "6 m"), ("A 13 m long ladder is placed with its foot 5 m from the wall. How high does it reach?", "12 m"), ("inverse of [[2,1],[1,1]]", "[1, −1] [−1, 2]"), ("2^(x+1) = 8", "x = 2"), ("log_2(x) = 5", "x = 32"), ("ln x = 2", "x = e² ≈ 7.38906"),
            ("solve 2 sin x = 1", "x = π/6 (30°)  or  x = 5π/6 (150°)"), ("x^3 - 6x^2 + 11x - 6 = 0", "x = 1  or  x = 2  or  x = 3"), ("sqrt(x+3) = 5", "x = 22"), ("1/x + 1/2 = 1", "x = 2"), ("angle between (1,0) and (1,1)", "θ ≈ 45°"),
            ("x + y + z = 6, x - y + z = 2, 2x + y - z = 1", "x = 1, y = 2, z = 3"), ("y = x + 1 and x^2 + y^2 = 25", "y = −3, x = −4  or  y = 4, x = 3"), ("make r the subject? solve for t: v = u + a t", "t = (v − u)/a"),
        ] {
            let got = a(q);
            if got != want {
                bad.push(format!("{q}\n    got  {got}\n    want {want}"));
            }
        }
        assert!(bad.is_empty(), "{} wrong:\n{}", bad.len(), bad.join("\n"));
    }

    #[test]
    fn leaves_other_messages_alone() {
        for q in [
            "If A is a square matrix with |A| = 5, what is A inverse?", "definite integrals", "integrals", "what are derivatives", "hello", "tell me a joke", "who was the first president in 1789?", "I am 12 years old", "what happened in 1969", "write a poem about 3 cats", "give me 5 ideas for dinner", "what is the capital of France", "my phone number is 555 1234",
            "A rectangle has a perimeter of 40 cm and its length is 4 cm more than its width. Find its width.", "The probability that it rains is 0.3 each day, independently. What is the probability that it rains on exactly 2 of 3 days?",
            "A particle in a one-dimensional infinite well of width L has ground state energy E. What is the energy of the third level (n=3) in terms of E?", "Two trains start 300 km apart and move towards each other at 70 km/h and 80 km/h. After how many hours do they meet?",
            "Using the ideal gas law, by what factor does the pressure change if the volume halves and the absolute temperature doubles?", "Tom is 4 years older than Ann. In 5 years their ages will add to 40. How old is Ann?", "A tank is filled by one tap in 6 hours and emptied by another in 8 hours. How long to fill it?",
            "Find the eigenvalues of the matrix with rows 2 1 and 1 2.", "A man spends half his money, then 20 more, and has 30 left. How much did he have?", "A car goes 60 km at 30 km/h and 60 km at 60 km/h. What is its average speed?",
            "how are you", "explain world war 2", "what is a derivative", "I have 2 dogs and 3 cats, what should I name them?", "summarise chapter 4", "how many planets are there?", "what is 5G", "translate good morning to spanish",
        ] {
            assert!(solve(q).is_none(), "{q}: {:?}", solve(q).map(|s| s.answer));
        }
    }

    #[test]
    fn read_aloud() {
        assert_eq!(spoken("x² − 5x + 6 = 0"), "x squared minus 5 x plus 6 equals 0");
        assert_eq!(spoken("√16 = 4"), "the square root of 16 equals 4");
        assert_eq!(spoken("−3 ≤ x"), "minus 3 is less than or equal to x");
    }
}
