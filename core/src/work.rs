//! Teaches from a student's own solution: the same lines and the same method, with the reason for every step.
//! The first wrong line is struck out and the sum goes on correctly from the last right one.
use crate::{check::{self, Verdict, Wrong}, maths::{num, read, E}, solve::{self, Solved, Step}, twelve::say};

/// Marks a topic as a solution that was read from a photo or typed.
pub const MARK: &str = "WORKED:\n";

const START: &[&str] = &["solution", "soln", "sol", "answer", "ans"];

/// The question, and the lines of the working below it.
fn split(text: &str) -> Option<(String, Vec<String>)> {
    let lines: Vec<String> = text.lines().map(|l| l.trim().trim_start_matches(['•', '-', '*']).trim().to_string()).filter(|l| !l.is_empty()).collect();
    let head = |l: &str| { let l = l.to_lowercase(); START.iter().find(|s| l.strip_prefix(**s).is_some_and(|r| !r.starts_with(|c: char| c.is_alphanumeric()))).map(|s| s.len()) };
    if let Some(i) = lines.iter().position(|l| head(l).is_some()) {
        let rest = lines[i][head(&lines[i]).unwrap_or(0)..].trim_start_matches([':', '.', '-', '–', '=', ' ']).to_string();
        let mut w: Vec<String> = if rest.is_empty() { vec![] } else { vec![rest] };
        w.extend(lines[i + 1..].iter().cloned());
        if i > 0 {
            return Some((lines[..i].join(" "), w));
        }
        // "Solution: 2x + 3 = 7": the first line of it is the question
        return (w.len() > 1).then(|| (w[0].clone(), w[1..].to_vec()));
    }
    (lines.len() > 1).then(|| (lines[0].clone(), lines[1..].to_vec()))
}
/// A line without "∴", "=>", "Step 2:" and the like.
fn clean(l: &str) -> String {
    let mut s = check::bare(l);
    for w in ["or,", "or "] {
        if let Some(r) = s.strip_prefix(w) {
            s = r.trim().into();
        }
    }
    // "5 x 3" is a multiplication, "3x = 6" and "x − 2" are not
    let w: Vec<char> = s.chars().collect();
    let s: String = (0..w.len()).map(|i| if w[i] == 'x' && i > 1 && i + 2 < w.len() && w[i - 1] == ' ' && w[i + 1] == ' ' && w[i - 2].is_alphanumeric() && w[i + 2].is_alphanumeric() { '×' } else { w[i] }).collect();
    s.replace(" - ", " − ").replace('*', "×")
}
fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 6e-3 * (a.abs().max(b.abs())).max(1e-9)
}
/// "15 N", "= 5 × 3", "½ × 2 × 10²": a number, if that is all it is.
fn amount(s: &str) -> Option<f64> {
    let mut t = s.trim().trim_end_matches(['.', ',']).replace('½', "(1/2)").replace(',', "");
    // the unit at the end
    if let Some(i) = t.rfind(|c: char| c.is_ascii_digit() || ")²³".contains(c) && !t.ends_with(['²', '³'])) {
        let k = i + t[i..].chars().next()?.len_utf8();
        let u = t[k..].trim().to_lowercase().replace('²', "^2").replace('³', "^3");
        if !u.is_empty() && (crate::science::is_unit(&u) || u.split('/').all(|p| crate::science::is_unit(p.trim_end_matches("^2").trim_end_matches("^3")))) {
            t.truncate(k);
        }
    }
    if t.chars().any(|c| c.is_alphabetic() && c != 'π') || !t.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    std::panic::catch_unwind(|| read(&t).map(|t| t.e().f())).ok().flatten().filter(|x| x.is_finite())
}
enum Judged {
    Right,
    /// The line, the last good one before it, and what is wrong.
    Wrong(usize, String, String),
}
/// Sums with formulas and units: every "=" is worked out, and the end has to be the exact answer.
fn numbers(lines: &[String], exact: Option<&Solved>) -> Option<Judged> {
    let mut known: Vec<(String, f64)> = vec![];
    let mut last = None;
    for (i, l) in lines.iter().enumerate() {
        let parts: Vec<&str> = l.split('=').map(str::trim).collect();
        if parts.len() < 2 {
            continue;
        }
        let v: Vec<f64> = parts.iter().filter_map(|p| amount(p)).collect();
        if let Some(w) = v.windows(2).find(|w| !close(w[0], w[1])) {
            return Some(Judged::Wrong(i, format!("This is {} on one side and {} on the other.", num(w[0]), num(w[1])), format!("Ek side {} hai aur doosri side {}. Dono barabar nahi hain.", num(w[0]), num(w[1]))));
        }
        let Some(x) = v.last().copied() else { continue };
        // "F = 15" after "F = 5 × 3", or a line that starts with "="
        let name = parts[0].to_string();
        let old = if name.is_empty() { last } else { known.iter().rev().find(|k| k.0 == name).map(|k| k.1) };
        if let Some(o) = old.filter(|o| !close(*o, x)) {
            return Some(Judged::Wrong(i, format!("The line before gives {}, not {}.", num(o), num(x)), format!("Pehle wali line se {} aata hai, {} nahi.", num(o), num(x))));
        }
        if !name.is_empty() {
            known.push((name, x));
        }
        last = Some(x);
    }
    let (x, e) = (last?, exact?);
    if crate::photo::agree(&e.answer, &num(x).replace('−', "-")) {
        return Some(Judged::Right);
    }
    // every sum is right, but the start wasn't: the formula or a value
    let bare = |l: &str| l.chars().filter(|c| !c.is_whitespace() && !"×*·()".contains(*c)).collect::<String>().replace('÷', "/").replace('λ', "w").to_lowercase();
    let right = e.steps.iter().find(|x| x.say.starts_with("Choose the formula")).map(|x| x.show.clone());
    let mine = lines.iter().position(|l| l.contains('=') && l.split('=').all(|p| amount(p).is_none()));
    if let (Some(r), Some(k)) = (right, mine) {
        if bare(&r) != bare(&lines[k]) && bare(&r).split('=').next() == bare(&lines[k]).split('=').next() {
            return Some(Judged::Wrong(k, format!("The formula is not right here. The right formula is {r}."), format!("Yahan formula hi galat hai. Sahi formula hai {r}.")));
        }
    }
    let i = lines.iter().position(|l| l.split('=').any(|p| amount(p).is_some() && p.contains(['+', '×', '÷', '/', '−', '²'])))?;
    Some(Judged::Wrong(i, "The formula or a value put into it is not right, so the answer is wrong too.".into(), "Yahan formula ya usme rakhi value sahi nahi hai, isliye answer bhi galat aaya.".into()))
}

