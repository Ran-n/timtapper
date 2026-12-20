/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:21.359932
+ Revised: 	2026/12/20 17:15:18.890801
*/

//! `HttpSource` against the test server: both card lists merged, errors named, set ids and release days read.

use std::collections::HashMap;

use serde_json::json;
use timtapper_catalog::CatalogError;
use timtapper_catalog_fetch::{CatalogSource, Endpoints, HttpSource};

use crate::server::{Reply, ok, serve};

fn leader(code: &str, name: &str) -> serde_json::Value {
    json!({"card_set_id": code, "card_name": name, "card_color": "Red", "card_type": "Leader", "card_image_id": code})
}

fn routes(pairs: Vec<(&str, Reply)>) -> HashMap<String, Reply> {
    pairs.into_iter().map(|(p, r)| (p.to_owned(), r)).collect()
}

async fn source(pairs: Vec<(&str, Reply)>) -> HttpSource {
    let base = serve(routes(pairs)).await;
    HttpSource::for_local_server(Endpoints {
        api: format!("{base}/api"),
        sets_page: format!("{base}/cards"),
        image: format!("{base}/img/{{code}}.jpg"),
        official: format!("{base}/official.json"),
        official_portrait: format!("{base}/official/{{code}}.webp"),
    })
    .expect("client")
}

fn list(items: &[serde_json::Value]) -> Reply {
    ok(serde_json::to_vec(items).expect("json"))
}

#[tokio::test]
async fn leaders_come_from_both_card_lists() {
    let src = source(vec![
        ("/api/allSetCards/", list(&[leader("OP01-001", "Zoro")])),
        ("/api/allSTCards/", list(&[leader("ST01-001", "Luffy (Parallel)")])),
    ])
    .await;
    let leaders = src.leaders().await.expect("leaders");
    let names: Vec<(&str, &str)> = leaders.iter().map(|l| (l.code.as_str(), l.name.as_str())).collect();
    assert_eq!(names, [("OP01-001", "Zoro"), ("ST01-001", "Luffy")]);
}

#[tokio::test]
async fn http_errors_bad_json_wrong_shapes_and_empty_lists_are_named() {
    let cases = [
        (
            Reply {
                status: 500,
                body: b"boom".to_vec(),
            },
            "network",
        ),
        (ok("{not json"), "invalid"),
        (ok("{\"a\": 1}"), "invalid"),
        (list(&[]), "invalid"),
    ];
    for (reply, kind) in cases {
        let src = source(vec![("/api/allSetCards/", reply), ("/api/allSTCards/", list(&[]))]).await;
        let err = src.leaders().await.expect_err("fails");
        let got = match err {
            CatalogError::Network(_) => "network",
            CatalogError::Invalid(_) => "invalid",
        };
        assert_eq!(got, kind, "{err}");
    }
}

#[tokio::test]
async fn the_app_source_refuses_plain_http_addresses() {
    let src = HttpSource::new(Endpoints {
        api: "http://127.0.0.1:9/api".into(),
        sets_page: "http://127.0.0.1:9/cards".into(),
        image: "http://127.0.0.1:9/{code}".into(),
        official: "http://127.0.0.1:9/official".into(),
        official_portrait: "http://127.0.0.1:9/{code}.webp".into(),
    })
    .expect("client");
    assert!(matches!(src.sources().await, Err(CatalogError::Network(_))));
    assert!(matches!(src.release_dates().await, Err(CatalogError::Network(_))));
    assert!(matches!(src.official().await, Err(CatalogError::Network(_))));
}

#[tokio::test]
async fn an_unreachable_server_is_a_network_error() {
    let src = HttpSource::for_local_server(Endpoints {
        api: "http://127.0.0.1:9/api".into(),
        sets_page: "http://127.0.0.1:9/cards".into(),
        image: "http://127.0.0.1:9/{code}".into(),
        official: "http://127.0.0.1:9/official".into(),
        official_portrait: "http://127.0.0.1:9/{code}.webp".into(),
    })
    .expect("client");
    assert!(matches!(src.sources().await, Err(CatalogError::Network(_))));
}

