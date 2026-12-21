//! Std-only BLAKE3 (unkeyed hash, 32-byte output) for xtask's §56.0 log `inputs`, the journey runner's bundle
//! cross-check and tree digests (BD-064.03, BD-064.06, BD-064.08, BD-059). xtask takes no dependencies, so this is the
//! BLAKE3 specification's reference algorithm written out; the tests pin it to the published test vectors (input
//! `i % 251`, produced with `b3sum`) and the journey e2e test cross-checks it against `fs-blake3` through the receipt's
//! `spec_hash`.
//!
//! Inputs over 1 MiB are hashed on four threads: `check-stack-lock` reads about 2 GB of `.deps/` in an unoptimised build,
//! and one thread needs longer than the check's time limit.
//!
//! What green does NOT prove: speed (this is the portable form, without SIMD), or the keyed and derive-key modes, which
//! are not implemented.

const IV: [u32; 8] = [
    0x6A09_E667,
    0xBB67_AE85,
    0x3C6E_F372,
    0xA54F_F53A,
    0x510E_527F,
    0x9B05_688C,
    0x1F83_D9AB,
    0x5BE0_CD19,
];
const MSG_PERMUTATION: [usize; 16] = [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8];
const BLOCK_LEN: usize = 64;
const CHUNK_LEN: usize = 1024;
/// A power-of-two number of chunks, so every whole leaf is a complete subtree of the hash.
const LEAF_LEN: usize = 1024 * CHUNK_LEN;
/// Half the 8-core limit, because a lane runs other checks at the same time.
const THREADS: usize = 4;
const CHUNK_START: u32 = 1;
const CHUNK_END: u32 = 2;
const PARENT: u32 = 4;
const ROOT: u32 = 8;

fn g(s: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize, mx: u32, my: u32) {
    s[a] = s[a].wrapping_add(s[b]).wrapping_add(mx);
    s[d] = (s[d] ^ s[a]).rotate_right(16);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] = (s[b] ^ s[c]).rotate_right(12);
    s[a] = s[a].wrapping_add(s[b]).wrapping_add(my);
    s[d] = (s[d] ^ s[a]).rotate_right(8);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] = (s[b] ^ s[c]).rotate_right(7);
}

fn round(s: &mut [u32; 16], m: &[u32; 16]) {
    g(s, 0, 4, 8, 12, m[0], m[1]);
    g(s, 1, 5, 9, 13, m[2], m[3]);
    g(s, 2, 6, 10, 14, m[4], m[5]);
    g(s, 3, 7, 11, 15, m[6], m[7]);
    g(s, 0, 5, 10, 15, m[8], m[9]);
    g(s, 1, 6, 11, 12, m[10], m[11]);
    g(s, 2, 7, 8, 13, m[12], m[13]);
    g(s, 3, 4, 9, 14, m[14], m[15]);
}

fn compress(
    cv: &[u32; 8],
    block: &[u32; 16],
    counter: u64,
    block_len: u32,
    flags: u32,
) -> [u32; 16] {
    #[allow(clippy::cast_possible_truncation)]
    let (lo, hi) = (counter as u32, (counter >> 32) as u32);
    let mut s = [
        cv[0], cv[1], cv[2], cv[3], cv[4], cv[5], cv[6], cv[7], IV[0], IV[1], IV[2], IV[3], lo, hi,
        block_len, flags,
    ];
    let mut m = *block;
    for r in 0..7 {
        round(&mut s, &m);
        if r < 6 {
            m = std::array::from_fn(|i| m[MSG_PERMUTATION[i]]);
        }
    }
    for i in 0..8 {
        s[i] ^= s[i + 8];
        s[i + 8] ^= cv[i];
    }
    s
}

fn words(bytes: &[u8]) -> [u32; 16] {
    let mut padded = [0u8; BLOCK_LEN];
    padded[..bytes.len()].copy_from_slice(bytes);
    std::array::from_fn(|i| {
        u32::from_le_bytes([
            padded[4 * i],
            padded[4 * i + 1],
            padded[4 * i + 2],
            padded[4 * i + 3],
        ])
    })
}

fn first8(s: &[u32; 16]) -> [u32; 8] {
    std::array::from_fn(|i| s[i])
}

/// The last compression of a node, kept unevaluated so the root can set `ROOT`.
struct Output {
    cv: [u32; 8],
    block: [u32; 16],
    counter: u64,
    block_len: u32,
    flags: u32,
}

impl Output {
    fn chaining_value(&self) -> [u32; 8] {
        first8(&compress(
            &self.cv,
            &self.block,
            self.counter,
            self.block_len,
            self.flags,
        ))
    }