/// What was done between two lines, the way a teacher names it.
fn reason(a: &str, b: &str) -> (String, String) {
    let sides = |l: &str| -> Option<(E, E)> { let (p, q) = l.split_once('=')?; if q.contains('=') { return None; } let f = |s: &str| std::panic::catch_unwind(|| read(s).map(|t| t.e())).ok().flatten(); Some((f(p)?, f(q)?)) };
    let pair = |e: &str, h: &str| (e.to_string(), h.to_string());
    if b.contains(" or ") {
        return if a.contains("²") && !a.contains('(') { pair("Take the square root of both sides. Remember plus and minus.", "Dono side ka square root lo. Plus aur minus dono likhna.") } else { pair("If a product is 0, one of the brackets is 0.", "Do brackets ka guna zero hai, toh koi ek bracket zero hoga.") };
    }
    let (Some((p, q)), Some((r, s))) = (sides(a), sides(b)) else {
        return if b.trim_start().starts_with('=') { pair("Work it out one step further.", "Ise ek step aur solve karo.") } else { pair("From this we get the next line.", "Isse agli line milti hai.") };
    };
    let mut v = vec![];
    [&p, &q, &r, &s].iter().for_each(|e| e.vars(&mut v));
    v.sort();
    v.dedup();
    if v.len() > 1 {
        return pair("Put the values in.", "Values rakho.");
    }
    let x = v.first().copied().unwrap_or('x');
    let at = |e: &E, t: f64| e.at(x, t);
    let (t1, t2) = (0.73, 2.41);
    let (d1, d2, g1, g2) = (at(&r, t1) - at(&p, t1), at(&r, t2) - at(&p, t2), at(&s, t1) - at(&q, t1), at(&s, t2) - at(&q, t2));
    let same = |a: f64, b: f64| (a - b).abs() < 1e-7 * (1.0 + a.abs());
    if same(d1, 0.0) && same(d2, 0.0) && same(g1, 0.0) && same(g2, 0.0) {
        let open = |l: &str| l.matches('(').count();
        return if b.contains(")(") && !a.contains(")(") { pair("Write it as two brackets multiplied.", "Ise do brackets ke guna mein likho.") }
        else if open(b) > open(a) { pair("Take out what is common.", "Jo common hai use bahar nikalo.") }
        else if open(b) < open(a) { pair("Open the brackets.", "Brackets kholo.") }
        else if b.matches(x).count() > a.matches(x).count() { pair("Split the middle term.", "Beech wale term ko do hisson mein todo.") }
        else { pair("Work out each side.", "Dono side ko simplify karo.") };
    }
    if same(d1, g1) && same(d2, g2) {
        if same(d1, d2) {
            let k = num(d1.abs());
            return if d1 < 0.0 { (format!("Take {k} away from both sides."), format!("Dono side se {k} ghatao.")) } else { (format!("Add {k} to both sides."), format!("Dono side mein {k} jodo.")) };
        }
        if same(d1 / t1, d2 / t2) {
            let m = d1 / t1;
            let k = if same(m.abs(), 1.0) { x.to_string() } else { format!("{}{x}", num(m.abs())) };
            return if m < 0.0 { (format!("Take {k} away from both sides."), format!("Dono side se {k} ghatao.")) } else { (format!("Add {k} to both sides."), format!("Dono side mein {k} jodo.")) };
        }
    }
    let ratio = |a: f64, b: f64| if b.abs() < 1e-12 { None } else { Some(a / b) };
    let ks: Vec<f64> = [(at(&r, t1), at(&p, t1)), (at(&r, t2), at(&p, t2)), (at(&s, t1), at(&q, t1)), (at(&s, t2), at(&q, t2))].iter().filter_map(|k| ratio(k.0, k.1)).collect();
    if ks.len() > 1 && ks.windows(2).all(|w| same(w[0], w[1])) && ks[0].abs() > 1e-9 {
        let k = ks[0];
        let nice = |n: f64| (n * 60.0).fract().abs() < 1e-6;
        return if k.abs() < 1.0 && nice(1.0 / k) { (format!("Divide both sides by {}.", num(1.0 / k)), format!("Dono side ko {} se divide karo.", num(1.0 / k))) } else { (format!("Multiply both sides by {}.", num(k)), format!("Dono side ko {} se multiply karo.", num(k))) };
    }
    if a.contains('²') && !b.contains('²') {
        return pair("Take the square root of both sides. Remember plus and minus.", "Dono side ka square root lo. Plus aur minus dono likhna.");
    }
    pair("From this we get the next line.", "Isse agli line milti hai.")
}
/// The small sum behind a line, for the rough side: "11 + 7 = 18".
fn rough(a: &str, b: &str) -> Option<String> {
    let last = |l: &str| l.rsplit('=').next().map(|s| s.trim().to_string());
    let (p, q) = (last(a)?, last(b)?);
    let (x, y) = (amount(&p)?, amount(&q)?);
    (p != q && close(x, y) && p.contains(['+', '−', '×', '÷', '/']) && !q.contains(['+', '×', '÷']) && p.chars().count() < 18).then(|| format!("{p} = {q}"))
}
fn line(prev: Option<&str>, l: &str, first: bool) -> Step {
    let (e, h) = match prev {
        _ if first && l.split('=').filter(|p| amount(p).is_some()).count() == 0 && l.contains('=') => ("Start with the formula.".to_string(), "Sabse pehle formula likho.".to_string()),
        Some(p) => {
            let (pn, ln) = (p.split('=').skip(1).any(|x| amount(x).is_some()), l.split('=').skip(1).any(|x| amount(x).is_some()));
            let maths = p.contains('x') || l.contains('x');
            if ln && !pn && !maths { ("Put the values in the formula.".into(), "Formula mein values rakho.".into()) } else if ln && pn && !maths { ("Now work it out.".into(), "Ab calculate karo.".into()) } else { reason(p, l) }
        }
        None => ("This is the first line.".into(), "Yeh pehli line hai.".into()),
    };
    let r = prev.and_then(|p| rough(p, l)).map(|r| format!(" [[{r}]]")).unwrap_or_default();
    Step { say: say(&format!("{e}{r}"), &format!("{h}{r}")), show: l.into(), ..Default::default() }
}

