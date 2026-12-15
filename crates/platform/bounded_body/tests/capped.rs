/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:16:46.560211
+ Revised: 	2026/12/15 11:36:57.211761
*/

//! The cap on a response body, against a local server that sends a body of a chosen size (no third-party host).

#![cfg(not(target_arch = "wasm32"))]

use std::io::{Read, Write};
use std::net::TcpListener;

use timtapper_bounded_body::{BodyError, read_capped};

/// Serves one response with `head` and `body` to the first connection, on a local port; returns its address.
fn serve(head: String, body: Vec<u8>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let address = listener.local_addr().expect("address").to_string();
    std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut request = [0u8; 4096];
            let _ = stream.read(&mut request);
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(&body);
        }
    });
    address
}

/// The head of an answer that declares its body's length.
fn declared(body_len: usize) -> String {
    format!("HTTP/1.1 200 OK\r\nContent-Length: {body_len}\r\nConnection: close\r\n\r\n")
}

/// The head of an answer that declares no length: its body runs until the connection closes.
const UNDECLARED: &str = "HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n";

async fn fetch(head: String, body: Vec<u8>) -> reqwest::Response {
    let address = serve(head, body);
    reqwest::get(format!("http://{address}/")).await.expect("answered")
}

#[tokio::test(flavor = "current_thread")]
async fn a_body_within_the_cap_is_read_whole() {
    let response = fetch(declared(1000), vec![7u8; 1000]).await;
    assert_eq!(read_capped(response, 1000).await, Ok(vec![7u8; 1000]));
}

#[tokio::test(flavor = "current_thread")]
async fn a_declared_body_over_the_cap_is_refused() {
    let response = fetch(declared(2000), vec![1u8; 2000]).await;
    assert_eq!(
        read_capped(response, 1000).await,
        Err(BodyError::TooLarge { cap: 1000 })
    );
}

#[tokio::test(flavor = "current_thread")]
async fn an_undeclared_body_over_the_cap_is_refused_as_it_arrives() {
    let response = fetch(UNDECLARED.to_owned(), vec![1u8; 5000]).await;
    assert_eq!(
        read_capped(response, 1000).await,
        Err(BodyError::TooLarge { cap: 1000 })
    );
}
