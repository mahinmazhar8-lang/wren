//! Questions about numbers that ask for more than a value: prove, find numbers between, write as p/q, how many
//! decimal places, show on the number line, simplify a fraction of polynomials. Each has its own exact method.
use crate::{hindi::pair, maths::{gcd, int, r, Rat}, solve::*};
use std::collections::BTreeMap;

fn t(en: &str, hi: &str) -> String {
    pair(en, hi);
    en.into()
}
fn go(en: &str, hi: &str, show: impl Into<String>) -> Step {
    st(t(en, hi), show)
}
const TIPS: &[(&str, &str)] = &[
    ("Same bottom first. Not enough room? Make the bottom bigger.", "Pehle neeche wala same karo. Jagah kam hai? Neeche wala bada karo."),
    ("Never ending and never repeating: that is irrational.", "Na kabhi khatam ho, na repeat ho: wahi irrational hai."),
    ("Suppose a/b in lowest terms, square it, and find a common factor. That is the contradiction.", "a/b ko lowest terms mein maano, square karo, aur common factor dhoondo. Wahi contradiction hai."),
    ("A sum of squares is zero only when every one of them is zero.", "Squares ka sum tabhi zero hota hai jab har ek square zero ho."),
    ("Multiply by the bottom to get rid of the fraction.", "Neeche wale se multiply karo, fraction khatam."),
    ("p ends in a digit that isn't 0, so 2 and 5 can never both cancel.", "p ka last digit 0 nahi hai, isliye 2 aur 5 dono kabhi nahi kat sakte."),
    ("Only 2s and 5s below: the decimal ends. Anything else: it repeats.", "Neeche sirf 2 aur 5: decimal khatam hota hai. Kuch aur bhi ho: repeat hota hai."),
    ("Count the 2s and the 5s below. The bigger count is the number of decimal places.", "Neeche ke 2 aur 5 gino. Jo ginti badi hai, utne decimal places."),
    ("Count the decimal places: that many zeros go below.", "Decimal places gino: neeche utne hi zero lagte hain."),
    ("Shift by one round, subtract, and the endless part is gone.", "Ek round aage khiskao, subtract karo, endless part gayab."),
    ("Remainder 0: it ends. A remainder that comes back: it repeats.", "Remainder 0: khatam. Wahi remainder wapas aaya: repeat."),
    ("Make a right triangle whose long side is the root.", "Aisa right triangle banao jiski sabse lambi side root ho."),
    ("The bottom says how many pieces, the top how many to count.", "Neeche wala batata hai kitne tukde, upar wala kitne ginne hain."),
    ("Each digit tells the mark in the next, ten times smaller piece.", "Har digit agle, das guna chhote tukde ka nishaan batata hai."),
    ("Common factor first, then an identity, then split the middle term.", "Pehle common factor, phir identity, phir middle term todo."),
    ("Factorise first. Only whole factors cancel, never single terms.", "Pehle factorise karo. Sirf poore factors kat-te hain, akele terms kabhi nahi."),
    ("Multiply every term by the LCM, on both sides, and no fraction is left.", "Dono side ke har term ko LCM se multiply karo, koi fraction nahi bachega."),
];
fn sum(title: String, steps: Vec<Step>, answer: String, tip: &'static str) -> Option<Solved> {
    let hi = TIPS.iter().find(|x| x.0 == tip).map_or(tip, |x| x.1);
    pair(tip, hi);
    Some(Solved { title, topic: "Numbers", steps, answer, tip, of: true, ..Default::default() })
}
fn lcm(a: i128, b: i128) -> i128 {
    a / gcd(a, b).max(1) * b
}

// ---------- reading ----------

/// Lower case, plain signs, one space, (7)/(12) as 7/12.
fn norm(q: &str) -> String {
    let mut s = q.to_lowercase();
    for (a, b) in [("−", "-"), ("–", "-"), ("⁄", "/"), ("²", "^2"), ("³", "^3"), ("⁴", "^4"), ("⁵", "^5"), ("₁", "1"), ("₂", "2"), ("k_1", "k1"), ("k_2", "k2"), ("·", " × "), ("*", " × "), ("...", "…"), ("\n", " "), ("√ ", "√"), ("sqrt", "√")] {
        s = s.replace(a, b);
    }
    // brackets round a whole number beside a fraction bar
    let c: Vec<char> = s.chars().collect();
    let mut o = String::new();
    let mut i = 0;
    while i < c.len() {
        if c[i] == '(' {
            if let Some(k) = c[i..].iter().position(|x| *x == ')') {
                let inside: String = c[i + 1..i + k].iter().collect();
                let whole = !inside.is_empty() && inside.trim_start_matches('-').chars().all(|x| x.is_ascii_digit());
                if whole && (i > 0 && c[i - 1] == '/' || c.get(i + k + 1) == Some(&'/')) && !(i > 0 && (c[i - 1] == '.' || c[i - 1].is_ascii_digit())) {
                    o += &inside;
                    i += k + 1;
                    continue;
                }
            }
        }
        o.push(c[i]);
        i += 1;
    }
    o.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A decimal with the digits that repeat: 1.2(35) is 1.2353535…
#[derive(Clone, Debug, PartialEq)]
struct Dec { neg: bool, whole: String, fix: String, rep: String }
impl Dec {
    fn read(s: &str) -> Option<Dec> {
        let (neg, s) = s.strip_prefix('-').map_or((false, s), |x| (true, x));
        let (w, f) = s.split_once('.')?;
        if !w.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let whole = if w.is_empty() { "0".into() } else { w.to_string() };
        if let Some((a, b)) = f.split_once('(') {
            let b = b.strip_suffix(')')?;
            return (!b.is_empty() && (a.to_string() + b).chars().all(|c| c.is_ascii_digit())).then(|| Dec { neg, whole, fix: a.into(), rep: b.into() });
        }
        if let Some(d) = f.strip_suffix('…') {
            // 0.232323…: the shortest piece that comes again up to the end
            for len in 1..=d.len() / 2 {
                for from in 0..=d.len() - 2 * len {
                    let p = d.get(from..from + len)?;
                    if d[from..].chars().zip(p.chars().cycle()).all(|(a, b)| a == b) {
                        return Some(Dec { neg, whole, fix: d[..from].into(), rep: p.into() });
                    }
                }
            }
            return None;
        }
        (!f.is_empty() && f.chars().all(|c| c.is_ascii_digit())).then(|| Dec { neg, whole, fix: f.into(), rep: String::new() })
    }
    fn of(q: Rat) -> Option<Dec> {
        let (mut rem, d) = (q.n.abs() % q.d, q.d);
        let (mut seen, mut digits) = (vec![], String::new());
        while rem != 0 {
            if let Some(k) = seen.iter().position(|x| *x == rem) {
                return Some(Dec { neg: q.n < 0, whole: (q.n.abs() / d).to_string(), fix: digits[..k].into(), rep: digits[k..].into() });
            }
            if seen.len() > 40 {
                return None;
            }
            seen.push(rem);
            digits += &(rem * 10 / d).to_string();
            rem = rem * 10 % d;
        }
        Some(Dec { neg: q.n < 0, whole: (q.n.abs() / d).to_string(), fix: digits, rep: String::new() })
    }
    fn value(&self) -> Option<Rat> {
        let p = |n: usize| 10i128.checked_pow(n as u32);
        let all: i128 = format!("{}{}{}", self.whole, self.fix, self.rep).parse().ok()?;
        let v = if self.rep.is_empty() { r(all, p(self.fix.len())?) } else {
            let short: i128 = format!("{}{}", self.whole, self.fix).parse().ok()?;
            r(all - short, p(self.fix.len())? * (p(self.rep.len())? - 1))
        };
        Some(if self.neg { -v } else { v })
    }
    /// 1.23535…
    fn show(&self) -> String {
        self.moved(0)
    }
    /// The same after moving the point `k` places to the right.
    fn moved(&self, k: usize) -> String {
        let mut f = self.fix.clone();
        if !self.rep.is_empty() {
            while f.len() < self.fix.len().max(k) + (2 * self.rep.len()).max(3) {
                f += &self.rep;
            }
        } else {
            while f.len() < k { f.push('0') }
        }
        let w = format!("{}{}", self.whole, &f[..k]);
        let w = w.trim_start_matches('0');
        let rest = &f[k..];
        format!("{}{}{}{}{}", if self.neg { "−" } else { "" }, if w.is_empty() { "0" } else { w }, if rest.is_empty() { "" } else { "." }, rest, if self.rep.is_empty() { "" } else { "…" })
    }
}

/// Every number in the text: 3, 12.6, 1.2(35), 2/5, −3/4, 2 1/3.
fn values(s: &str) -> Vec<(String, Rat, Option<Dec>)> {
    let c: Vec<char> = s.chars().collect();
    let mut o = vec![];
    let mut i = 0;
    let digit = |i: usize| c.get(i).is_some_and(char::is_ascii_digit);
    while i < c.len() {
        let neg = c[i] == '-' && digit(i + 1) && !(i > 0 && (c[i - 1].is_alphanumeric() || c[i - 1] == ')') || i > 1 && c[i - 1] == ' ' && c[i - 2].is_alphanumeric() && c[i - 2].is_ascii_digit());
        if !(digit(i) || neg) || i > 0 && (c[i - 1].is_alphabetic() || "^√_".contains(c[i - 1])) {
            i += 1;
            continue;
        }
        let a = i;
        i += usize::from(neg);
        let whole = |mut i: usize| { while digit(i) { i += 1 } i };
        i = whole(i);
        if c.get(i) == Some(&'.') && (digit(i + 1) || c.get(i + 1) == Some(&'(') && digit(i + 2)) {
            i = whole(i + 1);
            if c.get(i) == Some(&'(') && digit(i + 1) {
                let k = whole(i + 1);
                if c.get(k) == Some(&')') { i = k + 1 }
            } else if c.get(i) == Some(&'…') {
                i += 1;
            }
            let x: String = c[a..i].iter().collect();
            if let Some(d) = Dec::read(&x) {
                if let Some(v) = d.value() {
                    o.push((d.show(), v, Some(d)));
                }
            }
            continue;
        }
        let num: String = c[a..i].iter().collect();
        let Ok(mut n) = num.parse::<i128>() else { continue };
        let mut d = 1;
        // "2 1/3"
        let mixed = c.get(i) == Some(&' ') && digit(i + 1) && { let k = whole(i + 1); c.get(k) == Some(&'/') && digit(k + 1) };
        if mixed {
            let k = whole(i + 1);
            let e = whole(k + 1);
            let (x, y) = (c[i + 1..k].iter().collect::<String>().parse::<i128>().unwrap_or(0), c[k + 1..e].iter().collect::<String>().parse::<i128>().unwrap_or(0));
            if y != 0 {
                (n, d) = ((n.abs() * y + x) * if neg { -1 } else { 1 }, y);
            }
            i = e;
        } else {
            let k = if c.get(i) == Some(&'/') { i + 1 } else if c.get(i) == Some(&' ') && c.get(i + 1) == Some(&'/') && c.get(i + 2) == Some(&' ') { i + 3 } else { 0 };
            if k > 0 && digit(k) {
                let e = whole(k);
                d = c[k..e].iter().collect::<String>().parse().unwrap_or(1);
                i = e;
            }
        }
        if d != 0 {
            o.push((if d == 1 { n.to_string() } else { format!("{n}/{d}") }.replace('-', "−"), r(n, d), None));
        }
    }
    o
}
fn count_word(w: &str) -> Option<usize> {
    ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"].iter().position(|x| *x == w).or_else(|| if w == "a" || w == "any" { None } else { w.parse().ok().filter(|n| (1..=30).contains(n)) })
}
/// "2^3 × 5" with the value 40.
fn product(s: &str) -> Option<(String, i128)> {
    let mut v = 1i128;
    let mut shown = vec![];
    for f in s.split('×') {
        let f = f.trim().trim_matches(['(', ')']);
        let (b, e) = f.split_once('^').unwrap_or((f, "1"));
        let (b, e): (i128, u32) = (b.trim().parse().ok()?, e.trim().trim_matches(['(', ')']).parse().ok()?);
        v = v.checked_mul(b.checked_pow(e)?)?;
        shown.push(if e == 1 { b.to_string() } else { format!("{b}{}", up(e)) });
    }
    Some((shown.join(" × "), v))
}
fn up(k: u32) -> String {
    k.to_string().chars().map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c as usize - 48).unwrap()).collect()
}
fn prime_power(b: i128, e: u32) -> String {
    if e == 1 { b.to_string() } else { format!("{b}{}", up(e)) }
}
fn primes(mut n: i128) -> Vec<(i128, u32)> {
    let mut o = vec![];
    let mut p = 2;
    while p * p <= n && p < 100_000 {
        let mut k = 0;
        while n % p == 0 { n /= p; k += 1 }
        if k > 0 { o.push((p, k)) }
        p += 1;
    }
    if n > 1 { o.push((n, 1)) }
    o
}
fn as_primes(n: i128) -> String {
    let p = primes(n);
    if p.is_empty() { n.to_string() } else { p.iter().map(|(b, e)| prime_power(*b, *e)).collect::<Vec<_>>().join(" × ") }
}

