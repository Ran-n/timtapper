/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:16:46.444156
+ Revised: 	2026/12/15 12:49:58.641926
*/

//! Reading a response body under a size cap. `reqwest::Response::bytes` reads whatever the server sends, so a
//! server (or a page it was pointed at) that sends gigabytes would fill memory; here the body is read chunk by chunk
//! and refused the moment it passes the cap, and a declared length over the cap is refused before a byte is read.
//! On the web the browser buffers the body first, so only the kept size is bounded there (see [`read_capped`]).
//! Timeouts are set on each request (`RequestBuilder::timeout`), which reqwest applies in the browser too.

/// Why a body wasn't read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum BodyError {
    /// The body is larger than the cap.
    #[error("the answer is larger than {cap} bytes")]
    TooLarge {
        /// The cap, in bytes.
        cap: usize,
    },
    /// The body couldn't be read to its end.
    #[error("the answer couldn't be read: {0}")]
    Read(String),
}

/// The whole body of `response`, if it is no larger than `cap` bytes.
///
/// Native targets read the body chunk by chunk and stop at the cap. In the browser `fetch` buffers the whole body
/// before any of it can be read, so there the cap bounds what is kept and parsed, not what is downloaded: a server
/// can still send gigabytes to the page before the cap refuses them (the request timeout bounds the wait). A declared
/// length over the cap is refused before the body is taken either way.
///
/// The same limit applies to redirects: native clients can refuse them (`reqwest::redirect::Policy::none()`), but the
/// browser follows them itself, so a web client can't stop one from reaching another address. Callers that must not
/// follow a redirect (`timtapper-tcg-plus`) say so where they build their client.
///
/// # Errors
/// [`BodyError::TooLarge`] when it is (declared or received), [`BodyError::Read`] when the connection fails.
pub async fn read_capped(response: reqwest::Response, cap: usize) -> Result<Vec<u8>, BodyError> {
    if response.content_length().is_some_and(|declared| declared > cap as u64) {
        return Err(BodyError::TooLarge { cap });
    }
    #[cfg(not(target_arch = "wasm32"))]
    let body = read_chunks(response, cap).await?;
    #[cfg(target_arch = "wasm32")]
    let body = response
        .bytes()
        .await
        .map_err(|e| BodyError::Read(e.without_url().to_string()))?
        .to_vec();
    if body.len() > cap {
        return Err(BodyError::TooLarge { cap });
    }
    Ok(body)
}

/// Reads the body chunk by chunk, refusing the moment it passes `cap`.
#[cfg(not(target_arch = "wasm32"))]
async fn read_chunks(mut response: reqwest::Response, cap: usize) -> Result<Vec<u8>, BodyError> {
    let mut body = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|e| BodyError::Read(e.without_url().to_string()))?
    {
        if body.len() + chunk.len() > cap {
            return Err(BodyError::TooLarge { cap });
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}
