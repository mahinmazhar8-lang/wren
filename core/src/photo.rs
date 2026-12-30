//! Solving from a photo of a book, a question paper or handwriting: read the question first, then solve it.
use crate::R;

/// The part of the Advanced model that sees (from Qwen3.5-2B, Apache 2.0).
pub const EYES: &str = "https://huggingface.co/mradermacher/Qwen3.5-2B-GGUF/resolve/064259e76b8b1f0ab1b0f5d948f58cf911507933/Qwen3.5-2B.mmproj-Q8_0.gguf";
pub const EYES_SHA: &str = "526dbf85f350baf3a5107b1f14e629e94571c7cbab4277476fbdaaa8c4a31a64";
pub const EYES_SIZE: u64 = 364_664_384;

/// Which question on the page: "solve question 3", "q.3", "3rd sum", "sawaal 3", "teesra sawaal".
pub fn number(t: &str) -> Option<String> {
    let low = t.to_lowercase();
    let w: Vec<&str> = low.split(|c: char| !(c.is_alphanumeric() || c == '(' || c == ')')).filter(|w| !w.is_empty()).collect();
    const WORDS: &[&str] = &["question", "questions", "ques", "que", "qn", "q", "sum", "problem", "no", "number", "num", "sawaal", "sawal", "prashn", "prashna", "exercise"];
    const ORDER: &[(&str, &str)] = &[("first", "1"), ("pehla", "1"), ("pahla", "1"), ("pehle", "1"), ("second", "2"), ("doosra", "2"), ("dusra", "2"), ("third", "3"), ("teesra", "3"), ("tisra", "3"), ("fourth", "4"), ("chautha", "4"), ("fifth", "5"), ("paanchva", "5"), ("last", "last"), ("aakhri", "last"), ("akhri", "last")];
    // "3", "3rd", "3b", "3(b)"
    let num = |s: &str| -> Option<String> {
        let s = s.trim_start_matches('(');
        let d: String = s.chars().take_while(char::is_ascii_digit).collect();
        if d.is_empty() || d.len() > 3 {
            return None;
        }
        let rest = s[d.len()..].trim_matches(|c| c == '(' || c == ')');
        match rest {
            "" | "st" | "nd" | "rd" | "th" => Some(d),
            "a" | "b" | "c" | "d" | "e" | "i" | "ii" | "iii" | "iv" | "v" => Some(format!("{d}({rest})")),
            _ => None,
        }
    };
    for (i, x) in w.iter().enumerate() {
        if WORDS.contains(x) {
            // "question no 5", "5 number question"
            if let Some(n) = w[i + 1..].iter().take(2).find_map(|x| num(x)).or_else(|| w[..i].iter().rev().take(2).find_map(|x| num(x))) {
                return Some(n);
            }
            if let Some(o) = ORDER.iter().find(|o| w[i.saturating_sub(2)..(i + 3).min(w.len())].contains(&o.0)) {
                return Some(o.1.into());
            }
        }
        // "q5"
        if let Some(n) = x.strip_prefix('q').and_then(num) {
            return Some(n);
        }
    }
    // just "5" or "solve 5"
    (w.len() <= 3).then(|| w.iter().find_map(|x| num(x))).flatten()
}

