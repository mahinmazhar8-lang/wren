//! The written answer to a question, as it stands in the chat.
fn main() {
    let s = wren_core::solve::solve(&std::env::args().nth(1).unwrap()).unwrap();
    println!("{}", wren_core::tutor::worked_hi(&s, wren_core::lesson::Style::Normal));
}
