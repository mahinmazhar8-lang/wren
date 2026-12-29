//! Every Hinglish word of the lessons and how it is spoken, except those that `say.txt` and `say-hi.txt` fix.
use std::collections::{BTreeMap, BTreeSet};
use wren_core::{hindi, lesson};
fn main() {
    let fixed: BTreeSet<&str> = [include_str!("../assets/say.txt"), include_str!("../assets/say-hi.txt")].iter().flat_map(|f| f.lines()).filter_map(|l| l.split_whitespace().next()).collect();
    let mut m: BTreeMap<String, usize> = BTreeMap::new();
    for l in lesson::hinglish() {
        for t in l.points.iter().flat_map(|p| [&p.more, &p.say, &p.key_line]).chain([&l.hook, &l.remember, &l.tip.1, &l.roast]).chain(l.quiz.iter().flat_map(|q| [&q.ask, &q.why])) {
            for w in t.split(|c: char| !c.is_ascii_alphabetic()).filter(|w| w.len() > 1 && !fixed.contains(w.to_lowercase().as_str())) {
                *m.entry(w.to_lowercase()).or_default() += 1;
            }
        }
    }
    let say = |w: &str| hindi::spoken(&format!("mera {w} hai")).replace("मेरा ", "").replace(" है", "").trim_end_matches(['.', ' ']).to_string();
    println!("{} words", m.len());
    println!("{}", m.keys().map(|w| format!("{w}={}", say(w))).collect::<Vec<_>>().join(" "));
}
