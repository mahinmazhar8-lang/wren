//! Sound, picture and the MP4 file, all made on the phone.
use crate::{board::{self, Film}, R};
use openh264::{encoder::{BitRate, Complexity, Encoder, EncoderConfig, FrameRate, IntraFramePeriod, RateControlMode, UsageType}, formats::YUVSource, OpenH264API};
use std::{sync::{atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed}, mpsc}, time::Duration};

pub const FPS: u32 = 24;
pub const RATE: u32 = 24_000;

/// One channel of sound.
#[derive(Clone, Default)]
pub struct Track {
    pub rate: u32,
    pub pcm: Vec<i16>,
}
impl Track {
    pub fn new() -> Track {
        Track { rate: RATE, pcm: vec![] }
    }
    pub fn seconds(&self) -> f32 {
        self.pcm.len() as f32 / self.rate as f32
    }
    pub fn silence(&mut self, s: f32) {
        self.pcm.resize(self.pcm.len() + (s * self.rate as f32) as usize, 0);
    }
    /// Reads a WAV file, any rate, one or two channels, and brings it to ours.
    pub fn wav(b: &[u8]) -> Option<Track> {
        if b.len() < 44 || &b[..4] != b"RIFF" {
            return None;
        }
        let u32_ = |i: usize| b.get(i..i + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap()));
        let u16_ = |i: usize| b.get(i..i + 2).map(|x| u16::from_le_bytes(x.try_into().unwrap()));
        let (mut i, mut fmt, mut data) = (12, None, None);
        while i + 8 <= b.len() {
            let n = u32_(i + 4)? as usize;
            match &b[i..i + 4] {
                b"fmt " => fmt = Some((u16_(i + 8)?, u16_(i + 10)?, u32_(i + 12)?, u16_(i + 22)?)),
                // a stream's length may be unknown when the header is written
                b"data" => data = Some(&b[i + 8..(i + 8).saturating_add(n).min(b.len())]),
                _ => {}
            }
            i = i.saturating_add(8 + n + n % 2);
        }
        let ((_, ch, rate, bits), d) = (fmt?, data?);
        if bits != 16 || ch == 0 || rate == 0 {
            return None;
        }
        let s: Vec<f32> = d.chunks_exact(2 * ch as usize).map(|f| f.chunks_exact(2).map(|x| i16::from_le_bytes([x[0], x[1]]) as f32).sum::<f32>() / ch as f32).collect();
        let k = rate as f64 / RATE as f64;
        let n = (s.len() as f64 / k) as usize;
        let pcm = (0..n).map(|j| {
            let p = j as f64 * k;
            let (a, f) = (p as usize, p.fract() as f32);
            let x = s[a.min(s.len() - 1)];
            (x + (s.get(a + 1).copied().unwrap_or(x) - x) * f) as i16
        }).collect();
        Some(Track { rate: RATE, pcm })
    }
    pub fn to_wav(&self) -> Vec<u8> {
        let n = self.pcm.len() as u32 * 2;
        let mut o = [b"RIFF", &(36 + n).to_le_bytes()[..], b"WAVEfmt ", &16u32.to_le_bytes(), &[1, 0, 1, 0], &self.rate.to_le_bytes(), &(self.rate * 2).to_le_bytes(), &[2, 0, 16, 0], b"data", &n.to_le_bytes()].concat();
        o.extend(self.pcm.iter().flat_map(|s| s.to_le_bytes()));
        o
    }
    /// Cuts the silence voices leave at both ends, and evens out the loudness.
    pub fn tidy(mut self) -> Track {
        let loud = |s: &i16| s.unsigned_abs() > 330;
        let (Some(a), Some(b)) = (self.pcm.iter().position(loud), self.pcm.iter().rposition(loud)) else { return self };
        let pad = (self.rate / 25) as usize;
        self.pcm = self.pcm[a.saturating_sub(pad)..(b + pad * 2).min(self.pcm.len())].to_vec();
        let top = self.pcm.iter().map(|s| s.unsigned_abs()).max().unwrap_or(1).max(1) as f32;
        let k = (26_000.0 / top).min(4.0);
        self.pcm.iter_mut().for_each(|s| *s = (*s as f32 * k) as i16);
        self
    }
    pub fn add(&mut self, t: &Track) {
        self.pcm.extend_from_slice(&t.pcm);
    }
    /// Ba-dum… tss.
    pub fn drums(&mut self) {
        let r = self.rate as f32;
        let at = self.pcm.len();
        self.silence(1.25);
        let mut noise = 12345u32;
        let mut hit = |start: f32, len: f32, tone: f32, fall: f32, hiss: f32, vol: f32| {
            let mut ph = 0.0f32;
            for i in 0..(len * r) as usize {
                let t = i as f32 / r;
                noise = noise.wrapping_mul(1664525).wrapping_add(1013904223);
                let n = (noise >> 16) as f32 / 32768.0 - 1.0;
                ph += tone * (1.0 + (-t * 30.0).exp()) / r * std::f32::consts::TAU;
                let v = (ph.sin() * (1.0 - hiss) + n * hiss) * (-t * fall).exp() * vol;
                let k = at + (start * r) as usize + i;
                if let Some(s) = self.pcm.get_mut(k) {
                    *s = (*s as f32 + v * 32767.0).clamp(-32768.0, 32767.0) as i16;
                }
            }
        };
        hit(0.05, 0.25, 150.0, 22.0, 0.25, 0.5);
        hit(0.20, 0.30, 95.0, 18.0, 0.15, 0.6);
        hit(0.48, 0.75, 400.0, 7.0, 0.97, 0.22);
    }
}

