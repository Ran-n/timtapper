/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:25.943867
+ Revised: 	2026/12/02 21:15:24.343922
*/

//! The web build's database file, kept where the Python web build kept it: Emscripten's IDBFS record in
//! IndexedDB. Database `/home/pyodide/.timtapper` (version 21), store `FILE_DATA`, key
//! `/home/pyodide/.timtapper/timtapper.db`, value `{timestamp, mode, contents: Uint8Array}`. Reading and writing
//! that same record keeps a browser's events across the switch, in both directions.

use js_sys::Uint8Array;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

#[wasm_bindgen(inline_js = r#"
const DB = "/home/pyodide/.timtapper", STORE = "FILE_DATA", KEY = DB + "/timtapper.db", VERSION = 21;
const FILE_MODE = 33206; // a regular file, rw-rw-rw-, as IDBFS writes one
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
export async function load_db() {
  const db = await open();
  try {
    return await new Promise((resolve, reject) => {
      const get = db.transaction(STORE).objectStore(STORE).get(KEY);
      get.onsuccess = () => resolve(get.result ? new Uint8Array(get.result.contents) : null);
      get.onerror = () => reject(get.error);
    });
  } finally { db.close(); }
}
export async function save_db(bytes) {
  const db = await open();
  try {
    await new Promise((resolve, reject) => {
      const tx = db.transaction(STORE, "readwrite");
      tx.objectStore(STORE).put({ timestamp: new Date(), mode: FILE_MODE, contents: bytes }, KEY);
      tx.oncomplete = () => resolve();
      tx.onerror = () => reject(tx.error);
    });
  } finally { db.close(); }
}
"#)]
extern "C" {
    #[wasm_bindgen(catch)]
    fn load_db() -> Result<js_sys::Promise, JsValue>;
    #[wasm_bindgen(catch)]
    fn save_db(bytes: Uint8Array) -> Result<js_sys::Promise, JsValue>;
}

/// IndexedDB refused to load or save the database.
#[derive(Debug, thiserror::Error)]
#[error("browser storage: {0}")]
pub struct BrowserStoreError(String);

fn js_error(err: &JsValue) -> BrowserStoreError {
    BrowserStoreError(err.as_string().unwrap_or_else(|| format!("{err:?}")))
}

/// The database file's bytes saved by an earlier visit (of either app), or `None` on a first visit.
///
/// # Errors
/// [`BrowserStoreError`] when IndexedDB refuses.
pub async fn load() -> Result<Option<Vec<u8>>, BrowserStoreError> {
    let found = JsFuture::from(load_db().map_err(|e| js_error(&e))?)
        .await
        .map_err(|e| js_error(&e))?;
    Ok((!found.is_null()).then(|| Uint8Array::new(&found).to_vec()))
}

/// Save the database file's bytes for the next visit.
///
/// # Errors
/// [`BrowserStoreError`] when IndexedDB refuses (full, or private browsing).
pub async fn save(bytes: &[u8]) -> Result<(), BrowserStoreError> {
    let promise = save_db(Uint8Array::from(bytes)).map_err(|e| js_error(&e))?;
    JsFuture::from(promise).await.map_err(|e| js_error(&e))?;
    Ok(())
}

/// Saves `store` for the next visit: call it after every write, since on the web the database lives in memory.
///
/// # Errors
/// [`timtapper_events::StoreError::Database`] when the bytes can't be taken or IndexedDB refuses; the change is
/// still in memory, so the caller tells the person it wasn't saved.
pub async fn persist(store: &mut crate::SqliteStore) -> Result<(), timtapper_events::StoreError> {
    let bytes = store.to_bytes()?;
    save(&bytes).await.map_err(|e| {
        tracing::error!(%e, "the database was not saved to browser storage");
        timtapper_events::StoreError::Database(e.to_string())
    })
}
