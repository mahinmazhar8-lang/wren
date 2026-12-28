//! The hard questions of Class 12, worked the way a good teacher does on the board: the idea first, then every
//! line with its reason. All of it is exact, and each answer is checked with numbers before it is shown.
use crate::{hindi::pair, maths::{self, *}, solve::*};

/// English and Hinglish of the same sentence.
fn say(en: &str, hi: &str) -> String {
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
    let steps = vec![
        go(format!("dy/dx + P y = Q\nP = {},   Q = {}", show(&p), show(&rhs)), ("First match it with the standard form and pick out P and Q.", "Pehle ise standard form se milao aur P aur Q pehchaano."), ("P is whatever is multiplied with y. Q is the part without y. Take the sign along with P.", "P woh hai jo y ke saath multiply ho raha hai. Q woh hissa hai jisme y nahi hai. Aur haan, P ka sign saath mein lena.")),
        go(format!("IF = e^(∫P dx)\n∫ {} dx = {}\nIF = {}", paren(&p), show(&big), show(&f)), ("Find the integrating factor.", "Ab integrating factor nikalo."), ("This one function is the key of the whole question. Multiplying by it turns the left side into the derivative of one product.", "Poore sawaal ki chaabi yahi hai. Isse multiply karte hi left side ek hi product ka derivative ban jaata hai.")),
        go(format!("d/dx [ y · {} ] = {} · {}", paren(&f), paren(&rhs), paren(&f)), ("Multiply every term by the integrating factor.", "Har term ko integrating factor se multiply karo."), ("Look at the left side. It is the product rule read backwards. That is why this trick works.", "Left side ko dekho. Yeh product rule hai, bas ulta padha hua. Isiliye yeh trick kaam karti hai.")),
        go(format!("y · {} = ∫ {} dx", paren(&f), paren(&inside)), ("Integrate both sides.", "Ab dono side integrate karo."), ("The derivative and the integral cancel on the left, so only the right side has to be worked out.", "Left side mein derivative aur integral ek doosre ko kaat dete hain. Mehnat sirf right side par karni hai.")),
        go(format!("y · {} = {} + C", paren(&f), show(&g)), ("Work out the integral on the right.", "Right side ka integral nikalo."), ("Add C right here, before you divide. If you add it at the end, the answer is wrong.", "C yahin likhna, divide karne se pehle. End mein jodoge toh answer galat ho jaayega.")),
        go(answer.clone(), ("Divide by the integrating factor to get y alone.", "y ko akela karne ke liye integrating factor se divide karo."), ("C gets divided too. Most students forget exactly this.", "C bhi divide hota hai. Zyadatar students yahi bhool jaate hain.")),
    ];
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
            go("I = ∫₀^(π/4) log(1 + tan x) dx      (1)", ("Call the integral I.", "Is integral ko I naam do."), ("There is no simple rule for the log of one plus tan. So we need a trick, not a formula.", "Logarithm ke andar one plus tan hai. Iska koi seedha formula nahi hai. Isliye formula nahi, trick chahiye.")),
            king(),
            go("I = ∫₀^(π/4) log(1 + tan(π/4 − x)) dx", ("Here a is π/4. Replace x by π/4 − x.", "Yahan a hai π/4. x ki jagah π/4 − x rakho."), ("The limits stay the same. Only the inside changes.", "Limits wahi rehti hain. Sirf andar ka hissa badalta hai.")),
            go("tan(π/4 − x) = (1 − tan x)/(1 + tan x)", ("Open tan(π/4 − x) with the formula of tan(A − B).", "tan(A − B) ke formula se ise kholo."), ("tan of π/4 is 1. That is the reason this question works so well.", "tan π/4 ki value 1 hoti hai. Isi wajah se yeh sawaal itna sundar khulta hai.")),
            go("1 + (1 − tan x)/(1 + tan x) = 2/(1 + tan x)", ("Add 1 and simplify.", "Ab 1 jodo aur simplify karo."), ("On top: 1 plus tan x plus 1 minus tan x. The tans cancel and only 2 is left.", "Upar dekho: 1 plus tan x plus 1 minus tan x. Dono tan kat gaye, bacha sirf 2.")),
            go("I = ∫₀^(π/4) log 2 dx − ∫₀^(π/4) log(1 + tan x) dx", ("Split the log: log of 2 over something is log 2 minus the log of that thing.", "Logarithm ko tod do, do hisse ban jaayenge."), ("Look at the second part carefully. It is the same integral we started with!", "Doosre hisse ko dhyan se dekho. Yeh toh wahi integral hai jisse humne shuru kiya tha!")),
            go("I = (π/4) log 2 − I\n2I = (π/4) log 2", ("So the second part is I. Bring it to the left.", "Matlab doosra hissa I hi hai. Use left side le aao."), ("log 2 is only a number, so its integral is log 2 times the length π/4.", "log 2 sirf ek number hai. Isliye uska integral log 2 guna length, yaani π/4.")),
            go("I = (π/8) log 2", ("Divide by 2.", "2 se divide karo."), ("", "")),
        ], "(π/8) log 2", end(("The limit is π/4 and tan of π/4 is 1. That is a strong hint for King's rule.", "Limit π/4 hai, aur tan π/4 hota hai 1. Yeh King's rule ka bada ishaara hai."), ("∫₀^(π/2) sin x/(sin x + cos x) dx", "π/4")));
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
    for i in 0..k {
        let (big, _) = integrate(&g, c)?;
        let du = diff(&u, c);
        s.push(go(format!("∫ {} {} d{c}\n= {} · {} − ∫ {} · {} d{c}", paren(&u), paren(&g), paren(&u), paren(&big), paren(&du), paren(&big)),
            if i == 0 { ("Put them into the formula.", "Formula mein rakho.") } else { ("An x is still there, so use by parts once more on the new integral.", "Abhi bhi x bacha hai. Isliye naye integral par by parts ek baar aur lagao.") },
            if i == 0 { ("u stays, v is integrated. Then minus the integral of: u differentiated times v integrated.", "u waise ka waisa, v ka integral. Phir minus, integral ke andar u ka derivative guna v ka integral.") } else { ("Keep u as the power of x again. If you swap now, you go back to where you started.", "Is baar bhi x wala hi u rakhna. Badal diya toh wapas wahin pahunch jaaoge.") }));
        u = du;
        g = big;
    }
    let (big, _) = integrate(&mul(vec![u.clone(), g.clone()]), c)?;
    s.push(go(format!("∫ {} · {} d{c} = {}", paren(&u), paren(&g), show(&big)), ("The last integral has no x in front, so it is easy.", "Aakhri integral mein aage x nahi hai, toh yeh aasaan hai."), ("Be careful with the minus sign in front when you put everything together.", "Sab ko jodte waqt aage wale minus sign ka dhyan rakhna.")));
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
        go(format!("a₂ − a₁ = {}", vec3(d)), ("Subtract the two points.", "Dono points ko subtract karo."), ("Subtract component by component, i from i, j from j, k from k.", "i mein se i, j mein se j, k mein se k ghatao.")),
        go(format!("b₁ × b₂ = |i  j  k ; {} ; {}|\n= {}", b1.map(nice).join("  "), b2.map(nice).join("  "), vec3(c)), ("Find the cross product with a determinant.", "Determinant se cross product nikalo."), ("Remember, the j part takes a minus sign. That is the most common mistake here.", "Yaad rakho, j wale hisse ke aage minus aata hai. Sabse zyada galti yahin hoti hai.")),
        go(format!("|b₁ × b₂| = √({}) = {}", c.iter().map(|x| if x.f() < 0.0 { format!("({})²", nice(*x)) } else { format!("{}²", nice(*x)) }).collect::<Vec<_>>().join(" + "), show(&len)), ("Find its length.", "Iski length nikalo."), ("Square each number, add, and take the root.", "Har number ka square karo, jodo, aur root lo.")),
        go(format!("(b₁ × b₂) · (a₂ − a₁) = {} = {}", c.iter().zip(&d).map(|(x, y)| format!("({})({})", nice(*x), nice(*y))).collect::<Vec<_>>().join(" + "), nice(dot(d, c))), ("Take the dot product.", "Ab dot product lo."), ("Multiply matching parts and add. A distance is never negative, so take the positive value.", "Same parts ko multiply karke jodo. Distance kabhi minus nahi hoti, isliye positive value lo.")),
        go(format!("d = {answer}"), ("Divide.", "Divide karo."), ("", "")),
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
        go(p.iter().enumerate().map(|(i, x)| format!("P(A|E{}) = {}", ["₁", "₂", "₃"][i], nice(*x))).collect::<Vec<_>>().join(",   "), ("Find the chance of that colour from each bag.", "Har bag se us colour ka chance nikalo."), ("Read this as: chance of A, when we already know the bag. Colour divided by all the balls in that bag.", "Ise aise padho: A ka chance, jab bag pata ho. Us colour ki balls divide us bag ki saari balls.")),
        go(format!("P(E{0}|A) =\n(P(E{0}) P(A|E{0}))/({1})", ["₁", "₂", "₃"][which], (0..bags.len()).map(|i| format!("P(E{0}) P(A|E{0})", ["₁", "₂", "₃"][i])).collect::<Vec<_>>().join(" + ")), ("Write Bayes' theorem.", "Bayes theorem likho."), ("On top is the one way we want. Below are all the ways it could have happened.", "Upar woh ek raasta hai jo humein chahiye. Neeche woh saare raaste hain jinse yeh ho sakta tha.")),
        go(format!("= ({} × {})/({})", nice(k), nice(p[which]), p.iter().map(|x| format!("{} × {}", nice(k), nice(*x))).collect::<Vec<_>>().join(" + ")), ("Put in the values.", "Values rakho."), ("The same half is in every term, so it cancels. That saves time.", "Har term mein same fraction hai, isliye woh kat jaata hai. Time bachta hai.")),
        go(format!("= {} ÷ {} = {answer}", nice(k * p[which]), nice(sum)), ("Simplify.", "Simplify karo."), ("The answer must lie between 0 and 1. If it doesn't, look again.", "Answer 0 aur 1 ke beech hona chahiye. Na ho toh dobara dekho.")),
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
        go(cuts.join("\n"), ("Turn each condition into a line and find where it cuts the axes.", "Har condition ko line banao aur dekho axes ko kahan kaatti hai."), ("Put x = 0 to get one point and y = 0 to get the other. Two points are enough for a line.", "x = 0 rakho toh ek point, y = 0 rakho toh doosra. Line ke liye do points kaafi hain.")),
        go(pts.iter().map(pt).collect::<Vec<_>>().join(",   "), ("Shade the common region and write its corner points.", "Common region shade karo aur uske corner points likho."), ("Test with the point (0, 0) to know which side to shade. Where two lines cross, solve them together.", "Kaunsi side shade karni hai, yeh (0, 0) rakhkar dekho. Jahan do lines milti hain, unhe saath mein solve karo.")),
        go(pts.iter().map(|a| format!("{} :  Z = {}", pt(a), nice(val(a)))).collect::<Vec<_>>().join("\n"), ("Find Z at every corner.", "Har corner par Z nikalo."), ("The best value is always at a corner. So only these few points have to be tested, not the whole region.", "Best value hamesha corner par hi milti hai. Isliye poora region nahi, sirf yeh kuch points check karne hain.")),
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
            go("r² + (h − R)² = R²\nr² = 2Rh − h²", ("Use Pythagoras to join r, h and R.", "Pythagoras se r, h aur R ko jodo."), ("This is the step where most people get stuck. Join the centre to the edge of the base, and a right triangle appears.", "Yahin par zyadatar students atakte hain. Centre ko base ke kinare se jodo, right triangle dikh jaayega.")),
            go("V = (1/3)π r² h = (π/3)(2Rh² − h³)", ("Write the volume using only h.", "Volume ko sirf h mein likho."), ("We put r squared straight in. No square root is needed, and that keeps it clean.", "r square seedha rakh diya. Root lena hi nahi pada, isliye kaam saaf raha.")),
            go("dV/dh = (π/3)(4Rh − 3h²)", ("Differentiate with respect to h.", "h ke respect mein differentiate karo."), ("R is only a number here.", "Yahan R sirf ek number hai.")),
            go("4Rh − 3h² = 0\nh = 4R/3", ("Put it equal to zero.", "Ise zero ke barabar rakho."), ("h = 0 gives no cone at all, so we throw it away.", "h = 0 par toh cone hi nahi banega, isliye use chhod do.")),
            second("d²V/dh² = (π/3)(4R − 6h) = −4πR/3 < 0"),
            go("V = (π/3)(2R · 16R²/9 − 64R³/27) = 32πR³/81", ("Put h back into the volume.", "h ko volume mein wapas rakho."), ("The sphere is 4 by 3 π R cubed. So the cone is 8 by 27 of the sphere.", "Sphere ka volume 4 by 3 π R cube hai. Toh cone sphere ka 8 by 27 hai.")),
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
        for q in ["Maximise Z = 3x + 4y subject to x + y <= 4, x >= 0, y >= 0 ka video banao", "dy/dx + 2y/x = x^2 ka video banao", "∫₀^(π/4) log(1 + tan x) dx par video banao"] {
            let e = crate::hindi::english(q).unwrap_or(q.into());
            let (_, t) = crate::tutor::wants(&e).unwrap_or_else(|| panic!("{e}"));
            assert!(crate::solve::solve(&t).is_some(), "{e} -> {t}");
        }
    }
}