// ---------- which question is it ----------

/// The parts (i), (ii), … of a question, and what stands before them.
pub fn parts(q: &str) -> Option<(String, Vec<(String, String)>)> {
    const R: [&str; 12] = ["(i)", "(ii)", "(iii)", "(iv)", "(v)", "(vi)", "(vii)", "(viii)", "(ix)", "(x)", "(xi)", "(xii)"];
    let mut at = vec![];
    let mut from = 0;
    for k in R {
        let Some(i) = q[from..].find(k) else { break };
        at.push((from + i, k));
        from += i + k.len();
    }
    if at.len() < 2 {
        return None;
    }
    let p = (0..at.len()).map(|i| (at[i].1.to_string(), q[at[i].0 + at[i].1.len()..at.get(i + 1).map_or(q.len(), |x| x.0)].trim().trim_end_matches([',', ';', '.']).trim().to_string())).collect::<Vec<_>>();
    p.iter().all(|x| !x.1.is_empty()).then(|| (q[..at[0].0].trim().trim_end_matches(':').to_string(), p))
}
/// Only the wanted part: "question 3 part (v)".
pub fn only_part(q: &str, asked: &str) -> Option<String> {
    let low = asked.to_lowercase();
    let (stem, p) = parts(q)?;
    let w: Vec<&str> = low.split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty()).collect();
    let bare = |x: &str| x.trim_matches(|c: char| !c.is_alphanumeric()).to_string();
    let hit = p.iter().find(|x| w.iter().enumerate().any(|(i, y)| *y == x.0 || (i > 0 && ["part", "bhaag", "number", "no"].contains(&bare(w[i - 1]).as_str()) && bare(y) == bare(&x.0)) || y.ends_with(x.0.as_str()) && y.trim_end_matches(x.0.as_str()).chars().all(|c| c.is_ascii_digit())))?;
    Some(format!("{stem}\n{}", hit.1))
}

pub fn solve(q: &str) -> Option<Solved> {
    if let Some((stem, p)) = parts(q) {
        let done: Vec<(String, Option<Solved>)> = p.into_iter().map(|(k, x)| { let s = one(&format!("{stem} {x}")); (k, s) }).collect();
        if done.iter().all(|d| d.1.is_none()) {
            return None;
        }
        let mut o = Solved { title: "Each part, one by one".into(), topic: "Numbers", of: true, ..Default::default() };
        let (mut ans, mut left) = (vec![], vec![]);
        for (k, s) in done {
            let Some(s) = s else { left.push(k); continue };
            ans.push(format!("{k} {}", s.answer));
            if o.tip.is_empty() {
                o.tip = s.tip;
            }
            for (i, mut z) in s.steps.into_iter().enumerate() {
                if i == 0 {
                    let hi = crate::hindi::step(&z.say);
                    z.say = t(&format!("{k} {}", z.say), &format!("{k} {hi}"));
                }
                o.steps.push(z);
            }
        }
        if !left.is_empty() {
            o.trap = t(&format!("I could not work out {} exactly, so they are left out here.", left.join(", ")), &format!("{} main pakka solve nahi kar paayi, isliye yahan nahi likha.", left.join(", ")));
        }
        o.answer = ans.join("\n");
        return Some(o);
    }
    one(q)
}
fn one(q: &str) -> Option<Solved> {
    let l = norm(q);
    let l = l.as_str();
    last_place(l).or_else(|| zero_sum(l)).or_else(|| sign_of(l)).or_else(|| irrational(l)).or_else(|| between(l)).or_else(|| irrational_between(l)).or_else(|| ends(l)).or_else(|| on_line(l)).or_else(|| to_fraction(l)).or_else(|| to_decimal(l)).or_else(|| simplify(q)).or_else(|| linear(l))
}
/// Does the question ask for a proof, a reason or numbers, so that only working out a number in it is no answer?
pub fn asks_more(q: &str) -> bool {
    let l = norm(q);
    any(&l, &["prove", "show that", "justify", "give reason", "explain why", "explain your", "is it necessary", "without performing", "without actual", "how many decimal places", "number of decimal places", "terminating", "numbers between", "fractions between", "lying between", "number line", "irrational", "p/q", "p / q", "rational number in its", "rational expression", "positive or negative"])
}

// ---------- numbers between ----------

fn between(l: &str) -> Option<Solved> {
    if l.contains("irrational") || !any(l, &["rational number", "fractions between", "fraction between"]) {
        return None;
    }
    let letters = l.contains("k1") && l.contains("k2");
    let (a, b) = if letters {
        // "let a = 7/12 and b = 5/6 … write exactly five …"
        let v = values(l.split("express").next()?);
        (v.first()?.clone(), v.get(1)?.clone())
    } else {
        let tail = after(l, &["between "])?;
        let v = values(tail);
        (v.first()?.clone(), v.get(1)?.clone())
    };
    let w: Vec<&str> = l.split_whitespace().collect();
    let n = w.iter().enumerate().filter(|(_, x)| x.starts_with("number") || x.starts_with("fraction")).find_map(|(i, _)| (1..=4).find_map(|k| i.checked_sub(k).and_then(|j| count_word(w[j])))).unwrap_or(1);
    let rising = a.1 < b.1;
    let (lo, hi) = if rising { (a, b) } else { (b, a) };
    if lo.1 == hi.1 {
        return None;
    }
    let m = lcm(lo.1.d, hi.1.d);
    let (k1, k2) = (lo.1.n * (m / lo.1.d), hi.1.n * (m / hi.1.d));
    // the book's own condition may ask for a little more room
    let need = if letters && l.contains("k2 - k1 >") { n as i128 + 2 } else { n as i128 + 1 };
    let s = (need + (k2 - k1) - 1) / (k2 - k1);
    let (km, a1, a2) = (m * s, k1 * s, k2 * s);
    let f = |k: i128, d: i128| format!("{k}/{d}").replace('-', "−");
    let mut steps = vec![];
    if m > 1 || s > 1 {
        if lo.1.d != hi.1.d || s == 1 {
            steps.push(go("Write both numbers with the same denominator.", "Dono numbers ko same denominator ke saath likho.", [(&lo, k1), (&hi, k2)].iter().filter(|x| x.0 .0 != f(x.1, m)).map(|x| format!("{} = {}", x.0 .0, f(x.1, m))).collect::<Vec<_>>().join("\n")));
        }
    }
    if s > 1 {
        steps.push(go(&format!("Between {k1} and {k2} there is not enough room for {n} whole numbers. So multiply top and bottom by {s}."), &format!("{k1} aur {k2} ke beech {n} whole numbers ki jagah nahi hai. Isliye upar aur neeche {s} se multiply karo."), format!("{} = {}\n{} = {}", lo.0, f(a1, km), hi.0, f(a2, km))));
    }
    let list: Vec<i128> = (1..=n as i128).map(|i| a1 + i).collect();
    steps.push(go(&format!("Now take {n} whole numbers between {a1} and {a2} for the top. The bottom stays {km}."), &format!("Ab upar ke liye {a1} aur {a2} ke beech ke {n} whole numbers lo. Neeche {km} hi rahega."), list.iter().map(|k| f(*k, km)).collect::<Vec<_>>().join(", ")));
    let small: Vec<String> = list.iter().filter(|k| gcd(**k, km) > 1).map(|k| format!("{} = {}", f(*k, km), r(*k, km).nice())).collect();
    if !small.is_empty() {
        steps.push(go("Some of them can be written shorter.", "Inme se kuch ko chhota bhi likh sakte hain.", small.join(", ")));
    }
    if letters {
        steps.push(go(&format!("Why the condition is needed: strictly between k₁ and k₂ there are k₂ − k₁ − 1 whole numbers. We need at least n of them, so k₂ − k₁ − 1 must be n or more. If k₂ − k₁ is n or less, there are fewer than n tops to choose from. The book's condition k₂ − k₁ > n + 1 makes sure there is room, with one to spare."),
            "Condition kyun chahiye: k₁ aur k₂ ke beech k₂ − k₁ − 1 whole numbers hote hain. Humein kam se kam n chahiye, isliye k₂ − k₁ − 1 ko n ya usse zyada hona chahiye. Agar k₂ − k₁ n ya usse kam ho, toh upar ke liye n numbers milenge hi nahi. Book ki condition k₂ − k₁ > n + 1 se jagah pakki ho jaati hai, ek extra ke saath.",
            format!("k₂ − k₁ = {a2} − {a1} = {}\n{} − 1 = {} whole numbers in between", a2 - a1, a2 - a1, a2 - a1 - 1)));
    }
    let shown = list.iter().map(|k| f(*k, km)).collect::<Vec<_>>().join(", ");
    let ans = if letters { format!("a = {}, b = {}, and in between: {shown}", f(if rising { a1 } else { a2 }, km), f(if rising { a2 } else { a1 }, km)) } else { shown };
    let mut o = sum(format!("{n} rational numbers between {} and {}", lo.0, hi.0), steps, ans, "Same bottom first. Not enough room? Make the bottom bigger.")?;
    o.check = format!("Every top lies between {a1} and {a2}. Other answers are right too, because there are endlessly many.");
    pair(&o.check, &format!("Har number ka upar wala hissa {a1} aur {a2} ke beech hai. Aur bhi sahi jawab ho sakte hain, kyunki aise numbers anginat hain."));
    Some(o)
}

