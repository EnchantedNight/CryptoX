use cryptox::{encrypt, hash::Algorithm, hash::StreamingHasher, uuid, uuid::Uuid};

fn main() {
    let id = String::from(uuid::v5(Uuid::NAMESPACE_OID, "cryptox/document"));
    println!("Stable UUID v5 is - {}", id);

    let mut sha = Algorithm::sha256(id.as_bytes());
    println!("SHA256 is - {}", sha);

    sha = Algorithm::sha512(id.as_bytes());
    println!("SHA512 is - {}", sha);

    let streamed = StreamingHasher::new(Algorithm::Sha256)
        .update(b"hello ")
        .update(b"world")
        .finalize_hex();
    println!("Streaming SHA256 is - {}", streamed);

    let parsed = uuid::stringify(&id).unwrap();
    println!("Parsed back is - {} (matches: {})", parsed, parsed.to_string() == id);

    let key: [u8; encrypt::KEY_LEN] = encrypt::derive(
        b"master secret",
        b"metalmind/v1",
        b"metalmind/rag",
        encrypt::KEY_LEN,
    )
    .unwrap()
    .try_into()
    .unwrap();
    let sealed = encrypt::seal(&key, b"payload", b"chunk-meta").unwrap();
    println!("Sealed blob is - {} bytes", sealed.len());

    let opened = encrypt::open(&key, &sealed, b"chunk-meta").unwrap();
    println!("Opened back is - {}", String::from_utf8_lossy(&opened));
}
