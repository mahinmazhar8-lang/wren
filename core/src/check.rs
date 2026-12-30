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

/// A page with several answers: every sum with numbers on both sides of an equals sign is worked out.
#[derive(Debug, PartialEq)]
pub struct Page { pub sums: usize, pub wrong: Vec<(String, String, String)> }
pub fn page(text: &str) -> Option<Page> {
    let mut lines: Vec<String> = vec![];
    for l in text.lines() {
        let mut l = l.replace(['₹', '£', '[', ']', '|'], " ").replace("°C", " ").replace("°", " ").replace("Rs.", " ").replace("Rs", " ").replace("∴", " ").replace("⇒", " ").replace("=>", " ").replace("$", "");
        let low = l.trim_start().to_lowercase();
        // "sol.", "(iv)", "Q1."
        for k in ["solution:", "solution", "sol.", "sol", "ans.", "ans"] {
            if low.starts_with(k) {
                l = l.trim_start()[k.len()..].to_string();
                break;
            }
        }
        let t = l.trim();
        let t = if t.starts_with('(') { t.split_once(')').filter(|x| x.0[1..].chars().all(|c| "ivxabcde".contains(c)) && x.0.len() > 1).map_or(t, |x| x.1.trim()) } else { t };
        let new = t.to_string();
        // "… =" goes on in the next line, and "= …" belongs to the one before
        match lines.last_mut() {
            Some(p) if p.trim_end().ends_with('=') || new.starts_with('=') && !p.trim().is_empty() => { p.push(' '); p.push_str(new.trim_start_matches(|c| c == '=' && p.trim_end().ends_with('='))); }
            _ => lines.push(new),
        }
    }
    let value = |p: &str| -> Option<f64> {
        let p = p.trim().trim_end_matches(['.', ',', ';']);
        (p.chars().any(|c| c.is_ascii_digit()) && !p.chars().any(char::is_alphabetic) || p.chars().all(|c| c.is_ascii_digit() || " x()-−.".contains(c)) && p.contains(" x ")).then(|| expr(&p.replace(" x ", " × "))).flatten().filter(|e| vars(e).is_empty()).map(|e| e.f()).filter(|x| x.is_finite())
    };
    let mut o = Page { sums: 0, wrong: vec![] };
    let mut asked: Option<f64> = None;
    for l in &lines {
        // a sum alone on its line is the question for the next one
        if !l.contains('=') {
            asked = value(l).filter(|_| l.contains(['÷', '×', '+', '/', '-', '−'])).or(if l.trim().is_empty() { asked } else { None });
            continue;
        }
        let parts: Vec<&str> = l.split('=').collect();
        let nums: Vec<(&str, f64)> = parts.iter().filter_map(|p| value(p).map(|v| (p.trim(), v))).collect();
        // "notes of ₹100 = 8" has words before it and says nothing to work out
        let Some((first, v)) = nums.first().copied() else { continue };
        if let Some(q) = asked.take().filter(|_| value(parts[0]).is_some()) {
            if !close(q, v) {
                return None; // another sum than the one that was asked: read wrongly, most likely
            }
        }
        if nums.len() < 2 {
            continue;
        }
        o.sums += 1;
        if nums[1..].iter().any(|x| !close(x.1, v) && (x.1 - v).abs() > 0.006 * v.abs()) {
            o.wrong.push((l.split_whitespace().collect::<Vec<_>>().join(" "), first.to_string(), num(v)));
        }
    }
    (o.sums > 1).then_some(o)
}
/// What the page check found, in words.
pub fn page_words(p: &Page, hi: bool) -> String {
    let n = p.sums;
    if p.wrong.is_empty() {
        return if hi { format!("**Shabaash! Page par jo {n} calculations hain, sab sahi hain.** Maine har ek dobara nikaal kar dekhi.\n\nMaine sirf calculations check ki hain. Sawaal sahi copy hua hai ya nahi, yeh book se mila lo.") }
            else { format!("**Well done! All {n} calculations on this page are right.** I worked each one out again.\n\nI checked only the calculations. Compare the questions with your book to see that they are copied correctly.") };
    }
    let mut o = if hi { format!("**{n} mein se {} calculation galat hai:**\n\n", p.wrong.len()) } else { format!("**{} of the {n} calculations {} wrong:**\n\n", p.wrong.len(), if p.wrong.len() == 1 { "is" } else { "are" }) };
    for (l, a, v) in &p.wrong {
        o += &if hi { format!("- `{l}`  \n  `{a}` ka sahi jawab **{v}** hai.\n") } else { format!("- `{l}`  \n  `{a}` is **{v}**.\n") };
    }
    o.trim_end().into()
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
    fn a_whole_page() {
        let a = "Q3. Aman has 8 notes of ₹100 each, 6 notes of ₹50 each and 4 notes of ₹20 each. What is the total amount Aman has ?\n\nsol. Aman has notes of ₹100 = 8\n∴ 8 × ₹100 = ₹800\nHe has ₹50 notes = 6\n⇒ 6 × ₹50 = ₹300\nSimilarly, he has ₹20 notes = 4\n⇒ 4 × ₹20 = ₹80\n∴ Total amount = ₹ (800 + 300 + 80)\n= ₹ 1180\n\nsol. When Monu's age = x years\n⇒ Sonu's age = (x + 5) years\n∴ y = x + 5\nWhen x = 25, y = 25 + 5 = y = 30.";
        assert_eq!(page(a), Some(Page { sums: 5, wrong: vec![] }));
        let b = "sol. Initial temperature = [ 10°C ]\nChange in temperature in 6 minutes =\n6 x (-3°C) = [ -18°C ]\nFinal temperature = 10°C + (-18°C)\n= [ -8°C ]\n\nEx-1.3\n\nQ1. Find the quotients:\n(i) 16 ÷ (-4)\nsol. 16 ÷ (-4) = - 16/4 = [ -4 ]\n(iii) (-16) ÷ (-4)\nsol. (-16) ÷ (-4) = - 16/-4 = [ 4 ]\n(iv) 0 ÷ (-8)\nsol. 0 ÷ (-8) = [ 0 ]\n(vii) 1000 ÷ (-10)\nsol. 1000 ÷ (-10) = 1000/-10 = [ -100 ]";
        assert_eq!(page(b), Some(Page { sums: 6, wrong: vec![] }));
        let w = page(&b.replace("[ -100 ]", "[ 100 ]")).unwrap();
        assert_eq!((w.sums, w.wrong.len(), w.wrong[0].2.as_str()), (6, 1, "−100"));
        assert_eq!(page("He was born in 1911.\nHe wrote novels."), None);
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
