//! BD-039.01: the pin of PolyMetriX record 15210035 (G-WEDGE-00 row 4's Pin arm; OPEN-DATA-05 default).
//!
//! The pinned file is checked by size (5,296,460 B) and md5 (`833ca70192089b0613b3292394b91c57`) before any record is
//! read; a mismatch, a missing or an unreadable file stops the run with a named error (no `FCHEM-*` code is
//! registered for a source-file pin, Q-9 default). The planted arm builds its wrong file in the test and never alters
//! the real bytes. The honest arm needs the real file, located by `FCHEM_POLYMETRIX_15210035`; without it the arm
//! writes an `Unavailable` line ("pinned file not configured") and passes, and such a line is never evidence.
//!
//! Green does NOT prove the bytes are licence-clear (BD-052/BD-054 decide the tier), that the record is the right
//! one to pin (OPEN-DATA-05 re-verification before the MVC-0 freeze), or anything about the parse.

mod support;

#[path = "support/md5.rs"]
mod md5;
#[path = "support/polymetrix.rs"]
mod polymetrix;

use md5::md5_hex;
use polymetrix::{
    PIN_ENV, PLAN_MD5, PLAN_RECORDS, PLAN_SIZE, Pin, PinFailure, conformance_read_back,
    contract_text, emit, pin_from_record, pin_line, pin_record_fields, pin_record_text,
    pin_refused_line, pin_unconfigured_line, pinned_path, run_id, run_pinned, schema_violations,
    verify_bytes,
};
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::time::Instant;
use support::{Input, Rng, master_seed};

const BEAD: &str = "BD-039.01";
const PIN_ROW: &str = "G-WEDGE-00 row 4 Pin";

fn scratch(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name)
}

/// Deterministic synthetic bytes (never PolyMetriX bytes).
fn synthetic(len: usize, seed: u64) -> Vec<u8> {
    let mut rng = Rng::new(seed);
    (0..len).map(|_| rng.next_u64() as u8).collect()
}

#[test]
fn md5_matches_the_rfc_1321_test_vectors() {
    // RFC 1321 appendix A.5.
    let vectors: [(&str, &str); 7] = [
        ("", "d41d8cd98f00b204e9800998ecf8427e"),
        ("a", "0cc175b9c0f1b6a831c399e269772661"),
        ("abc", "900150983cd24fb0d6963f7d28e17f72"),
        ("message digest", "f96b697d7cb7938d525a2f31aaf161d0"),
        (
            "abcdefghijklmnopqrstuvwxyz",
            "c3fcd3d76192e4007dfb496cca67e13b",
        ),
        (
            "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789",
            "d174ab98d277d9f5a5611c2c9f419d9f",
        ),
        (
            "12345678901234567890123456789012345678901234567890123456789012345678901234567890",
            "57edf4a22be3c955ac49da2e2107b67a",
        ),
    ];
    for (input, expected) in vectors {
        assert_eq!(md5_hex(input.as_bytes()), expected, "md5({input:?})");
    }
}

#[test]
fn the_pin_record_states_the_plan_identity_and_no_local_path() {
    let text = pin_record_text();
    let fields = pin_record_fields(&text);
    let field = |key: &str| fields.get(key).map(String::as_str);
    assert_eq!(field("doi"), Some("10.5281/zenodo.15210035"));
    assert_eq!(field("record_id"), Some("15210035"));
    assert_eq!(
        field("file_name"),
        Some("LAMALAB_CURATED_Tg_structured_polymerclass.csv")
    );
    assert_eq!(field("md5"), Some(PLAN_MD5));
    assert_eq!(field("size_bytes"), Some(PLAN_SIZE.to_string().as_str()));
    assert!(
        field("blake3").is_some_and(|b| b.len() == 64 && b.bytes().all(|c| c.is_ascii_hexdigit()))
    );
    assert_eq!(field("published"), Some("2025-04-14"));
    assert!(field("acquired").is_some_and(|d| d.len() == 20 && d.ends_with('Z')));
    assert!(field("acquired_by").is_some());
    assert_eq!(field("tier"), Some("T-OPEN"));
    assert_eq!(field("licence"), Some("CC-BY-4.0"));
    assert_eq!(field("psmiles_column"), Some("PSMILES"));
    assert_eq!(field("row_count"), Some(PLAN_RECORDS.to_string().as_str()));
    assert_eq!(field("location_env"), Some(PIN_ENV));
    assert!(field("location").is_some_and(|p| p.starts_with("cache/raw/polymetrix-15210035/")));
    assert_eq!(pin_from_record(), Pin::plan());
    for forbidden in ["/Users/", "/Volumes/", "/home/", "C:\\"] {
        assert!(
            !text.contains(forbidden),
            "the pin record holds a local path ({forbidden})"
        );
    }
}

