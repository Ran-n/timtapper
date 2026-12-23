/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:15:17.926594
+ Revised: 	2026/12/23 15:00:23.194495
*/

//! A tiny HTTP server answering TCG+'s paths from scripted replies, for the importer's tests without the network. Each
//! route answers its calls in order (its last reply repeats); a route whose key holds a `?` must match the start of the
//! query too. A path with no route is a 404. Every request read is kept.

use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

/// A scripted answer: the status and the body.
#[derive(Clone)]
pub struct Reply {
    pub status: u16,
    pub body: String,
}

/// A `200` with `body`.
#[must_use]
pub fn ok(body: &str) -> Reply {
    Reply {
        status: 200,
        body: body.to_owned(),
    }
}

/// A reply with `status` and `body`.
#[must_use]
pub fn status(status: u16, body: &str) -> Reply {
    Reply {
        status,
        body: body.to_owned(),
    }
}

/// The request lines read, in order.
pub type Seen = Arc<Mutex<Vec<String>>>;

/// One route: its key and its scripted replies.
pub type Route = (String, Vec<Reply>);

type Script = Arc<Mutex<Vec<(String, VecDeque<Reply>)>>>;

/// Whether a route's `key` answers the request `target` (path and query).
fn matches(key: &str, target: &str) -> bool {
    if key.contains('?') {
        target.starts_with(key)
    } else {
        target.split('?').next() == Some(key)
    }
}

/// The reply to `target`: the route's next one (its last repeats), or a 404.
fn reply_for(script: &Script, target: &str) -> Reply {
    let mut routes = script.lock().expect("not poisoned");
    if let Some((_, replies)) = routes.iter_mut().find(|(key, _)| matches(key, target)) {
        return if replies.len() > 1 {
            replies.pop_front().expect("one reply")
        } else {
            replies.front().cloned().expect("one reply")
        };
    }
    status(404, "{}")
}

/// Serves `routes` until the test ends; returns the base URL and the requests seen.
pub async fn serve(routes: Vec<Route>) -> (String, Seen) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("binds");
    let base = format!("http://{}", listener.local_addr().expect("address"));
    let seen = Seen::default();
    let kept = Arc::clone(&seen);
    let script: Script = Arc::new(Mutex::new(
        routes
            .into_iter()
            .map(|(key, replies)| (key, replies.into_iter().collect()))
            .collect(),
    ));
    tokio::spawn(async move {
        while let Ok((socket, _)) = listener.accept().await {
            tokio::spawn(answer(socket, Arc::clone(&script), Arc::clone(&kept)));
        }
    });
    (base, seen)
}

/// The `Content-Length` of a request's head, or 0.
fn body_length(head: &[u8]) -> usize {
    String::from_utf8_lossy(head)
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, length)| length.trim().parse().ok())
        .unwrap_or(0)
}

/// Reads one request and writes its reply.
async fn answer(mut socket: TcpStream, script: Script, seen: Seen) {
    let mut request = Vec::new();
    let mut buf = [0u8; 1024];
    while !request.windows(4).any(|w| w == b"\r\n\r\n") {
        match socket.read(&mut buf).await {
            Ok(0) | Err(_) => return,
            Ok(n) => request.extend_from_slice(&buf[..n]),
        }
    }
    // the body too: a socket closed with bytes still unread is reset, and the client may lose its answer
    let head_end = request.windows(4).position(|w| w == b"\r\n\r\n").map_or(0, |at| at + 4);
    let whole = head_end + body_length(&request[..head_end]);
    while request.len() < whole {
        match socket.read(&mut buf).await {
            Ok(0) | Err(_) => return,
            Ok(n) => request.extend_from_slice(&buf[..n]),
        }
    }
    let text = String::from_utf8_lossy(&request).into_owned();
    let target = text.split_whitespace().nth(1).unwrap_or("/").to_owned();
    seen.lock().expect("not poisoned").push(text);
    let reply = reply_for(&script, &target);
    let head = format!(
        "HTTP/1.1 {} X\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        reply.status,
        reply.body.len()
    );
    // a client that hung up early is the test's own doing; its assertions catch it
    let _ = socket.write_all(head.as_bytes()).await;
    let _ = socket.write_all(reply.body.as_bytes()).await;
}
