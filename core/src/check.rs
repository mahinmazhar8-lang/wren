//! Checks a student's working line by line with exact maths. It names the first line that doesn't follow
//! from the one before, and says nothing when it can't be sure.
use crate::{maths::{num, read, E}, solve};

#[derive(Debug, PartialEq)]
pub enum Wrong {
    /// The two sides are different numbers.
    Unequal(String, String),
    /// The line before was 0 = 0: something was cancelled that is zero.
    ZeroDivide,
    /// The answer changed from the line before.
    Changed(String, String),
    /// One of the answers got lost.
    Lost(String),
}
#[derive(Debug, PartialEq)]
pub enum Verdict {
    Right { lines: usize },
    Wrong { line: String, before: Option<String>, why: Wrong },
}

/// A written line without its arrows, numbers and words.
pub(crate) fn bare(l: &str) -> String {
    let mut s = l.trim().to_string();
    for w in ["=>", "⇒", "∴", "->", "→", "⟹", "\\"] {
        s = s.replace(w, " ");
    }
    let low = s.to_lowercase();
    for w in ["therefore", "hence", "so,", "so ", "solve", "solution", "given", "then", "step", "sin :", "(i)", "(ii)", "q.", "q)", "thus", "ans", "answer"] {
        if low.trim_start().starts_with(w) {
            let k = low.len() - low.trim_start().len() + w.len();
            s = s.get(k..).unwrap_or("").trim_start_matches([':', '.', '-', ' ']).to_string();
            break;
        }
    }
    for w in ["(proved)", "(proof)", "proved", "[proved]", "✓", "✗"] {
        s = s.replace(w, " ");
    }
    // "2) 3x = 6", but "2(x + 1) = 6" and "2 + 2 = 5" keep their number
    let t = s.trim();
    let d = t.trim_start_matches(|c: char| c.is_ascii_digit());
    let s = if d.len() < t.len() && (d.starts_with(") ") || d.starts_with(". ")) { d[2..].to_string() } else { t.to_string() };
    // letters used as a multiplication sign or words left over make it unreadable, which is fine
    s.trim().trim_end_matches(['.', ',', ';']).trim().to_string()
}
fn expr(s: &str) -> Option<E> {
    let s = s.trim();
    if s.is_empty() || s.split(|c: char| !c.is_alphabetic()).any(|w| w.len() > 1 && !["sin", "cos", "tan", "log", "ln", "sqrt"].contains(&w)) {
        return None;
    }
    std::panic::catch_unwind(|| read(s).map(|t| t.e())).ok().flatten()
}
/// Is something divided by a bracket or number that is zero, as in 5(2 − 2)/(2 − 2)?
fn zero_below(l: &str) -> bool {
    l.char_indices().filter(|(_, c)| "/÷".contains(*c)).any(|(i, c)| {
        let r = l[i + c.len_utf8()..].trim_start();
        let mut depth = 0;
        let end = r.char_indices().find(|(k, c)| {
            depth += (*c == '(') as i32 - (*c == ')') as i32;
            depth == 0 && (*c == ')' || *k > 0 && !c.is_ascii_digit() && !r.starts_with('(')) || depth < 0
        }).map_or(r.len(), |(k, c)| if c == ')' && r.starts_with('(') { k + 1 } else { k });
        r.get(..end).and_then(expr).is_some_and(|e| vars(&e).is_empty() && e.f().abs() < 1e-12)
    })
}
fn vars(e: &E) -> Vec<char> {
    let mut v = vec![];
    e.vars(&mut v);
    v.sort();
    v.dedup();
    v
}
fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * (1.0 + a.abs().max(b.abs()))
}
/// The numbers that make a line true: "x² = 9", "x = 3 or x = −3".
fn answers(l: &str) -> Option<Vec<f64>> {
    let mut o: Vec<f64> = vec![];
    for p in l.replace(" and ", " or ").split(" or ").flat_map(|p| p.split(", ")) {
        for x in solve::roots(p)? {
            if !o.iter().any(|y| close(x, *y)) {
                o.push(x);
            }
        }
    }
    o.sort_by(f64::total_cmp);
    (!o.is_empty()).then_some(o)
}

