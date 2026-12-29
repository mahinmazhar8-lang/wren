//! Times making a lesson video: `film <lesson> <folder with the voice> <out.mp4> [english]`.
use std::{sync::{Arc, Mutex}, time::Instant};
use wren_core::{hindi::Lang, lesson::{self, Style}, solve, tutor, video, voice, work};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let lang = if a.len() > 4 { Lang::English } else { Lang::Hinglish };
    // a lesson by its name, or a question to work out
    let l = std::fs::read_to_string(&a[1]).ok().and_then(|t| work::teach(&t)).map(|s| tutor::solved_lesson_hi(&s, 3, Lang::Hinglish)).or_else(|| lesson::question(&a[1], lang).or_else(|| lesson::find_for(&a[1], lang))).or_else(|| solve::solve(&a[1]).map(|s| if lang.is_hi() { tutor::solved_lesson_hi(&s, 3, lang) } else { tutor::solved_lesson(&s, 3) })).expect("lesson");
    let worked = l.worked;
    // "-" instead of the voice: only the picture, to look at quickly
    let me = (a[2] != "-").then(|| Mutex::new(voice::Speech::load(a[2].as_ref()).unwrap()));
    let voice: tutor::Voice = Arc::new(move |l, out| {
        let Some(me) = &me else { return false };
        let mut v = me.lock().unwrap();
        v.pace = if worked { voice::CAREFUL } else { voice::THEORY };
        v.say(l.text, Style::Normal, lang, voice::FIRST, &|| false).unwrap().is_some_and(|t| std::fs::write(out, t.to_wav()).is_ok())
    });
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
    std::fs::write(format!("{}.txt", a[3]), f.said.iter().map(|s| format!("{:.2}\t{:.2}\t{}\n", s.0, s.1, s.2)).collect::<String>()).unwrap();
}
