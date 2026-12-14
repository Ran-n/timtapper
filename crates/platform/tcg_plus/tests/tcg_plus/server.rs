/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 21:25:56.187956
+ Revised: 	2026/12/14 19:30:31.158609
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

async fn answer(mut socket: TcpStream, routes: HashMap<String, Reply>, seen: Seen) {
    let mut request = Vec::new();
    let mut buf = [0u8; 1024];
    while !request.windows(4).any(|w| w == b"\r\n\r\n") {
        match socket.read(&mut buf).await {
            Ok(0) | Err(_) => return,
            Ok(n) => request.extend_from_slice(&buf[..n]),
        }
    }
    let text = String::from_utf8_lossy(&request).into_owned();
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