pub fn check(text: &str) -> Option<Verdict> {
    let lines: Vec<String> = text.lines().map(bare).filter(|l| l.contains('=')).collect();
    let mut seen = 0;
    // sums with numbers only
    let mut last: Option<(String, Vec<f64>)> = None;
    // equations with a letter
    let mut eq: Option<(String, Vec<f64>)> = None;
    // the left side of "… = … = …" written over several lines
    let mut chain: Option<(String, f64, Option<char>)> = None;
    // answers given one at a time
    let mut found: Vec<f64> = vec![];
    let mut part = String::new();
    for (i, l) in lines.iter().enumerate() {
        let whole = if l.starts_with('=') { l.trim_start_matches('=').trim() } else { l.as_str() };
        if zero_below(l) {
            return Some(Verdict::Wrong { line: l.clone(), before: last.map(|p| p.0), why: Wrong::ZeroDivide });
        }
        // "x = 2 or x = 3"
        let first = whole.split(" or ").flat_map(|p| p.split(" and ")).flat_map(|p| p.split(", ")).next().unwrap_or(whole);
        let parts: Vec<E> = first.split('=').map(expr).collect::<Option<_>>()?;
        let v: Vec<char> = { let mut v: Vec<char> = parts.iter().flat_map(vars).collect(); v.sort(); v.dedup(); v };
        if l.starts_with('=') || chain.is_some() && parts.len() == 1 {
            // the next step of simplifying one expression
            let (prev, val, c) = chain.clone()?;
            for p in &parts {
                let x = match c { Some(c) => p.at(c, 1.7), None => p.f() };
                if !x.is_finite() || !val.is_finite() {
                    return None;
                }
                if !close(x, val) {
                    let (a, b) = if c.is_some() { (String::new(), String::new()) } else { (num(val), num(x)) };
                    return Some(Verdict::Wrong { line: l.clone(), before: Some(prev), why: if c.is_some() { Wrong::Changed(a, b) } else { Wrong::Unequal(a, b) } });
                }
            }
            seen += 1;
            chain = Some((l.clone(), val, c));
            continue;
        }
        if parts.len() < 2 {
            continue;
        }
        if v.is_empty() {
            let x: Vec<f64> = parts.iter().map(|p| p.f()).collect();
            if x.iter().any(|x| !x.is_finite()) {
                return None;
            }
            // what is to be proved comes first, maybe twice, and is not a step yet
            let plain = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
            let claim = lines.len() > i + 2 && lines[..i].iter().all(|p| plain(p) == plain(l));
            if let Some(w) = x.windows(2).find(|w| !close(w[0], w[1])).filter(|_| !claim) {
                let zero = last.as_ref().is_some_and(|p| p.1.iter().all(|x| x.abs() < 1e-9));
                return Some(Verdict::Wrong { line: l.clone(), before: last.map(|p| p.0), why: if zero { Wrong::ZeroDivide } else { Wrong::Unequal(num(w[0]), num(w[1])) } });
            }
            seen += 1;
            if !claim || close(x[0], x[1]) {
                last = Some((l.clone(), x.clone()));
            }
            chain = Some((l.clone(), x[x.len() - 1], None));
            continue;
        }
        if v.len() > 1 {
            return None;
        }
        // "2x + 3x = 5x" is true for every x: that is simplifying, not solving
        let same = [0.7, 1.9, -2.3].iter().all(|x| parts.windows(2).all(|w| close(w[0].at(v[0], *x), w[1].at(v[0], *x))));
        if same {
            seen += 1;
            chain = Some((l.clone(), parts[parts.len() - 1].at(v[0], 1.7), Some(v[0])));
            continue;
        }
        chain = None;
        let a = answers(whole)?;
        if let Some((p, b)) = &eq {
            let list = |v: &[f64]| v.iter().map(|x| num(*x)).collect::<Vec<_>>().join(", ");
            if a.iter().any(|x| !b.iter().any(|y| close(*x, *y))) {
                return Some(Verdict::Wrong { line: l.clone(), before: Some(p.clone()), why: Wrong::Changed(list(b), list(&a)) });
            }
            if a.len() < b.len() {
                // "x = 2", and maybe "x = 3" on the next line
                found.extend(a);
                part = l.clone();
                seen += 1;
                continue;
            }
        }
        found.clear();
        seen += 1;
        eq = Some((l.clone(), a));
    }
    if let Some((p, b)) = eq.filter(|_| !found.is_empty()) {
        let gone: Vec<String> = b.iter().filter(|x| !found.iter().any(|y| close(**x, *y))).map(|x| num(*x)).collect();
        if !gone.is_empty() {
            return Some(Verdict::Wrong { line: part, before: Some(p), why: Wrong::Lost(gone.join(", ")) });
        }
    }
    (seen > 1).then_some(Verdict::Right { lines: seen })
}

