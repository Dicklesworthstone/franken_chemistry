//! BD-604.03: `check-contracts` reads the per-operation `## Determinism class` table (plan §44.5, §45.5; ADR-107;
//! PD-483).
//!
//! Property (§56.0 rule 3): row order never changes the verdict. 256 seeded permutations (SplitMix64, std-only; the
//! seed is in `inputs`; `FCHEM_TEST_SEED` replays a run) of the rows of passing and refused fixture tables give the
//! same multiset of findings as the unpermuted table. End to end: every `CONTRACT.md` in this workspace passes the
//! reader, with one §56.0 line per crate (`stage` `check-contracts/determinism/<crate>`, `crate` `xtask`), written under
//! `CARGO_TARGET_TMPDIR/bd-604.03/` and validated by the `check-log` reader as it is rendered.
//!
//! What green does NOT prove: that any row is true of its code (CG5-02 replays, CG5-03 lints, BD-604.04 tests fs-ivl
//! soundness), or that every public operation has a row (review and CG5-03's resolver match rows to code).

use std::path::{Path, PathBuf};
use std::time::Instant;

use xtask::check_contracts::ContractRuleKind;
use xtask::check_contracts::properties::{BEAD, check_determinism_section, log_line};
use xtask::journey::b3::digest;
use xtask::journey::run_log::{RunLine, emit};

struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = (self.next_u64() % (i as u64 + 1)) as usize;
            v.swap(i, j);
        }
    }
}

fn master_seed() -> u64 {
    std::env::var("FCHEM_TEST_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0x0604_0003_5eed_0001)
}

fn log_dir() -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join("bd-604.03")
}

const HEADER: &str = "| Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability | Evidence |\n|---|---|---|---|---|---|---|";

/// Passing and refused fixture rows; each fixture is one table.
fn fixtures() -> Vec<(&'static str, Vec<&'static str>)> {
    vec![
        (
            "passing",
            vec![
                "| `a` | ExactValue | n/a (exact) | cross-isa (fails closed to same-isa until OPEN-SUB-102) | none | x86_64 Linux (rch) | `tests/a.rs` |",
                "| `b` | CertifiedEnclosure | VerifiedInterval | same-isa | none | x86_64 Linux (rch) | `tests/b.rs` |",
                "| `c` | BoundedApproximation | EmpiricalBenchmark | same-isa | none | x86_64 Linux (rch) | `tests/c.rs` |",
                "| `d` | EmpiricalEstimate | none | one-host | gel time; convergence: 8 batches; uncertainty: 95 % | x86_64 Linux (rch) | `tests/d.rs` |",
                "| `e` | ExactValue | none | none | none | x86_64 Linux (rch) | `tests/e.rs` |",
                "| `f` | CertifiedEnclosure | Proof | same-isa | none | x86_64 Linux (rch) | `tests/f.rs` |",
            ],
        ),
        (
            "refused",
            vec![
                "| `a` | ExactValue | VerifiedInterval | same-isa | none | x86_64 | - |",
                "| `b` | CertifiedEnclosure | VerifiedInterval | same-isa | none | x86_64 | - |",
                "| all operations | ExactValue | n/a | same-isa | none | x86_64 | - |",
                "| `c` | Exactly | n/a | same-isa | none | x86_64 | - |",
                "| `d` | CertifiedEnclosure | EmpiricalBenchmark | same-isa | none | x86_64 | - |",
                "| `e` | BoundedApproximation | n/a | same-isa | none | x86_64 | - |",
                "| `f` | ExactValue | n/a | as fs-evidence declares | none | x86_64 | - |",
            ],
        ),
    ]
}

fn contract(rows: &[&str]) -> String {
    format!(
        "# c\n\n## Determinism class\n\nPer operation.\n\n{HEADER}\n{}\n\n## Cancellation behavior\n\nnone\n",
        rows.join("\n")
    )
}

fn verdict(text: &str) -> Vec<(ContractRuleKind, String)> {
    let mut v: Vec<(ContractRuleKind, String)> =
        check_determinism_section("fchem-x", "crates/fchem-x/CONTRACT.md", text)
            .into_iter()
            .map(|f| {
                // The finding names its row by line; the row's identity is its Operation, which is in the detail.
                let op = f.detail.split('`').nth(1).unwrap_or("").to_owned();
                (f.rule, op)
            })
            .collect();
    v.sort();
    v
}

#[test]
fn row_order_never_changes_the_verdict_over_256_seeded_permutations() {
    const CASES: u64 = 256;
    let base = master_seed();
    let fixtures = fixtures();
    let expected: Vec<Vec<(ContractRuleKind, String)>> = fixtures
        .iter()
        .map(|(_, r)| verdict(&contract(r)))
        .collect();
    assert!(
        expected[0].is_empty(),
        "the passing fixture passes: {:?}",
        expected[0]
    );
    assert_eq!(
        expected[1]
            .iter()
            .map(|(r, _)| *r)
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        5,
        "the refused fixture raises five rules: {:?}",
        expected[1]
    );
    let mut lines = Vec::new();
    let mut failures = Vec::new();
    for i in 0..CASES {
        let seed = base ^ i.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let t = Instant::now();
        let k = (i % 2) as usize;
        let (name, rows) = &fixtures[k];
        let mut permuted = rows.clone();
        SplitMix64(seed).shuffle(&mut permuted);
        let text = contract(&permuted);
        let got = verdict(&text);
        let ok = got == expected[k];
        if !ok {
            failures.push(format!(
                "seed {seed} (case {i}, fixture {name}): expected {:?}, observed {got:?}",
                expected[k]
            ));
        }
        lines.push(
            RunLine::check(
                BEAD,
                format!("check-contracts/determinism/permutation/{name}/{i}"),
                t,
            )
            .input("seed", format!("seed:{seed}"))
            .input("table", digest(text.as_bytes()))
            .outcome(if ok { "PASS" } else { "FAIL" })
            .render()
            .expect("a check-log-valid line"),
        );
    }
    emit(&log_dir(), "permutations.jsonl", &lines).expect("write log");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn every_workspace_contract_passes_the_reader_with_one_json_line_per_crate() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let mut contracts: Vec<(String, String)> = Vec::new();
    for entry in std::fs::read_dir(root.join("crates")).unwrap() {
        let dir = entry.unwrap().path();
        if dir.join("CONTRACT.md").is_file() {
            let name = dir.file_name().unwrap().to_string_lossy().into_owned();
            contracts.push((name.clone(), format!("crates/{name}/CONTRACT.md")));
        }
    }
    contracts.push(("xtask".to_owned(), "xtask/CONTRACT.md".to_owned()));
    contracts.sort();
    assert!(
        contracts.len() >= 10,
        "every crate's contract is read: {contracts:?}"
    );
    let mut lines = Vec::new();
    let mut failures = Vec::new();
    for (krate, rel) in &contracts {
        let t = Instant::now();
        let text = std::fs::read_to_string(root.join(rel)).unwrap();
        let findings = check_determinism_section(krate, rel, &text);
        lines.push(log_line(krate, rel, &text, &findings, t).expect("a check-log-valid line"));
        for f in findings {
            failures.push(f.to_string());
        }
    }
    emit(&log_dir(), "workspace.jsonl", &lines).expect("write log");
    assert!(
        failures.is_empty(),
        "contract rows to fix (never the check):\n{}",
        failures.join("\n")
    );
}
