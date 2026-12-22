/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:58:06.933064
+ Revised: 	2026/12/22 20:48:39.194798
*/

//! A page served on localhost: the sign-in test's stand-in for TCG+. It keeps a session token in its local storage
//! when given one, as TCG+ does once a person has signed in.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

/// Serves `page` to every request on a free localhost port; returns the port. The server ends with the test process.
pub fn serve(page: String) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a localhost port");
    let port = listener.local_addr().expect("the port").port();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            answer(stream, &page);
        }
    });
    port
}

/// The page that signs the window in: it stores `token` the way TCG+ keeps its session.
pub fn signed_in_page(token: &str) -> String {
    format!(
        "<!doctype html><html><body><p>TCG+ test site</p>\
         <script>localStorage.setItem(\"userToken\", \"{token}\");</script></body></html>"
    )
}

/// The page of a window that never signs in.
pub fn signed_out_page() -> String {
    "<!doctype html><html><body><p>TCG+ test site, signed out</p></body></html>".to_owned()
}

/// A page that leaves for Google's sign-in a moment after it opens, as a person picking "Sign in with Google" would.
pub fn refusing_page() -> String {
    "<!doctype html><html><body><p>TCG+ test site, leaving for Google</p>\
     <script>setTimeout(function () { location.href = \"https://accounts.google.com/o/oauth2/auth\"; }, 200);</script>\
     </body></html>"
        .to_owned()
}

/// Answers one request. A connection that sends nothing (a browser's pre-connect) is closed without an answer, and
/// the server keeps serving.
fn answer(mut stream: TcpStream, page: &str) {
    let mut request = [0_u8; 4096];
    match stream.read(&mut request) {
        Ok(0) | Err(_) => return,
        Ok(_) => {}
    }
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        page.len()
    );
    stream.write_all(head.as_bytes()).expect("the head");
    stream.write_all(page.as_bytes()).expect("the page");
}