/// Should the working in the photo be checked for mistakes?
pub fn checks(t: &str) -> bool {
    let low = t.to_lowercase();
    ["mistake", "galti", "correct", "sahi hai", "check", "wrong", "galat", "is this right", "theek hai"].iter().any(|k| low.contains(k))
}
/// A question that stops in the middle: its choices were left out.
pub fn unfinished(t: &str) -> bool {
    let l = t.trim_end();
    !has_options(t) && (l.ends_with([':', '=', '-', '–']) || !l.ends_with(['.', '?', '!', ')', '°']) && l.split_whitespace().last().is_some_and(|w| ["is", "are", "be", "as", "called", "of", "by", "to", "equals", "in", "was", "were", "has", "have"].contains(&w.to_lowercase().as_str())))
}
/// The first question, without an answer or a second question after it.
pub fn one_question(t: &str) -> String {
    let t = t.replace("**", "");
    let mut o: Vec<&str> = vec![];
    for l in t.lines() {
        let low = l.trim().to_lowercase();
        if low.starts_with("answer") || low.starts_with("ans") || low.starts_with("---") && !o.is_empty() || low.starts_with("question") && o.len() > 2 {
            break;
        }
        o.push(l);
    }
    o.join("\n")
}
/// The choice that equals an exact answer, if exactly one does. `either`: all signs may be turned round.
pub fn pick(question: &str, answer: &str, either: bool) -> Option<String> {
    let nums = |t: &str| -> Option<Vec<f64>> {
        let t = t.split(" ≈").next()?.split(" (or").next()?;
        let t = t.rsplit_once(" = ").map_or(t, |x| x.1);
        let t = t.trim().trim_start_matches(['<', '[']).trim_end_matches(['>', ']', '.', ';']);
        t.split(',').map(|p| {
            // a unit after the number doesn't matter
            let p = p.trim().trim_end_matches(|c: char| c.is_alphabetic() || c == ' ');
            std::panic::catch_unwind(|| crate::maths::read(p).map(|t| t.e().f())).ok().flatten().filter(|x| x.is_finite())
        }).collect()
    };
    let want = nums(answer)?;
    let low = question.to_lowercase();
    let mut at: Vec<(usize, char)> = vec![];
    for c in ['a', 'b', 'c', 'd'] {
        let from = at.last().map_or(0, |x| x.0);
        let i = [format!("({c})"), format!("\n{c})"), format!("\n{c}.")].iter().filter_map(|k| low.get(from..)?.find(k.as_str()).map(|i| from + i + k.len())).min()?;
        at.push((i, c.to_ascii_uppercase()));
    }
    let hit: Vec<char> = (0..at.len()).filter(|&i| {
        let end = at.get(i + 1).map_or(question.len(), |n| n.0 - 3);
        let Some(v) = question.get(at[i].0..end).and_then(|t| nums(t.trim())) else { return false };
        let same = |k: f64| v.len() == want.len() && v.iter().zip(&want).all(|(a, b)| (a - b * k).abs() < 1e-6 * (1.0 + b.abs()));
        same(1.0) || either && same(-1.0)
    }).map(|i| at[i].1).collect();
    match hit[..] { [c] => Some(format!("({c})")), _ => None }
}
/// The question without its choices.
pub fn stem(t: &str) -> &str {
    let low = t.to_lowercase();
    ["(a)", "\na)", "\na."].iter().filter_map(|k| low.find(k)).min().and_then(|i| t.get(..i)).unwrap_or(t).trim()
}

/// Is the person asking about the photo itself, not for a question on it to be solved?
pub fn about_it(t: &str) -> bool {
    let low = format!(" {} ", t.to_lowercase());
    !solves(t) && number(t).is_none() && [" what is this", " what's this", "describe", " kya hai yeh", " kya hai", " yeh kya", " ye kya", "which ", "who is", "identify", "read this", "read the", "padho", "translate", "summar", "explain", "samjha", "write out", "notes"].iter().any(|k| low.contains(k))
}
pub fn solves(t: &str) -> bool {
    let low = t.to_lowercase();
    ["solve", "answer", "ans ", "hal kar", "jawab", "solution", "find ", "karo", "kar do", "nikalo"].iter().any(|k| low.contains(k))
}
/// A later message about the same photo: "and question 2?", "now the third one".
pub fn follows(t: &str) -> bool {
    let low = t.to_lowercase();
    t.split_whitespace().count() <= 12 && (number(t).is_some() && ["question", "ques", "sawa", "q", "next", "aur", "and", "now", "solve", "number", "no"].iter().any(|k| low.contains(k)) || ["photo", "picture", "page", "image", "tasveer"].iter().any(|k| low.contains(k)))
}