fn aac(t: &Track) -> R<(Vec<Vec<u8>>, Vec<u8>)> {
    use rusty_aac::{AacEncoder, AacEncoderConfig};
    let pcm: Vec<f32> = t.pcm.iter().map(|s| *s as f32 / 32768.0).collect();
    let mut e = AacEncoder::new(AacEncoderConfig { bitrate_bps: 56_000, ..Default::default() });
    e.push_pcm(&pcm, 1, t.rate).map_err(|_| "The sound could not be saved.")?;
    e.finish();
    let mut out = vec![];
    while let Ok(p) = e.next_packet() {
        out.push(p.data);
    }
    Ok((out, rusty_aac::encode::audio_specific_config_bytes(t.rate, 1)))
}

type Sample = (Vec<u8>, bool);
/// What the viewer can have before the film is finished.
pub enum Early<'a> {
    Cover(&'a [u8]),
    /// The next stretch of a streamable MP4, and how many seconds can be watched now.
    Part { bytes: Vec<u8>, seconds: f32, total: f32, codec: String },
}
/// One frame in the encoder's colours. Only rows that changed since the last frame are converted.
struct Frame {
    old: Vec<u8>,
    yuv: Vec<u8>,
}
impl Frame {
    fn new() -> Frame {
        let n = (board::W * board::H) as usize;
        Frame { old: vec![], yuv: vec![0; n * 3 / 2] }
    }
    fn set(&mut self, p: &[u8]) {
        let (w, h) = (board::W as usize, board::H as usize);
        if self.old.len() != p.len() {
            self.old = p.to_vec();
            (0..h / 2).for_each(|j| self.rows(p, j));
            return;
        }
        for j in 0..h / 2 {
            let r = j * 2 * w * 4..(j + 1) * 2 * w * 4;
            if self.old[r.clone()] != p[r.clone()] {
                self.old[r.clone()].copy_from_slice(&p[r]);
                self.rows(p, j);
            }
        }
    }
    /// Converts two rows of picture, which share one row of colour.
    fn rows(&mut self, p: &[u8], j: usize) {
        let (w, h) = (board::W as usize, board::H as usize);
        let (y, c) = self.yuv.split_at_mut(w * h);
        let (u, v) = c.split_at_mut(w * h / 4);
        let two = &p[j * 2 * w * 4..][..w * 8];
        for (d, s) in y[j * 2 * w..][..w * 2].iter_mut().zip(two.chunks_exact(4)) {
            *d = ((66 * s[0] as u32 + 129 * s[1] as u32 + 25 * s[2] as u32 + 4224) >> 8) as u8;
        }
        let (a, b) = two.split_at(w * 4);
        let (u, v) = (&mut u[j * w / 2..][..w / 2], &mut v[j * w / 2..][..w / 2]);
        for (((a, b), u), v) in a.chunks_exact(8).zip(b.chunks_exact(8)).zip(u).zip(v) {
            let s = |c: usize| (a[c] as i32 + a[4 + c] as i32 + b[c] as i32 + b[4 + c] as i32) / 4;
            let (r, g, bl) = (s(0), s(1), s(2));
            *u = ((-38 * r - 74 * g + 112 * bl + 32896) >> 8) as u8;
            *v = ((112 * r - 94 * g - 18 * bl + 32896) >> 8) as u8;
        }
    }
}
impl YUVSource for Frame {
    fn dimensions(&self) -> (usize, usize) {
        (board::W as usize, board::H as usize)
    }
    fn strides(&self) -> (usize, usize, usize) {
        let w = board::W as usize;
        (w, w / 2, w / 2)
    }
    fn y(&self) -> &[u8] {
        &self.yuv[..(board::W * board::H) as usize]
    }
    fn u(&self) -> &[u8] {
        let n = (board::W * board::H) as usize;
        &self.yuv[n..n * 5 / 4]
    }
    fn v(&self) -> &[u8] {
        &self.yuv[(board::W * board::H) as usize * 5 / 4..]
    }
}
/// One piece of the film, as H.264 that starts with a full picture: the frames, and the two headers.
fn piece(film: &Film, from: usize, to: usize, odd: bool, tick: &dyn Fn() -> bool) -> R<Option<(Vec<Sample>, Vec<u8>, Vec<u8>)>> {
    let e = |x: openh264::Error| format!("The video could not be made ({x}).");
    let cfg = EncoderConfig::new()
        .max_frame_rate(FrameRate::from_hz(FPS as f32))
        .bitrate(BitRate::from_bps(900_000))
        .rate_control_mode(RateControlMode::Quality)
        .usage_type(UsageType::CameraVideoRealTime)
        .intra_frame_period(IntraFramePeriod::from_num_frames(PIECE as u32 * 2))
        .complexity(Complexity::Low)
        .num_threads(1)
        .skip_frames(false);
    let mut enc = Encoder::with_api_config(OpenH264API::from_source(), cfg).map_err(e)?;
    let mut p = board::Painter::new(film);
    let mut y = Frame::new();
    let (mut out, mut sps, mut pps) = (vec![], vec![], vec![]);
    for i in from..to {
        y.set(p.frame(i as f32 / FPS as f32).data());
        if odd && i == from {
            // two full pictures in a row need different numbers, so every other piece starts at 1
            enc.encode(&y).map_err(e)?;
            enc.force_intra_frame();
        }
        let bits = enc.encode(&y).map_err(e)?;
        let (mut nal, mut key) = (vec![], false);
        for l in 0..bits.num_layers() {
            let layer = bits.layer(l).unwrap();
            for n in 0..layer.nal_count() {
                let b = layer.nal_unit(n).unwrap();
                let b = &b[if b.starts_with(&[0, 0, 0, 1]) { 4 } else { 3 }..];
                match b[0] & 31 {
                    7 => sps = b.to_vec(),
                    8 => pps = b.to_vec(),
                    t => {
                        key |= t == 5;
                        nal.extend((b.len() as u32).to_be_bytes());
                        nal.extend_from_slice(b);
                    }
                }
            }
        }
        out.push((nal, key));
        if tick() {
            return Ok(None);
        }
    }
    Ok(Some((out, sps, pps)))
}
/// Frames in one piece: four seconds, also how far a player has to go back when someone jumps.
const PIECE: usize = FPS as usize * 4;

