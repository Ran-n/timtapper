/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 21:25:56.187956
+ Revised: 	2026/12/23 04:24:34.803848
*/

//! A tiny HTTP server answering canned replies by path and keeping each request it read, for testing the client
//! without the network.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

/// A canned answer: status code and JSON body; for a 3xx status the body is where it redirects to.
#[derive(Clone)]
pub struct Reply {
    pub status: u16,
    pub body: String,
}

/// `body` with status 200.
pub fn ok(body: &str) -> Reply {
    Reply {
        status: 200,
        body: body.to_owned(),
    }
}

/// The requests a server read, as text.
pub type Seen = Arc<Mutex<Vec<String>>>;

/// Serves `routes` (path and query to reply; anything else is a 404) until the test ends; returns the base URL and
/// the requests seen.
pub async fn serve(routes: HashMap<&'static str, Reply>) -> (String, Seen) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("binds");
    let base = format!("http://{}", listener.local_addr().expect("address"));
    let seen = Seen::default();
    let kept = Arc::clone(&seen);
    let routes: HashMap<String, Reply> = routes.into_iter().map(|(k, v)| (k.to_owned(), v)).collect();
    tokio::spawn(async move {
        while let Ok((socket, _)) = listener.accept().await {
            tokio::spawn(answer(socket, routes.clone(), Arc::clone(&kept)));
        }
    });
    (base, seen)
}

/// The request read from the socket: its head, and a write's JSON body (by its Content-Length). `None` when the
/// client hung up first.
async fn read_request(socket: &mut TcpStream) -> Option<String> {
    let mut request = Vec::new();
    let mut buf = [0u8; 1024];
    let head_end = loop {
        if let Some(at) = request.windows(4).position(|w| w == b"\r\n\r\n") {
            break at + 4;
        }
        match socket.read(&mut buf).await {
            Ok(0) | Err(_) => return None,
            Ok(n) => request.extend_from_slice(&buf[..n]),
        }
    };
    let head = String::from_utf8_lossy(&request[..head_end]).to_ascii_lowercase();
    let length: usize = head
        .lines()
        .find_map(|line| line.strip_prefix("content-length:"))
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(0);
    while request.len() < head_end + length {
        match socket.read(&mut buf).await {
            Ok(0) | Err(_) => return None,
            Ok(n) => request.extend_from_slice(&buf[..n]),
        }
    }
    Some(String::from_utf8_lossy(&request).into_owned())
}

async fn answer(mut socket: TcpStream, routes: HashMap<String, Reply>, seen: Seen) {
    let Some(text) = read_request(&mut socket).await else {
        return;
    };
    let path = text.split_whitespace().nth(1).unwrap_or("/").to_owned();
    seen.lock().expect("not poisoned").push(text);
    let reply = routes.get(&path).cloned().unwrap_or(Reply {
        status: 404,
        body: "{}".into(),
    });
    let (location, body) = if (300..400).contains(&reply.status) {
        (format!("Location: {}\r\n", reply.body), String::new())
    } else {
        (String::new(), reply.body)
    };
    let head = format!(
        "HTTP/1.1 {} X\r\n{location}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        reply.status,
        body.len()
    );
    // a client that hung up early is the test's own doing; its assertions catch it
    let _ = socket.write_all(head.as_bytes()).await;
    let _ = socket.write_all(body.as_bytes()).await;
}

/// The requests with `method` the server read, as text, in order.
pub fn sent(seen: &Seen, method: &str) -> Vec<String> {
    let requests = seen.lock().expect("not poisoned");
    requests.iter().filter(|r| r.starts_with(method)).cloned().collect()
}

/// The JSON body of the `index`th request with `method`, and that request's first line.
pub fn body_of(seen: &Seen, method: &str, index: usize) -> (String, serde_json::Value) {
    let requests = sent(seen, method);
    let text = &requests[index];
    let body = text.split("\r\n\r\n").nth(1).unwrap_or_default();
    let line = text.lines().next().unwrap_or_default().to_owned();
    (line, serde_json::from_str(body).unwrap_or(serde_json::Value::Null))
}
