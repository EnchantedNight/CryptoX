//! # Encrypt Module
//!
//! AES-256-GCM authenticated encryption with HKDF-SHA256 key derivation.
//! Requires the `encrypt` feature.
//!
//! - [`seal`] encrypts with a fresh 12-byte nonce and returns `nonce‖ciphertext`
//!   as one blob — callers persist a single value, like an envelope.
//! - [`open`] authenticates and decrypts such a blob. The additional
//!   authenticated data (`aad`) is bound to the ciphertext: a mismatched key,
//!   a tampered blob, or different `aad` all fail closed.
//! - [`derive`] expands a high-entropy input (a master key or passphrase)
//!   into purpose-scoped subkeys via HKDF-SHA256, so one secret can back
//!   many independent keys.
//!
//! ## Portability
//!
//! The module compiles unmodified for `wasm32-unknown-unknown` (workerd /
//! browser): the nonce source is `getrandom` on native targets and
//! WebCrypto's `crypto.getRandomValues` on wasm. No backend configuration
//! or rustflags are needed in the consuming project.

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use hkdf::Hkdf;
use sha2::Sha256;

/// Nonce length in bytes (AES-GCM's 96-bit standard).
pub const NONCE_LEN: usize = 12;
/// Key length in bytes (AES-256).
pub const KEY_LEN: usize = 32;
const TAG_LEN: usize = 16;

/// Upper bound for HKDF-SHA256 output: 255 × hash length.
const MAX_DERIVE_LEN: usize = 255 * 32;

/// WebCrypto's per-call cap for `getRandomValues`.
const MAX_RANDOM_LEN: usize = 65536;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The randomness source failed; no value was produced.
    Random,
    /// `derive` length outside `1..=8160` bytes.
    Length,
    /// Sealing failed; no value was produced.
    Seal,
    /// Authentication failed — wrong key, truncated or tampered blob, or
    /// mismatched `aad`. Nothing about the cause is distinguishable here
    /// by design.
    Open,
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::Random => write!(f, "randomness source failed"),
            Error::Length => write!(f, "derive length out of bounds (1..=8160)"),
            Error::Seal => write!(f, "sealing failed"),
            Error::Open => write!(f, "open failed: wrong key, tampered blob, or mismatched aad"),
        }
    }
}

impl std::error::Error for Error {}

/// Seals plaintext with AES-256-GCM under `key`, binding `aad` as
/// additional authenticated data.
///
/// Returns `nonce‖ciphertext` as one blob. Every call uses a fresh nonce,
/// so sealing the same plaintext twice yields different blobs.
///
/// # Errors
///
/// Returns [`Error::Random`] if the nonce source fails, [`Error::Seal`] on
/// the (practically unreachable) encryption failure.
///
/// # Examples
///
/// ```
/// use cryptox::encrypt;
/// let key = [7u8; 32];
/// let sealed = encrypt::seal(&key, b"hello", b"ctx").unwrap();
/// assert_eq!(encrypt::open(&key, &sealed, b"ctx").unwrap(), b"hello");
/// ```
pub fn seal(key: &[u8; KEY_LEN], plaintext: &[u8], aad: &[u8]) -> Result<Vec<u8>, Error> {
    let nonce_bytes = random_bytes(NONCE_LEN)?;
    let cipher = Aes256Gcm::new(key.into());
    let nonce = Nonce::try_from(nonce_bytes.as_slice()).map_err(|_| Error::Random)?;
    let ciphertext = cipher
        .encrypt(&nonce, Payload { msg: plaintext, aad })
        .map_err(|_| Error::Seal)?;
    let mut out = Vec::with_capacity(NONCE_LEN + ciphertext.len());
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

/// Opens a blob produced by [`seal`], verifying both the ciphertext and
/// the `aad`.
///
/// # Errors
///
/// Returns [`Error::Open`] for a wrong key, truncated or tampered blob, or
/// mismatched `aad` — the causes are indistinguishable by design.
///
/// # Examples
///
/// ```
/// use cryptox::encrypt;
/// let key = [7u8; 32];
/// let sealed = encrypt::seal(&key, b"hello", b"ctx").unwrap();
/// assert!(encrypt::open(&key, &sealed, b"other").is_err());
/// ```
pub fn open(key: &[u8; KEY_LEN], sealed: &[u8], aad: &[u8]) -> Result<Vec<u8>, Error> {
    if sealed.len() < NONCE_LEN + TAG_LEN {
        return Err(Error::Open);
    }
    let (nonce_bytes, ciphertext) = sealed.split_at(NONCE_LEN);
    let nonce = Nonce::try_from(nonce_bytes).map_err(|_| Error::Open)?;
    let cipher = Aes256Gcm::new(key.into());
    cipher
        .decrypt(&nonce, Payload { msg: ciphertext, aad })
        .map_err(|_| Error::Open)
}

/// Derives a subkey of `len` bytes from `ikm` with HKDF-SHA256.
///
/// Use distinct `info` values (e.g. `b"metalmind/rag"`) per purpose so one
/// master secret yields independent keys.
///
/// # Errors
///
/// Returns [`Error::Length`] when `len` is `0` or above the HKDF-SHA256
/// maximum of 8160 bytes.
///
/// # Examples
///
/// ```
/// use cryptox::encrypt;
/// // RFC 5869 A.1 test vector
/// let okm = encrypt::derive(
///     &[0x0b; 22],
///     &[0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c],
///     &[0xf0, 0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9],
///     42,
/// ).unwrap();
/// assert_eq!(okm.len(), 42);
/// ```
pub fn derive(ikm: &[u8], salt: &[u8], info: &[u8], len: usize) -> Result<Vec<u8>, Error> {
    if len == 0 || len > MAX_DERIVE_LEN {
        return Err(Error::Length);
    }
    let hkdf = Hkdf::<Sha256>::new(Some(salt), ikm);
    let mut out = vec![0u8; len];
    hkdf.expand(info, &mut out).map_err(|_| Error::Length)?;
    Ok(out)
}

/// Fresh cryptographically random bytes from the target's CSPRNG:
/// `getrandom` on native targets, WebCrypto on wasm.
fn random_bytes(len: usize) -> Result<Vec<u8>, Error> {
    if len == 0 {
        return Ok(Vec::new());
    }
    if len > MAX_RANDOM_LEN {
        return Err(Error::Random);
    }
    random_bytes_impl(len)
}

#[cfg(target_arch = "wasm32")]
fn random_bytes_impl(len: usize) -> Result<Vec<u8>, Error> {
    use js_sys::{JsString, Reflect};
    use wasm_bindgen::JsCast;

    let crypto = Reflect::get(&js_sys::global(), &JsString::from("crypto"))
        .map_err(|_| Error::Random)?
        .unchecked_into::<web_sys::Crypto>();
    let mut out = vec![0u8; len];
    crypto
        .get_random_values_with_u8_array(&mut out)
        .map_err(|_| Error::Random)?;
    Ok(out)
}

#[cfg(not(target_arch = "wasm32"))]
fn random_bytes_impl(len: usize) -> Result<Vec<u8>, Error> {
    let mut out = vec![0u8; len];
    getrandom::fill(&mut out).map_err(|_| Error::Random)?;
    Ok(out)
}

#[cfg(test)]
mod tests;
