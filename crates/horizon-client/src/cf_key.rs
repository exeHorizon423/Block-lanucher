//! The CurseForge key, put back together. `build.rs` cuts the repository secret into masked
//! pieces (see `split_curseforge_key`); no complete copy of it exists in the source or the
//! library. [`get`] joins the pieces when CurseForge is first used and wipes its scratch
//! buffers. This makes the key harder to find in the APK; it cannot hide it from someone who
//! watches the app's network traffic, so the key is read-only and can be revoked.
include!(concat!(env!("OUT_DIR"), "/cf_key_parts.rs"));

/// The key, or None when the build had no secret.
pub fn get() -> Option<String> {
    assemble(ORDER.as_slice(), MASKED, MASKS)
}

fn assemble(order: &[u8], masked: &[&[u8]], masks: &[&[u8]]) -> Option<String> {
    if order.is_empty() {
        return None;
    }
    let mut joined: Vec<u8> = Vec::new();
    for &slot in order {
        let (piece, mask) = (masked.get(slot as usize)?, masks.get(slot as usize)?);
        joined.extend(piece.iter().zip(mask.iter()).map(|(b, m)| b ^ m));
    }
    let key = String::from_utf8(joined.clone()).ok();
    joined.fill(0);
    // black_box keeps the wipe from being optimised away.
    std::hint::black_box(&joined);
    key
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_join_in_order_whatever_the_storage_order() {
        let key = b"abc123XYZ";
        let masks: [&[u8]; 3] = [&[1, 2, 3], &[9, 8, 7, 6], &[5, 5]];
        let parts: [&[u8]; 3] = [&key[0..3], &key[3..7], &key[7..9]];
        let masked: Vec<Vec<u8>> = parts
            .iter()
            .zip(masks)
            .map(|(p, m)| p.iter().zip(m).map(|(b, x)| b ^ x).collect())
            .collect();
        // Stored as [piece 2, piece 0, piece 1].
        let m: [&[u8]; 3] = [&masked[2], &masked[0], &masked[1]];
        let k: [&[u8]; 3] = [masks[2], masks[0], masks[1]];
        assert_eq!(assemble(&[1, 2, 0], &m, &k).as_deref(), Some("abc123XYZ"));
        assert_eq!(assemble(&[], &m, &k), None);
        assert_eq!(assemble(&[7], &m, &k), None);
    }

    #[test]
    fn the_built_key_round_trips() {
        // Only meaningful when the variable was set while this test was built.
        match option_env!("HORIZON_CURSEFORGE_API_KEY") {
            Some(k) if !k.trim().is_empty() => assert_eq!(get().as_deref(), Some(k.trim())),
            _ => assert_eq!(get(), None),
        }
    }
}
