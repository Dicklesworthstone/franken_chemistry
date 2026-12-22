#![forbid(unsafe_code)]
//! FW-71.03: Compute the BLAKE3-256 source digest across `web/wasm` and its local dependencies
//! (including transitive `fchem-registry` and `fchem-xcheck` in `web/wasm/Cargo.lock`) with
//! zero `[build-dependencies]` (pure std reference BLAKE3-256).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const CONSUMED_CRATES: [&str; 10] = [
    "fchem-admit",
    "fchem-claim",
    "fchem-elements",
    "fchem-formula",
    "fchem-formulation",
    "fchem-molgraph",
    "fchem-polymer",
    "fchem-registry",
    "fchem-specimen",
    "fchem-xcheck",
];

// The examples' inputs outside src/**/*.rs and data/**, including their nested modules,
// embedded tables, workspace settings and native bridge fixtures. The doctor reads this list too.
const INCLUDED_EXAMPLES: [&str; 25] = [
    ".cargo/config.toml",
    "Cargo.toml",
    "rust-toolchain.toml",
    "web/wasm/stable-metadata.sh",
    "crates/fchem-admit/build.rs",
    "crates/fchem-admit/policy/P-FCHEM-ADMIT-1.md",
    "crates/fchem-admit/tests/support/mod.rs",
    "crates/fchem-elements/tests/data/edges.toml",
    "crates/fchem-formula/examples/formula.rs",
    "crates/fchem-formulation/examples/pu.rs",
    "crates/fchem-formulation/examples/recipe.rs",
    "crates/fchem-formulation/examples/recipe/report.rs",
    "crates/fchem-formulation/examples/recipe/weighed.rs",
    "crates/fchem-formulation/examples/recipe/weighed/article.rs",
    "crates/fchem-formulation/examples/recipe/weighed/command.rs",
    "crates/fchem-formulation/examples/recipe/weighed/latent.rs",
    "crates/fchem-formulation/examples/recipe/weighed/point.rs",
    "crates/fchem-formulation/examples/recipe/weighed/sample.rs",
    "crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml",
    "crates/fchem-formulation/tests/data/weighings/illustrative-2k-pu-a.toml",
    "crates/fchem-molgraph/examples/canonical_smiles.rs",
    "crates/fchem-molgraph/src/valence_table.txt",
    "data/chemreg/phase_vocabulary.toml",
    "data/journeys/INDEX.toml",
    "registries/permission_policy.toml",
];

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
    let chunks = input.len().div_ceil(CHUNK_LEN) as u64;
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

fn b3_hex(input: &[u8]) -> String {
    use std::fmt::Write as _;
    let h = subtree(input, 0).root();
    h.iter().fold(String::with_capacity(64), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

fn walk(root: &Path, dir: &Path, only_rs: bool, out: &mut BTreeMap<String, PathBuf>) {
    assert!(
        !dir.is_symlink(),
        "symlink in source tree: {}",
        dir.display()
    );
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("list {}: {e}", dir.display()));
    // Files discovered by a previous invocation cannot tell Cargo about a newly added module.
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut items: Vec<_> = entries
        .collect::<Result<_, _>>()
        .expect("read source entries");
    items.sort_by_key(|e| e.file_name());
    for entry in items {
        let path = entry.path();
        let ft = entry.file_type().expect("read source entry type");
        assert!(
            !ft.is_symlink(),
            "symlink in source tree: {}",
            path.display()
        );
        if ft.is_dir() {
            walk(root, &path, only_rs, out);
        } else if ft.is_file() {
            if only_rs && path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let rel = path
                .strip_prefix(root)
                .expect("strip repo root")
                .to_str()
                .expect("UTF-8 source path")
                .replace('\\', "/");
            out.insert(rel, path);
        }
    }
}

fn add_file(root: &Path, rel: &str, out: &mut BTreeMap<String, PathBuf>) {
    let p = root.join(rel);
    assert!(
        p.is_file() && !p.is_symlink(),
        "missing or non-regular build input: {rel}"
    );
    out.insert(rel.to_owned(), p);
}

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let repo_root = manifest_dir
        .parent()
        .and_then(Path::parent)
        .expect("repo root from web/wasm")
        .to_path_buf();

    let mut files: BTreeMap<String, PathBuf> = BTreeMap::new();
    for rel in [
        "web/wasm/Cargo.toml",
        "web/wasm/Cargo.lock",
        "web/wasm/build.rs",
    ] {
        add_file(&repo_root, rel, &mut files);
    }
    walk(
        &repo_root,
        &repo_root.join("web/wasm/src"),
        true,
        &mut files,
    );

    for krate in CONSUMED_CRATES {
        add_file(
            &repo_root,
            &format!("crates/{krate}/Cargo.toml"),
            &mut files,
        );
        // Cargo can run build.rs implicitly. Review its own inputs when it first appears.
        let script = format!("crates/{krate}/build.rs");
        let path = repo_root.join(&script);
        if path.is_symlink() || path.try_exists().expect("inspect local build script") {
            assert!(
                INCLUDED_EXAMPLES.contains(&script.as_str()),
                "unlisted build script: {script}"
            );
        }
        walk(
            &repo_root,
            &repo_root.join(format!("crates/{krate}/src")),
            true,
            &mut files,
        );
        let data = repo_root.join(format!("crates/{krate}/data"));
        assert!(
            !data.is_symlink(),
            "symlink in source tree: {}",
            data.display()
        );
        if data.try_exists().expect("inspect crate data directory") {
            walk(&repo_root, &data, false, &mut files);
        }
    }
    for rel in INCLUDED_EXAMPLES {
        add_file(&repo_root, rel, &mut files);
    }

    let mut acc = Vec::from(b"org.franken-chemistry.web.wasm-closure.v1\n".as_slice());
    for (rel, path) in &files {
        println!("cargo:rerun-if-changed={}", path.display());
        let bytes = fs::read(path).unwrap_or_else(|e| panic!("read {rel}: {e}"));
        let fh = b3_hex(&bytes);
        acc.extend_from_slice(rel.as_bytes());
        acc.push(0);
        acc.extend_from_slice(fh.as_bytes());
        acc.push(b'\n');
    }
    let closure_b3 = format!("b3:{}", b3_hex(&acc));
    println!("cargo:rustc-env=FCHEM_WASM_CLOSURE_B3={closure_b3}");
    println!("cargo:rustc-env=FCHEM_WASM_FILE_COUNT={}", files.len());
    let crates = CONSUMED_CRATES.join("\",\"");
    println!("cargo:rustc-env=FCHEM_WASM_CRATES={crates}");
}