const BAR: &str = "A bar over digits means they repeat: put those digits in round brackets, like 0.1(6).";
/// Is this the question that was asked for? "7" and a text that begins with "6." are not the same.
pub fn right_one(asked: &str, t: &str) -> bool {
    let (Some(n), Some(d)) = (number(asked), leading(t)) else { return true };
    !n.chars().all(|c| c.is_ascii_digit()) || n == d
}
/// The number a question begins with.
fn leading(t: &str) -> Option<String> {
    let t = t.trim_start().trim_start_matches(['*', '#', ' ']);
    let t = ["Question", "Ques", "Q"].iter().find_map(|k| t.strip_prefix(k)).unwrap_or(t).trim_start_matches(['.', ' ']);
    let d: String = t.chars().take_while(char::is_ascii_digit).collect();
    (!d.is_empty() && t[d.len()..].starts_with(['.', ')', ':'])).then_some(d)
}
/// For another try: the questions around it as well, so that the right one can be picked out.
pub fn around_ask(n: u32) -> String {
    format!("Write out questions {}, {n} and {} exactly as printed, each on a new line with its number. {BAR}", n.saturating_sub(1).max(1), n + 1)
}
/// Question 7 out of several.
pub fn picked(t: &str, n: u32) -> Option<String> {
    let l: Vec<&str> = t.lines().collect();
    let a = l.iter().position(|x| leading(x).as_deref() == Some(&n.to_string()))?;
    let b = l[a + 1..].iter().position(|x| leading(x).is_some_and(|d| d.parse::<u32>().is_ok_and(|d| d == n + 1))).map_or(l.len(), |i| a + 1 + i);
    Some(l[a..b].join("\n").trim().to_string())
}
/// A copy that ended in a long row of the same signs, with the row made short.
pub fn unstuck(t: &str) -> String {
    let c: Vec<char> = t.trim_end().chars().collect();
    let k = (1..=6).find(|k| c.len() > 60 && (c.len() - 40..c.len()).all(|i| c[i] == c[i - k]));
    let Some(k) = k else { return t.trim_end().into() };
    let mut n = c.len();
    while n > k && c[n - 1] == c[n - 1 - k] {
        n -= 1;
    }
    c[..n].iter().collect::<String>().replace("\\_", "_").trim_end().to_string() + " …"
}
/// The model goes round in circles: the same sign again and again, or the same line a third time.
pub fn stuck(t: &str) -> bool {
    let end: Vec<char> = t.chars().rev().take(60).collect();
    if end.len() == 60 && (1..=6).any(|k| (k..60).all(|i| end[i] == end[i - k])) && !end.iter().all(|c| c.is_whitespace()) {
        return true;
    }
    if !t.ends_with('\n') {
        return false;
    }
    // "= 0.0600" and "= 0.06000" are the same line for this
    let bare = |l: &str| l.chars().filter(|c| c.is_alphabetic() || "+=×÷/()".contains(*c)).collect::<String>();
    let l: Vec<String> = t.lines().map(bare).filter(|l| l.len() > 12).collect();
    l.last().is_some_and(|z| l.iter().filter(|x| *x == z).count() > 3)
}

/// What to ask the model so it copies the right question and nothing else.
pub fn copy_ask(t: &str) -> String {
    match number(t).as_deref() {
        Some("last") => "Write out the last question exactly as printed, with its options if it has any. Write only the question.".into(),
        Some(n) => format!("Write out question {n} exactly as printed: the whole question, and every answer choice (A), (B), (C), (D) under it if there are any. Write only this question. {BAR}"),
        None => "Write out the question exactly as it is printed or written here, with its options if it has any. If there are several questions, write all of them. Write only that.".into(),
    }
}

