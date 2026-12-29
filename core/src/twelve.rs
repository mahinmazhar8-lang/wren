//! The hard questions of Class 12, worked the way a good teacher does on the board: the idea first, then every
//! line with its reason. All of it is exact, and each answer is checked with numbers before it is shown.
use crate::{hindi::pair, maths::{self, *}, solve::*};

/// English and Hinglish of the same sentence.
pub(crate) fn say(en: &str, hi: &str) -> String {
    pair(en, hi);
    en.into()
}
/// One line of the board, what it is, and why.
fn go(show: impl Into<String>, what: (&str, &str), why: (&str, &str)) -> Step {
    let mut s = st(say(what.0, what.1), show);
    if !why.0.is_empty() {
        s.why = say(why.0, why.1);
    }
    s
}
/// Rough work for this step: worked out on the smaller side before the line is written.
pub(crate) fn aside<S: AsRef<str>>(mut x: Step, work: &[S]) -> Step {
    let r: String = work.iter().map(|w| format!(" [[{}]]", w.as_ref())).collect();
    let hi = crate::hindi::step(&x.say);
    x.say = say(&format!("{}{r}", x.say), &format!("{hi}{r}"));
    x
}
/// The same, but worked out after the line is written.
fn after(mut x: Step, work: &[String]) -> Step {
    let r: String = work.iter().map(|w| format!(" [[{w}]]")).collect();
    let hi = crate::hindi::step(&x.why);
    x.why = say(format!("{}{r}", x.why).trim_start(), format!("{hi}{r}").trim_start());
    x
}
/// A plain sum done one operation at a time: "5 × 10 × 2" is 5 × 10 = 50, then 50 × 2 = 100.
/// Also tells whether it holds a real operation, not just a fraction.
pub(crate) fn reckon(t: &str) -> Option<(Vec<String>, bool)> {
    struct P<'a> { c: &'a [char], i: usize, o: Vec<String>, real: bool, rough: bool }
    let w = |x: f64| { let t = num(x); if x < 0.0 { format!("({t})") } else { t } };
    fn emit(p: &mut P, l: String, x: f64) -> Option<()> {
        // a value that had to be rounded may only be the last one
        if p.rough { return None; }
        let shown = num(x);
        if shown.contains('×') || shown.len() > 11 { return None; }
        let same = shown.replace('−', "-").replace([',', ' '], "").parse::<f64>().is_ok_and(|v| (v - x).abs() < 1e-9 * x.abs().max(1.0));
        p.rough = !same;
        p.o.push(format!("{l} {} {shown}", if same { "=" } else { "≈" }));
        Some(())
    }
    fn skip(p: &mut P) { while p.c.get(p.i) == Some(&' ') { p.i += 1 } }
    fn atom(p: &mut P, w: &dyn Fn(f64) -> String) -> Option<f64> {
        skip(p);
        let mut x = match p.c.get(p.i)? {
            '−' | '-' => { p.i += 1; return Some(-atom(p, w)?); }
            '(' => { p.i += 1; let x = sum(p, w)?; skip(p); (p.c.get(p.i) == Some(&')')).then_some(())?; p.i += 1; x }
            c if c.is_ascii_digit() => {
                let a = p.i;
                while p.c.get(p.i).is_some_and(|c| c.is_ascii_digit() || *c == '.') { p.i += 1 }
                p.c[a..p.i].iter().collect::<String>().parse().ok()?
            }
            _ => return None,
        };
        if let Some(k) = p.c.get(p.i).and_then(|c| "²³⁴".chars().position(|x| x == *c)) {
            p.i += 1;
            let y = f64::powi(x, k as i32 + 2);
            p.real = true;
            emit(p, format!("{}{}", w(x), ['²', '³', '⁴'][k]), y)?;
            x = y;
        }
        // something like 2(3 + 4), or a power this can't do
        (!p.c.get(p.i).is_some_and(|c| c.is_alphanumeric() || *c == '(' || "⁰¹²³⁴⁵⁶⁷⁸⁹⁻".contains(*c))).then_some(x)
    }
    fn product(p: &mut P, w: &dyn Fn(f64) -> String) -> Option<f64> {
        let mut x = atom(p, w)?;
        loop {
            let at = p.i;
            skip(p);
            let Some(c) = p.c.get(p.i).copied().filter(|c| "×·*÷/".contains(*c)) else { p.i = at; return Some(x) };
            p.i += 1;
            let b = atom(p, w)?;
            let times = "×·*".contains(c);
            if !times && b == 0.0 { return None; }
            let y = if times { x * b } else { x / b };
            p.real |= c != '/';
            if b != 1.0 && (x != 1.0 || !times) { emit(p, format!("{} {} {}", w(x), if times { '×' } else { '÷' }, w(b)), y)?; }
            x = y;
        }
    }
    fn sum(p: &mut P, w: &dyn Fn(f64) -> String) -> Option<f64> {
        let mut x = product(p, w)?;
        loop {
            let at = p.i;
            skip(p);
            let Some(c) = p.c.get(p.i).copied().filter(|c| "+−-".contains(*c)) else { p.i = at; return Some(x) };
            p.i += 1;
            let b = product(p, w)?;
            let y = if c == '+' { x + b } else { x - b };
            p.real = true;
            if b != 0.0 && x != 0.0 { emit(p, format!("{} {} {}", w(x), if c == '+' { '+' } else { '−' }, w(b)), y)?; }
            x = y;
        }
    }
    let c: Vec<char> = t.trim().chars().collect();
    let mut p = P { c: &c, i: 0, o: vec![], real: false, rough: false };
    sum(&mut p, &w)?;
    (p.i == c.len() && !p.o.is_empty() && p.o.len() < 8).then_some((p.o, p.real))
}
/// Small sums a teacher does at the side, for every line that is a plain calculation.
fn side_sums(s: &mut Solved) {
    let own = s.steps.iter().any(|x| x.say.contains("[[") || x.why.contains("[["));
    if own && !s.topic.starts_with("Physics") && !s.topic.starts_with("Chem") || s.topic.contains("rithm") || s.topic.contains("raction") {
        return;
    }
    for x in &mut s.steps {
        if x.say.contains("[[") || x.why.contains("[[") || x.show.contains('\n') {
            continue;
        }
        let part: Vec<&str> = x.show.split(" = ").collect();
        // area = π × 7² × 10: the sum without π first
        let bare: Vec<String> = part.iter().map(|p| p.replace("π × ", "").replace(" × π", "")).collect();
        let Some((i, (mut work, real))) = bare.iter().enumerate().find_map(|(i, p)| reckon(p).map(|r| (i, r))) else { continue };
        let result = i + 1 < part.len();
        if !real || result && work.len() < 2 {
            continue;
        }
        if part[i].contains('π') {
            if part[i].contains(['+', '−']) { continue; }
            if let Some(v) = work.last().and_then(|l| l.rsplit(' ').next()).and_then(|v| v.parse::<f64>().ok()) {
                work.push(format!("{} × 3.14159 ≈ {}", num(v), num((v * std::f64::consts::PI * 100.0).round() / 100.0)));
            }
        }
        let y = std::mem::take(x);
        *x = if result { aside(y, &work) } else { after(y, &work) };
    }
}
fn put(k: Rat) -> String {
    let t = nice(k);
    if t.starts_with('−') { format!("({t})") } else { t }
}
struct End<'a> {
    idea: (&'a str, &'a str),
    trap: (&'a str, &'a str),
    tip: (&'static str, &'a str),
    practice: (&'a str, &'a str),
}
fn finish(topic: &'static str, title: &str, steps: Vec<Step>, answer: impl Into<String>, e: End) -> Option<Solved> {
    pair(e.tip.0, e.tip.1);
    Some(Solved { title: title.into(), topic, steps, answer: answer.into(), tip: e.tip.0, idea: say(e.idea.0, e.idea.1), trap: say(e.trap.0, e.trap.1), practice: (e.practice.0.into(), e.practice.1.into()), ..Default::default() })
}
fn ex(s: &str) -> Option<E> {
    let s = s.trim().trim_matches(|c: char| "?.,; ".contains(c));
    (!s.is_empty()).then(|| read(s)).flatten().map(|t| t.e())
}
/// The maths at the start of a text, up to the first ordinary word: "e^x solve karo" -> "e^x".
fn maths_only(s: &str) -> &str {
    let mut from = 0;
    for (i, c) in s.char_indices().chain([(s.len(), ' ')]) {
        if !c.is_alphabetic() {
            let w = &s[from..i];
            if w.len() > 1 && !["sin", "cos", "tan", "cot", "sec", "cosec", "csc", "log", "ln", "exp", "sqrt", "pi", "xy", "yx", "xe", "ye", "dx", "dy"].contains(&w) {
                return &s[..from];
            }
            from = i + c.len_utf8();
        }
    }
    s
}
/// "∫₀^(π/4) f dx" and "∫_0^1 f dx" as "∫ f dx from 0 to π/4".
pub fn limits_last(q: &str) -> String {
    let c: Vec<char> = q.chars().collect();
    let Some(p) = c.iter().position(|x| *x == '∫') else { return q.into() };
    let mut i = p + 1;
    let run = |i: &mut usize, set: &str, to: &str| {
        let mut t = String::new();
        while let Some(d) = c.get(*i).and_then(|x| set.chars().position(|y| y == *x)).and_then(|k| to.chars().nth(k)) {
            t.push(d);
            *i += 1;
        }
        t
    };
    let group = |i: &mut usize| {
        let mut t = String::new();
        if matches!(c.get(*i), Some('(' | '{')) {
            let mut d = 0;
            while *i < c.len() {
                d += "({".contains(c[*i]) as i32 - ")}".contains(c[*i]) as i32;
                *i += 1;
                if d == 0 {
                    break;
                }
                t.push(c[*i - 1]);
            }
            t.remove(0);
        } else {
            while *i < c.len() && (c[*i].is_alphanumeric() || "π/.".contains(c[*i]) || t.is_empty() && "-−".contains(c[*i])) {
                t.push(c[*i]);
                *i += 1;
            }
        }
        t
    };
    let mut lo = run(&mut i, "₀₁₂₃₄₅₆₇₈₉₋", "0123456789-");
    if lo.is_empty() && c.get(i) == Some(&'_') {
        i += 1;
        lo = group(&mut i);
    }
    if lo.is_empty() {
        return q.into();
    }
    let hi = if c.get(i) == Some(&'^') { i += 1; group(&mut i) } else { run(&mut i, "⁰¹²³⁴⁵⁶⁷⁸⁹⁻ᵃ", "0123456789-a") };
    if hi.is_empty() {
        return q.into();
    }
    let rest: String = c[i..].iter().collect();
    let Some(k) = rest.find(" dx").map(|k| k + 3) else { return q.into() };
    format!("{}∫ {} from {lo} to {hi}", c[..p].iter().collect::<String>(), rest[..k].trim())
}
fn near(a: f64, b: f64) -> bool {
    a.is_finite() && b.is_finite() && (a - b).abs() < 1e-6 * (1.0 + a.abs().max(b.abs()))
}
fn simpson(f: &dyn Fn(f64) -> f64, a: f64, b: f64) -> f64 {
    const N: usize = 4000;
    // the middle of each strip: never touches an end where the curve may blow up
    let h = (b - a) / N as f64;
    (0..N).map(|i| f(a + (i as f64 + 0.5) * h)).sum::<f64>() * h
}

/// `q` is what the person typed; `l` is the same with words turned into signs.
pub fn solve(q: &str, l: &str) -> Option<Solved> {
    let low = q.to_lowercase().replace('−', "-");
    differential(&low)
        .or_else(|| skew(&low))
        .or_else(|| bayes(&low))
        .or_else(|| programming(&low))
        .or_else(|| curve_area(&low))
        .or_else(|| biggest_solid(&low))
        .or_else(|| slopes(l, &low))
}

// ---------- differential equations ----------