/// Decimals without an end and without a pattern that repeats, placed between two numbers.
fn irrational_between(l: &str) -> Option<Solved> {
    if !l.contains("irrational number") || !l.contains("between ") || any(l, &["prove", "rational and"]) {
        return None;
    }
    let v = values(after(l, &["between "])?);
    let (a, b) = (v.first()?.clone(), v.get(1)?.clone());
    let (lo, hi) = if a.1 < b.1 { (a, b) } else { (b, a) };
    if lo.1 == hi.1 || lo.1.n < 0 {
        return None;
    }
    let w: Vec<&str> = l.split_whitespace().collect();
    let n = w.iter().position(|x| *x == "irrational").and_then(|i| (1..=3).find_map(|k| i.checked_sub(k).and_then(|j| count_word(w[j])))).unwrap_or(1).min(9);
    // a short decimal t with t and t + one unit of its last place both inside
    let (t, k) = (1..8u32).find_map(|k| { let p = 10i128.pow(k); let t = (lo.1 * int(p)).n.div_euclid((lo.1 * int(p)).d) + 1; (r(t + 1, p) <= hi.1 && t % 10 != 0).then_some((t, k)) })?;
    let d = |t: i128| { let s = format!("{t:0>w$}", w = k as usize + 1); format!("{}.{}", &s[..s.len() - k as usize], &s[s.len() - k as usize..]) };
    let long = |q: &Rat| Dec::of(*q).map_or(String::new(), |d| d.show());
    let list: Vec<String> = (1..=n).map(|j| format!("{}0{j}00{j}000{j}0000{j}…", d(t))).collect();
    let steps = vec![
        go("Write both numbers as decimals.", "Dono numbers ko decimal mein likho.", [&lo, &hi].iter().map(|x| if x.0 == long(&x.1) || x.1.d == 1 { x.0.clone() } else { format!("{} = {}", x.0, long(&x.1)) }).collect::<Vec<_>>().join("\n")),
        go("Take a decimal that starts between them.", "Aisa decimal lo jo inke beech se shuru ho.", format!("{} < {} < {}", lo.0, d(t), hi.0)),
        go("Go on with one more zero each time. It never ends and no group of digits repeats, so it is irrational.", "Aage har baar ek zero zyada likho. Yeh kabhi khatam nahi hota aur koi group repeat nahi hota, isliye irrational hai.", list.join("\n")),
    ];
    let mut o = sum(format!("{n} irrational numbers between {} and {}", lo.0, hi.0), steps, list.join(", "), "Never ending and never repeating: that is irrational.")?;
    o.check = "Other answers are right too, because there are endlessly many.".into();
    pair(&o.check, "Aur bhi sahi jawab ho sakte hain, kyunki aise numbers anginat hain.");
    Some(o)
}

// ---------- proofs ----------

fn irrational(l: &str) -> Option<Solved> {
    if !l.contains("irrational") || !any(l, &["prove", "show", "proof"]) {
        return None;
    }
    let s = l.split("irrational").next()?;
    let roots: Vec<usize> = s.match_indices('√').map(|x| x.0).collect();
    let under = |i: usize| -> Option<i128> { s[i + '√'.len_utf8()..].trim_start_matches('(').chars().take_while(char::is_ascii_digit).collect::<String>().parse().ok() };
    let n = under(*roots.first()?)?;
    // √12 = 2√3
    let split = |n: i128| { let (mut out, mut f) = (1, 1); for (p, k) in primes(n) { out *= p.pow(k / 2); if k % 2 == 1 { f *= p } } (out, f) };
    let (out, f) = split(n);
    if n < 2 || f == 1 {
        return None;
    }
    // what stands round the root: "3 + 2√5"
    let w = s.trim();
    let from = w[..w.find('√')?].rfind(|c: char| !(c.is_ascii_digit() || "+-/() ".contains(c))).map_or(0, |i| i + w[i..].chars().next().map_or(1, char::len_utf8));
    let end = w.rfind('√')? + '√'.len_utf8();
    let end = end + w[end..].chars().take_while(|c| c.is_ascii_digit() || *c == ')').map(char::len_utf8).sum::<usize>();
    let what = w.get(from..end)?.trim().trim_start_matches("that").trim().to_string();
    let lone = what == format!("√{n}");
    let two = roots.len() == 2;
    if roots.len() > 2 || w[end..].trim_start().starts_with(['+', '-', '/', '×']) {
        return None;
    }
    let shown = what.replace('-', "−");
    let p = primes(f)[0].0;
    let m = f / p;
    let mut v = vec![];
    if out > 1 && lone {
        v.push(go(&format!("First make the root simple. If √{f} is irrational, then {out} times √{f} is irrational too."), &format!("Pehle root ko simple karo. Agar √{f} irrational hai, toh uska {out} guna bhi irrational hoga."), format!("√{n} = {out}√{f}")));
    }
    v.push(go(&format!("Suppose the opposite: let √{f} be rational. Then it is a fraction a/b in lowest terms, so a and b have no common factor except 1, and b is not 0."),
        &format!("Ulta maan lo: √{f} rational hai. Tab yeh lowest terms mein ek fraction a/b hai, yaani a aur b ka 1 ke alawa koi common factor nahi hai, aur b zero nahi hai."), format!("√{f} = a/b")));
    v.push(go("Square both sides and multiply by b².", "Dono side ka square karo aur b² se multiply karo.", format!("{f} = a²/b²\na² = {f}b²")));
    v.push(go(&format!("So a² can be divided by {p}. {p} is a prime number, so a can be divided by {p} too. Write a as {p}c."), &format!("Toh a² {p} se divide hota hai. {p} prime hai, isliye a bhi {p} se divide hoga. a ko {p}c likho."), format!("a = {p}c")));
    let line = if m == 1 { format!("({p}c)² = {f}b²\n{}c² = {f}b²\nb² = {p}c²", p * p) } else { format!("({p}c)² = {f}b²\n{}c² = {f}b²\n{m}b² = {p}c²", p * p) };
    v.push(go("Put this into the line above.", "Isko upar wali line mein rakho.", line));
    v.push(go(&if m == 1 { format!("Now b² can be divided by {p}, so b can be divided by {p} too.") } else { format!("Now {m}b² can be divided by {p}. {m} cannot, so b² can, and so b can be divided by {p} too.") },
        &if m == 1 { format!("Ab b² {p} se divide hota hai, isliye b bhi {p} se divide hoga.") } else { format!("Ab {m}b² {p} se divide hota hai. {m} nahi hota, isliye b² hota hai, aur b bhi {p} se divide hoga.") }, String::new()));
    v.push(go(&format!("But then {p} is a common factor of a and b. We said they have none. This is a contradiction, so √{f} is not rational. It is irrational."),
        &format!("Par phir {p} a aur b dono ka common factor hai. Humne kaha tha ki koi common factor nahi hai. Yeh contradiction hai, isliye √{f} rational nahi hai. Yeh irrational hai."), format!("√{f} is irrational")));
    if two {
        let k = under(roots[1])?;
        if what != format!("√{n} + √{k}") && what != format!("√{n}+√{k}") || split(k).1 == 1 || split(k).1 == f {
            return None;
        }
        let d = k - n;
        v.push(go(&format!("Now suppose √{n} + √{k} is a rational number r. Move √{n} over and square."), &format!("Ab maan lo √{n} + √{k} ek rational number r hai. √{n} ko doosri taraf le jao aur square karo."), format!("√{k} = r − √{n}\n{k} = r² − 2r√{n} + {n}\n√{n} = (r² {} {})/(2r)", if d < 0 { "+" } else { "−" }, d.abs())));
        v.push(go(&format!("The right side is made of rational numbers only, so √{n} would be rational. That is false."), &format!("Right side mein sirf rational numbers hain, toh √{n} bhi rational hota. Yeh galat hai."), format!("√{n} + √{k} is irrational")));
    } else if !lone {
        v.push(go(&format!("Now suppose {shown} is a rational number r. Then √{n} can be found from r with only +, −, × and ÷ of rational numbers, so √{n} would be rational."), &format!("Ab maan lo {shown} ek rational number r hai. Tab r se √{n} sirf rational numbers ke +, −, × aur ÷ se nikal aata, yaani √{n} bhi rational hota."), format!("{shown} = r")));
        v.push(go(&format!("But √{n} is irrational. So {shown} cannot be rational."), &format!("Par √{n} irrational hai. Isliye {shown} rational nahi ho sakta."), format!("{shown} is irrational")));
    }
    sum(format!("Prove that {shown} is irrational"), v, format!("{shown} is irrational (proved)"), "Suppose a/b in lowest terms, square it, and find a common factor. That is the contradiction.")
}

