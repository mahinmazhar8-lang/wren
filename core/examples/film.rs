//! Times making a lesson video: `film <lesson> <voice file> <out.mp4>`.
use std::{sync::Arc, time::Instant};
use wren_core::{hindi::Lang, lesson::{self, Style}, recorded, tutor, video};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let l = lesson::find_for(&a[1], Lang::Hinglish).expect("lesson");
    let pack = recorded::Pack::open(a[2].as_ref()).unwrap();
    let voice: tutor::Voice = Arc::new(move |l, out| pack.say(l.text, Style::Normal).is_some_and(|t| std::fs::write(out, t.to_wav()).is_ok()));
    let (t, mut v, mut ready, mut parts) = (Instant::now(), 0.0, 0.0, vec![]);
    let f = tutor::video(&l, Style::Normal, &voice, 0.25, &std::env::temp_dir(), &mut |e| if let video::Early::Part { bytes, seconds, total, codec } = e {
        parts.extend(bytes);
        if seconds / total >= 0.4 && ready == 0.0 {
            ready = t.elapsed().as_secs_f32();
            println!("{codec}: {:.0}% to watch after {ready:.2} s", seconds / total * 100.0);
        }
    }, &mut |p| { if p <= 0.25 { v = t.elapsed().as_secs_f32() } false }).unwrap().unwrap();
    println!("{}: {:.0} s film, voice {v:.2} s, all {:.2} s, {} bytes", l.title, f.seconds, t.elapsed().as_secs_f32(), f.mp4.len());
    std::fs::write(&a[3], &f.mp4).unwrap();
    std::fs::write(format!("{}.parts.mp4", a[3]), &parts).unwrap();
}