/// "x ^ { 2 } - 6 x" is how the model sometimes spaces LaTeX: x^{2} - 6x
fn close_up(t: &str) -> String {
    if !t.contains("^ {") && !t.contains("{ ") && !t.contains("_ {") {
        return t.into();
    }
    t.lines().map(|l| {
        let mut l = l.to_string();
        for (a, b) in [(" ^ ", "^"), ("^ ", "^"), (" _ ", "_"), ("{ ", "{"), (" }", "}"), ("( ", "("), (" )", ")")] {
            l = l.replace(a, b);
        }
        // "6 x" is 6x, but "6 or" and "5 kg" stay
        let c: Vec<char> = l.chars().collect();
        (0..c.len()).filter(|&i| !(c[i] == ' ' && i > 0 && c[i - 1].is_ascii_digit() && c.get(i + 1).is_some_and(|x| "xyzabn".contains(*x)) && !c.get(i + 2).is_some_and(|x| x.is_alphanumeric()) && !(c[i + 1] == 'x' && c.get(i + 2) == Some(&' ') && c.get(i + 3).is_some_and(|x| x.is_ascii_digit())))).map(|i| c[i]).collect::<String>()
    }).collect::<Vec<_>>().join("\n")
}
/// The model writes maths in LaTeX; the solver and the page want plain signs.
pub fn plain(t: &str) -> String {
    let t = &close_up(t);
    let mut s = t.replace("\\left", "").replace("\\right", "").replace("\\dfrac", "\\frac").replace("\\tfrac", "\\frac").replace("\\,", " ").replace("\\;", " ").replace("\\!", "").replace("\\%", "%").replace("\\$", "$");
    // \frac{a}{b} and \sqrt{a}, innermost first
    for _ in 0..40 {
        let Some(i) = s.rfind("\\frac{").max(s.rfind("\\sqrt{")) else { break };
        let frac = s[i..].starts_with("\\frac");
        let Some((a, n)) = group(&s[i + 5..]) else { break };
        let (new, end) = if frac {
            let Some((b, m)) = group(&s[i + 5 + n..]) else { break };
            let wrap = |x: &str| if x.chars().all(|c| c.is_alphanumeric() || c == '√' || c == '.') { x.to_string() } else { format!("({x})") };
            (format!("{}/{}", wrap(&a), wrap(&b)), i + 5 + n + m)
        } else {
            (if a.chars().all(char::is_alphanumeric) { format!("√{a}") } else { format!("√({a})") }, i + 5 + n)
        };
        s.replace_range(i..end, &new);
    }
    // x^{2} is x², and 2^{x+1} is 2^(x+1)
    while let Some(i) = s.find("^{").filter(|i| !s[*i..].starts_with("^{°") && !s[*i..].starts_with("^{\\circ")) {
        let Some((a, n)) = group(&s[i + 1..]) else { break };
        let a = a.trim().to_string();
        let new = match a.as_str() { "2" => "²".into(), "3" => "³".into(), _ if a.chars().all(char::is_alphanumeric) => format!("^{a}"), _ => format!("^({a})") };
        s.replace_range(i..i + 1 + n, &new);
    }
    for (a, b) in [("\\times", "×"), ("\\cdot", "·"), ("\\div", "÷"), ("\\pm", "±"), ("\\leq", "≤"), ("\\geq", "≥"), ("\\neq", "≠"), ("\\le", "≤"), ("\\ge", "≥"), ("\\ne", "≠"), ("\\pi", "π"), ("\\theta", "θ"), ("\\alpha", "α"), ("\\beta", "β"), ("\\gamma", "γ"), ("\\lambda", "λ"), ("\\Delta", "Δ"), ("\\Omega", "Ω"), ("\\mu", "μ"), ("\\infty", "∞"), ("\\int", "∫"), ("\\sum", "∑"), ("\\circ", "°"), ("^°", "°"), ("^{°}", "°"), ("\\Rightarrow", "⇒"), ("\\implies", "⇒"), ("\\rightarrow", "→"), ("\\to", "→"), ("\\therefore", "∴"), ("\\because", "∵"), ("\\angle", "∠"), ("\\triangle", "△"), ("\\perp", "⊥"), ("\\parallel", "∥"), ("\\quad", " "), ("\\sin", "sin"), ("\\cos", "cos"), ("\\tan", "tan"), ("\\cot", "cot"), ("\\sec", "sec"), ("\\log", "log"), ("\\ln", "ln"), ("\\lim", "lim"), ("\\(", ""), ("\\)", ""), ("\\[", ""), ("\\]", "")] {
        s = s.replace(a, b);
    }
    // the bar over repeating digits: 1.2\overline{35} is 1.2(35)
    while let Some(i) = s.find("\\overline{") {
        let Some((a, n)) = group(&s[i + 9..]) else { break };
        let digits = !a.is_empty() && a.chars().all(|c| c.is_ascii_digit()) && s[..i].ends_with(|c: char| c.is_ascii_digit() || c == '.');
        s.replace_range(i..i + 9 + n, &if digits { format!("({a})") } else { a });
    }
    for k in ["\\text{", "\\mathrm{", "\\mathbf{", "\\boxed{", "\\vec{", "\\hat{"] {
        while let Some(i) = s.find(k) {
            let Some((a, n)) = group(&s[i + k.len() - 1..]) else { break };
            s.replace_range(i..i + k.len() - 1 + n, &a);
        }
    }
    // $…$ around maths, but not a price like $5
    if s.matches('$').count() % 2 == 0 {
        s = s.replace("$$", "").replace('$', "");
    }
    s
}
/// "{abc}…" -> ("abc", 5)
fn group(s: &str) -> Option<(String, usize)> {
    let mut d = 0;
    for (i, c) in s.char_indices() {
        match c {
            '{' => d += 1,
            '}' => {
                d -= 1;
                if d == 0 {
                    return Some((s[1..i].into(), i + 1));
                }
            }
            _ if i == 0 => return None,
            _ => {}
        }
    }
    None
}