/// x + y + z = 0 and xy + yz + zx = 0
fn zero_sum(l: &str) -> Option<Solved> {
    let c: String = l.chars().filter(|c| !c.is_whitespace()).collect();
    let b = c.as_bytes();
    let i = (0..b.len().saturating_sub(6)).find(|&i| b[i].is_ascii_lowercase() && b[i + 1] == b'+' && b[i + 2].is_ascii_lowercase() && b[i + 3] == b'+' && b[i + 4].is_ascii_lowercase() && &b[i + 5..i + 7] == b"=0")?;
    let (x, y, z) = (b[i] as char, b[i + 2] as char, b[i + 4] as char);
    let has = |p: char, q: char| c.contains(&format!("{p}{q}")) || c.contains(&format!("{q}{p}"));
    if !(has(x, y) && has(y, z) && has(z, x) && any(l, &["show", "prove"]) && l.contains("zero")) || c.matches("=0").count() < 2 {
        return None;
    }
    let v = vec![
        go(&format!("Use the identity for the square of {x} + {y} + {z}."), &format!("{x} + {y} + {z} ke square ki identity lagao."), format!("({x} + {y} + {z})² = {x}² + {y}² + {z}² + 2({x}{y} + {y}{z} + {z}{x})")),
        go("Put in the two things that are given.", "Jo do baatein di hain, unhe rakho.", format!("0² = {x}² + {y}² + {z}² + 2 × 0\n{x}² + {y}² + {z}² = 0")),
        go("The square of a rational number is never negative. If even one of them were more than zero, the sum would be more than zero.", "Kisi rational number ka square kabhi negative nahi hota. Agar inme se ek bhi zero se bada hota, toh sum zero se bada hota.", format!("{x}² ≥ 0, {y}² ≥ 0, {z}² ≥ 0")),
        go("So each square has to be zero.", "Isliye har square zero hai.", format!("{x}² = 0, {y}² = 0, {z}² = 0\n{x} = {y} = {z} = 0")),
    ];
    sum(format!("Show that {x}, {y} and {z} are all zero"), v, format!("{x} = {y} = {z} = 0 (proved)"), "A sum of squares is zero only when every one of them is zero.")
}
/// a + 1/b = 0: is ab positive or negative?
fn sign_of(l: &str) -> Option<Solved> {
    if !l.contains("positive or negative") {
        return None;
    }
    let c: Vec<char> = l.chars().filter(|c| !c.is_whitespace()).collect();
    let i = (0..c.len().saturating_sub(6)).find(|&i| c[i].is_ascii_lowercase() && "+-".contains(c[i + 1]) && c[i + 2].is_ascii_digit() && c[i + 3] == '/' && c[i + 4].is_ascii_lowercase() && c[i + 5] == '=' && c[i + 6] == '0')?;
    let (a, plus, k, b) = (c[i], c[i + 1] == '+', c[i + 2], c[i + 4]);
    if !l.contains(&format!("{a}{b}")) && !l.contains(&format!("{b}{a}")) || k == '0' {
        return None;
    }
    let s = if plus { "+" } else { "−" };
    let val = if plus { format!("−{k}") } else { k.to_string() };
    let word = if plus { "negative" } else { "positive" };
    let v = vec![
        go(&format!("{b} is not zero, so both sides can be multiplied by {b}."), &format!("{b} zero nahi hai, isliye dono side ko {b} se multiply kar sakte hain."), format!("{a} {s} {k}/{b} = 0\n{a}{b} {s} {k} = 0")),
        go(&format!("Take the {k} to the other side."), &format!("{k} ko doosri side le jao."), format!("{a}{b} = {val}")),
        go(&format!("{val} is {word}, whatever {a} and {b} are. So {a} and {b} have {} signs.", if plus { "opposite" } else { "the same" }), &format!("{val} {word} hai, {a} aur {b} kuch bhi ho. Yaani {a} aur {b} ke signs {} hain.", if plus { "ulte" } else { "same" }), format!("{a}{b} is {word}")),
    ];
    sum(format!("Is {a}{b} positive or negative?"), v, format!("{a}{b} = {val}, so {a}{b} is {word}"), "Multiply by the bottom to get rid of the fraction.")
}
/// "… whose last non-zero digit occurs in the 4th decimal place"
fn last_place(l: &str) -> Option<Solved> {
    if !(l.contains("last non-zero digit") || l.contains("last nonzero digit")) || !l.contains("decimal place") {
        return None;
    }
    let w: Vec<&str> = l.split_whitespace().collect();
    let i = w.windows(2).position(|x| x[0] == "decimal" && x[1].starts_with("place"))?;
    const O: [&str; 10] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];
    let k: u32 = O.iter().position(|x| *x == w[i - 1]).map(|p| p as u32 + 1).or_else(|| w[i - 1].trim_end_matches(|c: char| c.is_alphabetic()).parse().ok()).filter(|k| (1..=12).contains(k))?;
    let (ten, two, five) = (prime_power(10, k), prime_power(2, k), prime_power(5, k));
    let mut v = vec![
        go(&format!("Multiply the number N by {ten}. The point moves {k} places, right behind the last digit, so we get a whole number p."), &format!("Number N ko {ten} se multiply karo. Point {k} jagah aage jaata hai, theek last digit ke baad, toh ek whole number p milta hai."), format!("{ten} × N = p\nN = p/{ten}")),
        go(&format!("The last digit of p is the digit in decimal place {k}, and that is not zero. So p is not divisible by 10."), &format!("p ka last digit wahi hai jo decimal place {k} par tha, aur woh zero nahi hai. Isliye p 10 se divide nahi hota."), format!("N = p/{ten}, p not divisible by 10")),
    ];
    let ask = l.contains("lowest form") || l.contains("lowest terms");
    let mut ans = format!("N = p/{ten} with p not divisible by 10 (shown)");
    if ask {
        v.push(go("Now the lowest form. The bottom is made of 2s and 5s only.", "Ab lowest form dekho. Neeche sirf 2 aur 5 hain.", format!("{ten} = {two} × {five}")));
        v.push(go("p is not divisible by 10, so it cannot have both 2 and 5 as factors. Only one kind of factor can cancel.", "p 10 se divide nahi hota, isliye uske factors mein 2 aur 5 dono nahi ho sakte. Sirf ek tarah ka factor kat sakta hai.", String::new()));
        v.push(go(&format!("If p has no factor 2, then {two} stays in the bottom. If p has no factor 5, then {five} stays."), &format!("Agar p mein 2 nahi hai, toh {two} neeche bacha rahta hai. Agar p mein 5 nahi hai, toh {five} bacha rahta hai."), format!("bottom divisible by {two} or by {five}")));
        let e = r(2, 10i128.pow(k));
        v.push(go("It does not have to be divisible by both. Here is an example.", "Dono se divide hona zaroori nahi hai. Ek example dekho.", format!("2/{ten} = {}/{}\n{} = {}", e.n, e.d, e.d, as_primes(e.d))));
        ans = format!("N = p/{ten}. Yes: in lowest form the denominator is always divisible by {two} or by {five}, but not always by both");
    }
    sum(format!("The last digit is in decimal place {k}"), v, ans, "p ends in a digit that isn't 0, so 2 and 5 can never both cancel.")
}

// ---------- decimals ----------

/// Does the decimal end, and after how many places? Without dividing.
fn ends(l: &str) -> Option<Solved> {
    let asks = any(l, &["without performing", "without actual", "without long division", "how many decimal places", "how many places", "number of decimal places", "after how many"]) && any(l, &["decimal", "terminat"]) || any(l, &["terminating or non", "terminates or", "will terminate", "is terminating"]) && !any(l, &["long division", "in the form of"]);
    if !asks || any(l, &["last non-zero"]) {
        return None;
    }
    let mut v = vec![];
    // the fraction itself, or only what stands below
    let (name, top, bottom, shown) = if let Some(tail) = after(l, &["denominator is ", "denominator of ", "denominator "]).filter(|x| x.trim_start().starts_with(|c: char| c.is_ascii_digit() || c == '(')) {
        let e: String = tail.chars().take_while(|c| c.is_ascii_digit() || " ×^()".contains(*c)).collect();
        let (s, d) = product(e.trim())?;
        (format!("a fraction with denominator {s}"), None, d, s)
    } else {
        // "17/(2^3 × 5^2)"
        let i = l.find("/(").filter(|i| l[..*i].ends_with(|c: char| c.is_ascii_digit()));
        if let Some(i) = i {
            let n: i128 = l[..i].rsplit(|c: char| !c.is_ascii_digit()).next()?.parse().ok()?;
            let (s, d) = product(l[i + 2..].split(')').next()?)?;
            (format!("{n}/({s})"), Some(n), d, s)
        } else {
            let (s, q, d) = values(l).into_iter().find(|x| x.0.contains('/'))?;
            if d.is_some() { return None; }
            let (a, b) = s.split_once('/')?;
            let (_, b): (&str, i128) = (a, b.parse().ok()?);
            if b != q.d {
                v.push(go("Write the fraction in lowest terms first.", "Pehle fraction ko lowest terms mein likho.", format!("{s} = {}", q.nice())));
            }
            (s, Some(q.n), q.d, String::new())
        }
    };
    let (top, bottom) = match top { Some(n) => { let q = r(n, bottom); if q.d != bottom { v.push(go("Write the fraction in lowest terms first.", "Pehle fraction ko lowest terms mein likho.", format!("{name} = {}", q.nice()))); } (Some(q.n), q.d) } None => (None, bottom) };
    let f = primes(bottom);
    if shown.is_empty() || !shown.contains('×') && !shown.contains(as_primes(bottom).as_str()) {
        v.push(go("Break the denominator into prime factors.", "Denominator ko prime factors mein todo.", format!("{bottom} = {}", as_primes(bottom))));
    }
    let other: Vec<String> = f.iter().filter(|x| x.0 != 2 && x.0 != 5).map(|x| x.0.to_string()).collect();
    if !other.is_empty() {
        let o = other.join(" and ");
        v.push(go(&format!("There is a factor other than 2 and 5: {o}. No power of 10 can be divided by it, so the decimal never ends. It repeats."), &format!("2 aur 5 ke alawa bhi factor hai: {o}. 10 ki koi power isse divide nahi hoti, isliye decimal kabhi khatam nahi hota. Woh repeat hota hai."), "non-terminating repeating"));
        return sum(format!("Does {name} end?"), v, format!("{name} is non-terminating repeating"), "Only 2s and 5s below: the decimal ends. Anything else: it repeats.");
    }
    let (a, b) = (f.iter().find(|x| x.0 == 2).map_or(0, |x| x.1), f.iter().find(|x| x.0 == 5).map_or(0, |x| x.1));
    let k = a.max(b);
    v.push(go("The only prime factors are 2 and 5, so the decimal ends. It is terminating.", "Prime factors sirf 2 aur 5 hain, isliye decimal khatam ho jaata hai. Yeh terminating hai.", String::new()));
    let (x, y) = if a > b { (5i128, a - b) } else { (2, b - a) };
    let full = prime_power(10, k);
    let by = prime_power(x, y);
    if k == 0 {
        return None;
    }
    let work = match top {
        Some(n) if y > 0 => format!("{} × {}/({bottom} × {})\n= {}/{full}", n, x.pow(y), x.pow(y), n * x.pow(y)),
        Some(n) => format!("{n}/{full}"),
        None => format!("{} × {by} = {full}", as_primes(bottom)),
    }.replace('-', "−");
    v.push(if y > 0 { go(&format!("Make the bottom a power of 10. For that multiply top and bottom by {by}."), &format!("Neeche 10 ki power banao. Iske liye upar aur neeche {by} se multiply karo."), work) } else { go("The bottom is a power of 10 already.", "Neeche pehle se 10 ki power hai.", work) });
    v.push(go(&format!("Dividing by {full} moves the point {k} places. So there are {k} decimal places."), &format!("{full} se divide karne par point {k} jagah peeche jaata hai. Isliye {k} decimal places hain."), top.and_then(|n| Dec::of(r(n, bottom))).map_or(format!("{k} decimal places"), |d| format!("{name} = {}", d.show()))));
    let end = if k == 1 { "place" } else { "places" };
    sum(format!("Does {name} end?"), v, if top.is_some() { format!("Terminating, with {k} decimal {end}") } else { format!("{k} decimal {end}") }, "Count the 2s and the 5s below. The bigger count is the number of decimal places.")
}

fn to_fraction(l: &str) -> Option<Solved> {
    let v = values(l);
    let bar = v.iter().any(|x| x.2.as_ref().is_some_and(|d| !d.rep.is_empty()));
    if !(any(l, &["p/q", "p / q"]) || bar && any(l, &["fraction", "rational", "express", "convert", "write"])) {
        return None;
    }
    let d = v.into_iter().find_map(|x| x.2)?;
    let q = d.value()?;
    let (n, k) = (d.fix.len(), d.rep.len());
    let whole = |s: &str| { let s = s.trim_start_matches('0'); if s.is_empty() { "0".to_string() } else { s.to_string() } };
    if d.rep.is_empty() {
        let ten = 10i128.checked_pow(n as u32)?;
        let top = whole(&format!("{}{}", d.whole, d.fix));
        let m = if d.neg { "−" } else { "" };
        let mut s = vec![go(&format!("There {} {n} decimal {}, so put {ten} below and leave out the point.", if n == 1 { "is" } else { "are" }, if n == 1 { "place" } else { "places" }), &format!("{n} decimal {} hain, isliye neeche {ten} likho aur point hata do.", if n == 1 { "place" } else { "places" }), format!("{} = {m}{top}/{ten}", d.show()))];
        let t: i128 = top.parse().ok()?;
        let g = gcd(t, ten);
        if g > 1 {
            s.push(go(&format!("Divide top and bottom by {g}."), &format!("Upar aur neeche {g} se divide karo."), format!("{m}{top}/{ten} = {}", q.nice())));
        }
        return sum(format!("{} as p/q", d.show()), s, format!("{} = {}", d.show(), q.nice()), "Count the decimal places: that many zeros go below.");
    }
    let x = Dec { neg: false, ..d.clone() };
    let (a, b) = (10i128.checked_pow(n as u32)?, 10i128.checked_pow((n + k) as u32)?);
    let (u, w) = (whole(&format!("{}{}{}", d.whole, d.fix, d.rep)), whole(&format!("{}{}", d.whole, d.fix)));
    let mut s = vec![go(&format!("Call the number x. The {} {} for ever.", if k == 1 { format!("digit {}", x.rep) } else { format!("digits {}", x.rep) }, if k == 1 { "repeats" } else { "repeat" }), &format!("Number ko x bolo. {} baar baar aata hai.", x.rep), format!("x = {}", x.show()))];
    if n > 0 {
        s.push(go(&format!("Multiply by {a}, so that only the repeating part stands behind the point."), &format!("{a} se multiply karo, taaki point ke baad sirf repeat hone wala part rahe."), format!("{a}x = {}", x.moved(n))));
    }
    s.push(go(&format!("Multiply x by {b} as well, one whole round further."), &format!("x ko {b} se bhi multiply karo, yaani ek poora round aage."), format!("{b}x = {}", x.moved(n + k))));
    let nine = b - a;
    let diff = u.parse::<i128>().ok()? - w.parse::<i128>().ok()?;
    let first = if a == 1 { "x".to_string() } else { format!("{a}x") };
    s.push(go("Subtract the two lines. The endless parts are the same, so they cancel.", "Dono lines ko subtract karo. Kabhi na khatam hone wale parts same hain, isliye kat jaate hain.", format!("{b}x − {first} = {u} − {w}\n{nine}x = {diff}")));
    let g = gcd(diff, nine);
    s.push(if g > 1 { go(&format!("Divide by {nine}, then divide top and bottom by {g}."), &format!("{nine} se divide karo, phir upar aur neeche {g} se divide karo."), format!("x = {diff}/{nine} = {}", q.abs().nice())) } else { go(&format!("Divide by {nine}."), &format!("{nine} se divide karo."), format!("x = {diff}/{nine}")) });
    sum(format!("{} as p/q", d.show()), s, format!("{} = {}", d.show(), q.nice()), "Shift by one round, subtract, and the endless part is gone.")
}

