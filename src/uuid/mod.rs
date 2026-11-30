//! # UUID Module
//!
//! Provides deterministic UUIDv5 generation — the same namespace and name
//! always map to the same UUID — plus string parsing and the [`Uuid`] type.
//! Requires the `uuid` feature.
//!
//! v5 needs no randomness source, so it works everywhere the crate does,
//! including `wasm32-unknown-unknown` (workerd / browser).
//!
//! The `stringify` function wraps [`Uuid::from_str`] to turn a string back
//! into a [`Uuid`].

pub use uuid::Uuid;

/// Generates a deterministic Universally Unique Identifier version 5.
///
/// The same namespace and name always map to the same UUID. Useful for
/// stable identities derived from content, such as vector-database point
/// ids keyed by `relpath#index`.
///
/// # Examples
///
/// ```
/// use cryptox::uuid::{self, Uuid};
/// let a = uuid::v5(Uuid::NAMESPACE_OID, "stable-thing");
/// let b = uuid::v5(Uuid::NAMESPACE_OID, "stable-thing");
/// assert_eq!(a, b);
/// ```
pub fn v5(ns: Uuid, name: &str) -> Uuid {
    Uuid::new_v5(&ns, name.as_bytes())
}

/// Parses a UUID string into a [`Uuid`].
///
/// Wraps [`Uuid::from_str`] (which accepts both the standard hyphenated form
/// and the bare hex form).
///
/// # Errors
///
/// Returns the underlying [`uuid::Error`] when the string is not a valid UUID.
///
/// # Examples
///
/// ```
/// use cryptox::uuid::{self, Uuid};
/// let id = uuid::v5(Uuid::NAMESPACE_OID, "stable-thing");
/// let parsed = uuid::stringify(&id.to_string()).unwrap();
/// assert_eq!(id, parsed);
/// ```
pub fn stringify(id: &str) -> Result<Uuid, uuid::Error> {
    id.parse()
}

#[cfg(test)]
mod tests;