/// "One. Two!" -> ["One.", "Two!"], leaving "3.5", "Dr. Bose" and list numbers whole.
pub fn sentences(l: &str) -> Vec<&str> {
    let mut o = vec![];
    let mut from = 0;
    let c: Vec<(usize, char)> = l.char_indices().collect();
    for k in 0..c.len() {
        if ".!?".contains(c[k].1) && c.get(k + 1).is_some_and(|n| n.1 == ' ') && c.get(k + 2).is_some_and(|n| n.1.is_uppercase() || n.1 == '*') && k - c.iter().position(|x| x.0 >= from).unwrap_or(0) > 12 {
            let end = c[k + 1].0;
            o.push(l[from..end].trim_start());
            from = end;
        }
    }
    if !l[from..].trim().is_empty() {
        o.push(l[from..].trim_start());
    }
    o
}
/// Takes the wrapping off: "Question 1:", code fences, "Here is the question".
pub fn tidy(t: &str) -> R<String> {
    let s = t.replace("```latex", "").replace("```", "").replace("**", "");
    // the rupee sign is often taken for a pound sign
    let s = plain(s.trim()).replace('£', "₹");
    let s = s.lines().map(str::trim_end).filter(|l| !["here is", "based on the image", "based on the photo", "sure"].iter().any(|k| l.trim().to_lowercase().starts_with(k))).collect::<Vec<_>>().join("\n");
    let s = s.trim().to_string();
    if s.chars().filter(|c| c.is_alphanumeric()).count() < 3 { Err("I couldn’t read this photo. Try again closer, with good light and the page flat.".into()) } else { Ok(s) }
}
/// "1. Find…" -> "Find…"
pub fn unnumbered(t: &str) -> &str {
    let low = t.to_lowercase();
    let mut r = t;
    for k in ["question", "ques", "qn", "q"] {
        if low.starts_with(k) && low[k.len()..].trim_start_matches([' ', '.']).starts_with(|c: char| c.is_ascii_digit()) {
            r = t[k.len()..].trim_start_matches([' ', '.']);
            break;
        }
    }
    let d = r.trim_start_matches(|c: char| c.is_ascii_digit());
    if d.len() < r.len() && d.starts_with(['.', ')', ':']) { d[1..].trim_start() } else { r }
}
pub fn has_options(t: &str) -> bool {
    let low = t.to_lowercase();
    ["(a)", "(b)"].iter().all(|k| low.contains(k)) || ["a)", "b)", "c)"].iter().all(|k| low.contains(k)) || ["a.", "b.", "c."].iter().all(|k| low.contains(&format!("\n{k}")))
}

