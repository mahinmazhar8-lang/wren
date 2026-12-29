//! Checks how the Hinglish of the lessons is spoken: words the voice would read as English, then new words and their spelling.
use std::collections::{BTreeMap, BTreeSet};
use wren_core::{hindi, lesson};
fn main() {
    let old: BTreeSet<String> = include_str!("../assets/hinglish.txt").to_lowercase().split(|c: char| !c.is_ascii_alphabetic()).map(String::from).collect();
    let (mut left, mut new) = (BTreeSet::new(), BTreeMap::new());
    for l in lesson::hinglish() {
        for t in l.points.iter().flat_map(|p| [&p.more, &p.say, &p.key, &p.key_line]).chain(l.quiz.iter().flat_map(|q| [&q.ask, &q.why, &q.right])).chain([&l.tip.1, &l.hook, &l.remember]) {
            for w in hindi::spoken(t).split(|c: char| !c.is_ascii_alphabetic()).filter(|w| !w.is_empty()) {
                left.insert(w.to_string());
            }
            for w in t.split(|c: char| !c.is_ascii_alphabetic()).filter(|w| w.len() > 1 && !old.contains(&w.to_lowercase())) {
                new.entry(w.to_lowercase()).or_insert_with(|| hindi::spoken(&format!("mera {} hai", w.to_lowercase())).replace("मेरा ", "").replace(" है", ""));
            }
        }
    }
    for t in include_str!("../assets/tours.txt").lines().filter_map(|l| l.split_once(" | ")) {
        for w in hindi::spoken(t.1).split(|c: char| !c.is_ascii_alphabetic()).filter(|w| !w.is_empty()) {
            left.insert(w.to_string());
        }
    }
    println!("LEFT {} {}", left.len(), left.into_iter().collect::<Vec<_>>().join(" "));
    println!("NEW {} {}", new.len(), new.iter().filter(|(_, d)| !d.chars().any(|c| c.is_ascii_alphabetic())).map(|(w, d)| format!("{w}={d}")).collect::<Vec<_>>().join(" "));
}