/// Run the pin check on `path` with a record reader that counts its calls.
fn check(path: &Path, label: &str) -> (Result<(), polymetrix::PinError>, usize) {
    let calls = Cell::new(0usize);
    let result = run_pinned(path, label, &Pin::plan(), |_| calls.set(calls.get() + 1));
    (result, calls.get())
}

#[test]
fn pin_planted_wrong_md5_same_size_refuses() {
    // Planted arm (must refuse): a synthetic file of exactly the pinned size whose md5 differs.
    let started = Instant::now();
    let path = scratch("bd039_01_planted_same_size.bin");
    let bytes = synthetic(PLAN_SIZE as usize, 0x0b39_0001);
    assert_ne!(md5_hex(&bytes), PLAN_MD5);
    std::fs::write(&path, &bytes).unwrap();
    let (result, reads) = check(&path, "planted/same-size-different-md5");
    let detected = matches!(
        &result,
        Err(e) if matches!(&e.failure, PinFailure::Mismatch { found_size, found_md5 }
            if *found_size == PLAN_SIZE && found_md5 != PLAN_MD5)
    ) && reads == 0;
    let line = match &result {
        Err(error) => pin_refused_line(
            BEAD,
            &run_id("-pin-planted"),
            if detected { "PASS" } else { "FAIL" },
            error,
            started,
        ),
        Ok(()) => pin_line(
            BEAD,
            &run_id("-pin-planted"),
            "FAIL",
            "Evaluated",
            &Pin::plan(),
            None,
            None,
            "planted/same-size-different-md5",
            "planted defect not detected: the pin check accepted a file with a different md5",
            started,
        ),
    };
    assert!(schema_violations(&line).is_empty(), "{line}");
    emit("bd039_01_pin_planted.jsonl", &[line]);
    assert!(
        detected,
        "planted defect not detected (Pin arm): {result:?}, record reads {reads}"
    );
}

#[test]
fn pin_refuses_a_file_one_byte_short_and_a_missing_file_before_any_read() {
    let started = Instant::now();
    let short = scratch("bd039_01_one_byte_short.bin");
    std::fs::write(&short, synthetic(PLAN_SIZE as usize - 1, 0x0b39_0011)).unwrap();
    let (result, reads) = check(&short, "planted/one-byte-short");
    assert_eq!(reads, 0, "the record reader ran on a short file");
    let error = result.unwrap_err();
    assert!(
        matches!(&error.failure, PinFailure::Mismatch { found_size, .. } if *found_size == PLAN_SIZE - 1),
        "{error:?}"
    );
    let short_line = pin_refused_line(BEAD, &run_id("-pin-short"), "PASS", &error, started);

    let started = Instant::now();
    let missing = scratch("bd039_01_no_such_file.csv");
    assert!(!missing.exists());
    let (result, reads) = check(&missing, "planted/missing");
    assert_eq!(reads, 0, "the record reader ran without a file");
    let error = result.unwrap_err();
    assert_eq!(error.failure, PinFailure::Missing);
    // The refusal names both expected values and the path checked.
    let text = error.to_string();
    assert!(
        text.contains(PLAN_MD5)
            && text.contains(&PLAN_SIZE.to_string())
            && text.contains("planted/missing")
    );
    let missing_line = pin_refused_line(BEAD, &run_id("-pin-missing"), "PASS", &error, started);
    for line in [&short_line, &missing_line] {
        assert!(schema_violations(line).is_empty(), "{line}");
    }
    emit(
        "bd039_01_pin_short_missing.jsonl",
        &[short_line, missing_line],
    );
}