fn to_decimal(l: &str) -> Option<Solved> {
    if !(any(l, &["decimal form", "decimal expansion", "long division", "as a decimal", "into decimal", "in decimal", "terminating decimal"]) && !l.contains("p/q")) {
        return None;
    }
    let (s, q, _) = values(l).into_iter().find(|x| x.0.contains('/') && x.2.is_none())?;
    let d = Dec::of(q)?;
    let (n, m) = (q.n.abs(), q.d);
    let mut v = vec![];
    if q.d == 1 {
        return None;
    }
    if s.replace('−', "-") != format!("{}/{}", q.n, q.d) {
        v.push(go("Write the fraction in lowest terms first.", "Pehle fraction ko lowest terms mein likho.", format!("{s} = {}", q.nice())));
    }
    if n < m {
        v.push(go(&format!("{n} is smaller than {m}, so write 0 and the point."), &format!("{n}, {m} se chhota hai, isliye 0 aur point likho."), String::new()));
    } else {
    v.push(go(&format!("Divide {n} by {m}. {m} goes into {n} {} times. Write that and the point.", n / m), &format!("{n} ko {m} se divide karo. {m}, {n} mein {} baar jaata hai. Woh aur point likho.", n / m), format!("{n} = {m} × {} + {}", n / m, n % m)));
    }
    let mut rem = n % m;
    let mut lines = vec![];
    let all = d.fix.len() + d.rep.len();
    for _ in 0..all.min(12) {
        let x = rem * 10;
        lines.push(format!("{x} ÷ {m} = {}, remainder {}", x / m, x % m));
        rem = x % m;
    }
    v.push(go("Now bring down a 0 each time and go on dividing the remainder.", "Ab har baar ek 0 neeche lao aur remainder ko divide karte jao.", lines.join("\n")));
    let end = d.rep.is_empty();
    v.push(if end { go("The remainder is 0, so the division ends. The decimal is terminating.", "Remainder 0 aa gaya, isliye division khatam. Decimal terminating hai.", format!("{s} = {}", d.show())) }
        else { go(&format!("The remainder {rem} was there before, so from here the same digits come again and again: {}. The decimal is non-terminating repeating.", d.rep), &format!("Remainder {rem} pehle bhi aaya tha, isliye yahan se wahi digits baar baar aayenge: {}. Decimal non-terminating repeating hai.", d.rep), format!("{s} = {}", d.show())) });
    sum(format!("{s} as a decimal"), v, format!("{s} = {} ({})", d.show(), if end { "terminating" } else { "non-terminating repeating" }), "Remainder 0: it ends. A remainder that comes back: it repeats.")
}

fn on_line(l: &str) -> Option<Solved> {
    if !l.contains("number line") || !any(l, &["locate", "represent", "show", "mark", "plot", "visuali"]) {
        return None;
    }
    if let Some(i) = l.find('√') {
        let n: i128 = l[i + '√'.len_utf8()..].chars().take_while(char::is_ascii_digit).collect::<String>().parse().ok()?;
        let (a, b) = (1..60i128).flat_map(|a| (1..=a).map(move |b| (a, b))).find(|(a, b)| a * a + b * b == n)?;
        let v = vec![
            go(&format!("Write {n} as a sum of two squares."), &format!("{n} ko do squares ke sum mein likho."), format!("{n} = {a}² + {b}²")),
            go(&format!("On the number line go from 0 to {a}. Call the point A. At A draw a line of length {b} straight up, to the point B."), &format!("Number line par 0 se {a} tak jao. Is point ko A bolo. A par seedhi upar {b} lambi line khincho, point B tak."), format!("OA = {a}, AB = {b}")),
            go("Join 0 to B. By Pythagoras this line has the length we want.", "0 ko B se jodo. Pythagoras se is line ki length wahi hai jo humein chahiye.", format!("OB = √({a}² + {b}²) = √{n}")),
            go("Put the compass at 0, open it up to B, and draw an arc down to the number line. It cuts the line at the point.", "Compass ko 0 par rakho, B tak kholo, aur arc number line tak khincho. Jahan kaate, wahi point hai.", format!("√{n} ≈ {}", crate::maths::num((n as f64).sqrt()))),
        ];
        return sum(format!("√{n} on the number line"), v, format!("√{n} is the point where the arc meets the line, at about {}", crate::maths::num(((n as f64).sqrt() * 1000.0).round() / 1000.0)), "Make a right triangle whose long side is the root.");
    }
    let (s, q, d) = values(after(l, &["number line"]).filter(|x| !values(x).is_empty()).unwrap_or(l)).into_iter().next()?;
    let mut v = vec![];
    let Some(d) = d else {
        if q.d == 1 {
            return None;
        }
        let lo = q.n.div_euclid(q.d);
        let k = q.n.rem_euclid(q.d);
        v.push(go(&format!("{s} lies between the whole numbers {lo} and {}.", lo + 1), &format!("{s} whole numbers {lo} aur {} ke beech hai.", lo + 1), format!("{lo} < {} < {}", q.nice(), lo + 1).replace('-', "−")));
        v.push(go(&format!("Divide the part from {lo} to {} into {} equal pieces.", lo + 1, q.d), &format!("{lo} se {} tak ke hisse ko {} barabar tukdon mein baanto.", lo + 1, q.d), format!("each piece = 1/{}", q.d)));
        v.push(go(&format!("Count {k} pieces from {lo} to the right. That mark is {s}."), &format!("{lo} se right ki taraf {k} tukde gino. Wahi nishaan {s} hai."), format!("{lo} + {k}/{} = {}", q.d, q.nice()).replace('-', "−")));
        return sum(format!("{s} on the number line"), v, format!("{s} is mark number {k} of {} between {lo} and {}", q.d, lo + 1).replace('-', "−"), "The bottom says how many pieces, the top how many to count.");
    };
    if d.neg {
        return None;
    }
    let digits: String = d.fix.clone() + &d.rep.repeat(4);
    let depth = if d.rep.is_empty() { d.fix.len() } else { (d.fix.len() + d.rep.len()).max(3) };
    let mut from = d.whole.clone();
    for i in 0..depth {
        let c = digits.as_bytes()[i] - b'0';
        let width = 10i128.pow(i as u32);
        let lo: i128 = from.replace('.', "").parse().ok()?;
        let up = r(lo + 1, width);
        let up = Dec::of(up)?;
        let up = if i == 0 { up.whole.clone() } else { format!("{}.{:0<w$}", up.whole, up.fix, w = i) };
        let next = if i == 0 { format!("{from}.{c}") } else { format!("{from}{c}") };
        let last = i + 1 == depth;
        let (en, hi) = if last && d.rep.is_empty() {
            (format!("Divide the part from {from} to {up} into 10 equal pieces. Mark number {c} is {s}."), format!("{from} se {up} tak ke hisse ko 10 barabar tukdon mein baanto. Nishaan number {c} hi {s} hai."))
        } else {
            (format!("Divide the part from {from} to {up} into 10 equal pieces. The number lies just after mark number {c}. Enlarge that piece."), format!("{from} se {up} tak ke hisse ko 10 barabar tukdon mein baanto. Number nishaan {c} ke theek baad hai. Us tukde ko bada karke dekho."))
        };
        v.push(go(&en, &hi, if last && d.rep.is_empty() { format!("{s} is at mark {c}") } else { format!("{next} < {s}") }));
        from = next;
    }
    let ans = if d.rep.is_empty() { { let a = from[..from.len() - 1].trim_end_matches('.').to_string(); let w = 10i128.pow(depth as u32 - 1); let n: i128 = a.replace('.', "").parse().ok()?; format!("{s} is mark number {} between {a} and {}", digits.as_bytes()[depth - 1] - b'0', Dec::of(r(n + 1, w)).map_or(String::new(), |u| u.show())) } } else {
        v.push(go("The digits go on for ever, so the piece gets smaller and smaller around one point.", "Digits kabhi khatam nahi hote, isliye tukda ek point ke aas paas chhota hota jaata hai.", format!("{s} = {}", q.nice())));
        format!("{s} lies just after {from}, and it is exactly {}", q.nice())
    };
    sum(format!("{s} on the number line"), v, ans, "Each digit tells the mark in the next, ten times smaller piece.")
}

// ---------- fractions of polynomials ----------