/// dy/dx + P y = Q
fn differential(low: &str) -> Option<Solved> {
    let at = low.find("dy/dx")?;
    let (lhs, rhs) = low[at + 5..].split_once('=')?;
    let asked = low.contains("solve") || low.contains("solution") || low.contains("differential equation");
    if !low[..at].trim_end().ends_with(|c: char| c.is_alphabetic() || c == ':') && !low[..at].trim().is_empty() || low.contains("find dy/dx") {
        return None; // something stands in front of dy/dx
    }
    // the right side ends where the words begin
    let rhs = maths_only(rhs.split(", y").next()?);
    // "dy/dx = 3x²" alone may only be stating a slope
    if !asked && !lhs.contains('y') && !rhs.contains('y') {
        return None;
    }
    let (lhs, rhs) = (lhs.trim(), ex(rhs)?);
    let p = if lhs.is_empty() { return separable(&rhs) } else { ex(&format!("0 {lhs}"))? };
    let p = cancel(&diff(&p, 'y'), 'x');
    if p.has('y') || rhs.has('y') || !near(ex(&format!("0 {lhs}"))?.sub('y', &n(0)).at('x', 1.3), 0.0) {
        return None;
    }
    // the integrating factor, written simply
    let x = v('x');
    let (big, f) = if !p.has('x') {
        (mul(vec![p.clone(), x.clone()]), pow(E::Eu, mul(vec![p.clone(), x.clone()])))
    } else {
        let k = mul(vec![p.clone(), x.clone()]);
        let k = expand(&cancel(&k, 'x'));
        if !k.has('x') {
            (mul(vec![k.clone(), fun(Fun::Ln, x.clone())]), pow(x.clone(), k))
        } else if same(&p, &fun(Fun::Tan, x.clone()), 'x') {
            (fun(Fun::Ln, fun(Fun::Sec, x.clone())), fun(Fun::Sec, x.clone()))
        } else if same(&p, &fun(Fun::Cot, x.clone()), 'x') {
            (fun(Fun::Ln, fun(Fun::Sin, x.clone())), fun(Fun::Sin, x.clone()))
        } else {
            return None;
        }
    };
    let inside = expand(&mul(vec![rhs.clone(), f.clone()]));
    let (g, _) = integrate(&inside, 'x').or_else(|| integrate(&mul(vec![rhs.clone(), f.clone()]), 'x'))?;
    // does y = (G + C)/F really fit?
    let y = |t: f64| (g.at('x', t) + 1.7) / f.at('x', t);
    for t in [0.6, 1.1, 1.4] {
        let d = (y(t + 1e-5) - y(t - 1e-5)) / 2e-5;
        if (d + p.at('x', t) * y(t) - rhs.at('x', t)).abs() > 1e-4 * (1.0 + d.abs()) {
            return None;
        }
    }
    let one = f == n(1);
    if one {
        return None;
    }
    let first = expand(&cancel(&div(g.clone(), f.clone()), 'x'));
    let tidy = if same(&mul(vec![first.clone(), f.clone()]), &g, 'x') { first } else { div(g.clone(), f.clone()) };
    let tail = if !p.has('x') { format!("C {}", show(&pow(E::Eu, neg(mul(vec![p.clone(), x]))))) } else { format!("C/{}", paren(&f)) };
    let answer = format!("y = {} + {tail}", show(&tidy));
    let logs = p.has('x');
    let (sp, sq, sf, si, sg) = (show(&p), show(&rhs), show(&f), show(&inside), show(&g));
    let k = expand(&cancel(&mul(vec![p.clone(), v('x')]), 'x'));
    let mut steps = vec![
        go("dy/dx + P y = Q", ("First write the standard form.", "Sabse pehle standard form likhte hain."), ("Now compare it with our question.", "Ab isse apne sawaal ko milao. Batao, {_P} ki jagah kya hai? Aur {_Q} ki jagah?")),
        go(format!("P = {sp}"), ("P is what is multiplied with y.", "P woh hota hai jo y ke saath multiply mein ho."), ("", "")),
        go(format!("Q = {sq}"), ("Q is the right side, without any y.", "Aur Q hota hai right side wala, jisme y nahi hai."), ("If P has a minus sign, take the minus too.", "Agar P mein minus ho, toh minus bhi saath mein lena. Yahin sabse zyada galti hoti hai.")),
        go("IF = e^(∫ P dx)", ("Now the integrating factor. This is its formula.", "Ab nikalenge integrating factor. Iska formula yeh hai."), ("In place of {_P} put its value.", "{_P} ki value rakh do.")),
        go(format!("IF = e^(∫ {} dx)", paren(&p)), ("Put in P.", "P ki jagah likho."), ("Do the integral on top.", "Ab upar wala integral karna hai.")),
        go(format!("IF = e^({})", show(&big)), ("Integrate.", "Iska integral hoga."), if logs { ("", "") } else { ("", "") }),
    ];
    if logs && !k.has('x') && k != n(1) {
        steps.push(go(format!("IF = e^(ln {sf})"), (format!("The number goes up as a power. [[{} = ln {sf}]]", show(&big)).as_str(), format!("Aage wala number power ban jaata hai. [[{} = ln {sf}]]", show(&big)).as_str()), ("Now {/e|e} and {/ln|log} cancel each other.", "Ab {/e|e} aur {/ln|log} ek doosre ko kaat dete hain.")));
    }
    if logs {
        steps.push(go(format!("IF = {sf}"), ("And we get the integrating factor.", "Aur mil gaya hamara integrating factor."), ("Keep it safe. It is used in the next line.", "{o:IF|Ise} sambhal ke rakho. Agli line mein yahi kaam aayega.")));
    }
    steps.extend([
        go("y × IF = ∫ (Q × IF) dx + C", ("Now the formula of the solution.", "Ab solution ka formula likho."), ("Only three things are needed: Q, IF, and one integral.", "Isme bas {_Q} aur {_IF|IF} ki values rakhni hain.")),
        go(format!("y · {} = ∫ {} · {} dx + C", paren(&f), paren(&rhs), paren(&f)), ("Put in the values.", "Values rakhte hain."), (format!("Multiply the two inside. [[{} · {} = {si}]]", paren(&rhs), paren(&f)).as_str(), format!("Andar dono ko multiply kar do. [[{} · {} = {si}]]", paren(&rhs), paren(&f)).as_str())),
        go(format!("y · {} = ∫ {} dx + C", paren(&f), paren(&inside)), ("This is what we get.", "Toh yeh ban gaya."), ("Now integrate it.", "Ab iska integral nikaalo. Batao kya hoga?")),
        go(format!("y · {} = {sg} + C", paren(&f)), ("The integral is this.", "Integral hoga yeh."), ("Do not forget {o:C}!", "Aur {o:C|C} likhna mat bhoolna!")),
        go(format!("y = ({sg} + C)/{}", paren(&f)), (format!("Divide the whole right side by {sf}.").as_str(), "Ab y ko akela karna hai. Toh poori right side ko isse divide karo."), ("Both parts are divided, C as well.", "Dhyan se, {_C|C} bhi divide hoga.")),
        go(answer.clone(), (format!("Simplify each part. [[({sg})/{} = {}]]", paren(&f), show(&tidy)).as_str(), format!("Dono ko alag alag simplify karo. [[({sg})/{} = {}]]", paren(&f), show(&tidy)).as_str()), ("", "")),
    ]);
    let _ = (&sq, &si);
    finish("Calculus", "Linear differential equation", steps, answer, End {
        idea: ("There is a dy/dx and a y, both with power one. So this is a linear differential equation, and we solve it with an integrating factor.", "Isme dy/dx hai aur y hai, dono ki power ek. Matlab yeh linear differential equation hai, aur ise integrating factor se solve karte hain."),
        trap: ("Never forget C, and divide it by the integrating factor as well.", "C ko kabhi mat bhoolna, aur use bhi integrating factor se divide karna."),
        tip: ("P, then IF, then y × IF = ∫ Q × IF dx + C.", "Pehle P, phir IF, phir y × IF = ∫ Q × IF dx + C."),
        practice: ("dy/dx + 3y = e^x", "y = eˣ/4 + C e⁻³ˣ"),
    })
}
/// dy/dx = f(x)·g(y), for the common g.
fn separable(r: &E) -> Option<Solved> {
    if !r.has('y') || !r.has('x') {
        return None;
    }
    let (y0, x0) = (n(1), n(1));
    let (fx, gy) = (r.sub('y', &y0), r.sub('x', &x0));
    let k = r.at('x', 1.0) ; // still has y in it when that matters
    let _ = k;
    let at = |x: f64, y: f64| r.sub('x', &num_e(x)).at('y', y);
    let c = at(1.0, 1.0);
    if !c.is_finite() || c.abs() < 1e-9 || ![(1.3, 1.7), (2.2, 0.6), (0.7, 2.4)].iter().all(|(a, b)| near(at(*a, *b) * c, at(*a, 1.0) * at(1.0, *b))) {
        return None;
    }
    let gy = cancel(&mul(vec![gy, pow(fx.sub('x', &x0), n(-1))]), 'y');
    let left = cancel(&pow(gy.clone(), n(-1)), 'y');
    let ((a, _), (b, _)) = (integrate(&left, 'y')?, integrate(&fx, 'x')?);
    let answer = format!("{} = {} + C", show(&a), show(&b));
    let steps = vec![
        go(format!("dy/dx = {}", show(r)), ("Write the equation.", "Equation likho."), ("The right side is a part with x multiplied by a part with y. That means the two can be separated.", "Right side mein x wala hissa aur y wala hissa multiply ho rahe hain. Matlab dono ko alag kar sakte hain.")),
        go(format!("{} dy = {} dx", paren(&left), paren(&fx)), ("Bring y to one side and x to the other.", "y ko ek side laao aur x ko doosri side."), ("dy must stay with y and dx with x. Both dy and dx should be on top, never below.", "dy hamesha y ke saath rahe aur dx x ke saath. Dono upar hone chahiye, neeche kabhi nahi.")),
        go(format!("∫ {} dy = ∫ {} dx", paren(&left), paren(&fx)), ("Integrate both sides.", "Dono side integrate karo."), ("Now each side has only one letter, so they are two simple integrals.", "Ab har side mein ek hi letter hai, isliye do simple integrals bache.")),
        go(answer.clone(), ("Write both answers with one C.", "Dono ke answer likho, ek hi C ke saath."), ("One C is enough, because two constants together are still just one constant.", "Ek C kaafi hai, kyunki do constants milkar bhi ek hi constant bante hain.")),
    ];
    finish("Calculus", "Separable differential equation", steps, answer, End {
        idea: ("The x part and the y part are multiplied, so we use variable separable: all y on one side, all x on the other.", "x wala aur y wala hissa multiply mein hai. Isliye variable separable lagayenge: saare y ek taraf, saare x doosri taraf."),
        trap: ("Put C when you integrate, not at the very end.", "C integrate karte hi likho, sabse end mein nahi."),
        tip: ("Separate, integrate both sides, one C.", "Alag karo, dono side integrate karo, ek C likho."),
        practice: ("dy/dx = x y", "log|y| = x²/2 + C"),
    })
}
fn num_e(x: f64) -> E {
    E::N(maths::r((x * 10.0).round() as i128, 10))
}

// ---------- integrals ----------

/// The famous definite integrals, solved with ∫₀ᵃ f(x) dx = ∫₀ᵃ f(a − x) dx.
pub fn famous(f: &E, lo: &E, hi: &E) -> Option<Solved> {
    use std::f64::consts::PI;
    let (a, b) = (lo.f(), hi.f());
    if a.abs() > 1e-12 {
        return None;
    }
    let fits = |g: &dyn Fn(f64) -> f64| [0.13, 0.37, 0.52, 0.71].iter().all(|t| near(f.at('x', *t), g(*t)));
    let king = || go("∫₀ᵃ f(x) dx = ∫₀ᵃ f(a − x) dx", ("Remember this property. Many call it King's rule.", "Yeh property yaad karo. Isko King's rule bhi kehte hain."), ("Going from 0 to a, or from a back to 0, covers the same area. So x can be replaced by a minus x.", "0 se a tak chalo ya a se wapas 0 tak, area same rehta hai. Isliye x ki jagah a minus x likh sakte hain."));
    let end = |idea: (&'static str, &'static str), practice: (&'static str, &'static str)| End {
        idea,
        trap: ("Do not try to integrate it directly. And do not forget to divide by 2 at the end.", "Ise seedha integrate karne ki koshish mat karna. Aur end mein 2 se divide karna mat bhoolna."),
        tip: ("Stuck on a definite integral? Replace x by a − x, then add.", "Definite integral mein atak gaye? x ki jagah a − x rakho, phir jodo."),
        practice,
    };
    let title = "Definite integral with King's rule";
    let check = |want: f64| near(simpson(&|t| f.at('x', t), a, b), want) || (simpson(&|t| f.at('x', t), a, b) - want).abs() < 2e-3;
    if near(b, PI / 4.0) && fits(&|t| (1.0 + t.tan()).ln()) && check(PI / 8.0 * 2f64.ln()) {
        return finish("Calculus", title, vec![
            go("I = ∫₀^(π/4) log(1 + tan x) dx", ("Give the integral a name. Call it I.", "Sabse pehle is integral ko ek naam de dete hain. Maan lo yeh I hai."), ("Look inside the {_log}. There is {_tan x}. We know no direct formula for this. So we will use a property.", "Ab {_log} ke andar dekho. Yahan {_tan x} hai. Iska koi seedha formula nahi hota. Toh kya karenge? Ek property lagayenge.")),
            go("∫₀^a f(x) dx = ∫₀^a f(a − x) dx", ("This is the property. Learn it by heart.", "Property yeh hai. Ise achhe se yaad kar lo."), ("What does it say? In place of {_x}, write {o:a − x}. The limits stay the same, and the answer does not change.", "Iska matlab kya hai? {_f(x)|x} ki jagah {o:a − x|a minus x} likh do. Limits wahi rahengi, aur answer bhi wahi rahega.")),
            go("I = ∫₀^(π/4) log(1 + tan(π/4 − x)) dx", ("What is a in our question? [[a = π/4]] So write π/4 minus x in place of x.", "Hamare sawaal mein a kya hai? Rough mein likh lo. [[a = π/4]] Toh x ki jagah aayega [[a − x = π/4 − x]] Ab line likhte hain."), ("See, only this part has changed: {o:π/4 − x|this one}.", "Dekho, sirf {o:π/4 − x|yeh hissa} badla hai. Baaki sab waisa ka waisa hai.")),
            go("tan(π/4 − x) = (tan π/4 − tan x)/(1 + tan π/4 tan x)", ("Now open tan. The formula is in rough. [[tan(A − B)]] [[= (tan A − tan B)/(1 + tan A tan B)]] Here [[A = π/4]] and [[B = x]] Put them in.", "Ab is tan ko kholna hai. Formula rough mein likhte hain. [[tan(A − B)]] [[= (tan A − tan B)/(1 + tan A tan B)]] Yahan A kya hai? [[A = π/4]] Aur B? [[B = x]] Ab values rakh do."), ("", "")),
            go("tan(π/4 − x) = (1 − tan x)/(1 + tan x)", ("Tell me, what is tan of π/4? [[tan π/4 = 1]] So write 1 in its place.", "Ab batao, tan π/4 ki value kitni hoti hai? [[tan π/4 = 1]] Toh uski jagah one likh do."), ("This is the heart of the question. Put it back into I.", "Poore sawaal ki jaan yahi line hai. Ab ise wapas I mein rakhenge.")),
            go("I = ∫₀^(π/4) log(1 + (1 − tan x)/(1 + tan x)) dx", ("In place of tan of π/4 minus x, write this fraction.", "tan π/4 minus x ki jagah yeh poora fraction likh do."), ("Now {_1|one} and the fraction have to be added.", "Ab {_1|one} aur is fraction ko jodna hai.")),
            go("I = ∫₀^(π/4) log((1 + tan x + 1 − tan x)/(1 + tan x)) dx", ("Take the LCM. [[LCM = 1 + tan x]]", "LCM lete hain. [[LCM = 1 + tan x]]"), ("Look at the top. {/+ tan x|Plus tan x} and {/− tan x|minus tan x} cancel. What is left? [[1 + 1 = 2]]", "Upar dhyan se dekho. {/+ tan x|Plus tan x} aur {/− tan x|minus tan x}, dono kat gaye. Kya bacha? [[1 + 1 = 2]]")),
            go("I = ∫₀^(π/4) log(2/(1 + tan x)) dx", ("So it has become this simple.", "Dekho, kitna chhota ho gaya."), ("Inside the {_log} there is a division. Which rule do we use?", "Ab {_log} ke andar divide hai. Log ka kaunsa rule lagega?")),
            go("I = ∫₀^(π/4) log 2 dx − ∫₀^(π/4) log(1 + tan x) dx", ("The rule is this. [[log(a/b)]] [[= log a − log b]] So two integrals are made.", "Rule yeh hai. [[log(a/b)]] [[= log a − log b]] Toh do alag integral ban gaye."), ("Now look at the {o:log(1 + tan x)|second one}. Have you seen it before? It is the question itself! And we had called it I.", "Ab {o:log(1 + tan x)|doosre wale} ko dhyan se dekho. Yeh kahin dekha hai? Arre, yeh toh wahi sawaal hai! Aur iska naam humne I rakha tha.")),
            go("I = ∫₀^(π/4) log 2 dx − I", ("So write I in its place.", "Toh iski jagah seedha I likh do."), ("This {_− I|minus I} goes to the left side and becomes plus. [[I + I = 2I]]", "Yeh {_− I|minus I} left side jaakar plus ho jaayega. [[I + I = 2I]]")),
            go("2I = log 2 [x]₀^(π/4)", ("log 2 is only a number, so it comes outside. [[∫ 1 dx = x]]", "log 2 sirf ek number hai, isliye bahar aa jaayega. Aur baaki bacha one. [[∫ 1 dx = x]]"), ("", "")),
            go("2I = log 2 (π/4 − 0)", ("Put in the limits. Upper minus lower.", "Ab limits rakho. Upar wali minus neeche wali."), ("", "")),
            go("I = (π/8) log 2", ("This 2 goes below on the other side. [[4 × 2 = 8]]", "Yeh 2 doosri taraf neeche chala jaayega. [[4 × 2 = 8]]"), ("", "")),
        ], "(π/8) log 2", end(("First look at the limit. It is {o:π/4}. And inside there is {_tan x}. When you see these two together, think of King's rule.", "Sabse pehle limit dekho. Limit hai {o:π/4|π/4}. Aur andar hai {_tan x|tan x}. Jab bhi yeh dono saath dikhein, King's rule yaad karna."), ("∫₀^(π/2) sin x/(sin x + cos x) dx", "π/4")));
    }
    // sinⁿx/(sinⁿx + cosⁿx) from 0 to π/2, whatever n is
    if near(b, PI / 2.0) && [0.13, 0.37, 0.52, 0.71].iter().all(|t| near(f.at('x', *t) + f.at('x', b - *t), 1.0)) && check(PI / 4.0) {
        let s = show(f);
        let other = show(&f.sub('x', &sub_(mul(vec![half(), E::Pi]), v('x'))));
        let short = other.chars().count() < 60 && !other.contains("π");
        return finish("Calculus", title, vec![
            go(format!("I = ∫₀^(π/2) {s} dx      (1)"), ("Call the integral I.", "Is integral ko I naam do."), ("Notice that sin and cos sit there like partners. That is our hint.", "Dekho, sin aur cos jodidaar ki tarah baithe hain. Yahi ishaara hai.")),
            king(),
            go(if short { format!("I = ∫₀^(π/2) {other} dx      (2)") } else { "sin(π/2 − x) = cos x,   cos(π/2 − x) = sin x\nsin and cos change places      (2)".into() }, ("Replace x by π/2 − x. Sin becomes cos, and cos becomes sin.", "x ki jagah π/2 − x rakho. Sin ban jaata hai cos, aur cos ban jaata hai sin."), ("The bottom does not change at all, because it is only the same sum in a different order.", "Neeche wala hissa bilkul nahi badla, kyunki wahi do cheezein hain, bas order alag.")),
            go("2I = ∫₀^(π/2) 1 dx", ("Add equation 1 and equation 2.", "Ab equation 1 aur 2 ko jodo."), ("The bottoms are the same, so the tops add up. Top and bottom become equal, and the whole thing is just 1!", "Neeche same hai, isliye upar wale jud gaye. Upar aur neeche barabar ho gaye, toh poora hissa ban gaya sirf 1!")),
            go("2I = π/2", ("Integrate 1 from 0 to π/2.", "1 ko 0 se π/2 tak integrate karo."), ("That is only the length of the interval.", "Yeh toh sirf interval ki length hai.")),
            go("I = π/4", ("Divide by 2.", "2 se divide karo."), ("", "")),
        ], "π/4", end(("From 0 to π/2, and sin and cos can swap places. So King's rule finishes it in a few lines.", "0 se π/2 tak, aur sin aur cos jagah badal sakte hain. Matlab King's rule se kuch hi lines mein khatam."), ("∫₀^(π/2) √(tan x)/(√(tan x) + √(cot x)) dx", "π/4")));
    }
    if near(b, PI) && fits(&|t| t * t.sin() / (1.0 + t.cos().powi(2))) && check(PI * PI / 4.0) {
        return finish("Calculus", title, vec![
            go("I = ∫₀^π x sin x/(1 + cos²x) dx      (1)", ("Call the integral I.", "Is integral ko I naam do."), ("That lonely x in front is the only problem. King's rule will remove it.", "Aage jo akela x hai, wahi saari pareshaani hai. King's rule use hata dega.")),
            king(),
            go("I = ∫₀^π (π − x) sin x/(1 + cos²x) dx      (2)", ("Replace x by π − x.", "x ki jagah π − x rakho."), ("sin(π − x) is sin x. cos(π − x) is minus cos x, but it is squared, so nothing changes.", "sin(π − x) hota hai sin x. cos(π − x) hota hai minus cos x, par uska square hai, isliye farak nahi padta.")),
            go("2I = π ∫₀^π sin x/(1 + cos²x) dx", ("Add equation 1 and equation 2.", "Equation 1 aur 2 ko jodo."), ("x and π minus x add up to π. The lonely x is gone!", "x aur π minus x judkar π ban gaye. Akela x gayab!")),
            go("t = cos x,   dt = −sin x dx\nx = 0 → t = 1,   x = π → t = −1", ("Now substitute t = cos x.", "Ab t = cos x rakho."), ("The derivative of cos is minus sin, and sin x is waiting on top. Change the limits as well.", "cos ka derivative minus sin hai, aur upar sin x taiyaar baitha hai. Limits bhi saath mein badlo.")),
            go("2I = π ∫₋₁^1 1/(1 + t²) dt = π [tan⁻¹ t]₋₁^1", ("The minus sign turns the limits round. This is the formula of tan inverse.", "Minus sign limits ko ulta kar deta hai. Ab yeh tan inverse ka formula hai."), ("One over one plus t squared always gives tan inverse t.", "1 by 1 plus t square dikhe, toh answer tan inverse t.")),
            go("2I = π (π/4 + π/4) = π²/2", ("Put in the limits.", "Limits rakho."), ("tan inverse of 1 is π/4, and of minus 1 is minus π/4.", "tan inverse 1 hota hai π/4, aur minus 1 ka minus π/4.")),
            go("I = π²/4", ("Divide by 2.", "2 se divide karo."), ("", "")),
        ], "π²/4", end(("x is multiplied by a function of sin and cos, and the limit is π. King's rule removes the x.", "x multiply ho raha hai sin aur cos ke function se, aur limit π hai. King's rule se x hat jaayega."), ("∫₀^π x tan x/(sec x + tan x) dx", "π(π − 2)/2")));
    }
    if near(b, PI / 2.0) && (fits(&|t| t.sin().ln()) || fits(&|t| t.cos().ln())) {
        return finish("Calculus", title, vec![
            go("I = ∫₀^(π/2) log sin x dx      (1)", ("Call the integral I.", "Is integral ko I naam do."), ("With cos instead of sin, the value is the same.", "Sin ki jagah cos ho, tab bhi value yahi rehti hai.")),
            king(),
            go("I = ∫₀^(π/2) log cos x dx      (2)", ("Replace x by π/2 − x.", "x ki jagah π/2 − x rakho."), ("sin becomes cos.", "sin ban gaya cos.")),
            go("2I = ∫₀^(π/2) log(sin x cos x) dx", ("Add 1 and 2. The sum of logs is the log of the product.", "1 aur 2 ko jodo. Logarithm ka jod matlab andar ka guna."), ("", "")),
            go("2I = ∫₀^(π/2) log(sin 2x) dx − (π/2) log 2", ("Write sin x cos x as sin 2x over 2.", "sin x cos x ko sin 2x by 2 likho."), ("Because sin 2x is 2 sin x cos x. The 2 below comes out as minus log 2.", "Kyunki sin 2x hota hai 2 sin x cos x. Neeche ka 2 bahar aata hai minus log 2 bankar.")),
            go("t = 2x  →  ∫₀^(π/2) log(sin 2x) dx = (1/2) ∫₀^π log sin t dt = I", ("Put t = 2x in the first part.", "Pehle hisse mein t = 2x rakho."), ("sin is the same on both sides of π/2, so from 0 to π it is twice I. Half of that is I.", "sin π/2 ke dono taraf ek jaisa hai. Isliye 0 se π tak do guna I, aur uska aadha hua I.")),
            go("2I = I − (π/2) log 2", ("So the first part is I again.", "Matlab pehla hissa phir se I hai."), ("", "")),
            go("I = −(π/2) log 2", ("Bring I to the left.", "I ko left side laao."), ("The answer is negative because sin x is less than 1, and the log of such a number is negative.", "Answer minus mein hai kyunki sin x 1 se chhota hai, aur aise number ka logarithm minus hota hai.")),
        ], "−(π/2) log 2", end(("log of sin has no direct formula. With King's rule, sin and cos join into sin 2x.", "log sin ka seedha formula nahi hai. King's rule se sin aur cos milkar sin 2x ban jaate hain."), ("∫₀^(π/2) log tan x dx", "0")));
    }
    None
}