#[test]
fn pin_byte_flip_property() {
    // 1,000 seeded positions on a synthetic buffer: flipping any one byte refuses; restoring it passes.
    let started = Instant::now();
    let seed = master_seed(0x0b39_01f1);
    const CASES: usize = 1_000;
    let mut buffer = synthetic(65_537, seed ^ 0x5eed);
    let pin = Pin {
        md5: md5_hex(&buffer),
        size: buffer.len() as u64,
    };
    assert!(verify_bytes(&buffer, &pin).is_ok());
    let mut rng = Rng::new(seed);
    let mut failures = Vec::new();
    for case in 0..CASES {
        let position = rng.below(buffer.len());
        let mask = (rng.below(255) + 1) as u8;
        buffer[position] ^= mask;
        let flipped = verify_bytes(&buffer, &pin);
        buffer[position] ^= mask;
        let restored = verify_bytes(&buffer, &pin);
        if flipped.is_ok() || restored.is_err() {
            failures.push(format!(
                "seed {seed} case {case} position {position} mask {mask:#04x}: flipped {flipped:?} restored {restored:?}"
            ));
        }
    }
    let mut log = support::Log::new("bd039_01_pin_flip.jsonl", BEAD);
    log.record(
        "polymetrix-pin/byte-flip-property",
        vec![
            ("seed".to_owned(), Input::Seed(seed)),
            ("buffer".to_owned(), support::input_of(&pin.md5)),
        ],
        vec![
            ("cases".to_owned(), CASES.to_string()),
            ("failures".to_owned(), failures.len().to_string()),
        ],
        if failures.is_empty() { "PASS" } else { "FAIL" },
        None,
        started,
    );
    log.emit();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn polymetrix_pin() {
    // Honest arm (must pass where configured): the pinned file itself. BD-125 reruns this test by name before the
    // MVC-0 freeze (§53.1).
    let started = Instant::now();
    let run = run_id("-pin");
    let Some((path, label)) = pinned_path() else {
        let line = pin_unconfigured_line(BEAD, &run, started);
        assert!(schema_violations(&line).is_empty(), "{line}");
        emit("bd039_01_pin_honest.jsonl", &[line]);
        return;
    };
    let pin = pin_from_record();
    let calls = Cell::new(0usize);
    let result = run_pinned(&path, &label, &pin, |pinned| {
        calls.set(calls.get() + 1);
        pinned.clone()
    });
    let line = match &result {
        Ok(pinned) => pin_line(
            BEAD,
            &run,
            "PASS",
            "Evaluated",
            &pin,
            Some(&pinned.blake3),
            Some((&pinned.md5, pinned.bytes.len() as u64)),
            &label,
            "the pinned file matches its md5 and size",
            started,
        ),
        Err(error) => pin_refused_line(BEAD, &run, "FAIL", error, started),
    };
    assert!(schema_violations(&line).is_empty(), "{line}");
    emit("bd039_01_pin_honest.jsonl", &[line]);
    let pinned = result.unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(calls.get(), 1);
    assert_eq!(pinned.md5, PLAN_MD5);
    assert_eq!(pinned.bytes.len() as u64, PLAN_SIZE);
    assert_eq!(
        pin_record_fields(&pin_record_text()).get("blake3"),
        Some(&pinned.blake3),
        "the pin record's BLAKE3 is not the file's"
    );
}

#[test]
fn pin_conformance_entry_reads_back() {
    let contract = contract_text();
    conformance_read_back(&contract, PIN_ROW, &["md5"]).unwrap();
    // The read-back can fail: a missing row, and a row naming a test that does not exist.
    let without: String = contract
        .lines()
        .filter(|l| !l.starts_with(&format!("| {PIN_ROW} |")))
        .map(|l| format!("{l}\n"))
        .collect();
    assert!(
        conformance_read_back(&without, PIN_ROW, &["md5"])
            .unwrap_err()
            .contains(PIN_ROW)
    );
    let renamed = contract.replace(
        "polymetrix_pin::pin_planted_wrong_md5_same_size_refuses",
        "polymetrix_pin::no_such_test",
    );
    assert_ne!(renamed, contract);
    assert!(
        conformance_read_back(&renamed, PIN_ROW, &["md5"])
            .unwrap_err()
            .contains("no_such_test")
    );
}
