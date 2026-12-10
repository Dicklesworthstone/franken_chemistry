//! Pure-std BLAKE3 (unkeyed 32-byte digest) for `w7-md-pilot` §56.0 logs, checkpoint integrity,
//! and `LineageId` hashing. Zero external dependencies, `#![forbid(unsafe_code)]`, zero `#[allow]`.

#![forbid(unsafe_code)]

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
    let lo = u32::try_from(counter & 0xFFFF_FFFF).unwrap_or(0);
    let hi = u32::try_from(counter >> 32).unwrap_or(0);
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
    let chunks = u64::try_from(input.len().div_ceil(CHUNK_LEN)).unwrap_or(u64::MAX);
    let left_chunks = 1u64 << (63 - (chunks - 1).leading_zeros());
    let left_len = usize::try_from(left_chunks).unwrap_or(usize::MAX) * CHUNK_LEN;
    let l = subtree(&input[..left_len], counter).chaining_value();
    let r = subtree(&input[left_len..], counter + left_chunks).chaining_value();
    let mut block = [0u32; 16];
    block[..8].copy_from_slice(&l);
    block[8..].copy_from_slice(&r);
    Output {
        cv: IV,
        block,
        counter: 0,
        block_len: 64,
        flags: PARENT,
    }
}

/// Compute raw 32-byte BLAKE3 digest of `input`.
#[must_use]
pub fn hash_bytes(input: &[u8]) -> [u8; 32] {
    subtree(input, 0).root()
}

/// Format a 32-byte digest as lowercase hex.
#[must_use]
pub fn to_hex(bytes: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for &b in bytes {
        out.push(char::from(HEX[usize::from(b >> 4)]));
        out.push(char::from(HEX[usize::from(b & 0x0F)]));
    }
    out
}

/// Compute canonical `b3:<64-lower-hex>` BLAKE3 digest of `input`.
#[must_use]
pub fn digest(input: &[u8]) -> String {
    format!("b3:{}", to_hex(&hash_bytes(input)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blake3_matches_published_vectors() {
        // Official BLAKE3 empty-input vector.
        assert_eq!(
            digest(b""),
            "b3:af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"
        );
        // Official BLAKE3 multi-chunk vectors (verified against `b3sum`):
        // input_len = 1025 and 2049, byte[i] = (i % 251) as u8.
        let data_1025: Vec<u8> = (0..1025usize)
            .map(|i| u8::try_from(i % 251).unwrap_or(0))
            .collect();
        assert_eq!(
            digest(&data_1025),
            "b3:d00278ae47eb27b34faecf67b4fe263f82d5412916c1ffd97c8cb7fb814b8444"
        );
        let data_2049: Vec<u8> = (0..2049usize)
            .map(|i| u8::try_from(i % 251).unwrap_or(0))
            .collect();
        assert_eq!(
            digest(&data_2049),
            "b3:5f4d72f40d7a5f82b15ca2b2e44b1de3c2ef86c426c95c1af0b6879522563030"
        );
    }
}
