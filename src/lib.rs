//! # CryptoX
//!
//! `cryptox` is a library providing centralized cryptography and utility functions.
//! It aims to be simple and easy to use, with features that can be enabled or disabled as needed.
//!
//! ## Features
//!
//! - **`uuid`**: Provides deterministic UUIDv5 generation (same namespace + name, same UUID) and string parsing.
//! - **`hash`**: Provides one-shot SHA-256/SHA-512 via [`Algorithm`] and incremental hashing via [`StreamingHasher`].
//! - **`encrypt`**: Provides AES-256-GCM sealing with HKDF-SHA256 key derivation. Works on native targets
//!   and on `wasm32-unknown-unknown` (workerd / browser) with no extra build configuration.
//! - **`full`**: Enables all features.
//!
//! ## Modules
//!
//! Each feature corresponds to a module:
//!
//! - [`uuid`] (requires `uuid` feature)
//! - [`hash`] (requires `hash` feature)
//! - [`encrypt`] (requires `encrypt` feature)
//!
//! ## Re-exports
//!
//! For convenience, when a feature is enabled, its contents are re-exported at the crate root.
//!
//! ```rust
//! // Example usage (with 'hash', 'uuid' and 'encrypt' features enabled)
//! # #[cfg(all(feature = "hash", feature = "uuid", feature = "encrypt"))]
//! # {
//! use cryptox::{encrypt, Algorithm, uuid::{self, Uuid}};
//!
//! let hashed = Algorithm::sha256(b"content");
//! let stable_id = uuid::v5(Uuid::NAMESPACE_OID, "stable-thing");
//!
//! let key: [u8; 32] = encrypt::derive(b"secret", b"salt", b"purpose", 32).unwrap().try_into().unwrap();
//! let sealed = encrypt::seal(&key, b"payload", b"context").unwrap();
//! assert_eq!(encrypt::open(&key, &sealed, b"context").unwrap(), b"payload");
//! # }
//! ```

#[cfg(feature = "hash")]
pub mod hash;
#[cfg(feature = "uuid")]
pub mod uuid;
#[cfg(feature = "encrypt")]
pub mod encrypt;

#[cfg(feature = "hash")]
pub use hash::*;
#[cfg(feature = "uuid")]
pub use uuid::*;
#[cfg(feature = "encrypt")]
pub use encrypt::*;