/// Small sums that show why a line is wrong: its answer put back into the line before.
fn proof(all: &[String], i: usize, equation: bool, exact: Option<&Solved>) -> Vec<String> {
    let l = &all[i];
    // two numbers that are not the same
    let v: Vec<(String, f64)> = l.split('=').filter_map(|p| amount(p).map(|x| (p.trim().to_string(), x))).collect();
    if let Some(w) = v.windows(2).find(|w| !close(w[0].1, w[1].1)) {
        let mut o = vec![];
        for (t, x) in w {
            if *t != num(*x) && t.chars().count() < 22 {
                o.push(format!("{t} = {}", num(*x)));
            }
        }
        o.push(format!("{} ≠ {}", num(w[0].1), num(w[1].1)));
        return o;
    }
    if let (true, Some(p)) = (equation, i.checked_sub(1).map(|k| &all[k])) {
        // what the wrong line says x is, put into the line before
        let x = solve::roots(l.split(" or ").next().unwrap_or(l)).and_then(|r| r.first().copied());
        if let (Some(x), Some((a, b))) = (x, p.split_once('=')) {
            let f = |s: &str| std::panic::catch_unwind(|| read(s).map(|t| t.e())).ok().flatten();
            if let (Some(a), Some(b)) = (f(a), f(b)) {
                let mut c = vec![];
                a.vars(&mut c);
                b.vars(&mut c);
                if let Some(c) = c.first() {
                    let (m, n) = (a.at(*c, x), b.at(*c, x));
                    if m.is_finite() && n.is_finite() && !close(m, n) {
                        let short = |v: f64| num((v * 100.0).round() / 100.0);
                        let left = p.split_once('=').map_or("", |q| q.0).trim();
                        let mut o = vec![format!("{c} = {}", short(x))];
                        if left.chars().count() < 14 {
                            o.push(format!("{left} = {}", short(m)));
                        }
                        o.push(format!("{} ≠ {}", short(m), short(n)));
                        return o;
                    }
                }
            }
        }
        return vec![];
    }
    // a wrong end after right lines: the sum again
    if let (Some(x), Some(p)) = (v.last().map(|v| v.1), i.checked_sub(1).map(|k| &all[k])) {
        if let Some((t, y)) = p.rsplit('=').next().and_then(|t| amount(t).map(|y| (t.trim().to_string(), y))).filter(|q| !close(q.1, x)) {
            return vec![format!("{t} = {}", num(y)), format!("{} ≠ {}", num(y), num(x))];
        }
    }
    // the formula: what it should be
    exact.and_then(|e| e.steps.iter().find(|x| x.say.starts_with("Choose the formula"))).map(|x| vec![x.show.clone()]).unwrap_or_default()
}

