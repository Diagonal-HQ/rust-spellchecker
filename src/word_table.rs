//! The layout of the built-in word table. `build.rs` writes it and the binary reads it in
//! place, so a run does not parse the lexicon.
//!
//! The table is `BUCKETS + 1` little-endian `u32` offsets, then the entries of each bucket.
//! An entry is one length byte and the word.

pub const BUCKETS: usize = 1 << 18;
const HEADER: usize = (BUCKETS + 1) * 4;

fn bucket(word: &[u8]) -> usize {
    let mix =
        |hash: u64, bits: u64| (hash.rotate_left(5) ^ bits).wrapping_mul(0x517c_c1b7_2722_0a95);
    let (chunks, rest) = word.as_chunks::<8>();
    let mut hash = word.len() as u64;
    for chunk in chunks {
        hash = mix(hash, u64::from_le_bytes(*chunk));
    }
    if !rest.is_empty() {
        let last = rest
            .iter()
            .rev()
            .fold(0, |bits, byte| bits << 8 | u64::from(*byte));
        hash = mix(hash, last);
    }
    (hash >> 32) as usize % BUCKETS
}

#[allow(dead_code)] // Only build.rs writes the table.
pub fn build(words: &std::collections::BTreeSet<String>) -> Vec<u8> {
    let mut buckets = vec![Vec::new(); BUCKETS];
    for word in words {
        let length = u8::try_from(word.len()).expect("a built-in word is longer than 255 bytes");
        let entries = &mut buckets[bucket(word.as_bytes())];
        entries.push(length);
        entries.extend_from_slice(word.as_bytes());
    }
    let mut table = Vec::new();
    let mut offset = HEADER;
    for entries in &buckets {
        table.extend_from_slice(&u32::try_from(offset).unwrap().to_le_bytes());
        offset += entries.len();
    }
    table.extend_from_slice(&u32::try_from(offset).unwrap().to_le_bytes());
    table.extend(buckets.into_iter().flatten());
    table
}

#[allow(dead_code)] // build.rs does not read the table.
pub fn contains(table: &[u8], word: &[u8]) -> bool {
    let offset = |index: usize| {
        let bytes = table[index * 4..index * 4 + 4].try_into().unwrap();
        u32::from_le_bytes(bytes) as usize
    };
    let index = bucket(word);
    let mut entries = &table[offset(index)..offset(index + 1)];
    while let Some((&length, rest)) = entries.split_first() {
        let (entry, following) = rest.split_at(usize::from(length));
        if entry == word {
            return true;
        }
        entries = following;
    }
    false
}