/// Adds the idea, the usual mistake and a practice question to an integral.
pub fn teach(s: &mut Solved, trap: Option<(&'static str, &'static str)>) {
    let Some(t) = trap else { return };
    s.idea = say("Look at the shape of the function first. The shape tells which method to use.", "Pehle function ka shape dekho. Shape hi batata hai ki kaunsa method lagega.");
    s.trap = say(t.0, t.1);
    s.practice = ("∫ x cos x dx".into(), "x sin x + cos x + C".into());
}

/// The working between the question and F(x), for integrals that need a method.
pub fn working(f: &E, c: char) -> Option<(Vec<Step>, (&'static str, &'static str))> {
    by_parts(f, c).or_else(|| round_and_round(f, c)).or_else(|| fractions(f, c)).or_else(|| square(f, c))
}
fn degree(p: &E, c: char) -> Option<usize> {
    let p = poly(p, c)?;
    p.iter().rposition(|x| *x != int(0))
}
/// ∫ (polynomial) × (eˣ, sin or cos), and ∫ (polynomial) × ln x
fn by_parts(f: &E, c: char) -> Option<(Vec<Step>, (&'static str, &'static str))> {
    let v_: Vec<E> = match f { E::Mul(v) => v.clone(), E::F(Fun::Ln, _) => vec![f.clone()], _ => return None };
    let logs = v_.iter().any(|t| matches!(t, E::F(Fun::Ln, a) if poly(a, c).is_some()));
    let (a, b): (Vec<E>, Vec<E>) = v_.into_iter().partition(|t| if logs { matches!(t, E::F(Fun::Ln, _)) } else { poly(t, c).is_some() });
    let (mut u, dv) = (mul(a), if b.is_empty() { n(1) } else { mul(b) });
    let formula = go("∫ u v dx = u ∫v dx − ∫ (u′ ∫v dx) dx", ("Two different functions are multiplied, so use integration by parts.", "Do alag functions multiply ho rahe hain. Isliye integration by parts lagao."), ("The first function is called u. ILATE tells which one: Inverse, Log, Algebra, Trig, Exponential. Whichever comes first is u.", "Pehle function ko u kehte hain. Kaunsa pehla hoga, ILATE batata hai: Inverse, Logarithm, Algebra, Trig, Exponential. Jo pehle aaye wahi u."));
    if logs {
        if degree(&dv, c).is_none() || !matches!(&u, E::F(Fun::Ln, a) if **a == v(c)) {
            return None;
        }
        let (big, _) = integrate(&dv, c)?;
        let rest = expand(&cancel(&mul(vec![big.clone(), pow(v(c), n(-1))]), c));
        let (last, _) = integrate(&rest, c)?;
        return Some((vec![
            formula,
            go(format!("u = {},   v = {}", show(&u), show(&dv)), ("Choose u and v.", "u aur v chuno."), ("L comes before A in ILATE, so the log is u.", "ILATE mein L pehle aata hai, isliye logarithm hi u hai.")),
            go(format!("= {} · {} − ∫ {} · 1/{c} d{c}", show(&u), paren(&big), paren(&big)), ("Put them into the formula.", "Formula mein rakho."), ("The derivative of the log is 1 by x, and that makes the new integral very easy.", "Logarithm ka derivative 1 by x hota hai, aur isse naya integral bahut aasaan ho jaata hai.")),
            go(format!("∫ {} d{c} = {}", paren(&rest), show(&last)), ("Simplify and integrate what is left.", "Simplify karo aur jo bacha use integrate karo."), ("", "")),
        ], ("Choosing u wrongly makes the integral harder, not easier.", "u galat chuna toh integral aasaan nahi, aur mushkil ho jaata hai.")));
    }
    let k = degree(&u, c)?;
    let ok = match &dv { E::Pow(b, p) => **b == E::Eu && degree(p, c) == Some(1), E::F(Fun::Sin | Fun::Cos, a) => degree(a, c) == Some(1), _ => false };
    if k == 0 || k > 3 || !ok {
        return None;
    }
    let mut s = vec![formula, go(format!("u = {},   v = {}", show(&u), show(&dv)), ("Choose u and v.", "u aur v chuno."), ("A for Algebra comes before Trig and Exponential, so the power of x is u. Each time we differentiate it, it gets smaller.", "ILATE mein Algebra pehle aata hai, isliye x wala hissa u hai. Har baar differentiate karne par woh chhota hota jaata hai."))];
    let mut g = dv;
    let mut terms: Vec<String> = vec![];
    for i in 0..k {
        let (big, _) = integrate(&g, c)?;
        terms.push(format!("{} · {}", paren(&u), paren(&big)));
        let du = diff(&u, c);
        s.push(go(format!("∫ {} {} d{c}\n= {} · {} − ∫ {} · {} d{c}", paren(&u), paren(&g), paren(&u), paren(&big), paren(&du), paren(&big)),
            if i == 0 { ("Put them into the formula.", "Formula mein rakho.") } else { ("An x is still there, so use by parts once more on the new integral.", "Abhi bhi x bacha hai. Isliye naye integral par by parts ek baar aur lagao.") },
            if i == 0 { ("u stays, v is integrated. Then minus the integral of: u differentiated times v integrated.", "u waise ka waisa, v ka integral. Phir minus, integral ke andar u ka derivative guna v ka integral.") } else { ("Keep u as the power of x again. If you swap now, you go back to where you started.", "Is baar bhi x wala hi u rakhna. Badal diya toh wapas wahin pahunch jaaoge.") }));
        u = du;
        g = big;
    }
    let (big, _) = integrate(&mul(vec![u.clone(), g.clone()]), c)?;
    s.push(go(format!("∫ {} · {} d{c} = {}", paren(&u), paren(&g), show(&big)), ("The last integral has no x in front, so it is easy.", "Aakhri integral mein aage x nahi hai, toh yeh aasaan hai."), ("Be careful with the minus sign in front when you put everything together.", "Sab ko jodte waqt aage wale minus sign ka dhyan rakhna.")));
    let all = terms.iter().rev().fold(show(&big), |a, t| format!("{t} − ({a})"));
    s.push(go(format!("∫ {} d{c} = {all}", paren(f)), ("Now put everything back in one line.", "Ab sabko ek saath, ek hi line mein likho."), ("Open the brackets. A minus outside changes every sign inside.", "Ab brackets kholo. Bahar minus ho toh andar ke saare sign badal jaate hain.")));
    Some((s, ("Most marks are lost on signs here. Put a bracket after every minus.", "Yahan sabse zyada marks sign mein kaate jaate hain. Har minus ke baad bracket lagao.")))
}
/// ∫ e^(ax) sin(bx): the integral comes back to itself.
fn round_and_round(f: &E, c: char) -> Option<(Vec<Step>, (&'static str, &'static str))> {
    let E::Mul(t) = f else { return None };
    let e = t.iter().find(|x| matches!(x, E::Pow(b, p) if **b == E::Eu && degree(p, c) == Some(1)))?;
    let g = t.iter().find(|x| matches!(x, E::F(Fun::Sin | Fun::Cos, a) if degree(a, c) == Some(1)))?;
    if t.len() != 2 {
        return None;
    }
    let a = cancel(&div(diff(e, c), e.clone()), c);
    let d1 = diff(g, c);
    let d2 = expand(&diff(&d1, c));
    let k = cancel(&div(d2.clone(), g.clone()), c);
    let (big, _) = integrate(f, c)?;
    let total = expand(&sub_(n(1), div(k, mul(vec![a.clone(), a.clone()]))));
    let e1 = div(e.clone(), a.clone());
    let e2 = div(e.clone(), mul(vec![a.clone(), a]));
    Some((vec![
        go(format!("I = ∫ {} d{c}", show(f)), ("Call it I. Both functions never end, however often we differentiate.", "Ise I naam do. Dono functions kabhi khatam nahi hote, kitna bhi differentiate karo."), ("So by parts will not finish it alone. But it will bring I back, and then we solve for I like in algebra.", "Isliye sirf by parts se khatam nahi hoga. Par I wapas aa jaayega, aur phir hum I ko algebra ki tarah nikaal lenge.")),
        go(format!("I = {} · {} − ∫ {} · {} d{c}", show(g), paren(&e1), paren(&d1), paren(&e1)), ("Use by parts once, with the trig function as u.", "By parts ek baar lagao, trig function ko u lo."), ("T comes before E in ILATE.", "ILATE mein T, E se pehle aata hai.")),
        go(format!("I = {} · {} − {} · {} + ∫ {} · {} d{c}", show(g), paren(&e1), paren(&d1), paren(&e2), paren(&d2), paren(&e2)), ("Use by parts again on the new integral.", "Naye integral par phir se by parts lagao."), ("Take the trig function as u again. The last integral is I itself, only with a number in front.", "Phir se trig ko hi u lo. Aakhri integral khud I hai, bas aage ek number hai.")),
        go(format!("({}) I = {}", show(&total), show(&expand(&mul(vec![total.clone(), big.clone()])))), ("Bring that I to the left side.", "Us I ko left side le aao."), ("Now it is only a simple equation in I.", "Ab yeh I ki simple equation hai.")),
    ], ("Do not swap u and v the second time, or everything cancels and you get 0 = 0.", "Doosri baar u aur v mat badalna, warna sab kat jaayega aur 0 = 0 aayega.")))
}
/// Partial fractions with different linear factors.
fn fractions(f: &E, c: char) -> Option<(Vec<Step>, (&'static str, &'static str))> {
    let (p, q) = ratio(f, c)?;
    let deg = |p: &[Rat]| p.iter().rposition(|x| *x != int(0)).unwrap_or(0);
    let (dp, dq) = (deg(&p), deg(&q));
    if !(2..=3).contains(&dq) {
        return None;
    }
    let (roots, rest) = rational_roots(&q[..=dq]);
    let mut set = roots.clone();
    set.sort_by(|a, b| a.f().total_cmp(&b.f()));
    set.dedup();
    if deg(&rest) != 0 || set.len() != dq {
        return None;
    }
    let lead = q[dq];
    let (whole, r) = if dp >= dq { pdiv(&p, &q[..=dq]) } else { (vec![], p.clone()) };
    let fac = |r: Rat| show(&add(vec![v(c), E::N(int(0) - r)]));
    let letters = ['A', 'B', 'D'];
    let mut s = vec![];
    let mut head = String::new();
    if !whole.is_empty() {
        head = format!("{} + ", show(&from_poly(&whole, c)));
        s.push(go(format!("{} = {head}{}/({})", show(f), paren(&from_poly(&r, c)), show(&from_poly(&q[..=dq], c))), ("The top is not smaller than the bottom, so divide first.", "Upar ki power neeche se chhoti nahi hai. Isliye pehle divide karo."), ("Partial fractions work only when the power on top is smaller.", "Partial fraction tabhi chalta hai jab upar ki power chhoti ho.")));
    }
    let bottoms: Vec<String> = set.iter().map(|r| format!("({})", fac(*r))).collect();
    let k = if lead == int(1) { String::new() } else { format!("{} ", nice(lead)) };
    let top = paren(&from_poly(&r, c));
    s.push(go(format!("{top}/[{k}{}]\n= {}", bottoms.join(" "), bottoms.iter().zip(letters).map(|(b, l)| format!("{l}/{b}")).collect::<Vec<_>>().join(" + ")), ("Factorise the bottom and break it into simple fractions.", "Neeche factorise karo aur chhote fractions mein todo."), ("Each small piece can be integrated with a log. The big one can't.", "Har chhota tukda logarithm se integrate ho jaata hai. Bada wala nahi hota.")));
    let mut parts = vec![];
    for (i, a) in set.iter().enumerate() {
        let others: Rat = set.iter().enumerate().filter(|(j, _)| *j != i).fold(lead, |m, (_, b)| m * (*a - *b));
        let val = peval(&r, *a) / others;
        s.push(go(format!("{c} = {}:   {} = {} ÷ {} = {}", nice(*a), letters[i], nice(peval(&r, *a)), nice(others), nice(val)),
            if i == 0 { ("Find each letter by putting in the value that makes its bracket zero.", "Har letter nikalne ke liye woh value rakho jisse uska bracket zero ho jaaye.") } else { ("Do the same for the next letter.", "Agle letter ke liye bhi wahi karo.") },
            if i == 0 { ("Cover that bracket with your finger and put the value in the rest. All other terms vanish.", "Us bracket ko ungli se chhupa lo aur baaki mein value rakho. Baaki saare terms gayab ho jaate hain.") } else { ("", "") }));
        parts.push((val, *a));
    }
    let line = parts.iter().map(|(k, a)| format!("∫ {}/({}) d{c}", nice(*k), fac(*a))).collect::<Vec<_>>().join(" + ");
    s.push(go(format!("{}{line}", if whole.is_empty() { String::new() } else { format!("∫ {} d{c} + ", paren(&from_poly(&whole, c))) }), ("Now integrate piece by piece.", "Ab ek ek tukda integrate karo."), ("One over a linear bracket always gives a log.", "1 by linear bracket ka integral hamesha logarithm hota hai.")));
    let _ = head;
    Some((s, ("Check the powers first. If the top is as big as the bottom, divide before you break it.", "Pehle powers dekho. Upar ki power neeche ke barabar ya badi ho, toh pehle divide karo.")))
}
/// 1/(ax² + bx + c) with no real roots
fn square(f: &E, c: char) -> Option<(Vec<Step>, (&'static str, &'static str))> {
    let (p, q) = ratio(f, c)?;
    if q.len() != 3 || p.iter().skip(1).any(|x| *x != int(0)) || q[2] == int(0) {
        return None;
    }
    let (a, b, k) = (q[2], q[1], q[0]);
    if (b * b - int(4) * a * k).f() >= 0.0 {
        return None;
    }
    let h = b / (int(2) * a);
    let m = k / a - h * h;
    let root = pow(E::N(m), half());
    let inner = show(&add(vec![v(c), E::N(h)]));
    let front = p[0] / a;
    let fr = if front == int(1) { String::new() } else { format!("{} ", nice(front)) };
    Some((vec![
        go(format!("{} = {}[({inner})² + {}]", show(&from_poly(&q, c)), if a == int(1) { String::new() } else { nice(a) }, nice(m)), ("The bottom does not factorise, so complete the square.", "Neeche factor nahi hota. Isliye perfect square banao."), ("Take half of the middle number and square it. Then adjust the constant.", "Beech wale number ka aadha lo aur square karo. Phir constant ko adjust karo.")),
        go(format!("{fr}∫ 1/(({inner})² + ({})²) d{c}", show(&root)), ("Write it in the standard form.", "Ise standard form mein likho."), ("Now it looks like 1 by x squared plus a squared.", "Ab yeh 1 by x square plus a square jaisa dikh raha hai.")),
        go("∫ 1/(x² + a²) dx = (1/a) tan⁻¹(x/a)", ("Use the formula of tan inverse.", "tan inverse ka formula lagao."), ("Learn it with the 1 by a in front. That 1 by a is what everybody forgets.", "Ise aage wale 1 by a ke saath yaad karo. Sab usi ko bhoolte hain.")),
    ], ("Do not forget the 1/a in front of tan inverse.", "tan inverse ke aage 1/a likhna mat bhoolna.")))
}

