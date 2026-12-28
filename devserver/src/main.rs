//! Runs the real app in a desktop browser for development: `wren-dev <data dir> <ui dir>`.
//! Listens on this computer only. Not part of the phone app.
use serde_json::{json, Value};
use std::{io::Read, path::Path, sync::{mpsc, Arc, Mutex}};
use tiny_http::{Header, Response, Server};

struct Stream(mpsc::Receiver<String>, Vec<u8>);
impl Read for Stream {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        if self.1.is_empty() {
            match self.0.recv_timeout(std::time::Duration::from_secs(10)) {
                Ok(s) => self.1 = s.into_bytes(),
                Err(mpsc::RecvTimeoutError::Timeout) => self.1 = b": \n\n".to_vec(),
                Err(_) => return Ok(0),
            }
        }
        let n = b.len().min(self.1.len());
        b[..n].copy_from_slice(&self.1[..n]);
        self.1.drain(..n);
        Ok(n)
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (data, ui) = (a[1].clone(), a[2].clone());
    let port = a.get(3).cloned().unwrap_or("8900".into());
    let subs: Arc<Mutex<Vec<mpsc::Sender<String>>>> = Default::default();
    let s2 = subs.clone();
    let app = wren_core::App::new(Path::new(&data), std::env::var("WREN_STARTER").ok().map(Into::into), Arc::new(move |n, v| {
        let m = format!("data: {}\n\n", json!({"event":n,"payload":v}));
        s2.lock().unwrap().retain(|s| s.send(m.clone()).is_ok());
    }))
    .expect("start");
    app.set_voice(wren_core::tutor::espeak());
    let server = Arc::new(Server::http(format!("127.0.0.1:{port}")).expect("port"));
    println!("http://127.0.0.1:{port}");
    let workers: Vec<_> = (0..12)
        .map(|_| {
            let (server, app, subs, ui) = (server.clone(), app.clone(), subs.clone(), ui.clone());
            std::thread::spawn(move || loop {
                let mut rq = server.recv().unwrap();
                let url = rq.url().split('?').next().unwrap().to_string();
                let h = |t: &str| Header::from_bytes("Content-Type", t).unwrap();
                if let Some(cmd) = url.strip_prefix("/cmd/") {
                    let mut s = String::new();
                    let _ = rq.as_reader().read_to_string(&mut s);
                    let r = app.call(cmd, &serde_json::from_str::<Value>(&s).unwrap_or_default());
                    let v = match r { Ok(v) => json!({"ok":v}), Err(e) => json!({"err":e}) };
                    let _ = rq.respond(Response::from_string(v.to_string()).with_header(h("application/json")));
                } else if url == "/events" {
                    let (tx, rx) = mpsc::channel();
                    let _ = tx.send(": hi\n\n".into());
                    subs.lock().unwrap().push(tx);
                    let mut w = rq.into_writer();
                    let _ = w.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n");
                    let mut st = Stream(rx, vec![]);
                    std::thread::spawn(move || {
                        let mut b = [0u8; 8192];
                        while let Ok(n) = st.read(&mut b) {
                            if n == 0 || w.write_all(&b[..n]).is_err() || w.flush().is_err() { break }
                        }
                    });
                } else {
                    let p = if url == "/" { "/index.html".into() } else { url };
                    let ty = match p.rsplit('.').next() { Some("html") => "text/html; charset=utf-8", Some("css") => "text/css", Some("js") => "text/javascript", Some("svg") => "image/svg+xml", Some("json") => "application/json", Some("woff2") => "font/woff2", _ => "application/octet-stream" };
                    let _ = match std::fs::read(format!("{ui}{p}")) {
                        Ok(b) if !p.contains("..") => rq.respond(Response::from_data(b).with_header(h(ty))),
                        _ => rq.respond(Response::from_string("not found").with_status_code(404)),
                    };
                }
            })
        })
        .collect();
    for w in workers { let _ = w.join(); }
}
