//! Loads the C++ engines at run time and wraps them in safe Rust.
use crate::{catalog::{ChatParams, ImageParams}, device, R};
use libloading::Library;
use std::ffi::{c_char, c_void, CStr, CString};
use std::os::raw::c_int;

type Cb = unsafe extern "C" fn(c_int, *const c_char, i64, i64, *mut c_void) -> c_int;

pub enum Event<'a> {
    Text(&'a str),
    Progress(i64, i64),
    Poll,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum End {
    Done,
    Length,
    Stopped,
}

struct Sink<'a> {
    f: &'a mut dyn FnMut(Event) -> bool,
    partial: Vec<u8>,
}

/// Hands over only complete characters: one letter or emoji can span several tokens.
fn take_complete(buf: &mut Vec<u8>) -> String {
    let mut out = String::new();
    loop {
        match std::str::from_utf8(buf) {
            Ok(s) => {
                out.push_str(s);
                buf.clear();
                return out;
            }
            Err(e) => {
                let ok = e.valid_up_to();
                out.push_str(std::str::from_utf8(&buf[..ok]).unwrap());
                match e.error_len() {
                    Some(bad) => {
                        out.push('\u{fffd}');
                        buf.drain(..ok + bad);
                    }
                    None => {
                        buf.drain(..ok);
                        return out;
                    }
                }
            }
        }
    }
}

unsafe extern "C" fn relay(ev: c_int, data: *const c_char, a: i64, b: i64, ud: *mut c_void) -> c_int {
    let sink = &mut *(ud as *mut Sink);
    // A panic must not cross into C++.
    let stop = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match ev {
        0 => {
            sink.partial.extend_from_slice(std::slice::from_raw_parts(data as *const u8, a as usize));
            let s = take_complete(&mut sink.partial);
            (sink.f)(Event::Text(&s))
        }
        1 => (sink.f)(Event::Progress(a, b)),
        _ => (sink.f)(Event::Poll),
    }))
    .unwrap_or(true);
    stop as c_int
}

fn open(name: &str) -> R<Library> {
    let mut last = String::new();
    for v in device::engine_variants() {
        let path = if let Ok(dir) = std::env::var("WREN_LIB_DIR") {
            format!("{dir}/lib{name}.so")
        } else if cfg!(target_os = "ios") {
            format!("@rpath/{name}.framework/{name}")
        } else if cfg!(target_os = "macos") {
            format!("lib{name}.dylib")
        } else {
            format!("lib{name}{v}.so")
        };
        match unsafe { Library::new(&path) } {
            Ok(l) => return Ok(l),
            Err(e) => last = e.to_string(),
        }
    }
    Err(format!("The AI engine could not start ({last})."))
}

fn err_text(buf: &[u8]) -> String {
    CStr::from_bytes_until_nul(buf).map(|c| c.to_string_lossy().into_owned()).unwrap_or_default()
}

fn end(rc: c_int, err: &[u8]) -> R<End> {
    match rc {
        0 => Ok(End::Done),
        1 => Ok(End::Length),
        2 => Ok(End::Stopped),
        _ => Err(err_text(err)),
    }
}

pub struct Chat {
    h: *mut c_void,
    lib: Library,
    pub params: ChatParams,
}
unsafe impl Send for Chat {}

