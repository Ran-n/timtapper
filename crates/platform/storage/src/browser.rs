/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:25.943867
+ Revised: 	2026/12/20 17:15:19.183980
*/

//! The web build's database file, kept where the Python web build kept it: Emscripten's IDBFS record in
//! IndexedDB. Database `/home/pyodide/.timtapper` (version 21), store `FILE_DATA`, key
//! `/home/pyodide/.timtapper/timtapper.db`, value `{timestamp, mode, contents: Uint8Array, revision}`. Reading and
//! writing that same record keeps a browser's events across the switch, in both directions. `revision` counts the
//! saves of this app (an absent one is 0, a record the Python build wrote has none): a save made from an older copy
//! is refused, so two tabs can't overwrite each other. Only the tab that holds the browser's lock
//! ([`claim_writer`]) opens the database; the lock lasts as long as the page.

use js_sys::{Reflect, Uint8Array};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

#[wasm_bindgen(inline_js = r#"
const DB = "/home/pyodide/.timtapper", STORE = "FILE_DATA", KEY = DB + "/timtapper.db", VERSION = 21;
const FILE_MODE = 33206; // a regular file, rw-rw-rw-, as IDBFS writes one
const LOCK = "timtapper-database";
// a reloaded page can ask before its old self has let go of the lock: it waits this long before it is another tab's
const WAIT_MS = 2000;
const YIELD_MS = 800;
let held = false; // Web Locks aren't re-entrant: one request per page
function open() {
  return new Promise((resolve, reject) => {
    const req = indexedDB.open(DB, VERSION);
    req.onupgradeneeded = () => {
      const db = req.result;
      if (!db.objectStoreNames.contains(STORE)) db.createObjectStore(STORE).createIndex("timestamp", "timestamp", { unique: false });
    };
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}
// "held": this page holds the lock until it closes; "refused": another tab does; "unsupported": no Web Locks here
export async function claim_writer() {
  if (held) return "held";
  if (!navigator.locks) return "unsupported";
  // a new release reloads every open tab at once: the one that had the data asks first, so it stays the one that does
  if (reloaded() && !was_writer()) await new Promise((done) => setTimeout(done, YIELD_MS));
  const wait = new AbortController();
  const given_up = setTimeout(() => wait.abort(), WAIT_MS);
  return new Promise((resolve, reject) => {
    navigator.locks.request(LOCK, { signal: wait.signal }, () => {
      clearTimeout(given_up);
      held = true;
      note_writer(true);
      resolve("held");
      return new Promise(() => {}); // never settles: the lock is kept until the page closes
    }).catch((error) => {
      if (!wait.signal.aborted) return reject(error);
      note_writer(false);
      resolve("refused");
    });
  });
}
function reloaded() {
  const visit = performance.getEntriesByType("navigation")[0];
  return !!visit && visit.type === "reload";
}
// this tab's own note, kept over a reload; a browser that blocks it only loses the order above
function was_writer() {
  try { return sessionStorage.getItem(LOCK) === "writer"; } catch { return false; }
}
function note_writer(writer) {
  try { writer ? sessionStorage.setItem(LOCK, "writer") : sessionStorage.removeItem(LOCK); } catch { /* blocked */ }
}
export async function load_db() {
  const db = await open();
  try {
    return await new Promise((resolve, reject) => {
      const get = db.transaction(STORE).objectStore(STORE).get(KEY);
      get.onsuccess = () => resolve(get.result
        ? { contents: new Uint8Array(get.result.contents), revision: String(get.result.revision || 0) }
        : null);
      get.onerror = () => reject(get.error);
    });
  } finally { db.close(); }
}
// Saves only if the record is still at `base`, in the same transaction as the read: a stale base rejects with
// "stale:<revision found>" and writes nothing. Resolves with the new revision.
export async function save_db(bytes, base) {
  const db = await open();
  try {
    return await new Promise((resolve, reject) => {
      const tx = db.transaction(STORE, "readwrite");
      const store = tx.objectStore(STORE);
      let next = 0;
      store.get(KEY).onsuccess = (e) => {
        const found = (e.target.result && e.target.result.revision) || 0;
        if (String(found) !== base) { reject("stale:" + found); tx.abort(); return; }
        next = found + 1;
        store.put({ timestamp: new Date(), mode: FILE_MODE, contents: bytes, revision: next }, KEY);
      };
      tx.oncomplete = () => resolve(String(next));
      tx.onerror = () => reject(tx.error);
      tx.onabort = () => reject(tx.error || "aborted");
    });
  } finally { db.close(); }
}
"#)]
extern "C" {
    #[wasm_bindgen(catch, js_name = claim_writer)]
    fn js_claim_writer() -> Result<js_sys::Promise, JsValue>;
    #[wasm_bindgen(catch, js_name = load_db)]
    fn js_load_db() -> Result<js_sys::Promise, JsValue>;
    #[wasm_bindgen(catch, js_name = save_db)]
    fn js_save_db(bytes: Uint8Array, base: &str) -> Result<js_sys::Promise, JsValue>;
}

/// IndexedDB refused to load or save the database, or the browser answered oddly.
#[derive(Debug, thiserror::Error)]
pub enum BrowserStoreError {
    /// The browser refused (full, private browsing, a failed transaction).
    #[error("browser storage: {0}")]
    Refused(String),
    /// Another tab saved the database after this one loaded it: this tab's change was not saved.
    #[error("another tab saved the database (revision {0}) after this one loaded it: reload to see its changes")]
    Stale(u64),
}

/// What the browser's lock says about this page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Claim {
    /// This page holds the lock: it may open and save the database.
    Held,
    /// Another tab holds it: this page must not open the database.
    Refused,
    /// The browser has no Web Locks: the revision check alone guards the saves.
    Unsupported,
}

/// The database file as the browser kept it, with its revision.
pub struct Saved {
    /// The database file's bytes.
    pub bytes: Vec<u8>,
    /// The number of saves this app made to it (0 when none).
    pub revision: u64,
}

fn js_error(err: &JsValue) -> BrowserStoreError {
    BrowserStoreError::Refused(err.as_string().unwrap_or_else(|| format!("{err:?}")))
}

/// A rejected save: a stale base says so, anything else is the browser's refusal.
fn save_error(err: &JsValue) -> BrowserStoreError {
    let stale = err
        .as_string()
        .and_then(|text| text.strip_prefix("stale:")?.parse().ok());
    match stale {
        Some(found) => BrowserStoreError::Stale(found),
        None => js_error(err),
    }
}

fn parse_revision(value: &JsValue) -> Result<u64, BrowserStoreError> {
    value
        .as_string()
        .and_then(|text| text.parse().ok())
        .ok_or_else(|| BrowserStoreError::Refused(format!("no revision in {value:?}")))
}

/// Asks for this tab's claim on the database. Call it before [`load`]: the first tab holds the browser's lock until
/// it closes, and any other gets [`Claim::Refused`] after waiting two seconds for it (a page just reloaded finds its old
/// self still holding it for a moment).
///
/// # Errors
/// [`BrowserStoreError`] when the browser can't answer.
pub async fn claim_writer() -> Result<Claim, BrowserStoreError> {
    let promise = js_claim_writer().map_err(|e| js_error(&e))?;
    let answer = JsFuture::from(promise).await.map_err(|e| js_error(&e))?;
    match answer.as_string().as_deref() {
        Some("held") => Ok(Claim::Held),
        Some("refused") => Ok(Claim::Refused),
        Some("unsupported") => {
            tracing::warn!("this browser has no Web Locks: two open tabs are guarded by the saved revision only");
            Ok(Claim::Unsupported)
        }
        _ => Err(BrowserStoreError::Refused(format!("unexpected lock answer {answer:?}"))),
    }
}

/// The database file's bytes and revision saved by an earlier visit (of either app), or `None` on a first visit.
///
/// # Errors
/// [`BrowserStoreError`] when IndexedDB refuses.
pub async fn load() -> Result<Option<Saved>, BrowserStoreError> {
    let found = JsFuture::from(js_load_db().map_err(|e| js_error(&e))?)
        .await
        .map_err(|e| js_error(&e))?;
    if found.is_null() {
        return Ok(None);
    }
    let contents = Reflect::get(&found, &"contents".into()).map_err(|e| js_error(&e))?;
    let revision = Reflect::get(&found, &"revision".into()).map_err(|e| js_error(&e))?;
    Ok(Some(Saved {
        bytes: Uint8Array::new(&contents).to_vec(),
        revision: parse_revision(&revision)?,
    }))
}

/// Saves the database file's bytes for the next visit, if the browser's copy is still at revision `base` (the one it
/// was loaded at, or the last save's). Returns the new revision.
///
/// # Errors
/// [`BrowserStoreError::Stale`] when another tab saved since `base`; [`BrowserStoreError::Refused`] when IndexedDB
/// refuses (full, or private browsing).
pub async fn save(bytes: &[u8], base: u64) -> Result<u64, BrowserStoreError> {
    let promise = js_save_db(Uint8Array::from(bytes), &base.to_string()).map_err(|e| js_error(&e))?;
    let saved = JsFuture::from(promise).await.map_err(|e| save_error(&e))?;
    parse_revision(&saved)
}
