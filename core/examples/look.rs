//! Asks the photo model directly: `look <model.gguf> <eyes.gguf> <photo> <file with prompts, split by ===>`.
use wren_core::{catalog::Catalog, engine::{Chat, Event}};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let c = Catalog::bundled();
    let mut m = Chat::load(a[1].as_ref(), c.get("desi").unwrap().chat.as_ref().unwrap()).unwrap();
    let b = std::fs::read(&a[3]).unwrap();
    for p in std::fs::read_to_string(&a[4]).unwrap().split("\n===\n") {
        let q = m.params.turn("user", &format!("<__media__>\n{}", p.trim())) + &m.params.answer_start();
        let mut o = String::new();
        m.see(a[2].as_ref(), &b, &q, 420, &mut |e| { if let Event::Text(t) = e { o += t } false }).unwrap();
        println!("--- {}\n{o}", p.trim());
    }
}
