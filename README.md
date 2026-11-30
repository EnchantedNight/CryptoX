# CryptoX

`cryptox` is a library providing centralized cryptography utility functions for Rust.

## Features

- **`uuid`**: Deterministic UUIDv5 generation — same namespace + name, same UUID (`v5`) — plus string parsing (`stringify`) and the `Uuid` type. Needs no randomness source, so it works everywhere the crate does.
- **`hash`**: One-shot SHA-256/SHA-512 hashes via `Algorithm`, and incremental hashing via `StreamingHasher` (pick an algorithm with an `Algorithm` enum, chainable `update`, `finalize_hex` / `finalize_bytes`).
- **`encrypt`**: AES-256-GCM sealing (`seal` / `open`, fresh 12-byte nonce per seal, `nonce‖ciphertext` blob out, `aad` bound into authentication) with HKDF-SHA256 key derivation (`derive`) for purpose-scoped subkeys. Compiles unmodified for `wasm32-unknown-unknown` (workerd / browser) — the nonce source is WebCrypto there, `getrandom` natively, with no backend configuration or rustflags in the consuming project.
- **`full`**: Enables all features.

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
cryptox = { version = "2.0.0", features = ["full"] }
```

## Quick Start

```rust
use cryptox::{encrypt, Algorithm, uuid::{self, Uuid}};

// Deterministic identity (e.g. vector-database point ids keyed by relpath#index)
let chunk_id = uuid::v5(Uuid::NAMESPACE_OID, "notes/idea.md#3");

// One-shot and streaming hashing
let hashed = Algorithm::sha256(b"content");
let streamed = StreamingHasher::new(Algorithm::Sha256).update(b"cont").update(b"ent").finalize_hex();

// Purpose-scoped subkey from a master secret, then seal a payload
let key: [u8; 32] = encrypt::derive(b"master secret", b"metalmind/v1", b"metalmind/rag", 32)
    .unwrap()
    .try_into()
    .unwrap();
let sealed = encrypt::seal(&key, b"secret payload", b"chunk-meta").unwrap();
assert_eq!(encrypt::open(&key, &sealed, b"chunk-meta").unwrap(), b"secret payload");
```

## Modules

- [`uuid`](https://docs.rs/cryptox/latest/cryptox/uuid/)
- [`hash`](https://docs.rs/cryptox/latest/cryptox/hash/)
- [`encrypt`](https://docs.rs/cryptox/latest/cryptox/encrypt/)

## License

MIT
