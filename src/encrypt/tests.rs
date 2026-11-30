use super::{derive, open, seal, Error, KEY_LEN};

const KEY: [u8; KEY_LEN] = [7u8; KEY_LEN];

#[test]
fn seal_open_roundtrip() {
    let sealed = seal(&KEY, b"payload", b"ctx").unwrap();
    assert_eq!(open(&KEY, &sealed, b"ctx").unwrap(), b"payload");
}

#[test]
fn empty_plaintext_roundtrip() {
    let sealed = seal(&KEY, b"", b"ctx").unwrap();
    assert!(open(&KEY, &sealed, b"ctx").unwrap().is_empty());
}

#[test]
fn fresh_nonce_per_seal() {
    let a = seal(&KEY, b"same", b"ctx").unwrap();
    let b = seal(&KEY, b"same", b"ctx").unwrap();
    assert_ne!(a, b);
    assert_eq!(open(&KEY, &a, b"ctx").unwrap(), open(&KEY, &b, b"ctx").unwrap());
}

#[test]
fn sealed_has_nonce_prefix() {
    let sealed = seal(&KEY, b"payload", b"ctx").unwrap();
    assert_eq!(sealed.len(), super::NONCE_LEN + b"payload".len() + super::TAG_LEN);
}

#[test]
fn wrong_key_fails() {
    let sealed = seal(&KEY, b"payload", b"ctx").unwrap();
    let other = [8u8; KEY_LEN];
    assert_eq!(open(&other, &sealed, b"ctx"), Err(Error::Open));
}

#[test]
fn tampered_ciphertext_fails() {
    let sealed = seal(&KEY, b"payload", b"ctx").unwrap();
    let mut tampered = sealed.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 0x01;
    assert_eq!(open(&KEY, &tampered, b"ctx"), Err(Error::Open));
}

#[test]
fn mismatched_aad_fails() {
    let sealed = seal(&KEY, b"payload", b"ctx-a").unwrap();
    assert_eq!(open(&KEY, &sealed, b"ctx-b"), Err(Error::Open));
}

#[test]
fn truncated_blob_fails() {
    assert_eq!(open(&KEY, &[0u8; super::NONCE_LEN + super::TAG_LEN - 1], b"ctx"), Err(Error::Open));
}

#[test]
fn derive_rfc5869_case1() {
    // A.1: IKM = 0x0b x 22, salt = 000102..0c, info = f0f1..f9, L = 42
    let okm = derive(
        &[0x0b; 22],
        &[0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c],
        &[0xf0, 0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9],
        42,
    )
    .unwrap();
    assert_eq!(
        okm,
        [
            0x3c, 0xb2, 0x5f, 0x25, 0xfa, 0xac, 0xd5, 0x7a, 0x90, 0x43, 0x4f, 0x64, 0xd0, 0x36,
            0x2f, 0x2a, 0x2d, 0x2d, 0x0a, 0x90, 0xcf, 0x1a, 0x5a, 0x4c, 0x5d, 0xb0, 0x2d, 0x56,
            0xec, 0xc4, 0xc5, 0xbf, 0x34, 0x00, 0x72, 0x08, 0xd5, 0xb8, 0x87, 0x18, 0x58, 0x65,
        ]
    );
}

#[test]
fn derive_rejects_zero_length() {
    assert_eq!(derive(b"ikm", b"salt", b"info", 0), Err(Error::Length));
}

#[test]
fn derive_rejects_overlong() {
    assert_eq!(derive(b"ikm", b"salt", b"info", 255 * 32 + 1), Err(Error::Length));
}

#[test]
fn derive_is_deterministic_and_info_separated() {
    let a = derive(b"ikm", b"salt", b"purpose-a", 32).unwrap();
    let b = derive(b"ikm", b"salt", b"purpose-a", 32).unwrap();
    let c = derive(b"ikm", b"salt", b"purpose-b", 32).unwrap();
    assert_eq!(a, b);
    assert_ne!(a, c);
}