/// None when the work can't be judged for certain.
pub fn teach(text: &str) -> Option<Solved> {
    let text = text.strip_prefix(MARK).unwrap_or(text);
    let (question, raw) = split(text)?;
    let lines: Vec<String> = raw.iter().map(|l| clean(l)).filter(|l| l.contains('=') || l.contains(" or ")).collect();
    if lines.is_empty() {
        return None;
    }
    let q = clean(crate::photo::unnumbered(&question));
    let exact = solve::solve(crate::photo::unnumbered(&question)).or_else(|| solve::solve(&q));
    let equation = q.contains('=') && q.split_whitespace().filter(|w| w.chars().filter(|c| c.is_alphabetic()).count() > 2).count() == 0;
    // the question is the first line of the working when it is an equation itself
    let mut all = vec![];
    if equation && lines.first() != Some(&q) {
        all.push(q.clone());
    }
    all.extend(lines);
    let judged = match check::check(&all.join("\n")) {
        Some(Verdict::Right { .. }) => {
            // each line follows; the start and the end have to belong to this question
            let end = all.last().cloned().unwrap_or_default();
            match &exact {
                Some(e) if !equation && !crate::photo::agree(&e.answer, &end) => numbers(&all, exact.as_ref())?,
                None if !equation => return None,
                _ => Judged::Right,
            }
        }
        Some(Verdict::Wrong { line, before, why }) => {
            let i = all.iter().position(|l| *l == line || check::bare(l) == line)?;
            let (e, h) = match &why {
                Wrong::ZeroDivide => ("Here both sides were divided by 0. That is never allowed.".to_string(), "Yahan dono side ko 0 se divide kiya gaya hai. Yeh maths mein allowed nahi hai.".to_string()),
                Wrong::Unequal(a, b) => (format!("The left side is {a} and the right side is {b}. They are not equal."), format!("Left side {a} hai aur right side {b}. Dono barabar nahi hain.")),
                Wrong::Changed(a, b) if !a.is_empty() => (format!("Before it the answer was {a}, but this line gives {b}. The number or its sign was not moved correctly."), format!("Pehle answer {a} aata tha, par is line se {b} aata hai. Number ya sign doosri side le jaate waqt galti hui hai.")),
                Wrong::Changed(..) => ("It is not equal to the line before.".into(), "Yeh pehle wali line ke barabar nahi hai.".into()),
                Wrong::Lost(a) => (format!("One answer is missing: {a} is right too."), format!("Ek answer chhoot gaya. {a} bhi sahi hai.")),
            };
            let _ = before;
            if why == Wrong::ZeroDivide && exact.is_none() {
                let mut s = build(&question, equation, &all, i, None, Some((e, h)))?;
                s.answer = "The proof is wrong: 0 se divide nahi kar sakte".into();
                return Some(s);
            }
            Judged::Wrong(i, e, h)
        }
        None => numbers(&all, exact.as_ref())?,
    };
    match judged {
        Judged::Right => build(&question, equation, &all, all.len(), exact, None),
        Judged::Wrong(i, e, h) => build(&question, equation, &all, i, exact, Some((e, h))),
    }
}
fn build(question: &str, equation: bool, all: &[String], good: usize, exact: Option<Solved>, wrong: Option<(String, String)>) -> Option<Solved> {
    // the question stands at the top already
    let skip = equation as usize;
    let mut steps: Vec<Step> = (skip..good).map(|i| line(i.checked_sub(1).map(|k| all[k].as_str()), &all[i], i == 0)).collect();
    let mut answer = all.last().cloned().unwrap_or_default();
    let mut s = Solved { topic: exact.as_ref().map_or("Algebra", |e| e.topic), ..Default::default() };
    if let Some((e, h)) = wrong {
        let l = &all[good];
        let mark = if l.contains('|') { l.clone() } else { format!("{{/{l}|This line}}") };
        let (me, mh) = if l.contains('|') { ("This line".to_string(), "Yeh line".to_string()) } else { (mark, format!("{{/{l}|Yeh line}}")) };
        // the mistake is proved on the rough side
        let r: String = proof(all, good, equation, exact.as_ref()).iter().map(|x| format!(" [[{x}]]")).collect();
        let (te, th) = if r.is_empty() { (String::new(), String::new()) } else { (format!(" Let's check it in the rough work.{r} So it can't be right."), format!(" Chalo, rough mein check karke dekhte hain.{r} Dekha? Barabar nahi aaya, isliye yeh line galat hai.")) };
        steps.push(Step { say: say("Now look at the next line in your working.", "Ab tumhari agli line dekho."), show: l.clone(), why: say(&format!("{me} is wrong. {e}{te}"), &format!("{mh} galat hai. {h}{th}")), ..Default::default() });
        // go on from the last right line, else from the question
        let from = good.checked_sub(1).map(|k| all[k].clone());
        let next = from.as_ref().filter(|f| f.contains('=') && f.chars().any(|c| c.is_ascii_lowercase())).and_then(|f| solve::solve(f)).filter(|_| equation).or(exact);
        if let Some(e) = next {
            let mut first = true;
            for x in e.steps.into_iter().filter(|x| Some(clean(&x.show)) != from.as_ref().map(|f| clean(f))) {
                let mut x = x;
                if first {
                    let hi = crate::hindi::step(&x.say);
                    x.say = say(&format!("The right way is this. {}", x.say), &format!("Sahi tareeka yeh hai. {hi}"));
                    first = false;
                }
                steps.push(x);
            }
            answer = e.answer;
            (s.practice, s.tip, s.pic) = (e.practice, e.tip, e.pic);
        } else {
            answer = String::new();
        }
        s.title = "Your solution, checked".into();
        s.idea = say("I will go through your own working, line by line.", "Hum tumhara apna solution line by line dekhenge.");
        s.trap = say(&e, &h);
    } else {
        if let Some(e) = exact {
            (s.practice, s.tip) = (e.practice, e.tip);
            // the clean form of the answer, when the working ends in one of its parts
            if !crate::photo::agree(&e.answer, &answer) || equation {
                answer = e.answer;
            }
        }
        s.title = "Your solution, explained".into();
        s.idea = say("Your working is right. Let's see why each line is true.", "Tumhara solution bilkul sahi hai. Chalo samajhte hain ki har line kyun sahi hai.");
    }
    let q = crate::photo::unnumbered(question).trim();
    let q = ["Q.", "Q:", "Que.", "Ques."].iter().find_map(|p| q.strip_prefix(p)).unwrap_or(q).trim();
    s.question = q.replace(" - ", " − ");
    s.answer = answer;
    s.steps = steps.into_iter().filter(|x| !x.show.is_empty() || !x.say.is_empty()).collect();
    (!s.steps.is_empty()).then_some(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn t(s: &str) -> Solved {
        teach(s).unwrap_or_else(|| panic!("not judged: {s}"))
    }
    #[test]
    fn keeps_the_method_when_it_is_right() {
        // by completing the square, which the solver itself would not choose
        let s = t("x² − 6x + 5 = 0\nx² − 6x + 9 = 4\n(x − 3)² = 4\nx = 5 or x = 1");
        assert!(s.title.contains("explained") && s.steps.iter().any(|x| x.show == "(x − 3)² = 4") && s.trap.is_empty(), "{s:?}");
        let s = t("3x − 7 = 11\n3x = 11 + 7\n3x = 18\nx = 6");
        assert!(s.steps[0].say.starts_with("Add 7 to both sides") && s.steps[2].say.starts_with("Divide both sides by 3"), "{:?}", s.steps);
        let s = t("Find the force needed to give a mass of 5 kg an acceleration of 3 m/s²\nSol: F = m x a\nF = 5 x 3\nF = 15 N");
        assert!(s.title.contains("explained") && s.steps[0].say.contains("formula") && s.steps[1].say.contains("values"), "{:?}", s.steps);
    }
    #[test]
    fn finds_the_wrong_line_and_goes_on() {
        let s = t("3x − 7 = 11\n3x = 11 − 7\n3x = 4\nx = 4/3");
        assert!(s.title.contains("checked") && s.steps[0].why.contains("{/3x = 11 − 7|") && s.steps[0].why.contains("≠ 11]]") && s.answer.contains('6'), "{s:?}");
        let s = t("A wave has frequency 500 Hz and wavelength 0.6 m. Find its speed.\nAns: v = f/λ\nv = 500/0.6\nv = 833.3 m/s");
        assert!(s.trap.contains("right formula is v = f × λ") && s.steps[0].why.contains("{/v = f/λ|") && s.answer.contains("300"), "{s:?}");
        let s = t("Find the force needed to give a mass of 5 kg an acceleration of 3 m/s²\nSolution\nF = ma\nF = 5 × 3\nF = 18 N");
        assert!(s.steps.iter().any(|x| x.why.contains("F = 18 N")) && s.answer.contains("15"), "{s:?}");
    }
    #[test]
    fn says_nothing_when_unsure() {
        for q in ["Explain the causes of the French Revolution\nAns: The king was weak\nTaxes were high", "a² + b² = c²\nc = 5", "The heat lost by a body\nQ = mcT\nQ = 5"] {
            assert!(teach(q).is_none(), "{q}: {:?}", teach(q));
        }
    }
}
