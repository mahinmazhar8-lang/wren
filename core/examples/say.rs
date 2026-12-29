//! How lines are spoken: one line in, one line out.
fn main() {
    for l in std::io::stdin().lines().map_while(Result::ok) {
        println!("{l}\n   {}", wren_core::hindi::spoken(&l));
    }
}
