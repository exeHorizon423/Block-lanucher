//! Embeds Horizon's icon (`packaging/icons/horizon.ico`) in the Windows executables, as icon
//! resource 1: Explorer and the task bar show it, and the window takes it as its icon.
//! The optional Segment Heap manifest is embedded in the same resource compilation.
fn main() {
    split_curseforge_key();
    let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let ico = format!("{dir}/../../packaging/icons/horizon.ico");
    println!("cargo:rerun-if-changed={ico}");
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon(&ico);
        if std::env::var_os("CARGO_FEATURE_WINDOWS_SEGMENT_HEAP").is_some() {
            let manifest = format!("{dir}/windows-segment-heap.manifest");
            println!("cargo:rerun-if-changed={manifest}");
            resource.set_manifest_file(&manifest);
        }
        if let Err(e) = resource.compile() {
            panic!("embedding Windows resources: {e}");
        }
    }
}

/// Writes `$OUT_DIR/cf_key_parts.rs`: the CurseForge key from `HORIZON_CURSEFORGE_API_KEY`, cut
/// into pieces of uneven length, each masked with its own random bytes, stored in a shuffled
/// order among decoys. Nothing here prints the key. `src/cf_key.rs` puts it back together on
/// first use. Without the variable the file declares no pieces and CurseForge stays off.
fn split_curseforge_key() {
    println!("cargo:rerun-if-env-changed=HORIZON_CURSEFORGE_API_KEY");
    let out = std::env::var("OUT_DIR").unwrap_or_default();
    let key = std::env::var("HORIZON_CURSEFORGE_API_KEY")
        .unwrap_or_default()
        .trim()
        .to_owned();
    let mut rng = Rng::new();
    let bytes = key.as_bytes();
    // (masked piece, mask, position in the key)
    let mut pieces: Vec<(Vec<u8>, Vec<u8>, usize)> = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let len = (4 + rng.next() as usize % 6).min(bytes.len() - at);
        let mask: Vec<u8> = (0..len).map(|_| rng.next() as u8).collect();
        let masked = bytes[at..at + len]
            .iter()
            .zip(&mask)
            .map(|(b, m)| b ^ m)
            .collect();
        pieces.push((masked, mask, pieces.len()));
        at += len;
    }
    let real = pieces.len();
    // Decoys look like pieces and are never read.
    for _ in 0..(3 + rng.next() as usize % 4) {
        let len = 4 + rng.next() as usize % 6;
        let junk: Vec<u8> = (0..len).map(|_| rng.next() as u8).collect();
        let mask: Vec<u8> = (0..len).map(|_| rng.next() as u8).collect();
        pieces.push((junk, mask, usize::MAX));
    }
    // Shuffle the storage order; `order[i]` says where piece i of the key is stored.
    let n = pieces.len();
    let mut slots: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        slots.swap(i, rng.next() as usize % (i + 1));
    }
    let mut stored: Vec<Option<&(Vec<u8>, Vec<u8>, usize)>> = vec![None; n];
    let mut order = vec![0u8; real];
    for (piece, slot) in pieces.iter().zip(&slots) {
        stored[*slot] = Some(piece);
        if piece.2 != usize::MAX {
            order[piece.2] = *slot as u8;
        }
    }
    let mut code = String::new();
    let list = |v: &[u8]| {
        v.iter()
            .map(|b| b.to_string())
            .collect::<Vec<_>>()
            .join(",")
    };
    code.push_str(&format!(
        "pub(crate) const ORDER: [u8; {real}] = [{}];\n",
        list(&order)
    ));
    code.push_str("pub(crate) static MASKED: &[&[u8]] = &[\n");
    for p in stored.iter().flatten() {
        code.push_str(&format!("    &[{}],\n", list(&p.0)));
    }
    code.push_str("];\npub(crate) static MASKS: &[&[u8]] = &[\n");
    for p in stored.iter().flatten() {
        code.push_str(&format!("    &[{}],\n", list(&p.1)));
    }
    code.push_str("];\n");
    std::fs::write(format!("{out}/cf_key_parts.rs"), code).expect("writing cf_key_parts.rs");
}

/// A small xorshift seeded from the clock, the process and the std hasher's random state: build
/// scripts have no rand crate, and the masks only need to differ from build to build.
struct Rng(u64);

impl Rng {
    fn new() -> Self {
        use std::hash::{BuildHasher, Hasher};
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u128(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos()),
        );
        h.write_u32(std::process::id());
        Self(h.finish() | 1)
    }

    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x >> 8
    }
}