    fn root(&self) -> [u8; 32] {
        let s = compress(&self.cv, &self.block, 0, self.block_len, self.flags | ROOT);
        let mut out = [0u8; 32];
        for (i, w) in s.iter().take(8).enumerate() {
            out[4 * i..4 * i + 4].copy_from_slice(&w.to_le_bytes());
        }
        out
    }
}

fn chunk_output(chunk: &[u8], counter: u64) -> Output {
    let mut cv = IV;
    let blocks: Vec<&[u8]> = if chunk.is_empty() {
        vec![&[][..]]
    } else {
        chunk.chunks(BLOCK_LEN).collect()
    };
    let last = blocks.len() - 1;
    for (i, block) in blocks.iter().enumerate().take(last) {
        let flags = if i == 0 { CHUNK_START } else { 0 };
        cv = first8(&compress(&cv, &words(block), counter, 64, flags));
    }
    let flags = CHUNK_END | if last == 0 { CHUNK_START } else { 0 };
    Output {
        cv,
        block: words(blocks[last]),
        counter,
        block_len: u32::try_from(blocks[last].len()).unwrap_or(64),
        flags,
    }
}

fn subtree(input: &[u8], counter: u64) -> Output {
    if input.len() <= CHUNK_LEN {
        return chunk_output(input, counter);
    }
    // The left subtree takes the largest power-of-two number of whole chunks that leaves at least one byte.
    let chunks = input.len().div_ceil(CHUNK_LEN) as u64;
    let left_chunks = 1u64 << (63 - (chunks - 1).leading_zeros());
    let left_len = usize::try_from(left_chunks).unwrap_or(usize::MAX) * CHUNK_LEN;
    let l = subtree(&input[..left_len], counter).chaining_value();
    let r = subtree(&input[left_len..], counter + left_chunks).chaining_value();
    parent(&l, &r)
}

fn parent(l: &[u32; 8], r: &[u32; 8]) -> Output {
    let mut block = [0u32; 16];
    block[..8].copy_from_slice(l);
    block[8..].copy_from_slice(r);
    Output {
        cv: IV,
        block,
        counter: 0,
        block_len: 64,
        flags: PARENT,
    }
}

/// The chaining value of every leaf, each thread taking an equal run of them.
fn leaf_values(input: &[u8]) -> Vec<[u32; 8]> {
    let leaves: Vec<&[u8]> = input.chunks(LEAF_LEN).collect();
    let mut values = vec![[0u32; 8]; leaves.len()];
    let share = leaves.len().div_ceil(THREADS);
    std::thread::scope(|s| {
        for (t, (run, out)) in leaves
            .chunks(share)
            .zip(values.chunks_mut(share))
            .enumerate()
        {
            s.spawn(move || {
                for (i, (leaf, value)) in run.iter().zip(out).enumerate() {
                    let counter = ((t * share + i) * (LEAF_LEN / CHUNK_LEN)) as u64;
                    *value = subtree(leaf, counter).chaining_value();
                }
            });
        }
    });
    values
}

/// Join two or more leaves as [`subtree`] would: the left side takes the largest power of two that leaves one over.
fn join(values: &[[u32; 8]]) -> Output {
    let left = values.len().next_power_of_two() / 2;
    let value = |side: &[[u32; 8]]| match side {
        [one] => *one,
        more => join(more).chaining_value(),
    };
    parent(&value(&values[..left]), &value(&values[left..]))
}

/// BLAKE3 of `input`.
#[must_use]
pub fn hash(input: &[u8]) -> [u8; 32] {
    if input.len() <= LEAF_LEN {
        subtree(input, 0).root()
    } else {
        join(&leaf_values(input)).root()
    }
}

/// Lowercase hex of `bytes`.
#[must_use]
pub fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        })
}

