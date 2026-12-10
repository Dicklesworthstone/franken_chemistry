//! BD-182.04: Bounded zero-panic fuzz test of `parse_smarts` (checked-in corpus plus
//! 20,000 seeded arbitrary/mutated byte inputs under RULE 1.1) and the CGR-06 subset-refusal
//! arm (planted token-ignoring parser vs honest parser).

mod support;

use fchem_molgraph::{IoCode, SmartsPattern, parse_smarts};
use std::panic::catch_unwind;
use std::path::Path;
use std::time::Instant;
use support::{Input, Log, Rng, digest, input_digest, json_str, master_seed};

/// Planted defect: silently strips out-of-subset tokens (`:`, `?`, `/`, `\`, `>`, `%`, `Q`,
/// `z`, `Z`, `^`) before calling `parse_smarts`, accepting patterns outside the subset.
fn planted_token_ignoring_parser(input: &str) -> Result<SmartsPattern, fchem_molgraph::Refusal> {
    let cleaned: String = input
        .chars()
        .filter(|c| !matches!(c, '?' | '/' | '\\' | '>' | '%' | 'Q' | 'z' | 'Z' | '^'))
        .collect();
    // Also strip `:digit` atom-map classes inside brackets.
    let mut out = String::with_capacity(cleaned.len());
    let bytes = cleaned.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b':' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit() {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            continue;
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    parse_smarts(&out)
}

#[test]
fn subset_refusal_arm_planted_token_ignoring_fails_and_honest_passes() {
    let mut log = Log::new("smarts_fuzz_arms.jsonl", "BD-182.04");
    let started = Instant::now();

    let out_of_subset = [
        "[C:1]",
        "[C@?]",
        "C/C=C/C",
        r"C\C=C\C",
        "C>>O",
        "[C;Q]",
        "[C;z2]",
        "[C;Z1]",
        "[C;^2]",
    ];

    let mut planted_accepted = 0usize;
    for pat in out_of_subset {
        // Honest parser MUST refuse with FCHEM-IO-SMARTS-UNSUPPORTED.
        let err = parse_smarts(pat).expect_err(&format!(
            "honest parser accepted out-of-subset pattern {pat:?} (digest b3:{})",
            digest(pat)
        ));
        assert_eq!(err.code, IoCode::SmartsUnsupported, "{pat:?}: {err}");

        // Planted token-ignoring parser silently accepts these patterns (proving the arm detects the defect).
        if planted_token_ignoring_parser(pat).is_ok() {
            planted_accepted += 1;
        }
    }
    assert!(
        planted_accepted >= 5,
        "planted token-ignoring parser must erroneously accept out-of-subset fixtures; accepted={planted_accepted}"
    );

    log.record(
        "smarts-fuzz/subset-refusal-arm",
        vec![("fixtures".to_owned(), input_digest(&out_of_subset.join("\n")))],
        vec![
            ("honest_refused".to_owned(), out_of_subset.len().to_string()),
            ("planted_accepted".to_owned(), planted_accepted.to_string()),
        ],
        "PASS",
        Some(IoCode::SmartsUnsupported.as_str()),
        started,
    );
    log.emit();
}

#[test]
fn bounded_smarts_parser_fuzz_zero_panics_on_corpus_and_20000_inputs() {
    const FUZZ_INPUTS: usize = 20_000;
    let seed = master_seed(0xBD18_2004);
    let mut rng = Rng::new(seed);
    let mut log = Log::new("smarts_fuzz.jsonl", "BD-182.04");
    let started = Instant::now();

    let corpus_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/corpus.txt");
    let corpus_text = std::fs::read_to_string(&corpus_path).expect("read fuzz/corpus.txt");
    let corpus: Vec<&str> = corpus_text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    assert!(!corpus.is_empty(), "seeded fuzz corpus must be non-empty");

    let mut total_tested = 0usize;
    let mut accepted = 0usize;
    let mut refused = 0usize;
    let mut panics = 0usize;

    let mut check_input = |candidate: &str, origin: &str| {
        total_tested += 1;
        let result = catch_unwind(|| parse_smarts(candidate));
        match result {
            Ok(Ok(_pat)) => accepted += 1,
            Ok(Err(refusal)) => {
                assert_eq!(
                    refusal.code,
                    IoCode::SmartsUnsupported,
                    "seed={seed} origin={origin} input={candidate:?} returned unexpected code {}",
                    refusal.code
                );
                refused += 1;
            }
            Err(_) => {
                panics += 1;
                panic!(
                    "SMARTS parser PANICKED: seed={seed} origin={origin} digest=b3:{} input={candidate:?}",
                    digest(candidate)
                );
            }
        }
    };

    // 1. Every checked-in corpus seed.
    for entry in &corpus {
        check_input(entry, "corpus");
    }

    // 2. 20,000 seeded mutations + arbitrary ASCII/UTF-8 byte strings.
    const ALPHABET: &[u8] = b"[]()$&!,;.~-=#:@+-*/\\>?%0123456789CNOSPFIBcnospbAHhDXvRrxQlZz^\x00\x09\x0a ";
    for i in 0..FUZZ_INPUTS {
        let candidate: String = match i % 4 {
            0 => {
                // Random SMARTS-alphabet string of length 0..=48
                let len = rng.below(49);
                let mut s = String::with_capacity(len);
                for _ in 0..len {
                    s.push(ALPHABET[rng.below(ALPHABET.len())] as char);
                }
                s
            }
            1 => {
                // Mutate a corpus entry (insert/delete/replace/truncate)
                let base = corpus[rng.below(corpus.len())];
                let mut bytes = base.as_bytes().to_vec();
                let ops = 1 + rng.below(4);
                for _ in 0..ops {
                    match rng.below(3) {
                        0 if !bytes.is_empty() => {
                            let idx = rng.below(bytes.len());
                            bytes[idx] = ALPHABET[rng.below(ALPHABET.len())];
                        }
                        1 if !bytes.is_empty() => {
                            let idx = rng.below(bytes.len());
                            bytes.remove(idx);
                        }
                        _ => {
                            let idx = rng.below(bytes.len() + 1);
                            bytes.insert(idx, ALPHABET[rng.below(ALPHABET.len())]);
                        }
                    }
                }
                String::from_utf8_lossy(&bytes).into_owned()
            }
            2 => {
                // Random valid UTF-8 including multi-byte Unicode
                let len = rng.below(24);
                let mut s = String::new();
                for _ in 0..len {
                    let cp = match rng.below(3) {
                        0 => rng.below(128) as u32,
                        1 => 0x0080 + (rng.below(0x0700) as u32),
                        _ => 0x2600 + (rng.below(0x0100) as u32),
                    };
                    if let Some(ch) = char::from_u32(cp) {
                        s.push(ch);
                    }
                }
                s
            }
            _ => {
                // Deeply nested brackets/parens/recursion stress
                let depth = 1 + rng.below(14);
                let mut s = "C".to_owned();
                for _ in 0..depth {
                    match rng.below(3) {
                        0 => s = format!("[C;$({s})]"),
                        1 => s = format!("C({s})"),
                        _ => s = format!("[[{s}]]"),
                    }
                }
                s
            }
        };
        check_input(&candidate, &format!("fuzz-{i}"));
    }

    assert_eq!(panics, 0);
    assert!(accepted > 0 && refused > 0);
    log.record(
        "smarts-fuzz",
        vec![
            ("seed".to_owned(), Input::Seed(seed)),
            ("corpus".to_owned(), input_digest(&corpus_text)),
        ],
        vec![
            ("input_count".to_owned(), total_tested.to_string()),
            ("accepted".to_owned(), accepted.to_string()),
            ("refused".to_owned(), refused.to_string()),
            ("panic_count".to_owned(), panics.to_string()),
            ("corpus_entries".to_owned(), corpus.len().to_string()),
            ("strategy".to_owned(), json_str("corpus+alphabet+mutate+utf8+nesting")),
        ],
        "PASS",
        None,
        started,
    );
    log.emit();
}