type Mono = Vec<(char, u32)>;
#[derive(Clone, PartialEq, Debug)]
struct Poly(BTreeMap<Mono, Rat>);
impl Poly {
    fn num(q: Rat) -> Poly {
        let mut m = BTreeMap::new();
        if q.n != 0 { m.insert(vec![], q); }
        Poly(m)
    }
    fn var(c: char) -> Poly {
        Poly([(vec![(c, 1)], int(1))].into())
    }
    fn plus(&self, o: &Poly, k: Rat) -> Poly {
        let mut m = self.0.clone();
        for (x, c) in &o.0 {
            let e = m.entry(x.clone()).or_insert(int(0));
            *e = *e + *c * k;
        }
        m.retain(|_, c| c.n != 0);
        Poly(m)
    }
    fn times(&self, o: &Poly) -> Poly {
        let mut p = Poly(BTreeMap::new());
        for (a, x) in &self.0 {
            for (b, y) in &o.0 {
                let mut m: BTreeMap<char, u32> = a.iter().copied().collect();
                b.iter().for_each(|(c, k)| *m.entry(*c).or_default() += k);
                p = p.plus(&Poly([(m.into_iter().collect::<Mono>(), *x * *y)].into()), int(1));
            }
        }
        p
    }
    fn vars(&self) -> Vec<char> {
        let mut v: Vec<char> = self.0.keys().flatten().map(|x| x.0).collect();
        v.sort();
        v.dedup();
        v
    }
    fn deg(&self) -> u32 {
        self.0.keys().map(|m| m.iter().map(|x| x.1).sum()).max().unwrap_or(0)
    }
    fn at(&self, f: &dyn Fn(char) -> f64) -> f64 {
        self.0.iter().map(|(m, c)| c.f() * m.iter().map(|(v, k)| f(*v).powi(*k as i32)).product::<f64>()).sum()
    }
    /// The terms from the highest power down, in the order they are written.
    fn terms(&self) -> Vec<(Mono, Rat)> {
        let vars = self.vars();
        let mut t: Vec<(Mono, Rat)> = self.0.iter().map(|(m, c)| (m.clone(), *c)).collect();
        let key = |m: &Mono| (m.iter().map(|x| x.1).sum::<u32>(), vars.iter().map(|v| m.iter().find(|x| x.0 == *v).map_or(0, |x| x.1)).collect::<Vec<_>>());
        t.sort_by(|a, b| key(&b.0).cmp(&key(&a.0)));
        t
    }
    fn show(&self) -> String {
        let mut t = self.terms();
        // 5z − 2y rather than −2y + 5z
        if t.first().is_some_and(|x| x.1.n < 0) {
            if let Some(i) = t.iter().position(|x| x.1.n > 0) {
                let x = t.remove(i);
                t.insert(0, x);
            }
        }
        if t.is_empty() {
            return "0".into();
        }
        let mut o = String::new();
        for (i, (m, c)) in t.iter().enumerate() {
            o += match (i == 0, c.n < 0) { (true, true) => "−", (true, false) => "", (_, true) => " − ", _ => " + " };
            let a = c.abs();
            if a != int(1) || m.is_empty() { o += &a.nice(); }
            for (v, k) in m { o.push(*v); if *k > 1 { o += &up(*k); } }
        }
        o
    }
    /// Exact division, or None.
    fn over(&self, d: &Poly) -> Option<Poly> {
        // plain alphabetical order is an order of monomials that division needs
        let vars = { let mut v = self.vars(); v.extend(d.vars()); v.sort(); v.dedup(); v };
        let key = |m: &Mono| vars.iter().map(|v| m.iter().find(|x| x.0 == *v).map_or(0, |x| x.1)).collect::<Vec<u32>>();
        let lead = |p: &Poly| p.0.iter().max_by_key(|x| key(x.0)).map(|x| (key(x.0), *x.1));
        let (dk, dc) = lead(d)?;
        let (mut rest, mut q) = (self.clone(), Poly(BTreeMap::new()));
        for _ in 0..200 {
            let Some((k, c)) = lead(&rest) else { return Some(q) };
            if k.iter().zip(&dk).any(|(a, b)| a < b) {
                return None;
            }
            let m: Mono = vars.iter().zip(k.iter().zip(&dk)).filter(|(_, (a, b))| a > b).map(|(v, (a, b))| (*v, a - b)).collect();
            let t = Poly([(m, c / dc)].into());
            rest = rest.plus(&t.times(d), int(-1));
            q = q.plus(&t, int(1));
        }
        None
    }
    /// Whole numbers without a common factor and a positive first term, and the number taken out.
    fn clean(&self) -> (Rat, Poly) {
        let d = self.0.values().fold(1, |a, c| lcm(a, c.d));
        let g = self.0.values().fold(0, |a, c| gcd(a, c.n * (d / c.d)));
        let mut k = r(g.max(1), d);
        // more plus signs than minus signs; if it is even, the first term is positive
        let minus = self.0.values().filter(|c| c.n < 0).count() * 2;
        if minus > self.0.len() || minus == self.0.len() && self.terms().first().is_some_and(|x| x.1.n < 0) { k = -k; }
        (k, Poly(self.0.iter().map(|(m, c)| (m.clone(), *c / k)).collect()))
    }
}
/// A number times factors with their powers.
struct Factored { k: Rat, f: Vec<(Poly, u32)> }
fn divisors(n: i128) -> Vec<i128> {
    let n = n.abs();
    (1..=n.min(200)).filter(|d| n % d == 0).flat_map(|d| [d, -d]).collect()
}
fn factor(p: &Poly) -> Option<Factored> {
    let (k, mut rest) = p.clean();
    let mut f: Vec<(Poly, u32)> = vec![];
    // single letters
    for v in rest.vars() {
        let x = Poly::var(v);
        let mut n = 0;
        while let Some(q) = rest.over(&x) { rest = q; n += 1 }
        if n > 0 { f.push((x, n)) }
    }
    'more: while rest.deg() > 1 {
        let vars = rest.vars();
        if vars.len() > 3 {
            return None;
        }
        // the numbers a linear factor can have, from the pure powers and the last number
        let mut choice: Vec<Vec<i128>> = vars.iter().map(|v| {
            let top = rest.0.iter().filter(|(m, _)| m.len() == 1 && m[0].0 == *v).max_by_key(|(m, _)| m[0].1);
            let mut c = top.map_or(vec![1, -1, 2, -2, 3, -3], |x| divisors(x.1.n));
            c.push(0);
            c
        }).collect();
        choice.push(rest.0.get(&vec![]).map_or(vec![0], |c| divisors(c.n)));
        let total: usize = choice.iter().map(Vec::len).product();
        if total > 60_000 {
            return None;
        }
        for mut i in 0..total {
            let c: Vec<i128> = choice.iter().map(|o| { let x = o[i % o.len()]; i /= o.len(); x }).collect();
            // one of each pair L and −L, without a common factor, and not only a letter or a number
            let first = c[..vars.len()].iter().find(|x| **x != 0).copied().unwrap_or(0);
            if first <= 0 || c.iter().filter(|x| **x != 0).count() < 2 || c.iter().fold(0, |a, x| gcd(a, *x)) != 1 {
                continue;
            }
            // is it zero wherever the factor is?
            let j = c[..vars.len()].iter().position(|x| *x != 0)?;
            let zero = [(1.3, 0.7), (-0.4, 2.1)].iter().all(|(a, b)| {
                let mut x: Vec<f64> = (0..vars.len()).map(|i| a + b * i as f64).collect();
                let s: f64 = c[vars.len()] as f64 + (0..vars.len()).filter(|i| *i != j).map(|i| c[i] as f64 * x[i]).sum::<f64>();
                x[j] = -s / c[j] as f64;
                rest.at(&|v| x[vars.iter().position(|y| *y == v).unwrap()]).abs() < 1e-6 * (1.0 + rest.0.values().map(|c| c.f().abs()).fold(0.0, f64::max))
            });
            if !zero {
                continue;
            }
            let mut l = Poly::num(int(c[vars.len()]));
            for (v, k) in vars.iter().zip(&c) { l = l.plus(&Poly::var(*v), int(*k)) }
            let l = l.clean().1;
            let mut n = 0;
            while let Some(q) = rest.over(&l) { rest = q; n += 1 }
            if n > 0 {
                f.push((l, n));
                continue 'more;
            }
        }
        break;
    }
    let (k2, rest) = rest.clean();
    let k = k * k2;
    if rest.deg() > 0 {
        match f.iter_mut().find(|x| x.0 == rest) { Some(x) => x.1 += 1, None => f.push((rest, 1)) }
    }
    Some(Factored { k, f })
}
impl Factored {
    fn show(&self) -> String {
        let one = self.f.len() == 1 && self.f[0].1 == 1 && self.k.abs() == int(1);
        let mut o = String::new();
        if self.k != int(1) || self.f.is_empty() {
            o += &if self.k == int(-1) && !self.f.is_empty() { "−".into() } else { self.k.nice() };
        }
        for (p, n) in &self.f {
            let s = p.show();
            let s = if p.0.len() > 1 && (!one || self.k != int(1)) { format!("({s})") } else { s };
            o += &s;
            if *n > 1 { o += &up(*n); }
        }
        o
    }
    fn back(&self) -> Poly {
        self.f.iter().fold(Poly::num(self.k), |a, (p, n)| (0..*n).fold(a, |a, _| a.times(p)))
    }
}
/// Reads "3p^2 - 3pq", "(x + 1)(x - 2)^2", "(a)/(b)": a top and a bottom.
fn read_ratio(s: &str) -> Option<(Poly, Poly)> {
    struct P { c: Vec<char>, i: usize }
    type F = (Poly, Poly);
    fn skip(p: &mut P) { while p.c.get(p.i) == Some(&' ') { p.i += 1 } }
    fn add(p: &mut P) -> Option<F> {
        skip(p);
        let mut a: Option<F> = None;
        loop {
            skip(p);
            let mut k = int(1);
            match p.c.get(p.i) { Some('+') => p.i += 1, Some('-') => { p.i += 1; k = int(-1) } _ if a.is_none() => {} _ => return a }
            let b = mul(p)?;
            a = Some(match a {
                None => (Poly::num(int(0)).plus(&b.0, k), b.1),
                Some(a) if a.1 == b.1 => (a.0.plus(&b.0, k), a.1),
                Some(a) => (a.0.times(&b.1).plus(&b.0.times(&a.1), k), a.1.times(&b.1)),
            });
        }
    }
    fn mul(p: &mut P) -> Option<F> {
        let mut a = pow(p)?;
        loop {
            skip(p);
            match p.c.get(p.i) {
                Some('×') => { p.i += 1; let b = pow(p)?; a = (a.0.times(&b.0), a.1.times(&b.1)) }
                Some('/') | Some('÷') => { p.i += 1; let b = pow(p)?; if b.0 .0.is_empty() { return None; } a = (a.0.times(&b.1), a.1.times(&b.0)) }
                Some(c) if c.is_alphanumeric() || *c == '(' => { let b = pow(p)?; a = (a.0.times(&b.0), a.1.times(&b.1)) }
                _ => return Some(a),
            }
        }
    }
    fn pow(p: &mut P) -> Option<F> {
        skip(p);
        let one = Poly::num(int(1));
        let a = match *p.c.get(p.i)? {
            '(' => { p.i += 1; let a = add(p)?; skip(p); (p.c.get(p.i) == Some(&')')).then_some(())?; p.i += 1; a }
            c if c.is_ascii_digit() => { let s = p.i; while p.c.get(p.i).is_some_and(char::is_ascii_digit) { p.i += 1 } (Poly::num(int(p.c[s..p.i].iter().collect::<String>().parse().ok()?)), one) }
            c if c.is_ascii_lowercase() => { p.i += 1; (Poly::var(c), one) }
            _ => return None,
        };
        if p.c.get(p.i) != Some(&'^') { return Some(a); }
        p.i += 1;
        let br = p.c.get(p.i) == Some(&'(');
        p.i += usize::from(br);
        let s = p.i;
        while p.c.get(p.i).is_some_and(char::is_ascii_digit) { p.i += 1 }
        let k: u32 = p.c[s..p.i].iter().collect::<String>().parse().ok()?;
        if br { (p.c.get(p.i) == Some(&')')).then_some(())?; p.i += 1; }
        (k <= 9).then_some(())?;
        let up = |x: &Poly| (0..k).fold(Poly::num(int(1)), |b, _| b.times(x));
        Some((up(&a.0), up(&a.1)))
    }
    let mut p = P { c: s.chars().collect(), i: 0 };
    let a = add(&mut p)?;
    skip(&mut p);
    (p.i == p.c.len()).then_some(a)
}
/// "(a)/(b)" -> "a" and "b", split at the fraction bar that stands outside all brackets.
fn halves(e: &str) -> Option<(String, String)> {
    let mut d = 0;
    let i = e.char_indices().find(|(_, c)| { d += (*c == '(') as i32 - (*c == ')') as i32; d == 0 && *c == '/' })?.0;
    Some((e[..i].trim().to_string(), e[i + 1..].trim().to_string()))
}
/// The brackets that are multiplied: "((x + 1)(x + 2))" has two.
fn brackets(s: &str) -> Vec<Poly> {
    let mut s = s.trim();
    loop {
        let (mut d, mut from, mut o) = (0, 0, vec![]);
        for (i, c) in s.char_indices() {
            if c == '(' { if d == 0 { if !s[from..i].trim().is_empty() { return vec![]; } from = i; } d += 1 }
            if c == ')' { d -= 1; if d == 0 { o.push(&s[from + 1..i]); from = i + 1 } }
        }
        if d != 0 || !s[from..].trim().is_empty() {
            return vec![];
        }
        if o.len() == 1 { s = o[0].trim(); continue; }
        return o.iter().filter_map(|p| read_ratio(p).map(|p| p.0)).collect();
    }
}
/// x/3 + x/5 = 16/15: multiply everything by the LCM, the way it is taught.
fn linear(l: &str) -> Option<Solved> {
    if any(l, &["prove", "show that", "graph", " and "]) || !l.contains('/') || l.matches('=').count() != 1 {
        return None;
    }
    let e = formula(l)?;
    let (a, b) = e.split_once('=')?;
    // the terms of a side, each a letter or number part over a plain number
    let terms = |s: &str| -> Option<Vec<(Poly, i128)>> {
        let (mut d, mut cur, mut o) = (0, String::new(), vec![]);
        for c in s.trim().chars() {
            d += (c == '(') as i32 - (c == ')') as i32;
            if d == 0 && "+-".contains(c) && !cur.trim().is_empty() && !cur.trim_end().ends_with(['/', '×', '(']) { o.push(std::mem::take(&mut cur)); }
            cur.push(c);
        }
        o.push(cur);
        o.iter().map(|t| { let (n, d) = read_ratio(t.trim().trim_start_matches('+'))?; let d = d.0.get(&vec![]).copied().filter(|_| d.deg() == 0)?; let n = Poly::num(int(0)).plus(&n, int(1) / d); let k = n.0.values().fold(1, |a, c| lcm(a, c.d)); Some((n, k)) }).collect()
    };
    let (x, y) = (terms(a)?, terms(b)?);
    let vars: Vec<char> = { let mut v: Vec<char> = x.iter().chain(&y).flat_map(|t| t.0.vars()).collect(); v.sort(); v.dedup(); v };
    let [c] = vars[..] else { return None };
    if x.iter().chain(&y).any(|t| t.0.deg() > 1) {
        return None;
    }
    let m = x.iter().chain(&y).fold(1, |a, t| lcm(a, t.1));
    if m == 1 {
        return None;
    }
    let line = |t: &[(Poly, i128)]| { let mut o = String::new(); for (i, (p, _)) in t.iter().enumerate() { let s = Poly::num(int(0)).plus(p, int(m)).show(); o += &match (i, s.strip_prefix('−')) { (0, _) => s.clone(), (_, Some(r)) => format!(" − {r}"), _ => format!(" + {s}") }; } o };
    let all = |t: &[(Poly, i128)]| t.iter().fold(Poly::num(int(0)), |a, p| a.plus(&p.0, int(m)));
    let (p, q) = (all(&x), all(&y));
    let (k, n) = (|p: &Poly| p.0.get(&vec![(c, 1)]).copied().unwrap_or(int(0)), |p: &Poly| p.0.get(&vec![]).copied().unwrap_or(int(0)));
    let (kk, nn) = (k(&p) - k(&q), n(&q) - n(&p));
    if kk.n == 0 {
        return None;
    }
    let ans = nn / kk;
    let pretty = |s: &str| s.trim().replace('-', "−").replace("^2", "²");
    let one = format!("{} = {}", line(&x), line(&y));
    let mut v = vec![go(&format!("The denominators have the LCM {m}. Multiply every term by {m}, and the fractions are gone."), &format!("Denominators ka LCM {m} hai. Har term ko {m} se multiply karo, fractions khatam."), format!("{} = {}\n{one}", pretty(a), pretty(b)))];
    let two = format!("{} = {}", p.show(), q.show());
    if two != one {
        v.push(go("Put the like terms together.", "Ek jaise terms ko jodo.", two.clone()));
    }
    let three = format!("{} = {}", Poly::num(int(0)).plus(&Poly::var(c), kk).show(), nn.nice());
    if three != two {
        v.push(go(&format!("Bring the {c} terms to the left and the numbers to the right."), &format!("{c} wale terms left mein aur numbers right mein lao."), three));
    }
    if kk != int(1) {
        v.push(go(&format!("Divide both sides by {}.", kk.nice()), &format!("Dono side ko {} se divide karo.", kk.nice()), format!("{c} = {}{}", if nn.d == 1 && kk.d == 1 && gcd(nn.n, kk.n) != 1 && kk.n > 0 { format!("{}/{} = ", nn.nice(), kk.nice()) } else { String::new() }, ans.nice())));
    }
    let put = |t: &[(Poly, i128)]| t.iter().fold(int(0), |a, p| a + p.0 .0.get(&vec![(c, 1)]).copied().unwrap_or(int(0)) * ans + p.0 .0.get(&vec![]).copied().unwrap_or(int(0)));
    let (u, w) = (put(&x), put(&y));
    if u != w {
        return None;
    }
    let mut o = sum(format!("Solve {} = {}", pretty(a), pretty(b)), v, format!("{c} = {}", ans.nice()), "Multiply every term by the LCM, on both sides, and no fraction is left.")?;
    o.topic = "Algebra";
    o.check = format!("Put {c} = {} back in: left side {}, right side {}. They match.", ans.nice(), u.nice(), w.nice());
    Some(o)
}
/// The longest run of maths in a question.
fn formula(l: &str) -> Option<String> {
    let word = |w: &str| { let b: String = w.chars().filter(|c| c.is_alphabetic()).collect(); let pure = w.trim_matches(|c: char| ",.:;?()".contains(c)).chars().all(|c| c.is_alphabetic()); pure && (b.len() > 3 || ["the", "is", "if", "to", "and", "of", "are", "in", "not", "for", "it", "by", "or", "as", "a", "an", "be", "that", "find", "its"].contains(&b.as_str())) };
    let w: Vec<&str> = l.split_whitespace().collect();
    let mut best = String::new();
    for run in w.split(|x| word(x)) {
        let s = run.join(" ");
        let s = s.trim_matches(|c: char| ",.:;? ".contains(c)).to_string();
        if s.len() > best.len() { best = s }
    }
    (!best.is_empty()).then_some(best)
}
/// Two numbers that multiply to one thing and add to another, for a quadratic.
fn split_words(p: &Poly) -> Option<(String, String)> {
    let v = p.vars();
    if p.deg() != 2 || v.is_empty() || v.len() > 2 || p.0.len() != 3 {
        return None;
    }
    let g = |m: Mono| p.0.get(&m).copied();
    let (a, b, c) = if v.len() == 1 { (g(vec![(v[0], 2)])?, g(vec![(v[0], 1)])?, g(vec![])?) } else { (g(vec![(v[0], 2)])?, g(vec![(v[0], 1), (v[1], 1)])?, g(vec![(v[1], 2)])?) };
    let (x, s) = ((a * c).n, b.n);
    let m = (-200..=200i128).find(|m| m * (s - m) == x)?;
    let f = |k: i128| k.to_string().replace('-', "−");
    let (en, hi) = (format!("Two numbers that multiply to {} and add to {}: {} and {}.", f(x), f(s), f(m), f(s - m)), format!("Do numbers jinka product {} ho aur sum {} ho: {} aur {}.", f(x), f(s), f(m), f(s - m)));
    Some((en, hi))
}
fn how(p: &Poly, f: &Factored) -> Option<(String, String)> {
    let linear = |i: usize| f.f.get(i).is_some_and(|x| x.0.deg() == 1);
    let lead = p.clean().1;
    if f.f.len() == 1 && f.f[0].1 == 3 && linear(0) {
        return Some(("This is the cube identity: a³ − 3a²b + 3ab² − b³ = (a − b)³.".into(), "Yeh cube ki identity hai: a³ − 3a²b + 3ab² − b³ = (a − b)³.".into())).filter(|_| f.f[0].0.terms().iter().any(|t| t.1.n < 0)).or(Some(("This is the cube identity: a³ + 3a²b + 3ab² + b³ = (a + b)³.".into(), "Yeh cube ki identity hai: a³ + 3a²b + 3ab² + b³ = (a + b)³.".into())));
    }
    if f.f.len() == 1 && f.f[0].1 == 2 && linear(0) {
        return Some(("This is a perfect square.".into(), "Yeh ek perfect square hai.".into()));
    }
    if lead.0.len() == 2 && lead.deg() % 2 == 0 && lead.0.values().any(|c| c.n < 0) {
        return Some(("Use a² − b² = (a − b)(a + b).".into(), "a² − b² = (a − b)(a + b) lagao.".into()));
    }
    if lead.deg() == 3 && lead.0.len() == 4 && lead.vars().len() == 3 {
        return Some(("Use a³ + b³ + c³ − 3abc = (a + b + c)(a² + b² + c² − ab − bc − ca).".into(), "a³ + b³ + c³ − 3abc = (a + b + c)(a² + b² + c² − ab − bc − ca) lagao.".into()));
    }
    let k = p.clean().0.abs();
    split_words(&lead).map(|(e, h)| if k == int(1) { (e, h) } else { (format!("Take {} out first. {e}", k.nice()), format!("Pehle {} common lo. {h}", k.nice())) })
}
fn simplify(q: &str) -> Option<Solved> {
    let l = norm(q);
    let factorise = any(&l, &["factorise", "factorize", "resolve into factors"]);
    if !factorise && !any(&l, &["simplify", "rational expression", "lowest terms", "reduce"]) {
        return None;
    }
    let tail = l.rsplit(':').next().filter(|x| x.contains('/') || factorise && x.chars().any(|c| c.is_ascii_digit())).unwrap_or(&l);
    let e = formula(tail)?;
    if e.contains(['=', '√', '.', '…']) {
        return None;
    }
    let (a, b) = read_ratio(&e)?;
    let mut vars = a.vars();
    vars.extend(b.vars());
    vars.sort();
    vars.dedup();
    if vars.is_empty() || a.0.is_empty() {
        return None;
    }
    let (x, y) = (factor(&a)?, factor(&b)?);
    if x.back() != a || y.back() != b {
        return None;
    }
    let step = |p: &Poly, f: &Factored, en: &str, hi: &str| {
        let show = format!("{}\n= {}", p.show(), f.show());
        let mut s = match how(p, f) { Some((e, h)) => go(&format!("{en} {e}"), &format!("{hi} {h}"), show.clone()), None => go(en, hi, show) };
        if p.show() == f.show() { s.show = p.show(); }
        s
    };
    if factorise {
        // one letter is done by the older method, step by step
        if vars.len() < 2 || b.deg() > 0 || x.f.iter().map(|f| f.1).sum::<u32>() + u32::from(x.k.abs() != int(1)) < 2 {
            return None;
        }
        let mut o = sum(format!("Factorise {}", a.show()), vec![step(&a, &x, "Find the factors.", "Factors nikaalo.")], x.show(), "Common factor first, then an identity, then split the middle term.")?;
        o.topic = "Algebra";
        o.check = format!("Multiply the brackets: they give {} again.", a.show());
        return Some(o);
    }
    if b.vars().is_empty() {
        return None;
    }
    // cancel what stands above and below
    let (mut n, mut d) = (Factored { k: x.k / y.k, f: x.f.clone() }, Factored { k: int(1), f: y.f.clone() });
    let mut gone = vec![];
    for f in &mut n.f {
        if let Some(g) = d.f.iter_mut().find(|g| g.0 == f.0) {
            let k = f.1.min(g.1);
            f.1 -= k;
            g.1 -= k;
            let s = f.0.show();
            gone.push(format!("{}{}", if f.0 .0.len() > 1 { format!("({s})") } else { s }, if k > 1 { up(k) } else { String::new() }));
        }
    }
    n.f.retain(|f| f.1 > 0);
    d.f.retain(|f| f.1 > 0);
    // parts that could still share something hidden
    if n.f.iter().any(|f| f.0.deg() > 1) && d.f.iter().any(|f| f.0.deg() > 1) && n.f.iter().chain(&d.f).any(|f| f.0.deg() > 3) {
        return None;
    }
    d.k = int(n.k.d);
    n.k = int(n.k.n);
    // a minus sign goes into a bracket
    if n.k.n < 0 {
        if let Some(f) = n.f.iter_mut().find(|f| f.1 % 2 == 1 && f.0 .0.len() > 1 && f.0 .0.values().any(|c| c.n < 0)) {
            f.0 = Poly::num(int(0)).plus(&f.0, int(-1));
            n.k = -n.k;
        }
    }
    let low = d.f.is_empty() && d.k == int(1);
    let wrap = |f: &Factored| { let s = f.show(); if (f.f.len() + usize::from(f.k != int(1))) > 1 || f.f.len() == 1 && f.f[0].0 .0.len() > 1 && !s.starts_with('(') { format!("({s})") } else { s } };
    let ans = if low { n.show() } else { format!("{}/{}", wrap(&n), wrap(&d)) };
    // the result has to have the same value as the question
    for s in [0.37, 1.61] {
        let v = |c: char| s + 0.83 * (c as u32 - 96) as f64;
        let (p, q) = (a.at(&v) / b.at(&v), n.back().at(&v) / d.back().at(&v));
        if !(p - q).is_finite() || (p - q).abs() > 1e-6 * (1.0 + p.abs()) {
            return None;
        }
    }
    // "(x² + x − 6)(x² − 7x + 12)" is factorised bracket by bracket
    let sides = halves(&e);
    let side = |i: usize, p: &Poly, f: &Factored, en: &str, hi: &str| {
        let g = brackets(sides.as_ref().map_or("", |s| if i == 0 { &s.0 } else { &s.1 }));
        if g.len() < 2 || g.iter().fold(Poly::num(int(1)), |a, b| a.times(b)) != *p {
            return step(p, f, en, hi);
        }
        let mut lines = vec![];
        for q in &g {
            if let Some(f) = factor(q) {
                if f.show() != q.show() { lines.push(format!("{} = {}", q.show(), f.show())); }
            }
        }
        go(&format!("{en} Take one bracket at a time."), &format!("{hi} Ek ek bracket lo."), lines.join("\n"))
    };
    let mut v = vec![side(0, &a, &x, "Factorise the top.", "Upar wale ko factorise karo."), side(1, &b, &y, "Factorise the bottom.", "Neeche wale ko factorise karo.")];
    if gone.is_empty() {
        v.push(go("Top and bottom have no common factor, so nothing cancels. It is in its simplest form.", "Upar aur neeche koi common factor nahi hai, isliye kuch nahi kat-ta. Yeh pehle se simplest form mein hai.", ans.clone()));
    } else {
        v.push(go(&format!("Cancel what is above and below: {}. {} not zero, because the bottom is not zero.", gone.join(" and "), if gone.len() == 1 { "It is" } else { "They are" }), &format!("Jo upar aur neeche dono mein hai, use kaato: {}. Yeh zero nahi hai, kyunki neeche zero nahi hai.", gone.join(" aur ")), ans.clone()));
    }
    let mut o = sum("Simplify the fraction".into(), v, String::new(), "Factorise first. Only whole factors cancel, never single terms.")?;
    o.answer = ans;
    o.topic = "Algebra";
    Some(o)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn a(q: &str) -> String {
        solve(q).unwrap_or_else(|| panic!("not solved: {q}")).answer
    }
    #[test]
    fn page_65() {
        assert_eq!(a("Find 6 rational numbers between 3 and 4."), "22/7, 23/7, 24/7, 25/7, 26/7, 27/7");
        assert_eq!(a("Find 5 rational numbers between 2/5 and 3/5."), "13/30, 14/30, 15/30, 16/30, 17/30");
        assert_eq!(a("Find 5 rational numbers between 1/6 and 2/5."), "6/30, 7/30, 8/30, 9/30, 10/30");
        assert_eq!(a("Let a and b be two non-zero rational numbers such that a + 1/b = 0. Without assigning any numerical values, determine whether ab is positive or negative. Justify your answer."), "ab = −1, so ab is negative");
        let s = a("A rational number has a terminating decimal expansion whose last non-zero digit occurs in the 4th decimal place. Show that such a number can be written in the form p/10^4, where p is an integer not divisible by 10. Is it necessary that the denominator of this rational number, when written in the lowest form, is divisible by 2^4 or 5^4? Give reasons.");
        assert!(s.contains("Yes") && s.contains("2⁴ or by 5⁴"), "{s}");
        assert_eq!(a("Without performing division, determine whether the decimal expansion of 18/125 is terminating or non-terminating. If it terminates, state the number of decimal places."), "Terminating, with 3 decimal places");
        assert_eq!(a("A rational number in its lowest form has denominator 2^3 × 5. How many decimal places will its decimal expansion have? Explain your answer."), "3 decimal places");
        let s = a("Let a = 7/12 and b = 5/6. Express both a and b in the form (k_1)/m and (k_2)/m where k_1, k_2 and m are integers and k_2 - k_1 > 6. Using the same denominator m, write exactly five distinct rational numbers lying between a and b keeping an integer numerator. Explain why the condition k_2 - k_1 > n + 1 is necessary to find n such rational numbers between the two rational numbers a and b using this method.");
        assert_eq!(s, "a = 21/36, b = 30/36, and in between: 22/36, 23/36, 24/36, 25/36, 26/36");
        assert_eq!(a("Three rational numbers x, y, z satisfy x + y + z = 0 and xy + yz + zx = 0. Show that all the rational numbers x, y, z must be simultaneously zero."), "x = y = z = 0 (proved)");
    }
    #[test]
    fn decimals() {
        assert_eq!(a("Convert the following rational numbers in the form of a terminating decimal or non-terminating and repeating decimal, whichever the case may be, by the process of long division:\n(i) 3/50\n(ii) 2/9"), "(i) 3/50 = 0.06 (terminating)\n(ii) 2/9 = 0.222… (non-terminating repeating)");
        let q = "Convert the following decimal numbers in the form of p/q.\n(i) 12.6 (ii) 0.0120 (iii) 3.0(52) (iv) 1.2(35) (v) 0.(23) (vi) 2.0(5) (vii) 2.12(5) (viii) 3.12(5) (ix) 2.(1625)";
        let want = [(126, 10), (12, 1000), (3022, 990), (1223, 990), (23, 99), (185, 90), (1913, 900), (2813, 900), (21623, 9999)];
        for (l, (n, d)) in a(q).lines().zip(want) {
            assert!(l.ends_with(&format!("= {}", r(n, d).nice())), "{l} {n}/{d}");
        }
        for (q, w) in [("Express 0.333... in the form p/q", "0.333… = 1/3"), ("Show that 1.272727... can be expressed in the form p/q", "1.2727… = 14/11"), ("express 0.2353535... in p/q form", "0.23535… = 233/990"), ("write -0.75 in the form p/q", "−0.75 = −3/4"),
            ("Write 13/11 in decimal form", "13/11 = 1.1818… (non-terminating repeating)"), ("Without actually performing the long division, state whether 13/3125 will have a terminating decimal expansion or not", "Terminating, with 5 decimal places"), ("After how many decimal places will 43/(2^4 × 5^3) terminate?", "Terminating, with 4 decimal places"), ("without actual division find if 6/15 is terminating or non-terminating", "Terminating, with 1 decimal place")] {
            assert_eq!(a(q), w, "{q}");
        }
        assert!(a("Is 29/343 terminating or non-terminating? Answer without performing division").contains("non-terminating"));
        assert!(a("Locate the following rational numbers on the number line.\n(i) 0.532 (ii) 1.1(5)").contains("just after 1.155") && a("represent √5 on the number line").contains("2.236") && a("Represent 7/4 on the number line").contains("mark number 3 of 4 between 1 and 2"));
    }
    #[test]
    fn proofs() {
        assert_eq!(a("Find an irrational number between 1/7 and 2/7"), "0.1501001000100001…");
        assert_eq!(a("Find two irrational numbers between 0.5 and 0.55"), "0.5101001000100001…, 0.5102002000200002…");
        for q in ["Prove that √5 is an irrational number.", "Prove that 3 + 2√5 is irrational", "Show that √12 is irrational", "prove √6 is irrational", "Prove that √2 + √3 is irrational"] {
            let s = solve(q).unwrap_or_else(|| panic!("{q}"));
            assert!(s.answer.ends_with("is irrational (proved)") && s.steps.len() > 5, "{q}: {}", s.answer);
        }
        assert!(solve("Prove that √9 is irrational").is_none() && solve("Prove that √(2) + √8 is irrational").is_none());
        assert!(asks_more("Prove that √5 is an irrational number.") && !asks_more("Find 2/5 of 30"));
    }
    #[test]
    fn fractions_in_equations() {
        for (q, w) in [("If x/3 + x/5 = 16/15, find the rational number x.", "x = 2"), ("Solve x/2 - 1/5 = x/3 + 1/4", "x = 27/10"), ("solve (x + 1)/2 = (2x - 3)/5", "x = −11"), ("Solve 2x/3 + 1 = 7x/15 + 3", "x = 10")] {
            assert_eq!(solve(q).unwrap_or_else(|| panic!("{q}")).answer, w, "{q}");
        }
    }
    #[test]
    fn exercise_4_5() {
        let q = "Simplify the following rational expressions assuming that the expressions in the denominators are not equal to zero:\n(i) (3p^2 - 3pq - 18q^2)/(p^2 + 3pq - 10q^2)\n(ii) (n^3 - 3n^2m + 3nm^2 - m^3)/(5m^2 - 10mn + 5n^2)\n(iii) (w^3 - v^3 + x^3 + 3wvx)/(w^2 + v^2 + x^2 - 2wv - 2vx + 2wx)\n(iv) (4y^2 - 20yz + 25z^2)/((25z^2 - 4y^2))\n(v) ((x^2 + x - 6)(x^2 - 7x + 12))/((x^2 - 6x + 8)(x^2 - 9))\n(vi) (p^4 - 16)/(p^2 - 4p + 4)";
        let s = a(q);
        let l: Vec<&str> = s.lines().collect();
        assert_eq!(l.len(), 6, "{s}");
        assert_eq!(l[4], "(v) 1");
        assert!(l[3].contains("(5z − 2y)/(2y + 5z)"), "{}", l[3]);
        assert!(l[5].contains("(p + 2)(p² + 4)") && l[5].ends_with("/(p − 2)"), "{}", l[5]);
        println!("{s}");
        assert_eq!(a("Simplify (x^2 - 9)/(x + 3)"), "x − 3");
        assert_eq!(a("Factorise 4x^2 + 12xy + 9y^2"), "(2x + 3y)²");
        assert_eq!(only_part(q, "solve question 1 part (vi)").unwrap().lines().last(), Some("(p^4 - 16)/(p^2 - 4p + 4)"));
        assert_eq!(only_part(q, "1(ii) solve karo").unwrap().lines().last(), Some("(n^3 - 3n^2m + 3nm^2 - m^3)/(5m^2 - 10mn + 5n^2)"));
    }
}