/// Draws the film and packs it, a piece on every core. `step` gets 0 to 1 and returns true to stop.
pub fn make(film: &Film, sound: &Track, early: &mut dyn FnMut(Early), step: &mut dyn FnMut(f32) -> bool) -> R<Option<(Vec<u8>, Vec<u8>)>> {
    let frames = (film.seconds * FPS as f32).ceil() as usize;
    let n = frames.div_ceil(PIECE);
    // one core stays free for the rest of the phone
    let cores = std::thread::available_parallelism().map_or(4, |c| c.get());
    let workers = cores.saturating_sub(1).clamp(2, 7).min(n.max(1));
    let (next, drawn, stop) = (AtomicUsize::new(0), AtomicUsize::new(0), AtomicBool::new(false));
    let (tx, rx) = mpsc::channel();
    let mut done: Vec<Option<(Vec<Sample>, Vec<u8>, Vec<u8>)>> = (0..n).map(|_| None).collect();
    let (mut poster, mut packed) = (vec![], None);
    let r: R<()> = std::thread::scope(|s| {
        for _ in 0..workers {
            let (tx, next, drawn, stop) = (tx.clone(), &next, &drawn, &stop);
            s.spawn(move || loop {
                let k = next.fetch_add(1, Relaxed);
                if k >= n || stop.load(Relaxed) {
                    return;
                }
                let r = piece(film, k * PIECE, ((k + 1) * PIECE).min(frames), k % 2 == 1, &|| {
                    drawn.fetch_add(1, Relaxed);
                    stop.load(Relaxed)
                });
                if tx.send((k, r)).is_err() {
                    return;
                }
            });
        }
        drop(tx);
        // the cover picture: the first board when it is full
        let pic = s.spawn(move || {
            let mut p = board::Painter::new(film);
            board::png(p.frame((film.seconds * 0.42).max(1.0)))
        });
        let mut pic = Some(pic);
        let mut voice = (!sound.pcm.is_empty()).then(|| s.spawn(move || aac(sound)));
        let mut r = Ok(());
        let mut sent = 0;
        loop {
            match rx.recv_timeout(Duration::from_millis(120)) {
                Ok((k, Ok(p))) => done[k] = p,
                Ok((_, Err(e))) => {
                    r = Err(e);
                    stop.store(true, Relaxed);
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
            if pic.as_ref().is_some_and(|p| p.is_finished()) {
                poster = pic.take().unwrap().join().unwrap_or_default();
                early(Early::Cover(&poster));
            }
            if voice.as_ref().is_some_and(|v| v.is_finished()) {
                match voice.take().unwrap().join() {
                    Ok(Ok(v)) => packed = Some(v),
                    _ => {
                        r = Err("The sound could not be saved.".into());
                        stop.store(true, Relaxed);
                    }
                }
            }
            // the pieces so far, in order, can be watched already
            while voice.is_none() && r.is_ok() && sent < n {
                let Some((v, sps, pps)) = &done[sent] else { break };
                let mut b = if sent == 0 { stream_head(sps, pps, packed.as_ref().map(|p| &p.1[..])) } else { vec![] };
                let from = sent * PIECE;
                b.extend(stream_part(sent as u32 + 1, v, from, packed.as_ref().map(|p| &p.0[..]), sent + 1 == n));
                sent += 1;
                let codec = format!("avc1.{:02x}{:02x}{:02x}{}", sps[1], sps[2], sps[3], if packed.is_some() { ",mp4a.40.2" } else { "" });
                early(Early::Part { bytes: b, seconds: (from + v.len()) as f32 / FPS as f32, total: film.seconds, codec });
            }
            if step(drawn.load(Relaxed) as f32 / frames.max(1) as f32) {
                stop.store(true, Relaxed);
            }
        }
        if let Some(p) = pic {
            poster = p.join().unwrap_or_default();
        }
        if let Some(v) = voice {
            packed = Some(v.join().map_err(|_| "The sound could not be saved.")??);
        }
        r
    });
    r?;
    if stop.load(Relaxed) || done.iter().any(|d| d.is_none()) {
        return Ok(None);
    }
    let (mut samples, mut sps, mut pps) = (vec![], vec![], vec![]);
    for (s, a, b) in done.into_iter().flatten() {
        samples.extend(s);
        (sps, pps) = (a, b);
    }
    Ok(Some((mp4(&samples, &sps, &pps, packed, board::W as u16, board::H as u16), poster)))
}

// ---------- the MP4 container ----------

fn bx(t: &[u8; 4], body: &[&[u8]]) -> Vec<u8> {
    let n: usize = body.iter().map(|b| b.len()).sum();
    let mut o = ((n + 8) as u32).to_be_bytes().to_vec();
    o.extend(t);
    body.iter().for_each(|b| o.extend_from_slice(b));
    o
}
fn be(v: &[u32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_be_bytes()).collect()
}
const UNIT: [u32; 9] = [0x10000, 0, 0, 0, 0x10000, 0, 0, 0, 0x4000_0000];

#[allow(clippy::too_many_arguments)]
fn trak(id: u32, dur: u32, vol: u16, w: u32, h: u32, scale: u32, len: u32, kind: &[u8; 4], head: Vec<u8>, stbl: Vec<u8>) -> Vec<u8> {
    let tk = [be(&[7, 0, 0, id, 0, dur, 0, 0]), vec![0, 0, 0, 0], vol.to_be_bytes().to_vec(), vec![0, 0], be(&UNIT), be(&[w << 16, h << 16])].concat();
    let dref = bx(b"dref", &[&be(&[0, 1]), &bx(b"url ", &[&be(&[1])])]);
    let minf = bx(b"minf", &[&head, &bx(b"dinf", &[&dref]), &stbl]);
    let mdhd = [be(&[0, 0, 0, scale, len]), vec![0x55, 0xc4, 0, 0]].concat();
    let hdlr = [be(&[0, 0]), kind.to_vec(), be(&[0, 0, 0]), b"Wren\0".to_vec()].concat();
    bx(b"trak", &[&bx(b"tkhd", &[&tk]), &bx(b"mdia", &[&bx(b"mdhd", &[&mdhd]), &bx(b"hdlr", &[&hdlr]), &minf])])
}
fn video_kind(sps: &[u8], pps: &[u8], w: u16, h: u16) -> Vec<u8> {
    let avcc = bx(b"avcC", &[&[1, sps[1], sps[2], sps[3], 0xff, 0xe1], &(sps.len() as u16).to_be_bytes(), sps, &[1], &(pps.len() as u16).to_be_bytes(), pps]);
    let avc1 = bx(b"avc1", &[&[0, 0, 0, 0, 0, 0, 0, 1], &[0; 16], &w.to_be_bytes(), &h.to_be_bytes(), &be(&[0x480000, 0x480000, 0]), &[0, 1], &[0; 32], &[0, 0x18, 0xff, 0xff], &avcc]);
    bx(b"stsd", &[&be(&[0, 1]), &avc1])
}
fn sound_kind(asc: &[u8]) -> Vec<u8> {
    let d = |t: u8, b: &[u8]| [&[t, b.len() as u8][..], b].concat();
    let dec = [&[0x40, 0x15, 0, 0, 0][..], &be(&[64_000, 64_000]), &d(5, asc)].concat();
    let es = [&[0, 1, 0][..], &d(4, &dec), &d(6, &[2])].concat();
    let esds = bx(b"esds", &[&be(&[0]), &d(3, &es)]);
    let mp4a = bx(b"mp4a", &[&[0, 0, 0, 0, 0, 0, 0, 1], &[0; 8], &[0, 1, 0, 16, 0, 0, 0, 0], &be(&[RATE << 16]), &esds]);
    bx(b"stsd", &[&be(&[0, 1]), &mp4a])
}

// The same film as a stream: a header, then stretches that can be played as soon as they arrive.
fn stream_head(sps: &[u8], pps: &[u8], asc: Option<&[u8]>) -> Vec<u8> {
    let empty = |stsd: Vec<u8>| bx(b"stbl", &[&stsd, &bx(b"stts", &[&be(&[0, 0])]), &bx(b"stsc", &[&be(&[0, 0])]), &bx(b"stsz", &[&be(&[0, 0, 0])]), &bx(b"stco", &[&be(&[0, 0])])]);
    let mut b = vec![
        bx(b"mvhd", &[&be(&[0, 0, 0, 1000, 0, 0x10000]), &[1, 0, 0, 0], &be(&[0, 0]), &be(&UNIT), &be(&[0; 6]), &be(&[3])]),
        trak(1, 0, 0, board::W, board::H, FPS * 100, 0, b"vide", bx(b"vmhd", &[&be(&[1, 0, 0])]), empty(video_kind(sps, pps, board::W as u16, board::H as u16))),
    ];
    let mut ex = vec![bx(b"trex", &[&be(&[0, 1, 1, 100, 0, 0])])];
    if let Some(a) = asc {
        b.push(trak(2, 0, 0x100, 0, 0, RATE, 0, b"soun", bx(b"smhd", &[&be(&[0, 0])]), empty(sound_kind(a))));
        ex.push(bx(b"trex", &[&be(&[0, 2, 1, 1024, 0, 0])]));
    }
    b.push(bx(b"mvex", &ex.iter().map(|x| &x[..]).collect::<Vec<_>>()));
    [bx(b"ftyp", &[b"iso5", &be(&[512]), b"iso5iso6mp41"]), bx(b"moov", &b.iter().map(|x| &x[..]).collect::<Vec<_>>())].concat()
}
fn stream_part(no: u32, v: &[Sample], from: usize, sound: Option<&[Vec<u8>]>, last: bool) -> Vec<u8> {
    // the sound that belongs to these pictures
    let at = |f: usize| f * RATE as usize / FPS as usize / 1024;
    let a: &[Vec<u8>] = sound.map_or(&[], |s| &s[at(from).min(s.len())..if last { s.len() } else { at(from + v.len()).min(s.len()) }]);
    let time = |t: usize| bx(b"tfdt", &[&be(&[0x0100_0000]), &(t as u64).to_be_bytes()]);
    let moof = |size: usize| {
        let rows: Vec<u32> = v.iter().flat_map(|s| [s.0.len() as u32, if s.1 { 0x0200_0000 } else { 0x0101_0000 }]).collect();
        let vlen: usize = v.iter().map(|s| s.0.len()).sum();
        let vt = bx(b"traf", &[&bx(b"tfhd", &[&be(&[0x020000, 1])]), &time(from * 100), &bx(b"trun", &[&be(&[0x000601, v.len() as u32, size as u32 + 8]), &be(&rows)])]);
        let mut b = vec![bx(b"mfhd", &[&be(&[0, no])]), vt];
        if !a.is_empty() {
            let rows: Vec<u32> = a.iter().map(|s| s.len() as u32).collect();
            b.push(bx(b"traf", &[&bx(b"tfhd", &[&be(&[0x020000, 2])]), &time(at(from) * 1024), &bx(b"trun", &[&be(&[0x000201, a.len() as u32, (size + 8 + vlen) as u32]), &be(&rows)])]));
        }
        bx(b"moof", &b.iter().map(|x| &x[..]).collect::<Vec<_>>())
    };
    let m = moof(moof(0).len());
    let data: Vec<&[u8]> = v.iter().map(|s| &s.0[..]).chain(a.iter().map(|s| &s[..])).collect();
    [m, bx(b"mdat", &data)].concat()
}

fn mp4(v: &[(Vec<u8>, bool)], sps: &[u8], pps: &[u8], sound: Option<(Vec<Vec<u8>>, Vec<u8>)>, w: u16, h: u16) -> Vec<u8> {
    let ms = |n: usize, r: u32| (n as u64 * 1000 / r as u64) as u32;
    let vd = ms(v.len(), FPS);
    let ad = sound.as_ref().map_or(0, |s| ms(s.0.len() * 1024, RATE));
    let ftyp = bx(b"ftyp", &[b"isom", &be(&[512]), b"isomiso2avc1mp41"]);
    let table = |sizes: Vec<u32>, offs: Vec<u32>, per: Vec<u32>, delta: u32, stsd: Vec<u8>, sync: Option<Vec<u32>>| {
        let n = sizes.len() as u32;
        // samples are stored in runs of one chunk each
        let mut sc: Vec<u32> = vec![];
        let mut rows = 0;
        for (i, p) in per.iter().enumerate() {
            if i == 0 || per[i - 1] != *p {
                sc.extend([i as u32 + 1, *p, 1]);
                rows += 1;
            }
        }
        let mut b = vec![stsd, bx(b"stts", &[&be(&[0, 1, n, delta])])];
        if let Some(s) = sync {
            b.push(bx(b"stss", &[&be(&[0, s.len() as u32]), &be(&s)]));
        }
        b.push(bx(b"stsc", &[&be(&[0, rows]), &be(&sc)]));
        b.push(bx(b"stsz", &[&be(&[0, 0, n]), &be(&sizes)]));
        b.push(bx(b"stco", &[&be(&[0, offs.len() as u32]), &be(&offs)]));
        bx(b"stbl", &b.iter().map(|x| &x[..]).collect::<Vec<_>>())
    };
    // half a second of picture, then half a second of sound, and so on
    let (vp, ap) = ((FPS / 2) as usize, (RATE / 2048) as usize);
    let build = |start: u32| {
        let mut data = vec![];
        let (mut vo, mut vn, mut ao, mut an) = (vec![], vec![], vec![], vec![]);
        let none = vec![];
        let a = sound.as_ref().map_or(&none, |s| &s.0);
        let (mut i, mut j) = (0, 0);
        while i < v.len() || j < a.len() {
            if i < v.len() {
                let e = (i + vp).min(v.len());
                vo.push(start + data.len() as u32);
                vn.push((e - i) as u32);
                v[i..e].iter().for_each(|s| data.extend_from_slice(&s.0));
                i = e;
            }
            if j < a.len() {
                let e = (j + ap).min(a.len());
                ao.push(start + data.len() as u32);
                an.push((e - j) as u32);
                a[j..e].iter().for_each(|s| data.extend_from_slice(s));
                j = e;
            }
        }
        let stsd = video_kind(sps, pps, w, h);
        let sync = v.iter().enumerate().filter(|s| s.1 .1).map(|s| s.0 as u32 + 1).collect();
        let vt = trak(1, vd, 0, w as u32, h as u32, FPS * 100, v.len() as u32 * 100, b"vide", bx(b"vmhd", &[&be(&[1, 0, 0])]), table(v.iter().map(|s| s.0.len() as u32).collect(), vo, vn, 100, stsd, Some(sync)));
        let mut tracks = vec![vt];
        if let Some((a, asc)) = &sound {
            let stsd = sound_kind(asc);
            tracks.push(trak(2, ad, 0x100, 0, 0, RATE, a.len() as u32 * 1024, b"soun", bx(b"smhd", &[&be(&[0, 0])]), table(a.iter().map(|s| s.len() as u32).collect(), ao, an, 1024, stsd, None)));
        }
        let mvhd = [be(&[0, 0, 0, 1000, vd.max(ad), 0x10000]), vec![1, 0, 0, 0], be(&[0, 0]), be(&UNIT), be(&[0; 6]), be(&[tracks.len() as u32 + 1])].concat();
        let moov = bx(b"moov", &[vec![bx(b"mvhd", &[&mvhd])], tracks].concat().iter().map(|x| &x[..]).collect::<Vec<_>>());
        (moov, data)
    };
    // the index goes first so the video starts at once; its size doesn't depend on the offsets
    let size = build(0).0.len();
    let (moov, data) = build((ftyp.len() + size + 8) as u32);
    [ftyp, moov, bx(b"mdat", &[&data])].concat()
}
