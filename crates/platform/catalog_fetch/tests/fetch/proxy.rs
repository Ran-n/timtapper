/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/08 12:40:20.434964
+ Revised: 	2026/12/20 17:15:18.988101
*/

//! The leader tool's source asks only through its SOCKS proxy (`HttpSource::through_proxy`): a request reaches the
//! proxy with the host's name, never an address (`socks5h`: the proxy resolves it, so no lookup leaves this
//! machine), and with the proxy down the fetch fails as a network error without reaching the site directly.

use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

use serde_json::json;
use timtapper_catalog::CatalogError;
use timtapper_catalog_fetch::{CatalogSource, Endpoints, HttpSource};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

use crate::server::{ok, serve};

/// What the stub proxy was asked to connect to: a host name, or an address (which `socks5h` never sends).
#[derive(Debug, Clone, PartialEq, Eq)]
enum Asked {
    Name(String),
    Address,
}

/// A SOCKS5 proxy that records each CONNECT and tunnels it to `upstream`, whatever was asked; its URL and the record.
async fn stub_proxy(upstream: SocketAddr) -> (String, Arc<Mutex<Vec<Asked>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("binds");
    let url = format!("socks5h://{}", listener.local_addr().expect("address"));
    let asked = Arc::new(Mutex::new(Vec::new()));
    let record = Arc::clone(&asked);
    tokio::spawn(async move {
        while let Ok((client, _)) = listener.accept().await {
            tokio::spawn(tunnel(client, upstream, Arc::clone(&record)));
        }
    });
    (url, asked)
}

/// One SOCKS5 exchange (no authentication, CONNECT only), then the bytes both ways.
async fn tunnel(mut client: TcpStream, upstream: SocketAddr, asked: Arc<Mutex<Vec<Asked>>>) -> std::io::Result<()> {
    let mut greeting = [0u8; 2];
    client.read_exact(&mut greeting).await?;
    let mut methods = vec![0u8; usize::from(greeting[1])];
    client.read_exact(&mut methods).await?;
    client.write_all(&[5, 0]).await?;
    let mut head = [0u8; 4];
    client.read_exact(&mut head).await?;
    let target = match head[3] {
        3 => {
            let mut len = [0u8; 1];
            client.read_exact(&mut len).await?;
            let mut name = vec![0u8; usize::from(len[0])];
            client.read_exact(&mut name).await?;
            Asked::Name(String::from_utf8_lossy(&name).into_owned())
        }
        1 => {
            client.read_exact(&mut [0u8; 4]).await?;
            Asked::Address
        }
        _ => {
            client.read_exact(&mut [0u8; 16]).await?;
            Asked::Address
        }
    };
    client.read_exact(&mut [0u8; 2]).await?;
    asked.lock().expect("record").push(target);
    client.write_all(&[5, 0, 0, 1, 0, 0, 0, 0, 0, 0]).await?;
    let mut server = TcpStream::connect(upstream).await?;
    tokio::io::copy_bidirectional(&mut client, &mut server).await?;
    Ok(())
}

/// HTTPS endpoints on `host`, a name only a proxy can resolve (`.test` is reserved: it never resolves for real).
fn endpoints_on(host: &str) -> Endpoints {
    endpoints_with_scheme("https", host)
}

fn endpoints_with_scheme(scheme: &str, host: &str) -> Endpoints {
    Endpoints {
        api: format!("{scheme}://{host}/api"),
        sets_page: format!("{scheme}://{host}/cards"),
        image: format!("{scheme}://{host}/img/{{code}}.jpg"),
        official: format!("{scheme}://{host}/official.json"),
        official_portrait: format!("{scheme}://{host}/official/{{code}}.webp"),
    }
}

fn set_lists() -> HashMap<String, crate::server::Reply> {
    let list = |items: serde_json::Value| ok(serde_json::to_vec(&items).expect("json"));
    [
        ("/api/allSets/".to_owned(), list(json!([{"set_id": "OP-01"}]))),
        (
            "/api/allDecks/".to_owned(),
            list(json!([{"structure_deck_id": "ST-01"}])),
        ),
    ]
    .into()
}

#[tokio::test]
async fn every_request_reaches_the_proxy_by_name() {
    // the stub tunnels to a plain-HTTP server, so the TLS handshake fails after the CONNECT: what is checked is the
    // name the proxy was asked for, and that the fetch fails as a network error
    let site = serve(set_lists()).await;
    let upstream: SocketAddr = site.trim_start_matches("http://").parse().expect("the site's address");
    let (proxy, asked) = stub_proxy(upstream).await;
    let source = HttpSource::through_proxy(endpoints_on("optcgapi.test"), &proxy).expect("client");
    assert!(matches!(source.sources().await, Err(CatalogError::Network(_))));
    let asked = asked.lock().expect("record").clone();
    assert!(!asked.is_empty(), "nothing went through the proxy");
    assert!(
        asked.iter().all(|a| *a == Asked::Name("optcgapi.test".into())),
        "{asked:?}"
    );
}

#[tokio::test]
async fn plain_http_is_refused_before_the_proxy_is_asked_anything() {
    let (proxy, asked) = stub_proxy("127.0.0.1:9".parse().expect("an address")).await;
    let source = HttpSource::through_proxy(endpoints_with_scheme("http", "optcgapi.test"), &proxy).expect("client");
    assert!(matches!(source.sources().await, Err(CatalogError::Network(_))));
    assert!(
        asked.lock().expect("record").is_empty(),
        "a plain-HTTP request reached the proxy"
    );
}

#[tokio::test]
async fn a_proxy_that_is_down_stops_the_fetch_and_nothing_else_is_asked() {
    // the site itself is up, on this machine: a fetch that fell back to a direct connection would reach it
    let site = TcpListener::bind("127.0.0.1:0").await.expect("binds");
    let site_address = site.local_addr().expect("address");
    let reached = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&reached);
    tokio::spawn(async move {
        while site.accept().await.is_ok() {
            count.fetch_add(1, Ordering::SeqCst);
        }
    });
    let closed = TcpListener::bind("127.0.0.1:0").await.expect("binds");
    let proxy = format!("socks5h://{}", closed.local_addr().expect("address"));
    drop(closed);
    let source = HttpSource::through_proxy(endpoints_on(&site_address.to_string()), &proxy).expect("client");
    assert!(matches!(source.sources().await, Err(CatalogError::Network(_))));
    assert_eq!(
        reached.load(Ordering::SeqCst),
        0,
        "the site was reached without the proxy"
    );
}
