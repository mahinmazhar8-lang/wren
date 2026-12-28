//! Prints every line the Hinglish lesson videos say, one per breath, for recording ahead of time.
use wren_core::{hindi, lesson::{self, Style}, tutor, voice};
fn main() {
    let mut seen = std::collections::HashSet::new();
    for l in lesson::hinglish() {
        for s in [Style::Normal, Style::Kid] {
            for b in tutor::script(l, s) {
                for x in voice::breaths(&hindi::spoken(&b.say)) {
                    if seen.insert(x.clone()) {
                        println!("{}\t{x}", b.joke as u8);
                    }
                }
            }
        }
    }
}
