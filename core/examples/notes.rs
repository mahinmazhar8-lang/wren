//! Draws the handmade notes of a lesson: `notes <lesson> <folder>`.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut l = wren_core::lesson::find_for(&a[1], wren_core::hindi::Lang::Hinglish).expect("lesson");
    if let Some(c) = a.get(3).and_then(|c| c.parse().ok()) {
        l.class = c;
    }
    for (i, p) in wren_core::tutor::note_pages(&l, wren_core::lesson::Style::Normal).iter().enumerate() {
        std::fs::write(format!("{}/note{}.png", a[2], i + 1), p).unwrap();
    }
}