/// The verdict in words.
pub fn words(v: &Verdict, hi: bool) -> String {
    match v {
        Verdict::Right { lines } => if hi { format!("**Shabaash, sab sahi hai!** Maine {lines} steps ek ek karke check kiye. Har step pehle wale se sahi nikalta hai.") } else { format!("**Well done, it is all correct!** I checked {lines} steps one by one, and each follows from the one before.") },
        Verdict::Wrong { line, before, why } => {
            let mut o = if hi { format!("**Pehli galti yahan hai:**\n\n`{line}`\n\n") } else { format!("**The first mistake is here:**\n\n`{line}`\n\n") };
            if let Some(b) = before {
                o += &if hi { format!("Isse pehle ki line `{b}` tak theek tha. ") } else { format!("Up to the line before, `{b}`, it was fine. ") };
            }
            o += &match (why, hi) {
                (Wrong::ZeroDivide, true) => "Us line mein dono side 0 hain. Yahan dono side ko **0 se divide** kar diya gaya, aur 0 se divide karna maths mein allowed nahi hai. Isiliye galat baat sach lagne lagti hai.".into(),
                (Wrong::ZeroDivide, false) => "Both sides of that line are 0. Here both sides were **divided by 0**, which is never allowed. That is how something false can look true.".into(),
                (Wrong::Unequal(a, b), true) => format!("Left side **{a}** hai aur right side **{b}**. Dono barabar nahi hain."),
                (Wrong::Unequal(a, b), false) => format!("The left side is **{a}** and the right side is **{b}**. They are not equal."),
                (Wrong::Changed(a, _), true) if a.is_empty() => "Yeh pehle wale ke barabar nahi hai.".into(),
                (Wrong::Changed(a, _), false) if a.is_empty() => "It is not equal to what came before.".into(),
                (Wrong::Changed(a, b), true) => format!("Pehle answer **{a}** aata tha, is line se **{b}** aata hai. Dekho: number ya sign doosri side le jaate waqt sahi badla ya nahi?"),
                (Wrong::Changed(a, b), false) => format!("Before it, the answer was **{a}**. This line gives **{b}**. Look at how a number or its sign was moved to the other side."),
                (Wrong::Lost(a), true) => format!("Ek answer chhoot gaya: **{a}** bhi sahi hai. Square root lete waqt plus aur minus dono likho."),
                (Wrong::Lost(a), false) => format!("One answer is missing: **{a}** works too. When you take a square root, write both plus and minus."),
            };
            o += if hi { "\n\nEk baar dekh lo ki upar maine lines sahi padhi hain." } else { "\n\nPlease look above and see that I read your lines correctly." };
            o
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn wrong(t: &str) -> (String, Wrong) {
        match check(t) { Some(Verdict::Wrong { line, why, .. }) => (line, why), x => panic!("{t}: {x:?}") }
    }
    #[test]
    fn finds_the_first_mistake() {
        assert_eq!(wrong("2 + 2 = 5\n2² − 2² = 10 − 10\n(2 + 2)(2 − 2) = 5 × 2 − 5 × 2\n(2 + 2)(2 − 2) = 5(2 − 2)\n2 + 2 = 5 (proved)"), ("2 + 2 = 5".into(), Wrong::ZeroDivide));
        assert_eq!(wrong("sin : 2+2 = 5\n2+2 = 5\n2^2 - 2^2 = 10 - 10\n(2+2)(2-2) = 5×2 - 5×2\n(2+2)(2-2) = 5(2-2)\n2+2 = 5(2-2) / (2-2)\n: 2+2 = 5 (proved)"), ("2+2 = 5(2-2) / (2-2)".into(), Wrong::ZeroDivide));
        assert_eq!(wrong("3x - 7 = 11\n3x = 11 - 7\n3x = 4\nx = 4/3").0, "3x = 11 - 7");
        assert_eq!(wrong("2(x + 3) = 14\n2x + 3 = 14\n2x = 11\nx = 5.5").0, "2x + 3 = 14");
        assert_eq!(wrong("12 + 8 × 2 = 40\n40 − 5 = 35").0, "12 + 8 × 2 = 40");
        assert_eq!(wrong("x² = 49\nx = 7").1, Wrong::Lost("−7".into()));
        assert_eq!(wrong("1/2 + 1/3 = 3/6 + 2/6\n= 5/12").0, "= 5/12");
    }
    #[test]
    fn praises_right_work_and_keeps_quiet_when_unsure() {
        for t in ["3x - 7 = 11\n3x = 11 + 7\n3x = 18\nx = 6", "x² − 5x + 6 = 0\n(x − 2)(x − 3) = 0\nx = 2 or x = 3", "x² − 5x + 6 = 0\n(x − 2)(x − 3) = 0\nx = 2\nx = 3", "25 × 4 = 100\n100 − 1 = 99", "1/2 + 1/3 = 3/6 + 2/6\n= 5/6"] {
            assert!(matches!(check(t), Some(Verdict::Right { .. })), "{t}: {:?}", check(t));
        }
        for t in ["The cell is the unit of life.", "a² + b² = c²\nc = 5", "x = 5"] {
            assert_eq!(check(t), None, "{t}");
        }
    }
}