impl Chat {
    pub fn load(path: &std::path::Path, params: &ChatParams) -> R<Chat> {
        let lib = open("wren_chat")?;
        let c = CString::new(path.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
        let mut err = [0u8; 512];
        let h = unsafe {
            let f = lib
                .get::<unsafe extern "C" fn(*const c_char, c_int, c_int, c_int, *mut u8, c_int) -> *mut c_void>(b"wren_chat_load\0")
                .map_err(|e| e.to_string())?;
            f(c.as_ptr(), params.ctx, device::threads(), cfg!(target_vendor = "apple") as c_int, err.as_mut_ptr(), 512)
        };
        if h.is_null() { Err(err_text(&err)) } else { Ok(Chat { h, lib, params: params.clone() }) }
    }

    pub fn count(&self, text: &str) -> usize {
        unsafe {
            match self.lib.get::<unsafe extern "C" fn(*mut c_void, *const u8, c_int) -> c_int>(b"wren_chat_count\0") {
                Ok(f) => f(self.h, text.as_ptr(), text.len() as c_int).max(0) as usize,
                Err(_) => text.len() / 3,
            }
        }
    }

    pub fn generate(&mut self, prompt: &str, max: i32, temp: Option<f32>, f: &mut dyn FnMut(Event) -> bool) -> R<End> {
        type F = unsafe extern "C" fn(*mut c_void, *const u8, c_int, c_int, f32, f32, c_int, f32, u32, Cb, *mut c_void, *mut u8, c_int) -> c_int;
        let mut sink = Sink { f, partial: vec![] };
        let mut err = [0u8; 512];
        let p = &self.params;
        let rc = unsafe {
            let g = self.lib.get::<F>(b"wren_chat_generate\0").map_err(|e| e.to_string())?;
            g(
                self.h, prompt.as_ptr(), prompt.len() as c_int, max, temp.unwrap_or(p.temp), p.top_p, p.top_k, p.presence,
                crate::seed() as u32, relay, &mut sink as *mut _ as *mut c_void, err.as_mut_ptr(), 512,
            )
        };
        end(rc, &err)
    }
}

impl Chat {
    /// Looks at a photo. `prompt` has "<__media__>" where the photo goes.
    pub fn see(&mut self, eyes: &std::path::Path, photo: &[u8], prompt: &str, max: i32, f: &mut dyn FnMut(Event) -> bool) -> R<End> {
        type F = unsafe extern "C" fn(*mut c_void, *const c_char, *const u8, c_int, *const u8, c_int, c_int, c_int, Cb, *mut c_void, *mut u8, c_int) -> c_int;
        let e = CString::new(eyes.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
        let mut sink = Sink { f, partial: vec![] };
        let mut err = [0u8; 512];
        let rc = unsafe {
            let g = self.lib.get::<F>(b"wren_chat_see\0").map_err(|e| e.to_string())?;
            g(self.h, e.as_ptr(), photo.as_ptr(), photo.len() as c_int, prompt.as_ptr(), prompt.len() as c_int, max, device::threads(), relay, &mut sink as *mut _ as *mut c_void, err.as_mut_ptr(), 512)
        };
        end(rc, &err)
    }
}

impl Drop for Chat {
    fn drop(&mut self) {
        unsafe {
            if let Ok(f) = self.lib.get::<unsafe extern "C" fn(*mut c_void)>(b"wren_chat_free\0") {
                f(self.h)
            }
        }
    }
}

pub struct Image {
    h: *mut c_void,
    lib: Library,
    pub params: ImageParams,
}
unsafe impl Send for Image {}

impl Image {
    pub fn load(path: &std::path::Path, params: &ImageParams) -> R<Image> {
        let lib = open("wren_image")?;
        let c = CString::new(path.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
        let mut err = [0u8; 512];
        let h = unsafe {
            let f = lib
                .get::<unsafe extern "C" fn(*const c_char, c_int, *mut u8, c_int) -> *mut c_void>(b"wren_image_load\0")
                .map_err(|e| e.to_string())?;
            f(c.as_ptr(), device::threads(), err.as_mut_ptr(), 512)
        };
        if h.is_null() { Err(err_text(&err)) } else { Ok(Image { h, lib, params: params.clone() }) }
    }

    /// Returns None when the user stopped it.
    pub fn generate(&mut self, prompt: &str, (width, height): (i32, i32), seed: i64, f: &mut dyn FnMut(Event) -> bool) -> R<Option<Vec<u8>>> {
        type F = unsafe extern "C" fn(
            *mut c_void, *const c_char, *const c_char, c_int, c_int, c_int, f32, *const c_char, *const c_char, i64, Cb, *mut c_void, *mut u8, *mut u8, c_int,
        ) -> c_int;
        let p = &self.params;
        let cs = |s: &str| CString::new(s.replace('\0', " ")).unwrap();
        let (pr, neg, m, sch) = (cs(prompt), cs(""), cs(&p.method), cs(&p.scheduler));
        let mut out = vec![0u8; (width * height * 3) as usize];
        let mut sink = Sink { f, partial: vec![] };
        let mut err = [0u8; 512];
        let rc = unsafe {
            let g = self.lib.get::<F>(b"wren_image_generate\0").map_err(|e| e.to_string())?;
            g(
                self.h, pr.as_ptr(), neg.as_ptr(), width, height, p.steps, p.cfg, m.as_ptr(), sch.as_ptr(), seed, relay,
                &mut sink as *mut _ as *mut c_void, out.as_mut_ptr(), err.as_mut_ptr(), 512,
            )
        };
        Ok((end(rc, &err)? != End::Stopped).then_some(out))
    }
}

/// Doubles a picture's size and sharpens it. Needs no download: the network is 2.4 MB and built in.
/// Returns None when the user stopped it.
pub fn sharpen(rgb: &[u8], (w, h): (i32, i32), f: &mut dyn FnMut(Event) -> bool) -> R<Option<Vec<u8>>> {
    type F = unsafe extern "C" fn(*const u16, i64, *const u8, c_int, c_int, c_int, *mut u8, Cb, *mut c_void) -> c_int;
    static WEIGHTS: &[u8] = include_bytes!("../assets/sharpen.bin");
    assert_eq!(rgb.len(), (w * h * 3) as usize);
    let half: Vec<u16> = WEIGHTS.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
    let lib = open("wren_image")?;
    let mut out = vec![0u8; rgb.len() * 4];
    let mut sink = Sink { f, partial: vec![] };
    let rc = unsafe {
        let g = lib.get::<F>(b"wren_image_sharpen\0").map_err(|e| e.to_string())?;
        g(half.as_ptr(), half.len() as i64, rgb.as_ptr(), w, h, device::threads(), out.as_mut_ptr(), relay, &mut sink as *mut _ as *mut c_void)
    };
    match rc {
        0 => Ok(Some(out)),
        2 => Ok(None),
        _ => Err("The picture could not be sharpened.".into()),
    }
}

impl Drop for Image {
    fn drop(&mut self) {
        unsafe {
            if let Ok(f) = self.lib.get::<unsafe extern "C" fn(*mut c_void)>(b"wren_image_free\0") {
                f(self.h)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::take_complete;
    #[test]
    fn holds_back_split_characters() {
        let emoji = "🐦".as_bytes();
        let mut b = [b"hi ", &emoji[..2]].concat();
        assert_eq!(take_complete(&mut b), "hi ");
        b.extend_from_slice(&emoji[2..]);
        assert_eq!(take_complete(&mut b), "🐦");
        let mut bad = vec![b'a', 0xff, b'b'];
        assert_eq!(take_complete(&mut bad), "a\u{fffd}b");
    }
}