#[tokio::test]
async fn set_ids_merge_sets_and_decks_sorted_once() {
    let src = source(vec![
        (
            "/api/allSets/",
            list(&[json!({"set_id": "OP-02"}), json!({"set_id": "OP-01"})]),
        ),
        (
            "/api/allDecks/",
            list(&[
                json!({"structure_deck_id": "ST-01"}),
                json!({"structure_deck_id": "OP-01"}),
            ]),
        ),
    ])
    .await;
    let ids: Vec<String> = src.sources().await.expect("ids").into_iter().collect();
    assert_eq!(ids, ["OP-01", "OP-02", "ST-01"]);
    let empty = source(vec![("/api/allSets/", list(&[])), ("/api/allDecks/", list(&[]))]).await;
    assert!(matches!(empty.sources().await, Err(CatalogError::Invalid(_))));
}

#[tokio::test]
async fn release_days_and_card_images() {
    let page = "<table><tr><td>OP01</td><td>Romance Dawn</td><td>02 Dec 22</td></tr></table>";
    let src = source(vec![
        ("/cards", ok(page)),
        ("/img/OP01-001.jpg", ok(b"\x01\x02".to_vec())),
    ])
    .await;
    let days = src.release_dates().await.expect("days");
    assert_eq!(days.get("OP01").map(String::as_str), Some("2022-12-02"));
    assert_eq!(src.card_image("OP01-001").await.expect("image"), [1, 2]);
    assert!(
        matches!(src.card_image("OP09-009").await, Err(CatalogError::Network(_))),
        "a 404"
    );
    let nothing = source(vec![("/cards", ok("<p>maintenance</p>"))]).await;
    assert!(matches!(nothing.release_dates().await, Err(CatalogError::Invalid(_))));
}

#[test]
fn a_proxy_url_reqwest_refuses_is_an_error() {
    assert!(HttpSource::through_proxy(Endpoints::default(), "not a url").is_err());
    assert!(HttpSource::through_proxy(Endpoints::default(), "socks5h://127.0.0.1:9050").is_ok());
}

#[tokio::test]
async fn a_list_that_is_something_else_says_what_it_was() {
    for (body, said) in [
        ("null", "null"),
        ("true", "a flag"),
        ("5", "a number"),
        ("\"x\"", "text"),
        ("{}", "an object"),
    ] {
        let src = source(vec![("/api/allSetCards/", ok(body))]).await;
        match src.leaders().await {
            Err(CatalogError::Invalid(message)) => {
                assert_eq!(message, format!("allSetCards: expected a list, got {said}"));
            }
            other => panic!("{body}: {other:?}"),
        }
    }
}

#[tokio::test]
async fn a_card_code_that_is_not_one_is_never_asked_for() {
    // the address answers nothing: a request would fail as a network error, not as a refusal of the code
    let src = source(vec![]).await;
    for code in ["../admin", "OP01-001/../../x", "OP01", "OP01-", ""] {
        assert!(
            matches!(src.card_image(code).await, Err(CatalogError::Invalid(_))),
            "{code:?} is refused before the request"
        );
    }
}

#[tokio::test]
async fn an_image_or_page_over_its_cap_is_refused_not_read() {
    let big = vec![0u8; (8 << 20) + 1];
    let src = source(vec![("/img/OP01-001.jpg", ok(big.clone())), ("/cards", ok(big))]).await;
    assert!(matches!(
        src.card_image("OP01-001").await,
        Err(CatalogError::Invalid(_))
    ));
    assert!(matches!(src.release_dates().await, Err(CatalogError::Invalid(_))));
}

#[tokio::test]
async fn timtappers_own_list_and_its_portraits_are_read_and_a_broken_one_is_named() {
    let entry = json!({"code": "ST37-001", "name": "Luffy", "set_code": "ST37", "colors": ["Red", "Blue"]});
    let src = source(vec![
        ("/official.json", list(&[entry])),
        ("/official/ST37-001.webp", ok("picture")),
    ])
    .await;
    assert_eq!(src.official().await.expect("list")[0].colors, ["Red", "Blue"]);
    assert_eq!(src.official_portrait("ST37-001").await.expect("picture"), b"picture");
    assert!(matches!(
        src.official_portrait("../secret").await,
        Err(CatalogError::Invalid(_))
    ));
    let broken = source(vec![("/official.json", ok("<html>"))]).await;
    assert!(matches!(broken.official().await, Err(CatalogError::Invalid(_))));
}
