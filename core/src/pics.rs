//! Real pictures for the lessons: photos and diagrams that ship inside the app, each with the name of its maker.
//! All of them are in the public domain, CC0 or CC BY, so they may be used in an app with adverts.
use crate::lesson::Lesson;
use std::{collections::HashMap, sync::{Arc, OnceLock}};
use tiny_skia::{Pixmap, PremultipliedColorU8};

static DATA: &[u8] = include_bytes!("../assets/pics.bin");

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Photo {
    /// A JPEG or PNG file.
    pub data: Arc<[u8]>,
    pub credit: String,
    /// Parts to point at: name, and where it is (0 to 1).
    pub spots: Vec<(String, f32, f32)>,
    /// Good enough for the front page.
    pub best: bool,
}
struct Row {
    at: (usize, usize),
    credit: &'static str,
    spots: Vec<(String, f32, f32)>,
    best: bool,
}
/// pics.txt: lesson|point|length|credit|name@x,y;name@x,y|*
fn table() -> &'static HashMap<(&'static str, usize), Row> {
    static T: OnceLock<HashMap<(&'static str, usize), Row>> = OnceLock::new();
    T.get_or_init(|| {
        let mut from = 0;
        include_str!("../assets/pics.txt").lines().filter_map(|l| {
            let p: Vec<&'static str> = l.split('|').collect();
            let n: usize = p.get(2)?.parse().ok()?;
            let at = (from, from + n);
            from += n;
            let spots = p.get(4).unwrap_or(&"").split(';').filter_map(|s| {
                let (name, xy) = s.split_once('@')?;
                let (x, y) = xy.split_once(',')?;
                Some((name.to_lowercase(), x.parse::<f32>().ok()? / 100.0, y.parse::<f32>().ok()? / 100.0))
            }).collect();
            Some(((p[0], p[1].parse::<usize>().ok()?.checked_sub(1)?), Row { at, credit: p.get(3).copied().unwrap_or(""), spots, best: p.get(5) == Some(&"*") }))
        }).collect()
    })
}
/// The picture for one idea of a lesson: its own, one found for it, or none.
pub fn of(l: &Lesson, i: usize) -> Option<Photo> {
    if let Some(p) = l.photos.iter().find(|p| p.0 == i) {
        return Some(p.1.clone());
    }
    let from = if l.from.is_empty() { &l.title } else { &l.from };
    let i = l.points.get(i).map_or(i, |p| p.place.unwrap_or(i));
    table().iter().find(|(k, _)| k.0 == from && k.1 == i).map(|(_, r)| Photo { data: DATA[r.at.0..r.at.1].into(), credit: r.credit.into(), spots: r.spots.clone(), best: r.best })
}
/// One step of a walk through a diagram: a place to circle or a way to draw, and what is said meanwhile.
pub type Stop = (Vec<(f32, f32)>, String);
/// The walk through the diagram of a lesson's idea, in the language of the lesson.
pub fn tour(l: &Lesson, i: usize) -> &'static [Stop] {
    static T: OnceLock<[HashMap<String, Vec<Stop>>; 2]> = OnceLock::new();
    let t = T.get_or_init(|| {
        // the places are written once, with the Hinglish; the English lines follow in the same order
        let english: HashMap<&str, Vec<&str>> = include_str!("../assets/tours-en.txt").trim_start_matches("# ").split("\n# ").filter_map(|b| { let mut l = b.lines(); Some((l.next()?, l.collect())) }).collect();
        let mut m: HashMap<String, Vec<Stop>> = HashMap::new();
        let mut n: HashMap<String, Vec<Stop>> = HashMap::new();
        let mut same = vec![];
        for b in format!("\n{}", include_str!("../assets/tours.txt")).split("\n# ").skip(1) {
            let mut lines = b.lines();
            let head = lines.next().unwrap_or("");
            if let Some((a, b)) = head.split_once(" = ") {
                same.push((a.to_string(), b.to_string()));
                continue;
            }
            let v = lines.filter_map(|x| {
                let (at, say) = x.split_once(" | ")?;
                let p: Option<Vec<(f32, f32)>> = at.split('>').map(|q| { let (x, y) = q.split_once(',')?; Some((x.trim().parse::<f32>().ok()? / 100.0, y.trim().parse::<f32>().ok()? / 100.0)) }).collect();
                Some((p?, say.trim().to_string()))
            }).collect();
            let v: Vec<Stop> = v;
            if let Some(e) = english.get(head).filter(|e| e.len() == v.len()) {
                n.insert(head.to_string(), v.iter().zip(e).map(|(s, e)| (s.0.clone(), e.to_string())).collect());
            }
            m.insert(head.to_string(), v);
        }
        for (a, b) in same {
            for x in [&mut m, &mut n] {
                if let Some(v) = x.get(&b).cloned() {
                    x.insert(a.clone(), v);
                }
            }
        }
        [m, n]
    });
    // a picture found on the internet is another one
    if l.photos.iter().any(|p| p.0 == i) {
        return &[];
    }
    let from = if l.from.is_empty() { &l.title } else { &l.from };
    let i = l.points.get(i).map_or(i, |p| p.place.unwrap_or(i));
    t[usize::from(!l.lang.is_hi())].get(&format!("{from}|{}", i + 1)).map_or(&[], Vec::as_slice)
}
pub fn count() -> usize {
    table().len()
}
impl Photo {
    pub fn pixels(&self) -> Option<Pixmap> {
        let (rgb, w, h) = if self.data.starts_with(&[0xff, 0xd8]) { jpeg(&self.data)? } else { png(&self.data)? };
        let mut p = Pixmap::new(w as u32, h as u32)?;
        for (o, c) in p.pixels_mut().iter_mut().zip(rgb.chunks_exact(3)) {
            *o = PremultipliedColorU8::from_rgba(c[0], c[1], c[2], 255)?;
        }
        Some(p)
    }
}
fn jpeg(b: &[u8]) -> Option<(Vec<u8>, usize, usize)> {
    use zune_jpeg::{zune_core::{bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions}, JpegDecoder};
    let mut d = JpegDecoder::new_with_options(ZCursor::new(b), DecoderOptions::default().set_max_width(6000).set_max_height(6000).jpeg_set_out_colorspace(ColorSpace::RGB));
    let v = d.decode().ok()?;
    let (w, h) = d.dimensions()?;
    (v.len() == w * h * 3).then_some((v, w, h))
}
fn png(b: &[u8]) -> Option<(Vec<u8>, usize, usize)> {
    let mut d = png::Decoder::new(b);
    d.set_transformations(png::Transformations::normalize_to_color8());
    let mut r = d.read_info().ok()?;
    if r.info().width.max(r.info().height) > 6000 {
        return None;
    }
    let mut v = vec![0; r.output_buffer_size()];
    let i = r.next_frame(&mut v).ok()?;
    let n = i.color_type.samples();
    // see-through parts stand on white paper
    let rgb = v[..i.buffer_size()].chunks_exact(n).flat_map(|p| {
        let (c, a) = match n { 1 => ([p[0]; 3], 255), 2 => ([p[0]; 3], p[1]), 3 => ([p[0], p[1], p[2]], 255), _ => ([p[0], p[1], p[2]], p[3]) };
        c.map(|c| ((c as u32 * a as u32 + 255 * (255 - a as u32)) / 255) as u8)
    }).collect();
    Some((rgb, i.width as usize, i.height as usize))
}
