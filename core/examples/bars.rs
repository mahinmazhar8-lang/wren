//! Shows the bars over digits found in photos: `bars <photo>… [out.png]`.
fn main() {
    for f in std::env::args().skip(1) {
        let t = std::time::Instant::now();
        let g = wren_core::bars::Grey::read(&std::fs::read(&f).unwrap()).unwrap();
        let b = wren_core::bars::find(&g);
        println!("{f} {}x{} {:.0?} {:?}", g.w, g.h, t.elapsed(), b.iter().map(|b| (b.at.0, b.at.1, b.under, b.digits)).collect::<Vec<_>>());
        if let Some(p) = g.cut(&b).filter(|_| !b.is_empty()) { std::fs::write(format!("{f}.bars.png"), p).unwrap() }
    }
}
