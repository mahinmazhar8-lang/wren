//! Asks the chat model directly: `raw <model.gguf> <file with prompts, split by a line of ===>`.
use wren_core::{catalog::Catalog, engine::{Chat, Event}, hindi};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let c = Catalog::bundled();
    let mut m = Chat::load(a[1].as_ref(), c.get("desi").unwrap().chat.as_ref().unwrap()).unwrap();
    for p in std::fs::read_to_string(&a[2]).unwrap().split("\n===\n") {
        let q = m.params.turn("user", p.trim()) + &m.params.answer_start();
        let mut o = String::new();
        m.generate(&q, 500, Some(0.0), &mut |e| { if let Event::Text(t) = e { o += t } false }).unwrap();
        println!("--- {}\n{o}", p.lines().next().unwrap_or(""));
        if hindi::has_deva(&o) { println!("=> {}", hindi::latin(&o)); }
    }
}
