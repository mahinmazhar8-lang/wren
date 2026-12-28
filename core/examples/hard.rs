//! What the exact solver does with a list of questions, one on each line: the answer, or with "say" what the Hinglish film says.
use wren_core::{hindi, lesson::Style, solve, tutor};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    for q in std::fs::read_to_string(&a[1]).unwrap().lines() {
        let Some(s) = solve::solve(q) else { println!("Q {q}\n  NOT SOLVED"); continue };
        println!("Q {q}\n  = {} | {} steps", s.answer, s.steps.len());
        if a.len() > 2 {
            for b in tutor::script(&tutor::solved_lesson_hi(&s, 1, hindi::Lang::Hinglish), Style::Normal) {
                println!("  [{}] {}\n     {}", b.vis.replace('\n', " / "), b.say, hindi::spoken(&b.say));
            }
        }
    }
}