/// `b3:<hex64>` of `input`, the §56.0 `inputs` form.
#[must_use]
pub fn digest(input: &[u8]) -> String {
    format!("b3:{}", hex(&hash(input)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Published BLAKE3 test vectors (input byte `i` is `i % 251`), reproduced locally with `b3sum`.
    const VECTORS: &[(usize, &str)] = &[
        (
            0,
            "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262",
        ),
        (
            1,
            "2d3adedff11b61f14c886e35afa036736dcd87a74d27b5c1510225d0f592e213",
        ),
        (
            63,
            "e9bc37a594daad83be9470df7f7b3798297c3d834ce80ba85d6e207627b7db7b",
        ),
        (
            64,
            "4eed7141ea4a5cd4b788606bd23f46e212af9cacebacdc7d1f4c6dc7f2511b98",
        ),
        (
            65,
            "de1e5fa0be70df6d2be8fffd0e99ceaa8eb6e8c93a63f2d8d1c30ecb6b263dee",
        ),
        (
            1023,
            "10108970eeda3eb932baac1428c7a2163b0e924c9a9e25b35bba72b28f70bd11",
        ),
        (
            1024,
            "42214739f095a406f3fc83deb889744ac00df831c10daa55189b5d121c855af7",
        ),
        (
            1025,
            "d00278ae47eb27b34faecf67b4fe263f82d5412916c1ffd97c8cb7fb814b8444",
        ),
        (
            2048,
            "e776b6028c7cd22a4d0ba182a8bf62205d2ef576467e838ed6f2529b85fba24a",
        ),
        (
            2049,
            "5f4d72f40d7a5f82b15ca2b2e44b1de3c2ef86c426c95c1af0b6879522563030",
        ),
        (
            3072,
            "b98cb0ff3623be03326b373de6b9095218513e64f1ee2edd2525c7ad1e5cffd2",
        ),
        (
            3073,
            "7124b49501012f81cc7f11ca069ec9226cecb8a2c850cfe644e327d22d3e1cd3",
        ),
        (
            4096,
            "015094013f57a5277b59d8475c0501042c0b642e531b0a1c8f58d2163229e969",
        ),
        (
            4097,
            "9b4052b38f1c5fc8b1f9ff7ac7b27cd242487b3d890d15c96a1c25b8aa0fb995",
        ),
        (
            5120,
            "9cadc15fed8b5d854562b26a9536d9707cadeda9b143978f319ab34230535833",
        ),
        (
            8193,
            "bab6c09cb8ce8cf459261398d2e7aef35700bf488116ceb94a36d0f5f1b7bc3b",
        ),
        (
            16384,
            "f875d6646de28985646f34ee13be9a576fd515f76b5b0a26bb324735041ddde4",
        ),
        (
            31744,
            "62b6960e1a44bcc1eb1a611a8d6235b6b4b78f32e7abc4fb4c6cdcce94895c47",
        ),
        (
            102400,
            "bc3e3d41a1146b069abffad3c0d44860cf664390afce4d9661f7902e7943e085",
        ),
    ];

    #[test]
    fn matches_the_published_vectors() {
        for &(n, want) in VECTORS {
            let input: Vec<u8> = (0..n).map(|i| u8::try_from(i % 251).unwrap()).collect();
            assert_eq!(hex(&hash(&input)), want, "length {n}");
        }
        assert_eq!(
            digest(b"abc"),
            "b3:6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85"
        );
    }

    /// The same input pattern hashed by `b3sum` 1.8, either side of the size where threads take over.
    #[test]
    fn threaded_hashes_match_b3sum_and_the_single_threaded_form() {
        for (n, want) in [
            (
                LEAF_LEN,
                "74cb441fd087764ca9c3694da742ebe30cbeb3060a17009ca81825c7a8d10343",
            ),
            (
                LEAF_LEN + 1,
                "2f053cd7472cf0cd2f9adaf45c1180255b91b9a865404a63671a0ee5f792ed33",
            ),
            (
                2 * LEAF_LEN,
                "96fbba37478c16b7614c890b26832f67b541cf14e69ab8ebf0c739818588c9f1",
            ),
            (
                3 * LEAF_LEN + 1025,
                "0f28f2b0a420e6f867b062268346a4fd56ecdaa3f16f0cccada991d3b850025a",
            ),
            (
                5 * LEAF_LEN + 1,
                "a2eed482c537df008175a978a474f0a2f257d3ef11f7ac1f6fa9f5e49af4d345",
            ),
        ] {
            let mut input: Vec<u8> = (0..n).map(|i| u8::try_from(i % 251).unwrap()).collect();
            let before = hash(&input);
            assert_eq!(hex(&before), want, "length {n}");
            assert_eq!(before, subtree(&input, 0).root(), "length {n}");
            input[n / 2] ^= 1;
            assert_ne!(hash(&input), before, "a flipped bit at length {n}");
        }
    }

    #[test]
    fn a_one_bit_flip_changes_the_hash_at_every_tree_shape() {
        for &(n, _) in VECTORS.iter().filter(|(n, _)| *n > 0) {
            let mut input: Vec<u8> = (0..n).map(|i| u8::try_from(i % 251).unwrap()).collect();
            let before = hash(&input);
            input[n - 1] ^= 1;
            assert_ne!(hash(&input), before, "length {n}");
        }
    }
}
