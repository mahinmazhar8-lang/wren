fn main() {
    for q in std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap().lines() {
        if let Some(s) = wren_core::solve::solve(q) {
            println!("# {q} [{}]", s.topic);
            s.steps.iter().for_each(|x| println!("  {} | {} | {}", x.say, x.show.replace('\n', " // "), x.why));
        } else { println!("# {q} NONE") }
    }
}
