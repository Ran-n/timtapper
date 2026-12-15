/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 03:07:35.865838
+ Revised: 	2026/12/15 19:31:02.606546
*/

//! A fixture release server for the updater's tests: canned replies by path, a declared length that may differ from
//! the body, paced bodies, and a count of requests per path. Plain HTTP on 127.0.0.1 (the debug build's test
//! transport allows it); it stops when dropped.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

/// One canned reply.
#[derive(Clone, Default)]
pub struct Reply {
    pub status: u16,
    pub body: Vec<u8>,
    /// A `Content-Length` other than the body's.
    pub declared: Option<u64>,
    /// A pause before each 1 KiB of the body.
    pub pace: Option<Duration>,
    /// No `Content-Length` at all: the body ends when the connection closes.
    pub no_length: bool,
}

impl Reply {
    pub fn ok(body: impl Into<Vec<u8>>) -> Self {
        Self {
            status: 200,
            body: body.into(),
            ..Self::default()
        }
    }

    pub fn status(status: u16) -> Self {
        Self {
            status,
            ..Self::default()
        }
    }
}

type Routes = Arc<Mutex<HashMap<String, Reply>>>;

pub struct Server {
    pub base: String,
    routes: Routes,
    hits: Arc<Mutex<HashMap<String, usize>>>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Server {
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bound");
        listener.set_nonblocking(true).expect("nonblocking");
        let base = format!("http://{}", listener.local_addr().expect("address"));
        let routes: Routes = Arc::default();
        let hits: Arc<Mutex<HashMap<String, usize>>> = Arc::default();
        let stop = Arc::new(AtomicBool::new(false));
        let (r, h, s) = (routes.clone(), hits.clone(), stop.clone());
        let thread = std::thread::spawn(move || accept(&listener, &r, &h, &s));
        Self {
            base,
            routes,
            hits,
            stop,
            thread: Some(thread),
        }
    }

    pub fn route(&self, path: &str, reply: Reply) {
        self.routes.lock().expect("routes").insert(path.into(), reply);
    }

    pub fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base)
    }

    pub fn hits(&self, path: &str) -> usize {
        self.hits.lock().expect("hits").get(path).copied().unwrap_or(0)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn accept(listener: &TcpListener, routes: &Routes, hits: &Arc<Mutex<HashMap<String, usize>>>, stop: &AtomicBool) {
    while !stop.load(Ordering::SeqCst) {
        let Ok((stream, _)) = listener.accept() else {
            std::thread::sleep(Duration::from_millis(5));
            continue;
        };
        let (routes, hits) = (routes.clone(), hits.clone());
        std::thread::spawn(move || serve(stream, &routes, &hits));
    }
}

fn serve(mut stream: TcpStream, routes: &Routes, hits: &Arc<Mutex<HashMap<String, usize>>>) {
    stream.set_nonblocking(false).expect("blocking");
    let mut reader = BufReader::new(stream.try_clone().expect("clone"));
    let Some(path) = read_request_path(&mut reader) else {
        return;
    };
    *hits.lock().expect("hits").entry(path.clone()).or_default() += 1;
    let reply = routes
        .lock()
        .expect("routes")
        .get(&path)
        .cloned()
        .unwrap_or(Reply::status(404));
    write_reply(&mut stream, &reply);
}

/// The path of the request line, after its headers are read; `None` when the request line can't be read.
fn read_request_path(reader: &mut BufReader<TcpStream>) -> Option<String> {
    let mut line = String::new();
    if reader.read_line(&mut line).is_err() {
        return None;
    }
    let path = line.split_whitespace().nth(1).unwrap_or("/").to_owned();
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header).map_or(true, |n| n == 0) || header == "\r\n" {
            break;
        }
    }
    Some(path)
}

/// Writes `reply` paced as it asks, and closes the connection after it.
fn write_reply(stream: &mut TcpStream, reply: &Reply) {
    let length = reply.declared.unwrap_or(reply.body.len() as u64);
    let length = if reply.no_length {
        String::new()
    } else {
        format!("Content-Length: {length}\r\n")
    };
    let head = format!("HTTP/1.1 {} X\r\n{length}Connection: close\r\n\r\n", reply.status);
    if stream.write_all(head.as_bytes()).is_err() {
        return;
    }
    for chunk in reply.body.chunks(1024) {
        if let Some(pace) = reply.pace {
            std::thread::sleep(pace);
        }
        if stream.write_all(chunk).is_err() {
            return;
        }
    }
    let _ = stream.flush();
}
