/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:05:28.640351
+ Revised: 	2026/12/15 11:36:56.798017
*/

//! The verified download. Nothing of the file is requested before its checksum and signature are fetched and the
//! signature's statement (this version, this file name, this hash) holds for a trusted key; the bytes are then
//! streamed into the download folder, hashed as they come, and kept only if both hashes match.

use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::check::Offer;
use crate::http::{Http, PROOF_CAP};
use crate::signature::hashes::{Digests, Hashes, parse_b3};
use crate::signature::minisign::{Signature, SignatureError, Statement};
use crate::signature::{KeyError, PublicKey};

/// The largest file accepted.
pub const MAX_SIZE: u64 = 200 << 20;
/// The prefix of every download's file, which the start-up cleanup looks for.
pub const PREFIX: &str = "timtapper-update-";
/// The suffix of a download still being written: a run that quit leaves one, which the next start removes at once.
pub const PARTIAL: &str = ".part";
const CHUNK: usize = 64 << 10;
const IDLE: Duration = Duration::from_mins(1);
/// The longest a download may take.
pub(crate) const WHOLE: Duration = Duration::from_mins(30);

/// Why an update wasn't downloaded.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DownloadError {
    /// The request failed (short reason).
    #[error("{0}")]
    Network(String),
    /// The checksum file is unreadable.
    #[error("{0}")]
    Checksum(String),
    /// The bytes don't match the checksum.
    #[error("the file didn't match its checksum")]
    Mismatch,
    /// The signature is missing, unreadable or not by a release key.
    #[error("{0}")]
    Signature(SignatureError),
    /// A built-in key is malformed.
    #[error("{0}")]
    Key(KeyError),
    /// Over [`MAX_SIZE`].
    #[error("the file was too large")]
    TooLarge,
    /// No data for a minute, or over half an hour in all.
    #[error("the download was too slow")]
    TooSlow,
    /// Cancelled (by the person or by quitting).
    #[error("the download was cancelled")]
    Cancelled,
    /// The download folder couldn't be written.
    #[error("the file couldn't be saved ({0})")]
    Disk(String),
}

/// How large and how slow a download may be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// The largest file accepted.
    pub max_size: u64,
    /// The longest wait for more data.
    pub idle: Duration,
    /// The longest the whole download may take.
    pub whole: Duration,
}

impl Limits {
    /// A release's: 200 MiB, a minute without data, half an hour in all.
    pub const RELEASE: Self = Self {
        max_size: MAX_SIZE,
        idle: IDLE,
        whole: WHOLE,
    };
}

/// One download's settings.
pub struct Download<'a> {
    /// The client.
    pub http: &'a Http,
    /// The keys a signature must be by.
    pub keys: &'a [PublicKey],
    /// Where the file goes.
    pub folder: &'a Path,
    /// Set to stop; checked between chunks and once more after the checks.
    pub cancel: Arc<AtomicBool>,
    /// Its limits ([`Limits::RELEASE`] but in tests).
    pub limits: Limits,
}

/// A downloaded, verified file and its BLAKE3 hash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verified {
    /// The file in the download folder.
    pub path: PathBuf,
    /// Its BLAKE3 hash, lowercase hex.
    pub blake3: String,
    /// The release's `.minisig` text, which an elevated install checks the file with again.
    pub signature: String,
}