/// Does the model's answer end with the same number the solver found?
pub fn agree(exact: &str, said: &str) -> bool {
    let nums = |t: &str| -> Vec<f64> {
        let t = t.replace('−', "-").replace(',', "");
        let mut v = vec![];
        let c: Vec<char> = t.chars().collect();
        let mut i = 0;
        while i < c.len() {
            if c[i].is_ascii_digit() {
                let from = i;
                while i < c.len() && (c[i].is_ascii_digit() || c[i] == '.' && c.get(i + 1).is_some_and(char::is_ascii_digit)) {
                    i += 1;
                }
                let x: f64 = c[from..i].iter().collect::<String>().parse().unwrap_or(f64::NAN);
                // 5/36 is one number
                if c.get(i) == Some(&'/') && c.get(i + 1).is_some_and(char::is_ascii_digit) {
                    let k = i + 1;
                    let mut j = k;
                    while j < c.len() && c[j].is_ascii_digit() {
                        j += 1;
                    }
                    let y: f64 = c[k..j].iter().collect::<String>().parse().unwrap_or(1.0);
                    i = j;
                    v.push(x / y);
                } else {
                    v.push(x);
                }
            } else {
                i += 1;
            }
        }
        v
    };
    let tail: String = { let k = said.chars().count().saturating_sub(260); said.chars().skip(k).collect() };
    let b = nums(&tail);
    nums(exact).first().is_some_and(|x| b.iter().any(|y| (x - y).abs() <= x.abs() * 0.006 + 1e-9))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_the_question() {
        for (t, n) in [("solve question 1", Some("1")), ("Question no. 12 solve karo", Some("12")), ("q5", Some("5")), ("Q.7 ka answer", Some("7")), ("sawaal 3 hal karo", Some("3")), ("solve the second question", Some("2")), ("3rd question", Some("3")), ("solve 4", Some("4")), ("last question", Some("last")), ("what is this", None), ("solve this", None), ("question 3(b)", Some("3(b)"))] {
            assert_eq!(number(t).as_deref(), n, "{t}");
        }
        assert!(checks("is this proof correct? find the mistake") && unfinished("Direction cosines of the line are") && !unfinished("Find x.") && stem("Which is it?\n(A) 1\n(B) 2") == "Which is it?" && about_it("yeh kya hai?") && !about_it("solve question 2") && follows("and question 2?") && !follows("what is gravity"));
    }
    #[test]
    fn reads_latex() {
        assert_eq!(plain("$\\frac{1-x}{0} = y = z$"), "(1-x)/0 = y = z");
        assert_eq!(plain("(B) $0, \\frac{-1}{\\sqrt{2}}$"), "(B) 0, (-1)/√2");
        assert_eq!(plain("costs $5"), "costs $5");
        assert_eq!(plain("$1.2\\overline{35}$ and $0.\\overline{23}$"), "1.2(35) and 0.(23)");
        assert!(right_one("solve question 7", "7. Find") && !right_one("solve question 7", "6. Find") && right_one("solve this", "6. Find"));
        assert_eq!(picked("6. Find a\n7. Find b\nand c\n8. If", 7).as_deref(), Some("7. Find b\nand c"));
        assert_eq!(unstuck(&format!("a = ({}", "_".repeat(90))), "a = (_ …");
        assert!(stuck(&"__ + ".repeat(20)) && stuck(&"So the number so far is 0.060.\n".repeat(4)) && !stuck("Step 1: Take 3 away from both sides.\nStep 2: Divide both sides by 2 now.\n"));
        let t = plain("x ^ { 2 } - 6 x + 5 = 0\n\nx ^ { 2 } - 6 x + 9 = 4\n\n( x - 3 ) ^ { 2 } = 4\n\nx - 3 = 2 or x - 3 = -2\n\nx = 5 or x = 1");
        assert!(crate::work::teach(&t).is_some_and(|s| s.title.contains("explained")), "{t}");
        assert!(plain("F ^ { 2 } = 5 x 3").contains("5 x 3"));
        assert_eq!(sentences("1. Light is very fast. Sound is slow at 3.5 units. Ok"), ["1. Light is very fast.", "Sound is slow at 3.5 units.", "Ok"]);
        assert!(agree("5/36", "so the chance is **5/36**.") && agree("282.743 cm³", "about 282.7 cm³") && !agree("12", "the answer is 6 m"));
        let q = "Direction cosines of line (1 - x)/0 = y = z are\n\n(A) 1, 1, 1\n(B) 0, (-1)/√2, (-1)/√2\n(C) 1, 0, 0\n(D) 0, -1, -1";
        let s = crate::solve::solve(stem(q)).unwrap();
        assert_eq!(pick(q, &s.answer, true).as_deref(), Some("(B)"));
        assert_eq!(pick("Find x\nA) 3\nB) 6\nC) 4/3\nD) 0", "x = 6", false).as_deref(), Some("(B)"));
        assert_eq!(pick("Find x\n(A) 3 (B) 6 (C) 4/3 (D) 0", "x = 5", false), None);
        assert_eq!(unnumbered("1. Find x"), "Find x");
        assert_eq!(unnumbered("Question 2: Find x"), "Find x");
        assert_eq!(unnumbered("2x + 3 = 7"), "2x + 3 = 7");
    }
}