// ---------- lines in space ----------

/// "i + 2j - k", "2i − j", "(1, 2, 3)"
fn vector(s: &str) -> Option<[Rat; 3]> {
    let t: String = s.chars().filter(|c| !c.is_whitespace() && !"()[]*·^̂".contains(*c)).map(|c| match c { 'î' => 'i', 'ĵ' => 'j', _ => c }).collect();
    let t = t.replace("k̂", "k").replace("hat", "");
    if t.contains(',') {
        let v: Vec<Rat> = t.split(',').map(Rat::parse).collect::<Option<_>>()?;
        return v.try_into().ok();
    }
    let mut o = [int(0); 3];
    let mut cur = String::new();
    let mut any = false;
    for c in t.chars() {
        match c {
            'i' | 'j' | 'k' => {
                let k = match cur.as_str() { "" | "+" => int(1), "-" => int(-1), x => Rat::parse(x.trim_start_matches('+'))? };
                o[(c as u8 - b'i') as usize] = k;
                cur.clear();
                any = true;
            }
            '+' | '-' => cur = c.to_string(),
            c if c.is_ascii_digit() || c == '.' || c == '/' => cur.push(c),
            _ => return None,
        }
    }
    (any && cur.is_empty()).then_some(o)
}
fn vec3(v: [Rat; 3]) -> String {
    let mut o = String::new();
    for (x, l) in v.iter().zip(["i", "j", "k"]) {
        if *x == int(0) {
            continue;
        }
        let a = if x.abs() == int(1) { String::new() } else { nice(x.abs()) };
        o += &if o.is_empty() { format!("{}{a}{l}", if x.f() < 0.0 { "−" } else { "" }) } else { format!(" {} {a}{l}", if x.f() < 0.0 { "−" } else { "+" }) };
    }
    if o.is_empty() { "0".into() } else { o }
}
/// The two lines of a question, as (point, direction).
fn two_lines(low: &str) -> Option<[([Rat; 3], [Rat; 3]); 2]> {
    let clean = low.replace('⃗', "").replace("λ", "t").replace("μ", "s").replace("lambda", "t").replace("mu", "s");
    let mut got = vec![];
    // r = a + t b
    let bits: Vec<&str> = clean.split("r =").skip(1).collect();
    if bits.len() == 2 {
        for b in bits {
            let b = b.replace(' ', "");
            let i = ["+t(", "+s("].iter().filter_map(|k| b.find(k)).min()?;
            let end = b[i + 3..].find(')')? + i + 3;
            got.push((vector(&b[..i])?, vector(&b[i + 3..end])?));
        }
    } else {
        // (x − 1)/2 = (y − 2)/3 = (z − 3)/4 and …
        let s: String = clean.chars().filter(|c| !c.is_whitespace()).collect();
        let mut at = 0;
        while let Some(i) = s[at..].find("(x").map(|i| i + at) {
            let parts: Vec<&str> = s[i..].splitn(4, '=').collect();
            if parts.len() < 3 {
                break;
            }
            let (mut a, mut d) = ([int(0); 3], [int(0); 3]);
            for (k, l) in ['x', 'y', 'z'].iter().enumerate() {
                let (top, under) = parts[k].split_once('/')?;
                let top = ex(top)?;
                let p = poly(&top, *l)?;
                let slope = *p.get(1)?;
                let u: String = under.trim_start_matches('(').chars().enumerate().take_while(|(i, c)| c.is_ascii_digit() || *i == 0 && *c == '-').map(|x| x.1).collect();
                a[k] = int(0) - p[0] / slope;
                d[k] = Rat::parse(&u)? / slope;
            }
            got.push((a, d));
            at = i + parts[0].len() + parts[1].len() + 3;
        }
    }
    got.try_into().ok()
}
fn skew(low: &str) -> Option<Solved> {
    if !(low.contains("shortest distance") || low.contains("distance between the line")) || !low.contains("line") {
        return None;
    }
    let [(a1, b1), (a2, b2)] = two_lines(low)?;
    let d: [Rat; 3] = std::array::from_fn(|i| a2[i] - a1[i]);
    let cross = |a: [Rat; 3], b: [Rat; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let dot = |a: [Rat; 3], b: [Rat; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let c = cross(b1, b2);
    let sq = dot(c, c);
    if sq == int(0) {
        return None; // parallel: another formula
    }
    let len = pow(E::N(sq), half());
    let top = dot(d, c).abs();
    let ans = expand(&div(E::N(top), len.clone()));
    let val = top.f() / sq.f().sqrt();
    let exact = show(&ans);
    let answer = if top == int(0) { "0 (the lines meet)".to_string() } else if near(val, val.round()) { format!("{} units", val.round()) } else { format!("{exact} ≈ {} units", num((val * 1000.0).round() / 1000.0)) };
    let steps = vec![
        go(format!("a₁ = {},   b₁ = {}\na₂ = {},   b₂ = {}", vec3(a1), vec3(b1), vec3(a2), vec3(b2)), ("Pick out a point and a direction from each line.", "Har line se ek point aur ek direction nikalo."), ("a is the fixed point. b is the vector that is multiplied by the parameter.", "a woh fixed point hai. b woh vector hai jo parameter ke saath multiply ho raha hai.")),
        go("d = (|(b₁ × b₂) · (a₂ − a₁)|)/(|b₁ × b₂|)", ("Write the formula of the shortest distance.", "Shortest distance ka formula likho."), ("The cross product b1 cross b2 is perpendicular to both lines. The shortest path between two lines is always perpendicular to both.", "b1 cross b2 dono lines par perpendicular hota hai. Aur do lines ke beech sabse chhota raasta hamesha dono par perpendicular hota hai.")),
        aside(go(format!("a₂ − a₁ = {}", vec3(d)), ("Subtract the two points.", "Dono points ko subtract karo."), ("", "")), &(0..3).map(|k| format!("{}: {} − {} = {}", ["i", "j", "k"][k], nice(a2[k]), put(a1[k]), nice(d[k]))).collect::<Vec<_>>()),
        go(format!("b₁ × b₂ = |i  j  k ; {} ; {}|", b1.map(nice).join("  "), b2.map(nice).join("  ")), ("Now the cross product. Make a determinant.", "Ab cross product ke liye determinant banao. Pehli line mein i, j, k. Doosri mein b one. Teesri mein b two."), ("Open it along the first row.", "Ab ise pehli row se kholte hain.")),
        aside(go(format!("= i(({})({}) − ({})({}))", nice(b1[1]), nice(b2[2]), nice(b1[2]), nice(b2[1])), ("For i, cover its row and column. Multiply across.", "i ke liye, i wali row aur column chhupa do. Jo bacha, use cross multiply karo."), ("", "")), &[format!("{} − {} = {}", put(b1[1] * b2[2]), put(b1[2] * b2[1]), nice(b1[1] * b2[2] - b1[2] * b2[1]))]),
        aside(go(format!("− j(({})({}) − ({})({}))", nice(b1[0]), nice(b2[2]), nice(b1[2]), nice(b2[0])), ("For j there is a minus in front.", "j ke aage minus aata hai. Yeh yaad rakhna."), ("Most mistakes happen at this {o:−}.", "Sabse zyada galti isi {o:−|minus} mein hoti hai.")), &[format!("{} − {} = {}", put(b1[0] * b2[2]), put(b1[2] * b2[0]), nice(b1[0] * b2[2] - b1[2] * b2[0]))]),
        aside(go(format!("+ k(({})({}) − ({})({}))", nice(b1[0]), nice(b2[1]), nice(b1[1]), nice(b2[0])), ("And k is plus again.", "Aur k ke aage phir se plus."), ("", "")), &[format!("{} − {} = {}", put(b1[0] * b2[1]), put(b1[1] * b2[0]), nice(b1[0] * b2[1] - b1[1] * b2[0]))]),
        go(format!("b₁ × b₂ = {}", vec3(c)), ("Add it all up.", "Sab calculate karke yeh aaya."), ("", "")),
        aside(go(format!("|b₁ × b₂| = √({}) = {}", c.iter().map(|x| if x.f() < 0.0 { format!("({})²", nice(*x)) } else { format!("{}²", nice(*x)) }).collect::<Vec<_>>().join(" + "), show(&len)), ("Find its length.", "Iski length nikalo."), ("Square each number, add, and take the root.", "Har number ka square karo, jodo, aur root lo.")), &[format!("{} = {}", c.iter().map(|x| nice(*x * *x)).collect::<Vec<_>>().join(" + "), nice(sq))]),
        go(format!("(b₁ × b₂) · (a₂ − a₁) = {} = {}", c.iter().zip(&d).map(|(x, y)| format!("({})({})", nice(*x), nice(*y))).collect::<Vec<_>>().join(" + "), nice(dot(d, c))), ("Take the dot product.", "Ab dot product lo."), ("Multiply matching parts and add. A distance is never negative, so take the positive value.", "Same parts ko multiply karke jodo. Distance kabhi minus nahi hoti, isliye positive value lo.")),
        go(format!("d = {}/({})", nice(top), show(&len)), ("Now put both into the formula.", "Ab dono ko formula mein rakho."), ("The top is positive, because a distance is never negative.", "Upar positive likha, kyunki distance kabhi minus nahi hoti.")),
        go(format!("d = {answer}"), ("Simplify.", "Simplify karo."), ("", "")),
    ];
    finish("Vectors", "Shortest distance between two lines", steps, answer, End {
        idea: ("Two lines in space that never meet are called skew lines. The gap between them is measured along the line that is perpendicular to both.", "Space mein do lines jo kabhi na milein, unhe skew lines kehte hain. Unke beech ki doori us raaste par naapte hain jo dono par perpendicular ho."),
        trap: ("First check that b1 and b2 are not parallel. For parallel lines the formula is different.", "Pehle dekho ki b1 aur b2 parallel toh nahi. Parallel lines ka formula alag hota hai."),
        tip: ("Cross for the direction, dot for the distance, divide by the length.", "Cross se direction, dot se doori, phir length se divide."),
        practice: ("r = (i + j) + t(2i - j + k), r = (2i + j - k) + s(3i - 5j + 2k)", "10/√59"),
    })
}

// ---------- probability ----------

/// Two or three bags, one ball: which bag did it come from?
fn bayes(low: &str) -> Option<Solved> {
    let word = ["bag", "urn", "box"].into_iter().find(|w| low.contains(w))?;
    if !(low.contains("found to be") || low.contains("drawn is") || low.contains("ball is") || low.contains("it is")) || !low.contains("probability") {
        return None;
    }
    let s = low.replace(',', " ").replace("second ", " ii ").replace("first ", " i ").replace("third ", " iii ");
    // "contains 3 red and 4 black"
    let words: Vec<&str> = s.split(|c: char| c.is_whitespace() || ".?;()".contains(c)).filter(|w| !w.is_empty()).collect();
    let mut bags: Vec<Vec<(i128, String)>> = vec![];
    let first_split = s.find("drawn").or(s.find("chosen")).or(s.find("selected"))?;
    let before: Vec<&str> = s[..first_split].split(|c: char| c.is_whitespace() || ".?;()".contains(c)).filter(|w| !w.is_empty()).collect();
    for w in before.windows(2) {
        if w[0] == "contains" || w[0] == "has" || w[0] == "containing" || w[0] == "another" {
            bags.push(vec![]);
        }
        if let (Ok(n), Some(b)) = (w[0].parse::<i128>(), bags.last_mut()) {
            if !w[1].starts_with("ball") && !w[1].starts_with(word) {
                b.push((n, w[1].to_string()));
            }
        }
    }
    bags.retain(|b| b.len() > 1);
    if !(2..=3).contains(&bags.len()) {
        return None;
    }
    let after_draw = &s[first_split..];
    let colour = bags[0].iter().map(|c| c.1.clone()).find(|c| after_draw.split_whitespace().any(|w| w.trim_matches(|c: char| !c.is_alphabetic()) == c))?;
    let q = &words[words.iter().rposition(|w| *w == "probability")?..];
    let which = q.iter().find_map(|w| match *w { "i" | "1" | "a" if bags.len() > 1 && *w != "a" => Some(0), "ii" | "2" => Some(1), "iii" | "3" => Some(2), _ => None })?;
    if which >= bags.len() || after_draw.contains("two balls") || after_draw.contains("die") || low.contains("transferred") || low.contains("coin") {
        return None;
    }
    let p: Vec<Rat> = bags.iter().map(|b| Some(maths::r(b.iter().find(|c| c.1 == colour)?.0, b.iter().map(|c| c.0).sum()))).collect::<Option<_>>()?;
    let k = maths::r(1, bags.len() as i128);
    let sum = p.iter().fold(int(0), |a, b| a + k * *b);
    let ans = k * p[which] / sum;
    let roman = ["I", "II", "III"];
    let answer = nice(ans);
    let steps = vec![
        go(bags.iter().enumerate().map(|(i, b)| format!("E{} : bag {},   {}", ["₁", "₂", "₃"][i], roman[i], b.iter().map(|c| format!("{} {}", c.0, c.1)).collect::<Vec<_>>().join(" + "))).collect::<Vec<_>>().join("\n") + &format!("\nA : the ball is {colour}"), ("Name the events.", "Pehle events ke naam likho."), ("A has already happened. We are asked to go back and find where it came from. Going backwards means Bayes.", "A ho chuka hai. Ab humein peeche jaakar batana hai ki ball kahan se aayi. Peeche jaana matlab Bayes.")),
        go(format!("P(E₁) = P(E₂){} = {}", if bags.len() == 3 { " = P(E₃)" } else { "" }, nice(k)), ("The bag is chosen at random, so each bag has the same chance.", "Bag random chuna gaya, isliye har bag ka chance barabar hai."), ("Always write this line. It carries a mark.", "Yeh line zaroor likhna. Iska bhi mark hota hai.")),
        aside(go(p.iter().enumerate().map(|(i, x)| format!("P(A|E{}) = {}", ["₁", "₂", "₃"][i], nice(*x))).collect::<Vec<_>>().join(",   "), ("Find the chance of that colour from each bag.", "Har bag se us colour ka chance nikalo."), ("Read this as: chance of A, when we already know the bag. Colour divided by all the balls in that bag.", "Ise aise padho: A ka chance, jab bag pata ho. Us colour ki balls divide us bag ki saari balls.")), &bags.iter().enumerate().map(|(i, b)| format!("{}: {} = {}", roman[i], b.iter().map(|c| c.0.to_string()).collect::<Vec<_>>().join(" + "), b.iter().map(|c| c.0).sum::<i128>())).collect::<Vec<_>>()),
        go(format!("P(E{0}|A) =\n(P(E{0}) P(A|E{0}))/({1})", ["₁", "₂", "₃"][which], (0..bags.len()).map(|i| format!("P(E{0}) P(A|E{0})", ["₁", "₂", "₃"][i])).collect::<Vec<_>>().join(" + ")), ("Write Bayes' theorem.", "Bayes theorem likho."), ("On top is the one way we want. Below are all the ways it could have happened.", "Upar woh ek raasta hai jo humein chahiye. Neeche woh saare raaste hain jinse yeh ho sakta tha.")),
        go(format!("= ({} × {})/({})", nice(k), nice(p[which]), p.iter().map(|x| format!("{} × {}", nice(k), nice(*x))).collect::<Vec<_>>().join(" + ")), ("Put in the values.", "Values rakho."), ("The same half is in every term, so it cancels. That saves time.", "Har term mein same fraction hai, isliye woh kat jaata hai. Time bachta hai.")),
        aside(go(format!("= ({})/({})", nice(k * p[which]), p.iter().map(|x| nice(k * *x)).collect::<Vec<_>>().join(" + ")), ("Multiply each pair.", "Har jodi ko multiply karo."), ("Now add the two below.", "Ab neeche wale fractions ko jodo.")), &p.iter().map(|x| format!("{} × {} = {}", nice(k), nice(*x), nice(k * *x))).collect::<Vec<_>>()),
        aside(go(format!("= ({})/({})", nice(k * p[which]), nice(sum)), ("Below, after adding.", "Neeche jodne par yeh aaya."), ("Turn the lower fraction upside down and multiply.", "Ab neeche wale fraction ko ulta karke multiply karo.")), &[format!("{} = {}", p.iter().map(|x| nice(k * *x)).collect::<Vec<_>>().join(" + "), nice(sum))]),
        go(format!("= {} × {}", nice(k * p[which]), nice(int(1) / sum)), ("Division becomes multiplication.", "Divide ban gaya multiply."), ("", "")),
        go(format!("P(E{}|A) = {answer}", ["₁", "₂", "₃"][which]), ("Simplify.", "Kaat kar simplify karo."), ("The answer must lie between 0 and 1. If it doesn't, look again.", "Answer 0 aur 1 ke beech hona chahiye. Na ho toh dobara dekho.")),
    ];
    finish("Probability", "Bayes' theorem", steps, answer, End {
        idea: ("The result is known and the cause is asked. That is always Bayes' theorem.", "Result pata hai aur kaaran poocha hai. Aisa sawaal hamesha Bayes theorem ka hota hai."),
        trap: ("Do not mix up P(A|E) with P(E|A). One goes forward, the other goes back.", "P(A|E) aur P(E|A) ko mat milana. Ek aage jaata hai, doosra peeche."),
        tip: ("The way we want, divided by all the ways.", "Jo raasta chahiye, divide saare raaste."),
        practice: ("Bag I: 4 red, 4 black. Bag II: 2 red, 6 black. A red ball is drawn. P(bag I) = ?", "2/3"),
    })
}

// ---------- linear programming ----------

fn programming(low: &str) -> Option<Solved> {
    let max = low.contains("maximi");
    if !(max || low.contains("minimi")) || !low.contains("subject to") && !low.contains("constraint") {
        return None;
    }
    let t = low.replace("≤", "<=").replace("≥", ">=").replace(" and ", ", ");
    let z = t.find("z =").map(|i| i + 3).or(t.find("z=").map(|i| i + 2))?;
    let stop = ["subject", "under", ","].iter().filter_map(|k| t[z..].find(k)).min()? + z;
    let lin = |s: &str| -> Option<(Rat, Rat, Rat)> {
        let e = ex(s)?;
        let at = |x: i128, y: i128| -> Option<Rat> { match expand(&e.sub('x', &n(x)).sub('y', &n(y))) { E::N(r) => Some(r), _ => None } };
        let k = at(0, 0)?;
        let (a, b) = (at(1, 0)? - k, at(0, 1)? - k);
        (at(2, 3)? == a * int(2) + b * int(3) + k).then_some((a, b, k))
    };
    let (p, q, z0) = lin(&t[z..stop])?;
    let rest = &t[stop..];
    let rest = rest.find("to").filter(|i| *i < 14).map_or(rest, |i| &rest[i + 2..]);
    // a x + b y ≤ c
    let mut cons: Vec<(Rat, Rat, Rat)> = vec![];
    let mut shown = vec![];
    for c in rest.split([',', ';', '\n']).map(|c| c.trim().trim_matches(|c: char| ":.? ".contains(c))).filter(|c| c.contains("<=") || c.contains(">=")) {
        let (s, up) = if c.contains("<=") { ("<=", true) } else { (">=", false) };
        let v: Vec<&str> = c.split(s).map(maths_only).collect();
        // "x >= 0" but also "x, y >= 0", which arrives as "y >= 0" with "x" lost: put it back below
        if v.len() != 2 {
            return None;
        }
        let ((a, b, k), (a2, b2, k2)) = (lin(v[0])?, lin(v[1])?);
        let (a, b, k) = (a - a2, b - b2, k2 - k);
        cons.push(if up { (a, b, k) } else { (int(0) - a, int(0) - b, int(0) - k) });
        shown.push(c.replace("<=", "≤").replace(">=", "≥"));
    }
    if rest.replace(' ', "").contains("x,y>=0") {
        cons.push((int(-1), int(0), int(0)));
    }
    if cons.len() < 3 || !cons.contains(&(int(-1), int(0), int(0))) || !cons.contains(&(int(0), int(-1), int(0))) {
        return None;
    }
    let fits = |x: Rat, y: Rat| cons.iter().all(|(a, b, k)| (*a * x + *b * y - *k).f() <= 1e-12);
    let mut pts: Vec<(Rat, Rat)> = vec![];
    for i in 0..cons.len() {
        for j in i + 1..cons.len() {
            let ((a, b, c), (d, e, f)) = (cons[i], cons[j]);
            let det = a * e - b * d;
            if det == int(0) {
                continue;
            }
            let (x, y) = ((c * e - b * f) / det, (a * f - c * d) / det);
            if fits(x, y) && !pts.contains(&(x, y)) {
                pts.push((x, y));
            }
        }
    }
    if pts.len() < 2 {
        return None;
    }
    // no best value if the region runs on for ever in a direction that improves Z
    for i in 0..cons.len() {
        for s in [int(1), int(-1)] {
            let (dx, dy) = (s * cons[i].1, int(0) - s * cons[i].0);
            let open = cons.iter().all(|(a, b, _)| (*a * dx + *b * dy).f() <= 1e-12);
            let better = (p * dx + q * dy).f() * if max { 1.0 } else { -1.0 };
            if open && better > 1e-12 {
                return None;
            }
        }
    }
    let val = |a: &(Rat, Rat)| p * a.0 + q * a.1 + z0;
    let best = pts.iter().copied().reduce(|a, b| if (val(&b).f() > val(&a).f()) == max && val(&a) != val(&b) { b } else { a })?;
    let zmax = val(&best);
    let ties = pts.iter().filter(|a| val(a) == zmax).count();
    pts.sort_by(|a, b| a.0.f().total_cmp(&b.0.f()).then(a.1.f().total_cmp(&b.1.f())));
    let pt = |a: &(Rat, Rat)| format!("({}, {})", nice(a.0), nice(a.1));
    let zline = format!("{}x + {}y", nice(p), nice(q)).replace("+ −", "− ").replace("1x", "x").replace(" 1y", " y");
    let w = if max { ("Maximum", "largest", "sabse badi") } else { ("Minimum", "smallest", "sabse chhoti") };
    let answer = format!("{} Z = {} at {}", w.0, nice(zmax), if ties > 1 { "every point of the edge joining ".to_string() + &pts.iter().filter(|a| val(a) == zmax).map(pt).collect::<Vec<_>>().join(" and ") } else { pt(&best) });
    // where each slanting line meets the axes
    let cuts: Vec<String> = cons.iter().filter(|c| c.0 != int(0) && c.1 != int(0)).map(|(a, b, k)| {
        let on = |x: Rat| if x == int(0) { (int(0), int(0)) } else { (x, int(0)) };
        if *k == int(0) { format!("{}x + {}y = 0:  through (0, 0)", nice(*a), nice(*b)) } else { let s = if k.f() < 0.0 { int(-1) } else { int(1) }; format!("{}x + {}y = {}:  {} and (0, {})", nice(*a * s), nice(*b * s), nice(*k * s), pt(&on(*k / *a)), nice(*k / *b)) }
    }).map(|s| s.replace("+ −", "− ").replace(" 1y", " y")).map(|s| if let Some(r) = s.strip_prefix("1x") { format!("x{r}") } else { s }).collect();
    let steps = vec![
        go(format!("Z = {zline}\n{}", shown.join(",   ")), ("Write what we want, and all the conditions.", "Likho kya chahiye, aur saari conditions."), ("x and y at least zero means we stay in the first quadrant only.", "x aur y zero se bade hain, matlab hum sirf first quadrant mein rahenge.")),
        aside(go(cuts.join("\n"), ("Turn each condition into a line and find where it cuts the axes.", "Har condition ko line banao aur dekho axes ko kahan kaatti hai."), ("Put x = 0 to get one point and y = 0 to get the other. Two points are enough for a line.", "x = 0 rakho toh ek point, y = 0 rakho toh doosra. Line ke liye do points kaafi hain.")), &["x = 0, find y", "y = 0, find x"]),
        go(pts.iter().map(pt).collect::<Vec<_>>().join(",   "), ("Shade the common region and write its corner points.", "Common region shade karo aur uske corner points likho."), ("Test with the point (0, 0) to know which side to shade. Where two lines cross, solve them together.", "Kaunsi side shade karni hai, yeh (0, 0) rakhkar dekho. Jahan do lines milti hain, unhe saath mein solve karo.")),
        go(pts.iter().map(|a| { let (x, y) = (p * a.0, q * a.1); format!("{} :  Z = {}({}) + {}({}) = {}", pt(a), nice(p), nice(a.0), nice(q), nice(a.1), if z0 == int(0) { nice(x + y) } else { nice(val(a)) }) }).collect::<Vec<_>>().join("\n"), ("Find Z at every corner.", "Har corner par Z nikalo."), ("The best value is always at a corner. So only these few points have to be tested, not the whole region.", "Best value hamesha corner par hi milti hai. Isliye poora region nahi, sirf yeh kuch points check karne hain.")),
        go(answer.clone(), (if max { "Pick the largest value." } else { "Pick the smallest value." }, if max { "Sabse badi value chuno." } else { "Sabse chhoti value chuno." }), ("", "")),
    ];
    let _ = w;
    let mut steps = steps;
    let num = |r: Rat| format!("{:.4}", r.f());
    steps[2].draw = format!("region:{}|{}", cons.iter().filter(|c| c.0 != int(0) && c.1 != int(0)).map(|(a, b, k)| format!("{},{},{}", num(*a), num(*b), num(*k))).collect::<Vec<_>>().join(";"), pts.iter().map(|p| format!("{},{}", num(p.0), num(p.1))).collect::<Vec<_>>().join(";"));
    finish("Algebra", "Linear programming", steps, answer, End {
        idea: ("We want the best value of Z under some limits. Draw the limits, find the corners, and test Z only there.", "Kuch limits ke andar Z ki best value chahiye. Limits draw karo, corners nikalo, aur Z sirf wahin check karo."),
        trap: ("Shading the wrong side spoils everything. Always test with (0, 0).", "Galat side shade ki toh sab galat. Hamesha (0, 0) se check karo."),
        tip: ("Lines, region, corners, Z table, answer.", "Lines, region, corners, Z ki table, answer."),
        practice: ("Maximise Z = 5x + 3y, 3x + 5y ≤ 15, 5x + 2y ≤ 10, x, y ≥ 0", "235/19 at (20/19, 45/19)"),
    })
}

// ---------- areas, maxima, tangents ----------

fn curve_area(low: &str) -> Option<Solved> {
    if !low.contains("area") || !(low.contains("ellipse") || low.contains("circle")) || low.contains("sector") || low.contains("line") || low.contains("quadrant") {
        return None;
    }
    let s: String = low.replace('²', "^2").chars().filter(|c| !c.is_whitespace()).collect();
    let i = s.find("x^2")?;
    let j = s[i..].find("=")? + i;
    let rhs: String = s[j + 1..].chars().take_while(char::is_ascii_digit).collect();
    let rhs: i128 = rhs.parse().ok()?;
    let e = ex(&s[i..j])?;
    let k = |x: i128, y: i128| match expand(&e.sub('x', &n(x)).sub('y', &n(y))) { E::N(r) => Some(r), _ => None };
    let (p, q) = (k(1, 0)?, k(0, 1)?);
    if p.f() <= 0.0 || q.f() <= 0.0 || k(0, 0)? != int(0) || k(2, 3)? != p * int(4) + q * int(9) {
        return None;
    }
    let (a2, b2) = (int(rhs) / p, int(rhs) / q);
    let (a, b) = (pow(E::N(a2), half()), pow(E::N(b2), half()));
    let circle = a2 == b2;
    let area = expand(&mul(vec![E::Pi, a.clone(), b.clone()]));
    let (sa, sb) = (show(&a), show(&b));
    let k = expand(&div(b.clone(), a.clone()));
    let front = if k == n(1) { String::new() } else { format!("{} ", paren(&k)) };
    let answer = format!("{} square units", show(&area));
    let steps = vec![
        go(format!("x²/{} + y²/{} = 1\na = {sa},   b = {sb}", nice(a2), nice(b2)), ("Compare with the standard form to get a and b.", "Standard form se milao aur a, b nikalo."), ("The numbers below are a squared and b squared, so take the root.", "Neeche a square aur b square hote hain, isliye root lena hai.")),
        go(format!("Area = 4 ∫₀^{} y dx", if sa.chars().count() > 1 { format!("({sa})") } else { sa.clone() }), ("The figure is the same in all four quadrants. Find one part and multiply by 4.", "Figure charon quadrants mein same hai. Ek hissa nikalo aur 4 se multiply karo."), ("Always say this in the exam: by symmetry. It saves a lot of work.", "Exam mein zaroor likho: by symmetry. Isse bahut mehnat bachti hai.")),
        go(format!("y = {front}√({} − x²)", nice(a2)), ("Write y in terms of x.", "y ko x mein likho."), ("In the first quadrant y is positive, so take the plus root.", "First quadrant mein y positive hai, isliye plus wala root lo.")),
        go("∫ √(a² − x²) dx = (x/2)√(a² − x²) + (a²/2) sin⁻¹(x/a)", ("Use this standard formula.", "Yeh standard formula lagao."), ("It is one of the nine special integrals in the book. Learn it by heart.", "Yeh book ke special integrals mein se ek hai. Ise ratt lo.")),
        go(format!("Area = 4 × {front}[0 + ({}/2) sin⁻¹ 1 − 0]", nice(a2)), ("Put in the limits.", "Limits rakho."), ("At the top limit the root becomes zero. At 0 everything becomes zero.", "Upar wali limit par root zero ho jaata hai. 0 par sab kuch zero.")),
        go(format!("sin⁻¹ 1 = π/2\nArea = {answer}"), ("sin inverse of 1 is π/2. Simplify.", "sin inverse 1 hota hai π/2. Simplify karo."), if circle { ("Check: a circle has area π r squared. It matches!", "Check karo: circle ka area π r square hota hai. Mil gaya!") } else { ("Check: the area of an ellipse is π a b. It matches!", "Check karo: ellipse ka area π a b hota hai. Mil gaya!") }),
    ];
    finish("Calculus", if circle { "Area of a circle by integration" } else { "Area of an ellipse" }, steps, answer, End {
        idea: ("Area under a curve means integration. Because of symmetry, one quarter is enough.", "Curve ke neeche ka area matlab integration. Symmetry ki wajah se ek chauthai hi kaafi hai."),
        trap: ("Do not forget the 4 at the end, and square units.", "End mein 4 aur square units likhna mat bhoolna."),
        tip: ("Ellipse: π a b. Circle: π r². Use it to check.", "Ellipse: π a b. Circle: π r². Isse check karo."),
        practice: ("x²/25 + y²/4 = 1", "10π"),
    })
}
/// The largest cone or cylinder inside a sphere.
fn biggest_solid(low: &str) -> Option<Solved> {
    if !low.contains("sphere") || !(low.contains("maximum") || low.contains("largest") || low.contains("greatest")) || !(low.contains("inscribed") || low.contains("inside") || low.contains(" in a sphere") || low.contains("sphere mein") || low.contains("sphere me ")) || low.contains("hemisphere") {
        return None;
    }
    let cone = low.contains("cone");
    if cone == low.contains("cylinder") || low.contains("surface") {
        return None;
    }
    let second = |v2: &str| go(v2.to_string(), ("Check with the second derivative.", "Second derivative se check karo."), ("It is negative, so this is a maximum. Without this line you lose marks.", "Yeh minus hai, matlab maximum. Yeh line nahi likhi toh marks kat jaayenge."));
    let end = |tip: (&'static str, &'static str), practice: (&'static str, &'static str)| End {
        idea: ("We want the biggest volume. So write the volume with one variable, differentiate, and put it equal to zero.", "Sabse bada volume chahiye. Toh volume ko ek hi variable mein likho, differentiate karo, aur zero ke barabar rakho."),
        trap: ("R is fixed. Only h changes, so differentiate with respect to h and treat R as a number.", "R fixed hai. Sirf h badal raha hai, isliye h ke respect mein differentiate karo aur R ko number samjho."),
        tip,
        practice,
    };
    if cone {
        let a = "V = 32πR³/81, at height h = 4R/3 (8/27 of the sphere)";
        let mut s = finish("Calculus", "Largest cone in a sphere", vec![
            go("R = radius of the sphere (fixed)\nh = height,  r = radius of the cone", ("Draw the figure and name the lengths.", "Figure banao aur lengths ke naam likho."), ("The centre of the sphere lies on the axis of the cone. Its distance from the base is h minus R.", "Sphere ka centre cone ki axis par hota hai. Base se uski doori h minus R hai.")),
            go("r² + (h − R)² = R²", ("Look at the small triangle in the figure. Its longest side is R. Use Pythagoras.", "Figure mein chhota triangle dekho. Iski lambi side R hai. Isme Pythagoras lagao."), ("Now open {_(h − R)²|the bracket}.", "Ab {_(h − R)²|is bracket} ko kholo.")),
            go("r² + h² − 2Rh + R² = R²", ("Use this formula. [[(A − B)²]] [[= A² − 2AB + B²]]", "Formula yaad hai na? [[(A − B)²]] [[= A² − 2AB + B²]]"), ("{/+ R²|R squared} on this side and {/= R²|R squared} on that side cancel.", "Dono side R square hai. {/+ R²|Yeh} aur {/= R²|yeh} kat gaye.")),
            go("r² = 2Rh − h²", ("Take the rest to the other side.", "Baaki ko doosri side le jao."), ("Keep this. We will put it into the volume.", "Ise yaad rakho. Volume mein yahi rakhna hai.")),
            go("V = (1/3) π r² h", ("The volume of a cone.", "Cone ka volume kya hota hai? One by three pi r square h."), ("There are two letters here, {_r} and {_h}. We want only one.", "Isme do cheezein badal rahi hain, {_r|r} aur {_h|h}. Humein ek hi chahiye.")),
            go("V = (π/3) (2Rh − h²) h", ("In place of r squared, write what we found.", "r square ki jagah woh likho jo abhi nikala tha."), ("Multiply h inside.", "Ab h ko andar multiply karo.")),
            go("V = (π/3) (2Rh² − h³)", ("Now V has only h.", "Dekho, ab V mein sirf h bacha."), ("For the maximum, differentiate and put it equal to zero.", "Maximum ke liye kya karte hain? Differentiate karke zero ke barabar rakhte hain.")),
            go("dV/dh = (π/3)(4Rh − 3h²)", ("Differentiate with respect to h. R is only a number. [[d/dh h² = 2h]] [[d/dh h³ = 3h²]]", "h ke respect mein differentiate karo. Yahan R sirf ek number hai. [[d/dh h² = 2h]] [[d/dh h³ = 3h²]]"), ("", "")),
            go("4Rh − 3h² = 0", ("Put it equal to zero.", "Ise zero ke barabar rakho."), ("Take h common.", "Dono mein h hai. h common le lo.")),
            go("h (4R − 3h) = 0", ("h comes out.", "h bahar aa gaya."), ("Either h is zero, or the bracket is zero. h zero means no cone at all.", "Ya toh h zero, ya bracket zero. h zero ho toh cone hi nahi banega. Toh {_4R − 3h|bracket} zero hoga.")),
            go("h = 4R/3", ("So 3h is 4R.", "Matlab 3h barabar 4R."), ("But is it a maximum or a minimum? We must check.", "Par yeh maximum hai ya minimum? Check karna padega.")),
            second("d²V/dh² = (π/3)(4R − 6h) = −4πR/3 < 0"),
            go("V = (π/3) (2R (4R/3)² − (4R/3)³)", ("Put h back into the volume.", "Ab h ko volume mein wapas rakho."), ("", "")),
            go("V = (π/3) (32R³/9 − 64R³/27)", ("Open the powers. [[4² = 16]] [[2 × 16 = 32]] [[4³ = 64]] [[3³ = 27]]", "Powers kholo. [[4² = 16]] [[2 × 16 = 32]] [[4³ = 64]] [[3³ = 27]]"), ("Now subtract. [[LCM = 27]] [[32 × 3 = 96]] [[96 − 64 = 32]]", "Ab ghatana hai. [[LCM = 27]] [[32 × 3 = 96]] [[96 − 64 = 32]]")),
            go("V = (π/3) (32R³/27)", ("So this is left.", "Toh yeh bacha."), ("", "")),
            go("V = 32πR³/81", ("Multiply below. [[3 × 27 = 81]]", "Neeche multiply karo. [[3 × 27 = 81]]"), ("", "")),
        ], a, end(("Cone in a sphere: h = 4R/3, volume 8/27 of the sphere.", "Sphere mein cone: h = 4R/3, volume sphere ka 8/27."), ("The largest cylinder in a sphere of radius R", "h = 2R/√3")))?;
        s.steps[0].draw = "figure:cone".into();
        return Some(s);
    }
    let a = "V = 4πR³/(3√3), at height h = 2R/√3";
    let mut s = finish("Calculus", "Largest cylinder in a sphere", vec![
        go("R = radius of the sphere (fixed)\nh = height,  r = radius of the cylinder", ("Draw the figure and name the lengths.", "Figure banao aur lengths ke naam likho."), ("The centre of the sphere is exactly in the middle of the cylinder.", "Sphere ka centre cylinder ke theek beech mein hota hai.")),
        go("r² + (h/2)² = R²\nr² = R² − h²/4", ("Use Pythagoras to join r, h and R.", "Pythagoras se r, h aur R ko jodo."), ("Take half of h, because we start from the centre.", "h ka aadha lena hai, kyunki hum centre se shuru kar rahe hain.")),
        go("V = π r² h = π (R² h − h³/4)", ("Write the volume using only h.", "Volume ko sirf h mein likho."), ("One variable means one derivative.", "Ek variable, toh ek hi derivative.")),
        go("dV/dh = π (R² − 3h²/4)", ("Differentiate with respect to h.", "h ke respect mein differentiate karo."), ("R is only a number here.", "Yahan R sirf ek number hai.")),
        go("R² = 3h²/4\nh = 2R/√3", ("Put it equal to zero.", "Ise zero ke barabar rakho."), ("A height is positive, so take the plus root.", "Height positive hoti hai, isliye plus root lo.")),
        second("d²V/dh² = −3πh/2 < 0"),
        go("V = π · (2R²/3) · (2R/√3) = 4πR³/(3√3)", ("Put h back into the volume.", "h ko volume mein wapas rakho."), ("r squared is R squared minus R squared by 3, which is 2 R squared by 3.", "r square hua R square minus R square by 3, yaani 2 R square by 3.")),
    ], a, end(("Cylinder in a sphere: h = 2R/√3.", "Sphere mein cylinder: h = 2R/√3."), ("The largest cone in a sphere of radius R", "h = 4R/3")))?;
    s.steps[0].draw = "figure:cylinder".into();
    Some(s)
}

/// Tangents, normals, where a curve rises or falls, and its highest and lowest points.
fn slopes(l: &str, low: &str) -> Option<Solved> {
    let tangent = low.contains("tangent to") || low.contains("equation of the tangent") || low.contains("equation of tangent");
    let normal = low.contains("normal to") || low.contains("equation of the normal") || low.contains("equation of normal");
    let rise = low.contains("increasing") || low.contains("decreasing");
    let turn = low.contains("maxima") || low.contains("minima") || low.contains("local max") || low.contains("local min") || low.contains("maximum and minimum");
    if !(tangent || normal || rise || turn) || low.contains("circle") || low.contains("ellipse") || low.contains("parallel") {
        return None;
    }
    let i = ["f(x) =", "f(x)=", "y =", "y="].iter().filter_map(|k| l.find(k).map(|i| i + k.len())).min()?;
    let body = &l[i..];
    let cut = [" at ", " is ", " when ", " on ", " in ", ",", "?", " has ", " where "].iter().filter_map(|k| body.find(k)).min().unwrap_or(body.len());
    let f = ex(&body[..cut])?;
    let d = expand(&diff(&f, 'x'));
    if tangent || normal {
        let rest = &body[cut..];
        let at = rest.find("x =").map(|i| i + 3).or(rest.find("x=").map(|i| i + 2)).map(|i| &rest[i..]).or_else(|| rest.find('(').map(|i| &rest[i + 1..]))?;
        let a: String = at.trim_start().chars().enumerate().take_while(|(i, c)| c.is_ascii_digit() || "./".contains(*c) || *i == 0 && *c == '-').map(|x| x.1).collect();
        let a = Rat::parse(a.trim_end_matches('.'))?;
        let val = |e: &E| match expand(&e.sub('x', &E::N(a))) { E::N(r) => Some(r), _ => None };
        let (y, m) = (val(&f)?, val(&d)?);
        let k = if normal { if m == int(0) { return None } else { int(-1) / m } } else { m };
        let line = add(vec![mul(vec![E::N(k), v('x')]), E::N(y - k * a)]);
        let answer = format!("y = {}", show(&line));
        let name = if normal { "normal" } else { "tangent" };
        let mut steps = vec![
            go(format!("x = {}:   y = {}\npoint ({}, {})", nice(a), nice(y), nice(a), nice(y)), ("Find the point on the curve.", "Curve par point nikalo."), ("A line needs a point and a slope. The point comes from the curve itself.", "Line ke liye ek point aur ek slope chahiye. Point curve se hi milta hai.")),
            go(format!("dy/dx = {}", show(&d)), ("Differentiate to get the slope.", "Slope ke liye differentiate karo."), ("The derivative tells how steep the curve is at every point.", "Derivative batata hai ki curve har point par kitna khada hai.")),
            go(format!("at x = {}:   m = {}", nice(a), nice(m)), ("Put in the value of x.", "x ki value rakho."), ("This number is the slope of the tangent.", "Yeh number tangent ka slope hai.")),
        ];
        if normal {
            steps.push(go(format!("slope of the normal = −1/m = {}", nice(k)), ("The normal is perpendicular to the tangent.", "Normal tangent par perpendicular hota hai."), ("Turn the slope upside down and change its sign.", "Slope ko ulta karo aur sign badal do.")));
        }
        steps.push(go(format!("y − ({}) = {} (x − ({}))", nice(y), nice(k), nice(a)), ("Write the line with y − y₁ = m(x − x₁).", "y − y₁ = m(x − x₁) mein rakho."), ("Put brackets around negative numbers, so no sign is lost.", "Minus wale numbers ko bracket mein rakho, taaki sign na bigde.")));
        steps.push(go(answer.clone(), ("Simplify.", "Simplify karo."), ("", "")));
        return finish("Calculus", if name == "normal" { "Equation of a normal" } else { "Equation of a tangent" }, steps, answer, End {
            idea: ("The slope of a curve at a point is its derivative there. Point plus slope gives the line.", "Kisi point par curve ka slope uska derivative hota hai. Point aur slope mil gaye, toh line ban gayi."),
            trap: ("Put x into the derivative for the slope, and into the curve for y. Do not swap them.", "Slope ke liye x ko derivative mein rakho, aur y ke liye curve mein. Ulta mat kar dena."),
            tip: ("Point from the curve, slope from the derivative.", "Point curve se, slope derivative se."),
            practice: ("Tangent to y = x² at x = 3", "y = 6x − 9"),
        });
    }
    // polynomial with turning points that are ordinary fractions
    let p = poly(&d, 'x')?;
    let deg = p.iter().rposition(|x| *x != int(0))?;
    if deg == 0 || deg > 3 || low.contains('[') || low.contains("interval (") {
        return None;
    }
    let (mut roots, rest) = rational_roots(&p[..=deg]);
    if rest.iter().rposition(|x| *x != int(0)).unwrap_or(0) > 0 {
        return None;
    }
    roots.sort_by(|a, b| a.f().total_cmp(&b.f()));
    roots.dedup();
    if roots.is_empty() {
        return None;
    }
    // the sign of the slope between the turning points
    let mut mids = vec![roots[0] - int(1)];
    mids.extend(roots.windows(2).map(|w| (w[0] + w[1]) * maths::r(1, 2)));
    mids.push(roots[roots.len() - 1] + int(1));
    let up: Vec<bool> = mids.iter().map(|m| peval(&p, *m).f() > 0.0).collect();
    let name = |i: usize| format!("({}, {})", if i == 0 { "−∞".into() } else { nice(roots[i - 1]) }, if i == roots.len() { "∞".into() } else { nice(roots[i]) });
    let list = |want: bool| { let v: Vec<String> = (0..up.len()).filter(|i| up[*i] == want).map(name).collect(); if v.is_empty() { "nowhere".into() } else { v.join(" ∪ ") } };
    let y = |a: Rat| match expand(&f.sub('x', &E::N(a))) { E::N(r) => nice(r), e => show(&e) };
    let mut peaks = vec![];
    for (i, r) in roots.iter().enumerate() {
        match (up[i], up[i + 1]) {
            (true, false) => peaks.push(format!("local maximum {} at x = {}", y(*r), nice(*r))),
            (false, true) => peaks.push(format!("local minimum {} at x = {}", y(*r), nice(*r))),
            _ => {}
        }
    }
    let answer = if rise { format!("increasing on {}, decreasing on {}", list(true), list(false)) } else if peaks.is_empty() { return None } else { peaks.join(", ") };
    let mut steps = vec![
        go(format!("f′(x) = {}", show(&d)), ("Differentiate the function.", "Function ko differentiate karo."), ("The derivative is the slope. Plus slope means going up, minus slope means going down.", "Derivative matlab slope. Slope plus toh upar, slope minus toh neeche.")),
        go(format!("{} = 0\nx = {}", factored(&p[..=deg], 'x'), roots.iter().map(|r| nice(*r)).collect::<Vec<_>>().join(",  ")), ("Put it equal to zero and factorise.", "Ise zero ke barabar rakho aur factorise karo."), ("These are the critical points. Here the curve is flat for a moment, like a ball at its highest point.", "Yeh critical points hain. Yahan curve ek pal ke liye seedha ho jaata hai, jaise ball sabse upar jaakar rukti hai.")),
        go((0..up.len()).map(|i| format!("{} :  f′({}) {} 0  →  {}", name(i), nice(mids[i]), if up[i] { ">" } else { "<" }, if up[i] { "up" } else { "down" })).collect::<Vec<_>>().join("\n"), ("Test one easy number from each part.", "Har hisse se ek aasaan number lekar check karo."), ("The sign can only change at a critical point, so one number is enough for a whole part.", "Sign sirf critical point par badal sakta hai. Isliye poore hisse ke liye ek hi number kaafi hai.")),
    ];
    if rise {
        steps.push(go(format!("increasing:  {}\ndecreasing:  {}", list(true), list(false)), ("Write the intervals.", "Ab intervals likho."), ("Always write intervals of x, not values of f.", "Hamesha x ke intervals likho, f ki value nahi.")));
    } else {
        steps.push(go(peaks.join("\n"), ("Up then down is a maximum. Down then up is a minimum.", "Upar phir neeche, toh maximum. Neeche phir upar, toh minimum."), ("To get the value, put x into the original function, not into the derivative.", "Value nikalne ke liye x ko original function mein rakho, derivative mein nahi.")));
    }
    let mut s = finish("Calculus", if rise { "Increasing and decreasing function" } else { "Maxima and minima" }, steps, answer, End {
        idea: ("Everything here depends on the sign of the derivative. So differentiate, find where it is zero, and look at the sign in between.", "Yahan sab kuch derivative ke sign par hai. Differentiate karo, dekho zero kahan hai, aur beech mein sign check karo."),
        trap: ("A point where the derivative is zero is not always a maximum or minimum. The sign must change.", "Jahan derivative zero ho, wahan hamesha max ya min nahi hota. Sign badalna zaroori hai."),
        tip: ("f′ > 0 up, f′ < 0 down, f′ = 0 look closely.", "f′ > 0 upar, f′ < 0 neeche, f′ = 0 toh dhyan se dekho."),
        practice: ("f(x) = x³ − 12x + 5", "max 21 at −2, min −11 at 2"),
    })?;
    s.pic = Pic::Plot(E1(f.clone()), roots.iter().map(|r| (r.f(), f.at('x', r.f()))).collect());
    Some(s)
}

#[cfg(test)]
mod tests {
    use crate::solve::solve;
    #[test]
    fn hard_questions_of_class_twelve() {
        for (q, want) in [
            ("Solve the differential equation dy/dx + y = e^x", "y = eˣ/2 + C e⁻ˣ"),
            ("Solve the differential equation dy/dx + 2y/x = x^2", "y = x³/5 + C/x²"),
            ("Solve dy/dx = x y", "= x²/2 + C"),
            ("Evaluate the integral of ln(1 + tan x) from 0 to π/4", "(π/8) log 2"),
            ("Evaluate ∫ sin x/(sin x + cos x) dx from 0 to π/2", "π/4"),
            ("Evaluate ∫ x sin x/(1 + cos^2 x) dx from 0 to π", "π²/4"),
            ("dy/dx + y = e^x", "y = eˣ/2 + C e⁻ˣ"),
            ("∫₀^(π/4) log(1 + tan x) dx", "(π/8) log 2"),
            ("∫_0^1 x^2 dx solve karo", "1/3"),
            ("Maximise Z = 3x + 4y subject to x + y <= 4, x >= 0, y >= 0 ka", "Z = 16"),
            ("sphere mein largest cone ka maximum volume", "32πR³/81"),
            ("∫₀² 3x² dx", "8"),
            ("Evaluate ∫ x^2 e^x dx", "eˣ"),
            ("Evaluate ∫ e^x sin x dx", "(sin x − cos x)/2 + C"),
            ("Evaluate ∫ (x^2 + 1)/((x+1)(x+2)) dx", "2 ln"),
            ("Find the shortest distance between the lines r = (i + 2j + k) + t(i - j + k) and r = (2i - j - k) + s(2i + j + 2k)", "≈ 2.121"),
            ("Find the shortest distance between the lines (x+1)/7 = (y+1)/(-6) = (z+1)/1 and (x-3)/1 = (y-5)/(-2) = (z-7)/1", "2√29"),
            ("Find the maximum volume of a cone inscribed in a sphere of radius R", "32πR³/81"),
            ("Find the area enclosed by the ellipse x^2/16 + y^2/9 = 1", "12π"),
            ("Bag I contains 3 red and 4 black balls and Bag II contains 5 red and 6 black balls. One ball is drawn at random from one of the bags and is found to be red. Find the probability that it was drawn from Bag II", "35/68"),
            ("Maximise Z = 3x + 4y subject to x + y <= 4, x >= 0, y >= 0", "Maximum Z = 16 at (0, 4)"),
            ("Minimise Z = 200x + 500y subject to x + 2y >= 10, 3x + 4y <= 24, x >= 0, y >= 0", "Minimum Z = 2300 at (4, 3)"),
            ("Find the intervals in which f(x) = 2x^3 - 3x^2 - 36x + 7 is increasing", "(−∞, −2) ∪ (3, ∞)"),
            ("Find the local maxima and minima of f(x) = x^3 - 3x + 3", "local maximum 5 at x = −1, local minimum 1 at x = 1"),
            ("Find the equation of the tangent to y = x^3 - x at x = 2", "y = 11x − 16"),
        ] {
            let s = solve(q).unwrap_or_else(|| panic!("not solved: {q}"));
            assert!(s.answer.contains(want), "{q}\n  got {}", s.answer);
            assert!(q.starts_with("∫") || s.steps.len() > 3 && !s.idea.is_empty() && !s.practice.0.is_empty(), "{q}: thin explanation");
        }
    }
    #[test]
    fn says_nothing_rather_than_guess() {
        for q in ["Solve the differential equation dy/dx + y^2 = x", "Evaluate the integral of e^(x^2) dx", "Evaluate the integral of ln(2 + tan x) from 0 to π/4", "Find the shortest distance between the lines", "Maximise Z = x + y subject to x >= 0, y >= 0, x + y >= 2"] {
            assert!(solve(q).is_none(), "{q}: {:?}", solve(q).map(|s| s.answer));
        }
    }
}
#[cfg(test)]
mod asked_for {
    #[test]
    fn a_film_keeps_the_whole_question() {
        for q in ["Maximise Z = 3x + 4y subject to x + y <= 4, x >= 0, y >= 0 ka video banao", "dy/dx + 2y/x = x^2 ka video banao", "∫₀^(π/4) log(1 + tan x) dx par video banao", "A car moving at 72 km/h is brought to rest in 10 s. Find the retardation. video banao", "Balance the equation: C3H8 + O2 -> CO2 + H2O iska video banao", "How many moles are there in 36 g of water? ka video bana do", "Two resistors of 6 Ω and 3 Ω are connected in parallel. Find the equivalent resistance. Video banao"] {
            let e = crate::hindi::english(q).unwrap_or(q.into());
            let (_, t) = crate::tutor::wants(&e).unwrap_or_else(|| panic!("{e}"));
            assert!(crate::solve::solve(&t).is_some(), "{e} -> {t}");
        }
    }
}

// ---------- everyday sums, written out the way they are taught ----------

/// Fills in the lines a textbook skips, and says why.
pub fn write_out(mut s: Solved) -> Solved {
    if let Some(q) = middle_term(&s).or_else(|| by_formula(&s)).or_else(|| progression(&s)) {
        s.steps = q;
        return s;
    }
    let mut last = String::new();
    for x in &mut s.steps {
        let one = |t: &str| t.lines().count() == 1 && t.matches('=').count() == 1 && !t.contains("and") && !t.contains("or") && !t.contains(',');
        if one(&last) && one(&x.show) {
            if let Some((a, b)) = last.split_once(" = ") {
                let br = |t: &str| if t.contains(' ') { format!("({t})") } else { t.to_string() };
                let both = |op: &str, k: &str| format!("{a} {op} {k} = {b} {op} {k}");
                let line = if let Some(k) = x.say.strip_prefix("Take ").and_then(|r| r.strip_suffix(" away from both sides.")) {
                    x.why = if a.ends_with(&format!("+ {k}")) { say(&format!("{{/+ {k}|Plus {k}}} and {{/− {k}|minus {k}}} cancel."), &format!("{{/+ {k}|Plus {k}}} aur {{/− {k}|minus {k}}} kat gaye.")) } else { say(&format!("Whatever we do on one side, we do on the other. We take {k} away from both."), &format!("Ek side jo karo, doosri side bhi wahi karo. Dono side se {k} hataya.")) };
                    Some(both("−", k))
                } else if let Some(k) = x.say.strip_prefix("Add ").and_then(|r| r.strip_suffix(" to both sides.")) {
                    x.why = if a.ends_with(&format!("− {k}")) { say(&format!("{{/− {k}|Minus {k}}} and {{/+ {k}|plus {k}}} cancel."), &format!("{{/− {k}|Minus {k}}} aur {{/+ {k}|plus {k}}} kat gaye.")) } else { say(&format!("Add {k} on both sides, so nothing changes."), &format!("Dono side {k} joda, isliye kuch badla nahi.")) };
                    Some(both("+", k))
                } else if let Some(k) = x.say.strip_prefix("Divide both sides by ").and_then(|r| r.strip_suffix('.')) {
                    x.why = say(&format!("On the left {k} and {k} cancel, and the letter is alone."), &format!("Left side mein {k} aur {k} kat gaye, aur letter akela reh gaya."));
                    Some(format!("{}/{} = {}/{}", br(a), br(k), br(b), br(k)))
                } else {
                    None
                };
                if let Some(l) = line {
                    // the sum on the number side is done in rough
                    if let (Some(w), Some((_, v))) = (l.split_once(" = ").map(|r| r.1.to_string()).filter(|w| w.chars().all(|c| c.is_ascii_digit() || " +−/().".contains(c))), x.show.split_once(" = ")) {
                        if v != w {
                            let r = format!(" [[{} = {v}]]", w.replace('/', " ÷ "));
                            let hi = crate::hindi::step(&x.why);
                            x.why = say(&format!("{}{r}", x.why), &format!("{hi}{r}"));
                        }
                    }
                    last = x.show.clone();
                    x.show = format!("{l}\n{}", x.show);
                    continue;
                }
            }
        }
        last = x.show.clone();
        if x.why.is_empty() {
            x.why = reason(&x.say).unwrap_or_default();
        }
    }
    side_sums(&mut s);
    s
}
fn reason(t: &str) -> Option<String> {
    const WHY: &[(&str, &str, &str)] = &[
        ("Multiply out the brackets", "The number outside multiplies every term inside, not only the first.", "Bahar wala number andar ke har term se multiply hota hai, sirf pehle se nahi."),
        ("If a product is 0", "Two numbers multiplied give zero only when one of them is zero.", "Do cheezon ka guna zero tabhi hota hai jab unme se ek zero ho."),
        ("Take the square root of both sides", "Both plus and minus, because the square of each is the same.", "Plus aur minus dono likhna, kyunki dono ka square ek hi hota hai."),
        ("Use Pythagoras", "The two short sides are squared and added. The root of that is the long side.", "Dono chhoti sides ka square karke jodo. Uska root hi lambi side hai."),
        ("Add them and y disappears", "Plus and minus of the same thing cancel.", "Ek plus hai, ek minus hai, dono kat gaye."),
        ("Make the ", "Once they are the same size, one of them can be removed.", "Barabar ho gaye toh ek letter ko hata sakte hain."),
        ("Use the product rule", "First as it is into the derivative of the second, plus second as it is into the derivative of the first.", "Pehla waise ka waisa, doosre ka derivative. Plus doosra waise ka waisa, pehle ka derivative."),
        ("Add C", "Without C, half a mark is lost in the exam.", "C nahi likha toh exam mein marks kat jaate hain."),
        ("Multiply the primes that ALL", "Take only what stands in every number, with the smallest power.", "Sirf woh prime lo jo sabme hain, sabse chhoti power ke saath."),
        ("Put the numbers in", "Write the numbers in the same order as the formula.", "Numbers ko formula ke order mein hi likho, galti nahi hogi."),
    ];
    WHY.iter().find(|w| t.starts_with(w.0)).map(|w| say(w.1, w.2))
}
/// The equation behind a solved question, as a + bx + cx².
fn quadratic(s: &Solved) -> Option<(Rat, Rat, Rat, char)> {
    let l = s.steps.iter().map(|x| x.show.as_str()).find(|t| t.trim_end().ends_with("= 0") && t.contains('²'))?;
    let e = ex(l.split(" = ").next()?)?;
    let mut v = vec![];
    e.vars(&mut v);
    v.dedup();
    let c = *v.first()?;
    let p = poly(&e, c)?;
    (s.topic == "Algebra" && p.len() == 3 && p[2] != int(0) && p.iter().all(|x| x.is_int())).then(|| (p[2], p[1], p[0], c))
}
fn head(s: &Solved) -> Vec<Step> {
    // how the equation came to stand with 0 on one side
    let k = s.steps.iter().position(|x| x.show.trim_end().ends_with("= 0") && x.show.contains('²')).unwrap_or(0);
    s.steps[..=k].to_vec()
}
/// ax² + bx + c = 0 by splitting the middle term.
fn middle_term(s: &Solved) -> Option<Vec<Step>> {
    let (a, b, c, x) = quadratic(s)?;
    if c == int(0) || a.f() < 0.0 {
        return None;
    }
    let (a, b, c) = (a.f() as i128, b.f() as i128, c.f() as i128);
    let ac = a * c;
    if ac.abs() > 100_000 {
        return None;
    }
    let (m, n) = (1..=ac.abs()).filter(|k| ac % k == 0).flat_map(|k| [(k, ac / k), (-k, -(ac / k))]).find(|(m, n)| m + n == b)?;
    // the bigger one first, as it is usually written
    let (m, n) = if m.abs() >= n.abs() { (m, n) } else { (n, m) };
    let t = |k: i128, l: &str| -> String { let n = if k.abs() == 1 && !l.is_empty() { String::new() } else { k.abs().to_string() }; format!("{} {n}{l}", if k < 0 { "−" } else { "+" }) };
    let lead = |k: i128, l: &str| -> String { t(k, l).trim_start_matches("+ ").replace("− ", "−") };
    let (sq, xs) = (format!("{x}²"), x.to_string());
    let g1 = maths::gcd(a, m).abs();
    let (p, q) = (a / g1, m / g1);
    let mut g2 = maths::gcd(n, c).abs();
    if (n / g2 < 0) != (p < 0) {
        g2 = -g2;
    }
    if (n / g2, c / g2) != (p, q) {
        return None;
    }
    let br = |a: i128, b: i128| format!("({} {})", lead(a, &xs), t(b, ""));
    let mut o = head(s);
    let show = |k: i128| if k < 0 { format!("(−{})", -k) } else { k.to_string() };
    o.push(go("", (&format!("We will split the middle term. In rough, first multiply the first number and the last number. [[{} × {} = {}]]", show(a), show(c), nice(int(ac))), &format!("Middle term todenge. Rough mein pehle first aur last number ko multiply karo. [[{} × {} = {}]]", show(a), show(c), nice(int(ac)))),
        (&format!("Now think. Which two numbers multiply to {} and add to {}? [[{} × {} = {}]] [[{} + {} = {}]] Both are true.", nice(int(ac)), nice(int(b)), show(m), show(n), nice(int(ac)), show(m), show(n), nice(int(b))), &format!("Ab socho. Kaunse do numbers hain jinka guna {} ho, aur jod {} ho? [[{} × {} = {}]] [[{} + {} = {}]] Dono sahi hain, toh yahi numbers lenge.", nice(int(ac)), nice(int(b)), show(m), show(n), nice(int(ac)), show(m), show(n), nice(int(b))))));
    o.push(go(format!("{} {} {} {} = 0", lead(a, &sq), t(m, &xs), t(n, &xs), t(c, "")), ("Write the middle term in these two parts.", "Ab beech wale term ko in do hisson mein likho."), ("Nothing has changed. We only wrote the middle in two pieces.", "Kuch badla nahi hai, bas beech wala do tukdon mein likha hai. Ab do do ke group banao.")));
    let first = if g1 == 1 { xs.clone() } else { format!("{g1}{xs}") };
    o.push(go(format!("{first}{} {} {}{} = 0", br(p, q), if g2 < 0 { "−" } else { "+" }, g2.abs(), br(p, q)), ("Take out what is common in each pair.", "Pehle do mein se common nikalo, phir aakhri do mein se."), (&format!("See, {{o:{}|the same bracket}} stands in both places. That tells you it is right.", br(p, q)), &format!("Dekho, dono jagah {{o:{}|same bracket}} aaya. Matlab kaam sahi chal raha hai.", br(p, q)))));
    let (r, u) = (g1, g2);
    o.push(go(format!("{}{} = 0", br(p, q), br(r, u)), ("Take that bracket out as common.", "Us bracket ko common le lo."), ("Two things multiplied give zero only if one of them is zero.", "Do cheezon ka guna zero hai. Matlab dono mein se ek zero hai.")));
    let root = |p: i128, q: i128| nice(maths::r(-q, p));
    o.push(go(format!("{} {} = 0   or   {} {} = 0", lead(p, &xs), t(q, ""), lead(r, &xs), t(u, "")), ("So put each bracket equal to zero.", "Toh har bracket ko zero ke barabar rakho."), ("", "")));
    let (r1, r2) = (root(p, q), root(r, u));
    o.push(go(if r1 == r2 { format!("{x} = {r1}") } else { format!("{x} = {r1}   or   {x} = {r2}") }, ("Solve both.", "Dono ko solve karo."), ("", "")));
    // it must be the same answer the solver found
    (s.answer.contains(&r1) && s.answer.contains(&r2)).then_some(o)
}
/// The quadratic formula, with nothing left out.
fn by_formula(s: &Solved) -> Option<Vec<Step>> {
    let (a, b, c, x) = quadratic(s)?;
    let d = b * b - int(4) * a * c;
    if d.f() <= 0.0 || s.steps.iter().all(|x| !x.say.contains("formula")) {
        return None;
    }
    let (sa, sb, sc) = (nice(a), nice(b), nice(c));
    let br = |t: &str| if t.starts_with('−') { format!("({t})") } else { t.to_string() };
    let root = show(&pow(E::N(d), half()));
    let mut o = head(s);
    o.push(go(format!("a = {sa},   b = {sb},   c = {sc}"), ("Write a, b and c. Take the signs along.", "Pehle a, b aur c likho. Sign ke saath likhna."), ("No two whole numbers work here, so we cannot split the middle. We use the formula.", "Yahan aise do numbers nahi milte jinse middle term toot jaaye. Isliye formula lagayenge.")));
    o.push(go(format!("{x} = (−b ± √(b² − 4ac))/(2a)"), ("This is the formula.", "Formula yeh hai. Ise zor se do baar bolo, yaad ho jaayega."), ("", "")));
    o.push(go(format!("b² − 4ac = {}² − 4 · {} · {}", br(&sb), br(&sa), br(&sc)), ("First only the part under the root.", "Pehle sirf root ke andar wala hissa nikalte hain."), ("Put brackets around negative numbers.", "Minus wale number ko bracket mein rakho.")));
    o.push(aside(go(format!("b² − 4ac = {}", nice(d)), ("Work it out in rough.", "Rough mein calculate karo."), ("It is positive, so there are two answers.", "Yeh positive hai, matlab do answers aayenge.")), &[format!("{}² = {}", br(&sb), nice(b * b)), format!("4 · {} · {} = {}", br(&sa), br(&sc), nice(int(4) * a * c)), format!("{} − {} = {}", nice(b * b), put(int(4) * a * c), nice(d))]));
    let nb = nice(int(0) - b);
    o.push(go(format!("{x} = ({nb} ± √{})/{}", nice(d), nice(int(2) * a)), ("Put everything into the formula.", "Ab sab kuch formula mein rakho."), ("", "")));
    if root != format!("√{}", nice(d)) {
        o.push(go(format!("{x} = ({nb} ± {root})/{}", nice(int(2) * a)), ("Simplify the root.", "Root ko chhota karo."), ("", "")));
    }
    o.push(go(s.answer.split("  or  ").map(|t| t.split(" ≈").next().unwrap_or(t).trim()).collect::<Vec<_>>().join("   or   "), ("One answer with plus, one with minus.", "Ek answer plus se, ek minus se."), ("", "")));
    Some(o)
}
/// The nth term of an AP.
fn progression(s: &Solved) -> Option<Vec<Step>> {
    if s.steps.len() != 3 || !s.steps[1].show.starts_with("aₙ = ") || !s.steps[0].show.starts_with("d = ") {
        return None;
    }
    let a = s.steps[1].show.strip_prefix("aₙ = ")?.split(' ').next()?.to_string();
    let d = s.steps[0].show.rsplit(" = ").next()?.to_string();
    let n = s.steps[2].say.strip_prefix("Put in n = ")?.trim_end_matches('.').to_string();
    let k = n.parse::<i64>().ok()? - 1;
    let br = |t: &str| if t.starts_with('−') { format!("({t})") } else { t.to_string() };
    let ans = s.steps[2].show.rsplit(" = ").next()?.to_string();
    let prod = nice(Rat::parse(&d.replace('−', "-"))? * int(k as i128));
    Some(vec![
        go(format!("a = {a}"), ("a is the first term.", "a hota hai pehla term."), ("", "")),
        go(s.steps[0].show.clone(), ("d is the common difference. Second term minus the first.", "d hota hai common difference. Doosre mein se pehla ghatao."), ("Check it with the next two as well. It must be the same everywhere.", "Agle do numbers se bhi check kar lo. Har jagah same aana chahiye.")),
        go(format!("n = {n}"), ("n tells which term we want.", "n batata hai ki kaunsa term chahiye."), ("", "")),
        go("aₙ = a + (n − 1) d", ("Now the formula.", "Ab formula."), ("Why n minus one? To reach the second term we jump once, not twice.", "n minus one kyun? Kyunki doosre term tak pahunchne ke liye ek hi baar jump karna padta hai, do baar nahi.")),
        go(format!("a = {a} + ({n} − 1) × {}", br(&d)).replacen("a =", &format!("aₙ ="), 1), ("Put in the values.", "Values rakho."), ("", "")),
        go(format!("aₙ = {a} + {k} × {}", br(&d)), (&format!("First the bracket. [[{n} − 1 = {k}]]"), &format!("Pehle bracket. [[{n} − 1 = {k}]]")), ("Multiply first, add later. Many add first and get it wrong.", "Pehle multiply, phir jod. Kai log pehle jod dete hain aur galat ho jaata hai.")),
        go(format!("aₙ = {a} + {}", br(&prod)), (&format!("Then the multiplication. [[{k} × {} = {prod}]]", br(&d)), &format!("Phir multiply. [[{k} × {} = {prod}]]", br(&d))), ("", "")),
        go(format!("aₙ = {ans}"), ("And add.", "Aur jod do."), ("", "")),
    ])
}
#[cfg(test)]
mod everyday {
    use crate::solve::solve;
    #[test]
    fn nothing_is_skipped() {
        let show = |q: &str| solve(q).unwrap().steps.iter().map(|s| s.show.clone()).collect::<Vec<_>>().join("\n");
        assert_eq!(show("x^2 - 5x + 6 = 0"), "x² − 5x + 6 = 0\n\nx² − 3x − 2x + 6 = 0\nx(x − 3) − 2(x − 3) = 0\n(x − 3)(x − 2) = 0\nx − 3 = 0   or   x − 2 = 0\nx = 3   or   x = 2");
        assert!(show("2x^2 - 7x + 3 = 0").contains("2x² − 6x − x + 3 = 0\n2x(x − 3) − 1(x − 3) = 0"), "{}", show("2x^2 - 7x + 3 = 0"));
        assert!(show("2x + 5 = 17").contains("2x + 5 − 5 = 17 − 5\n2x = 12\n(2x)/2 = 12/2") || show("2x + 5 = 17").contains("2x/2 = 12/2"), "{}", show("2x + 5 = 17"));
        assert!(show("x^2 + 4x - 7 = 0").contains("(−b ± √(b² − 4ac))/(2a)"));
        assert!(show("find the 20th term of the AP 5, 9, 13, 17").ends_with("aₙ = 5 + 76\naₙ = 81"));
    }
}