impl Download<'_> {
    /// Fetches the proof, then the file; `progress` gets the bytes so far and the declared size.
    ///
    /// # Errors
    /// [`DownloadError`]; the partial file is deleted.
    pub fn run(&self, offer: &Offer, progress: &mut dyn FnMut(u64, Option<u64>)) -> Result<Verified, DownloadError> {
        let proof = self.proof(offer)?;
        let (partial, finished) = self.paths()?;
        let fetched = self.fetch(&offer.asset.url, &partial, progress);
        let verified = fetched.and_then(|digests| {
            if digests.blake3 != proof.statement.blake3 {
                return Err(DownloadError::Mismatch);
            }
            proof
                .signature
                .check_file(&proof.key, &digests.blake2b)
                .map_err(DownloadError::Signature)?;
            if self.cancel.load(Ordering::SeqCst) {
                return Err(DownloadError::Cancelled);
            }
            // only a whole, verified file gets its name: until now it was a partial
            std::fs::rename(&partial, &finished).map_err(|e| DownloadError::Disk(e.to_string()))?;
            Ok(Verified {
                path: finished.clone(),
                blake3: digests.blake3,
                signature: proof.text.clone(),
            })
        });
        if verified.is_err() {
            remove(&partial);
        }
        verified
    }

    /// The checksum and signature, checked for this version, file name and hash before the file is asked for.
    fn proof(&self, offer: &Offer) -> Result<Proof, DownloadError> {
        let network = |e: crate::release::ReleaseError| DownloadError::Network(e.to_string());
        let b3 = self
            .http
            .text(&offer.checksum.url, "text/plain", PROOF_CAP)
            .map_err(network)?;
        let blake3 = parse_b3(&b3).map_err(DownloadError::Checksum)?;
        let text = self
            .http
            .text(&offer.signature.url, "text/plain", PROOF_CAP)
            .map_err(network)?;
        let signature = Signature::parse(&text).map_err(DownloadError::Signature)?;
        let statement = Statement {
            version: offer.release.version.to_string(),
            file: offer.asset.name.clone(),
            blake3,
        };
        let key = signature
            .accept(self.keys, &statement)
            .map_err(DownloadError::Signature)?;
        Ok(Proof {
            text,
            signature,
            key,
            statement,
        })
    }

    /// The partial file and the name the verified file gets, in the download folder.
    fn paths(&self) -> Result<(PathBuf, PathBuf), DownloadError> {
        std::fs::create_dir_all(self.folder).map_err(|e| DownloadError::Disk(e.to_string()))?;
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let finished = self.folder.join(format!("{PREFIX}{}-{stamp}", std::process::id()));
        let partial = self
            .folder
            .join(format!("{PREFIX}{}-{stamp}{PARTIAL}", std::process::id()));
        Ok((partial, finished))
    }

    /// Streams `url` into `path`, hashing as it goes.
    fn fetch(
        &self,
        url: &str,
        path: &Path,
        progress: &mut dyn FnMut(u64, Option<u64>),
    ) -> Result<Digests, DownloadError> {
        let mut answer = self
            .http
            .download(url, self.limits.idle)
            .map_err(|e| DownloadError::Network(e.to_string()))?;
        let declared = answer.body().content_length();
        if declared.is_some_and(|size| size > self.limits.max_size) {
            return Err(DownloadError::TooLarge);
        }
        let mut file = File::create(path).map_err(|e| DownloadError::Disk(e.to_string()))?;
        // held while written, so a start-up cleanup in another process leaves it ([`crate::install::clean_leftovers`])
        file.try_lock()
            .map_err(|e| DownloadError::Disk(format!("the file is locked: {e}")))?;
        let mut reader = answer.body_mut().as_reader();
        let digests = self.copy(&mut reader, &mut file, &mut |done| progress(done, declared))?;
        file.sync_all().map_err(|e| DownloadError::Disk(e.to_string()))?;
        Ok(digests)
    }

    /// Copies `reader` into `file` chunk by chunk, stopping on cancel, past the size limit or the whole-time limit,
    /// and hashing what is written.
    fn copy(
        &self,
        reader: &mut dyn Read,
        file: &mut File,
        progress: &mut dyn FnMut(u64),
    ) -> Result<Digests, DownloadError> {
        let mut hashes = Hashes::default();
        let (mut buffer, mut total, started) = (vec![0u8; CHUNK], 0u64, Instant::now());
        loop {
            if self.cancel.load(Ordering::SeqCst) {
                return Err(DownloadError::Cancelled);
            }
            let read = reader.read(&mut buffer).map_err(|e| stream_error(&e))?;
            if read == 0 {
                return Ok(hashes.finish());
            }
            total += read as u64;
            if total > self.limits.max_size {
                return Err(DownloadError::TooLarge);
            }
            if started.elapsed() > self.limits.whole {
                return Err(DownloadError::TooSlow);
            }
            hashes.update(&buffer[..read]);
            file.write_all(&buffer[..read])
                .map_err(|e| DownloadError::Disk(e.to_string()))?;
            progress(total);
        }
    }
}

/// What the checks before the download established: the signature's text and the parsed signature, the trusted key
/// that made it and the statement it makes.
struct Proof {
    text: String,
    signature: Signature,
    key: PublicKey,
    statement: Statement,
}

fn stream_error(error: &std::io::Error) -> DownloadError {
    // the client wraps its own read timeout in the error it gives
    let timed_out = matches!(
        error.kind(),
        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
    ) || error
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<ureq::Error>())
        .is_some_and(|inner| matches!(inner, ureq::Error::Timeout(_)));
    if timed_out {
        DownloadError::TooSlow
    } else {
        DownloadError::Network("the connection failed".into())
    }
}

/// Deletes `path`; a file already gone is fine, any other failure is logged.
pub(crate) fn remove(path: &Path) {
    if let Err(err) = std::fs::remove_file(path)
        && err.kind() != std::io::ErrorKind::NotFound
    {
        tracing::warn!(target: "timtapper::update", %err, path = %path.display(), "a failed download wasn't deleted");
    }
}
