//! The INV-SUB-06 enumeration ratchet's file and rules (BD-025.01, BD-025.02).
//!
//! - BD-025.01: `registries/fchem-enumeration-ratchet.json` holds the three closed enums with the M0 values and the
//!   plan's ceilings (one line per enum, stage `ratchet/value/<enum>`).
//! - BD-025.02: the count and ceiling rules, absent-crate counting, a missing type, the ceiling-change ADR rule, the
//!   variant counter over real rustdoc JSON, the CLI's file refusal, and the add-then-remove round trip (seeded,
//!   1,000 cases). One line per case, stage `ratchet/<enum>/<case>`.
//!
//! What green does NOT prove: that `current` was changed by the bead that added the variant (no check can see a
//! bead; review and the BD-025.03 arms carry that), or that a ratcheted variant is a good design.

mod lint_support;

use std::collections::BTreeMap;
use std::time::Instant;

use lint_support::{
    SplitMix, cargo, cli, enum_lib, fixture, keep, master_seed, read_fixture, repo_root, scratch,
    write_workspace,
};
use xtask::check_color::rustdoc::Doc;
use xtask::journey::b3::digest;
use xtask::journey::run_log::RunLine;
use xtask::ratchet::enumeration::{
    AdrRegister, Base, CeilingRule, Observed, RATCHET_PATH, RatchetFile, Rule, Verdict,
    count_variants, evaluate,
};

/// One BD-025.01 value row: `(row, crate, type, ceiling, current at M0, planned path fragments)`.
type Value = (
    &'static str,
    &'static str,
    &'static str,
    u64,
    u64,
    &'static [&'static str],
);

/// The BD-025.01 value table.
const VALUES: &[Value] = &[
    (
        "protocol_kernels",
        "fchem-protocol",
        "Kernel",
        7,
        0,
        &["4 after BD-087", "6 after BD-152", "7 at M3"],
    ),
    (
        "fchem_ir_opcodes",
        "fchem-ir",
        "Opcode",
        8,
        0,
        &["0 at M0 and at BD-092's M1 row", "BD-093"],
    ),
    (
        "worker_request_kinds",
        "fchem-wire",
        "WorkerRequestKind",
        12,
        0,
        &["7 after BD-077"],
    ),
];

fn one(id: &str, current: u64, ceiling: u64) -> RatchetFile {
    let text = format!(
        "{{\"schema\":\"fchem.enumeration-ratchet/1\",\"enums\":{{\"{id}\":{{\"crate\":\"fchem-protocol\",\
         \"type\":\"Kernel\",\"ceiling\":{ceiling},\"current\":{current},\"ceiling_adr\":null,\
         \"ceiling_source\":\"test\",\"planned\":\"test\"}}}}}}"
    );
    RatchetFile::parse(&text).expect("test ratchet")
}

fn obs(id: &str, o: Observed) -> BTreeMap<String, Observed> {
    BTreeMap::from([(id.to_owned(), o)])
}

fn register() -> AdrRegister {
    AdrRegister::parse(&read_fixture("ratchet/enumeration/adr_register.md"))
        .expect("fixture register")
}

fn rules(v: &Verdict) -> Vec<Rule> {
    v.findings().iter().map(|f| f.rule).collect()
}

fn case_line(
    row: &str,
    case: &str,
    v: &Verdict,
    inputs: &[(&str, String)],
    started: Instant,
) -> String {
    let r = &v.rows.iter().find(|r| r.entry.id == row).expect("row");
    let mut line = RunLine::check("BD-025.02", format!("ratchet/{row}/{case}"), started);
    for (n, d) in inputs {
        line = line.input(n, d.clone());
    }
    line.outcome(if v.is_ok() { "PASS" } else { "FAIL" })
        .extra(
            "count",
            r.count.map_or_else(|| "null".to_owned(), |n| n.to_string()),
        )
        .extra("current", r.entry.current.to_string())
        .extra("ceiling", r.entry.ceiling.to_string())
        .extra(
            "findings",
            format!(
                "[{}]",
                v.findings()
                    .iter()
                    .map(|f| xtask::json::format_json_string(&f.to_string()))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        )
        .render()
        .expect("case line")
}

#[test]
fn bd025_01_ratchet_file_holds_the_m0_values_and_ceilings() {
    let started = Instant::now();
    let path = repo_root().join(RATCHET_PATH);
    let text = std::fs::read_to_string(&path).expect("registries/fchem-enumeration-ratchet.json");
    let file = RatchetFile::parse(&text).expect("the ratchet file parses");
    assert!(
        !repo_root().join("fchem-enumeration-ratchet.json").exists(),
        "the file lives under registries/ (§44.1), never at the repository root"
    );
    assert_eq!(
        file.enums.keys().map(String::as_str).collect::<Vec<_>>(),
        {
            let mut ids: Vec<&str> = VALUES.iter().map(|v| v.0).collect();
            ids.sort_unstable();
            ids
        },
        "exactly the three INV-SUB-06 enums"
    );
    let mut lines = Vec::new();
    for (id, krate, ty, ceiling, current, planned) in VALUES {
        let e = &file.enums[*id];
        let ok = e.krate == *krate
            && e.type_path == *ty
            && e.ceiling == *ceiling
            && e.current == *current
            && e.ceiling_adr.is_none()
            && !e.ceiling_source.is_empty()
            && planned.iter().all(|p| e.planned.contains(p));
        println!(
            "{id}: crate {} type {} ceiling {} current {} planned {:?} ceiling_source {:?}",
            e.krate, e.type_path, e.ceiling, e.current, e.planned, e.ceiling_source
        );
        lines.push(
            RunLine::check("BD-025.01", format!("ratchet/value/{id}"), started)
                .input(RATCHET_PATH, digest(text.as_bytes()))
                .outcome(if ok { "PASS" } else { "FAIL" })
                .extra("ceiling", e.ceiling.to_string())
                .extra("current", e.current.to_string())
                .extra("enum_crate", xtask::json::format_json_string(&e.krate))
                .extra("enum_type", xtask::json::format_json_string(&e.type_path))
                .extra("planned", xtask::json::format_json_string(&e.planned))
                .render()
                .expect("value line"),
        );
        assert!(ok, "{id}: the value table does not match: {e:?}");
    }
    keep("bd025_01_values.jsonl", &lines);
}

#[test]
fn bd025_02_count_ceiling_and_absence_rules() {
    let reg = register();
    let id = "protocol_kernels";
    let mut lines = Vec::new();
    // (case, current, ceiling, observed, expected rules)
    let cases: Vec<(&str, u64, u64, Observed, Vec<Rule>)> = vec![
        ("count-equals-current", 4, 7, Observed::Count(4), vec![]),
        (
            "count-current-plus-one",
            4,
            7,
            Observed::Count(5),
            vec![Rule::Count],
        ),
        ("current-equals-ceiling", 7, 7, Observed::Count(7), vec![]),
        (
            "current-ceiling-plus-one",
            8,
            7,
            Observed::Count(8),
            vec![Rule::Ceiling],
        ),
        (
            "absent-crate-current-0",
            0,
            7,
            Observed::CrateAbsent,
            vec![],
        ),
        (
            "absent-crate-current-4",
            4,
            7,
            Observed::CrateAbsent,
            vec![Rule::Count],
        ),
        (
            "existing-crate-missing-enum",
            0,
            7,
            Observed::Unreadable("no enum `Kernel` in crate `fchem_protocol`".to_owned()),
            vec![Rule::Unreadable],
        ),
    ];
    for (case, current, ceiling, o, want) in cases {
        let started = Instant::now();
        let file = one(id, current, ceiling);
        let v = evaluate(&file, Base::Absent, Ok(&reg), &obs(id, o.clone()));
        for f in v.findings() {
            println!("{case}: {f}");
        }
        lines.push(case_line(
            id,
            case,
            &v,
            &[(
                "case",
                digest(format!("{case} {current} {ceiling} {o:?}").as_bytes()),
            )],
            started,
        ));
        assert_eq!(rules(&v), want, "{case}");
        if want.contains(&Rule::Count) {
            let f = &v.findings()[0];
            assert!(
                f.detail.contains(&format!("current {current}"))
                    && f.detail.contains(&format!("ceiling {ceiling}")),
                "a count failure prints count, current and ceiling: {f}"
            );
        }
        if case == "existing-crate-missing-enum" {
            assert_eq!(
                v.rows[0].count, None,
                "a missing enum is never counted as 0 variants"
            );
        }
    }
    // A row with no observation at all is unreadable, never 0.
    let v = evaluate(&one(id, 0, 7), Base::Absent, Ok(&reg), &BTreeMap::new());
    assert_eq!(rules(&v), vec![Rule::Unreadable]);
    keep("bd025_02_count_cases.jsonl", &lines);
}

#[test]
fn bd025_02_ceiling_changes_need_a_registered_new_adr() {
    let reg = register();
    let base_text = read_fixture("ratchet/enumeration/base.json");
    let base = RatchetFile::parse(&base_text).expect("base");
    let observed = BTreeMap::from([
        ("protocol_kernels".to_owned(), Observed::Count(4)),
        ("fchem_ir_opcodes".to_owned(), Observed::CrateAbsent),
    ]);
    let mut lines = Vec::new();
    for (case, file, want, rule) in [
        (
            "ceiling-change-no-adr",
            "ceiling_change_no_adr.json",
            vec![Rule::CeilingChange],
            CeilingRule::Refused,
        ),
        (
            "ceiling-change-unregistered-adr",
            "ceiling_change_unregistered.json",
            vec![Rule::CeilingChange],
            CeilingRule::Refused,
        ),
        (
            "ceiling-change-registered-adr",
            "ceiling_change_adr.json",
            vec![],
            CeilingRule::ChangedWithAdr("ADR-120".to_owned()),
        ),
        (
            "ceiling-unchanged",
            "base.json",
            vec![],
            CeilingRule::Unchanged,
        ),
        (
            "row-removed",
            "row_removed.json",
            vec![Rule::RowRemoved],
            CeilingRule::Unchanged,
        ),
    ] {
        let started = Instant::now();
        let text = read_fixture(&format!("ratchet/enumeration/{file}"));
        let cand = RatchetFile::parse(&text).expect("fixture");
        let v = evaluate(&cand, Base::File(&base), Ok(&reg), &observed);
        for f in v.findings() {
            println!("{case}: {f}");
        }
        assert_eq!(rules(&v), want, "{case}");
        if let Some(r) = v.rows.iter().find(|r| r.entry.id == "protocol_kernels") {
            assert_eq!(r.ceiling_rule, rule, "{case}");
        }
        let row = if case == "row-removed" {
            "fchem_ir_opcodes"
        } else {
            "protocol_kernels"
        };
        lines.push(case_line(
            row,
            case,
            &v,
            &[
                (file, digest(text.as_bytes())),
                ("base:base.json", digest(base_text.as_bytes())),
            ],
            started,
        ));
    }
    // The same change judged with no readable register is refused, not waved through.
    let cand = RatchetFile::parse(&read_fixture("ratchet/enumeration/ceiling_change_adr.json"))
        .expect("fixture");
    let v = evaluate(&cand, Base::File(&base), Err("register missing"), &observed);
    assert_eq!(rules(&v), vec![Rule::CeilingChange]);
    // Re-citing the base row's ADR for a second change is refused (only protocol_kernels, the first `ceiling` key,
    // changes; fchem_ir_opcodes keeps 8).
    let v2 = evaluate(
        &RatchetFile::parse(
            &read_fixture("ratchet/enumeration/ceiling_change_adr.json").replacen(
                "\"ceiling\": 8",
                "\"ceiling\": 9",
                1,
            ),
        )
        .expect("re-cited"),
        Base::File(&cand),
        Ok(&reg),
        &observed,
    );
    assert_eq!(rules(&v2), vec![Rule::CeilingChange], "{:?}", v2.findings());
    assert!(
        v2.findings()[0]
            .detail
            .contains("the ADR the base row already cited")
    );
    // With no base read, the ceiling rule records NotRun rather than passing.
    let v3 = evaluate(&cand, Base::NotRun, Ok(&reg), &observed);
    assert!(
        v3.rows
            .iter()
            .all(|r| r.ceiling_rule == CeilingRule::NotRun)
    );
    keep("bd025_02_ceiling_cases.jsonl", &lines);
}

#[test]
fn bd025_02_malformed_ratchet_file_fails_with_its_parse_position() {
    let started = Instant::now();
    let text = read_fixture("ratchet/enumeration/malformed.json");
    let err = RatchetFile::parse(&text).expect_err("a truncated file never parses");
    assert!(
        err.contains("malformed JSON") && err.contains("line "),
        "{err}"
    );
    let repo = repo_root();
    let (code, out, errs) = cli(&[
        "check-ratchet",
        "--workspace-root",
        repo.to_str().expect("utf-8"),
        "--ratchet",
        fixture("ratchet/enumeration/malformed.json")
            .to_str()
            .expect("utf-8"),
        "--no-base",
    ]);
    println!("{out}{errs}");
    assert_eq!(code, 1, "a malformed ratchet file fails the check");
    assert!(errs.contains("[inv-sub-06/schema]"), "{errs}");
    for bad in [
        text.clone(),
        r#"{"schema":"fchem.enumeration-ratchet/1","enums":{"k":{"crate":"c","type":"T","ceiling":7,"current":-1,"ceiling_adr":null,"ceiling_source":"s","planned":"p"}}}"#.to_owned(),
        r#"{"schema":"fchem.enumeration-ratchet/1","enums":{"k":{"crate":"c","type":"T","ceiling":7,"current":0,"ceiling_adr":"ADR-7","ceiling_source":"s","planned":"p"}}}"#.to_owned(),
        r#"{"schema":"fchem.enumeration-ratchet/1","enums":{"k":{"crate":"c","type":"T","ceiling":7,"current":0,"ceiling_source":"s","planned":"p"}}}"#.to_owned(),
        r#"{"schema":"fchem.enumeration-ratchet/1","enums":{"k":{"crate":"c","type":"T","ceiling":7,"ceiling":8,"current":0,"ceiling_adr":null,"ceiling_source":"s","planned":"p"}}}"#.to_owned(),
        r#"{"schema":"other","enums":{}}"#.to_owned(),
    ] {
        assert!(RatchetFile::parse(&bad).is_err(), "must refuse: {bad}");
    }
    keep(
        "bd025_02_malformed.jsonl",
        &[
            RunLine::check("BD-025.02", "ratchet/file/malformed", started)
                .input("malformed.json", digest(text.as_bytes()))
                .outcome("PASS")
                .extra("refused_with", xtask::json::format_json_string(&err))
                .render()
                .expect("line"),
        ],
    );
}

#[test]
fn bd025_02_round_trip_add_then_remove_restores_the_verdict() {
    let started = Instant::now();
    let seed = master_seed(0x5EED_0025_0002);
    let mut rng = SplitMix(seed);
    let reg = register();
    let id = "protocol_kernels";
    const CASES: usize = 1_000;
    for case in 0..CASES {
        let ceiling = 1 + rng.below(16);
        let current = rng.below(ceiling + 1);
        let file = one(id, current, ceiling);
        let before = evaluate(
            &file,
            Base::Absent,
            Ok(&reg),
            &obs(id, Observed::Count(current)),
        );
        let added = evaluate(
            &file,
            Base::Absent,
            Ok(&reg),
            &obs(id, Observed::Count(current + 1)),
        );
        let removed = evaluate(
            &file,
            Base::Absent,
            Ok(&reg),
            &obs(id, Observed::Count(current)),
        );
        let ok = before.is_ok() && rules(&added) == vec![Rule::Count] && removed == before;
        assert!(
            ok,
            "case {case} (master seed {seed}): current {current} ceiling {ceiling}: before {:?} added {:?} removed {:?}",
            before.findings(),
            added.findings(),
            removed.findings()
        );
    }
    println!("round trip: {CASES} cases, master seed {seed}");
    keep(
        "bd025_02_round_trip.jsonl",
        &[
            RunLine::check("BD-025.02", format!("ratchet/{id}/round-trip"), started)
                .input("seed", format!("seed:{seed}"))
                .outcome("PASS")
                .extra("cases", CASES.to_string())
                .render()
                .expect("line"),
        ],
    );
}

#[test]
fn bd025_02_variants_are_counted_from_real_rustdoc_json() {
    let started = Instant::now();
    let root = scratch("ratchet-count");
    let lib = "//! Counting fixture.\n\npub enum Kernel { A, B(u8), C { x: u8 } }\n\
               pub mod a { pub enum Dup { X } }\npub mod b { pub enum Dup { Y, Z } }\n\
               pub struct NotEnum;\n#[doc(hidden)]\npub enum Hidden { P, Q }\nenum Private { R }\n\
               pub fn touch(p: Private) -> u8 { match p { Private::R => 0 } }\n";
    write_workspace(&root, &[("fchem-protocol", lib)], &[]);
    let target = root.join("target");
    let out = cargo()
        .current_dir(&root)
        .args([
            "rustdoc",
            "-p",
            "fchem-protocol",
            "--lib",
            "--locked",
            "--target-dir",
        ])
        .arg(&target)
        .args([
            "--",
            "-Z",
            "unstable-options",
            "--output-format",
            "json",
            "--document-private-items",
            "--document-hidden-items",
        ])
        .output()
        .expect("spawn cargo rustdoc");
    assert!(
        out.status.success(),
        "rustdoc: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text =
        std::fs::read_to_string(target.join("doc/fchem_protocol.json")).expect("rustdoc JSON");
    let doc = Doc::parse("fchem-protocol", &text).expect("doc");
    assert_eq!(count_variants(&doc, "Kernel"), Ok(3));
    assert_eq!(count_variants(&doc, "a::Dup"), Ok(1));
    assert_eq!(count_variants(&doc, "b::Dup"), Ok(2));
    assert_eq!(
        count_variants(&doc, "Hidden"),
        Ok(2),
        "hidden variants are documented and counted"
    );
    assert_eq!(
        count_variants(&doc, "Private"),
        Ok(1),
        "private enums are documented and counted"
    );
    let missing = count_variants(&doc, "Opcode").expect_err("missing type");
    assert!(missing.contains("no enum `Opcode`"), "{missing}");
    let not_enum = count_variants(&doc, "NotEnum").expect_err("struct");
    assert!(not_enum.contains("not an enum"), "{not_enum}");
    let dup = count_variants(&doc, "Dup").expect_err("ambiguous");
    assert!(dup.contains("ambiguous"), "{dup}");
    // A document whose enum reports stripped variants is refused, never read as a partial count.
    let stripped = r#"{"format_version":61,"includes_private":true,"root":0,"index":{"0":{"id":0,"crate_id":0,"name":"c","inner":{"module":{"items":[1]}}},"1":{"id":1,"crate_id":0,"name":"Kernel","inner":{"enum":{"generics":{"params":[],"where_predicates":[]},"has_stripped_variants":true,"variants":[2],"impls":[]}}}},"paths":{"1":{"crate_id":0,"path":["c","Kernel"],"kind":"enum"}},"external_crates":{}}"#;
    let sdoc = Doc::parse("c", stripped).expect("minimal doc");
    let e = count_variants(&sdoc, "Kernel").expect_err("stripped");
    assert!(e.contains("stripped"), "{e}");
    keep(
        "bd025_02_rustdoc_count.jsonl",
        &[RunLine::check(
            "BD-025.02",
            "ratchet/protocol_kernels/rustdoc-count",
            started,
        )
        .input("rustdoc_json", digest(text.as_bytes()))
        .outcome("PASS")
        .extra(
            "counts",
            "{\"Kernel\":3,\"a::Dup\":1,\"b::Dup\":2,\"Hidden\":2,\"Private\":1}".to_owned(),
        )
        .render()
        .expect("line")],
    );
}

#[test]
fn bd025_02_cli_counts_absent_crates_as_zero_and_refuses_one_outside_the_workspace() {
    let started = Instant::now();
    let root = scratch("ratchet-absent");
    write_workspace(&root, &[("fchem-other", &enum_lib("Other", 1))], &[]);
    let reg = fixture("ratchet/enumeration/adr_register.md");
    let run = |ratchet: &str, base: &str| {
        let log = root.join(format!("{}.jsonl", ratchet.replace('.', "_")));
        let (code, out, err) = cli(&[
            "check-ratchet",
            "--workspace-root",
            root.to_str().expect("utf-8"),
            "--ratchet",
            fixture(&format!("ratchet/enumeration/{ratchet}"))
                .to_str()
                .expect("utf-8"),
            "--base-file",
            fixture(&format!("ratchet/enumeration/{base}"))
                .to_str()
                .expect("utf-8"),
            "--adr-register",
            reg.to_str().expect("utf-8"),
            "--target-dir",
            root.join("target").to_str().expect("utf-8"),
            "--log",
            log.to_str().expect("utf-8"),
        ]);
        println!("{ratchet}: exit {code}\n{out}{err}");
        (
            code,
            format!("{out}{err}"),
            lint_support::log_file_lines(&log),
        )
    };
    // fchem-protocol absent: the base fixture's current 4 fails, an all-zero file passes.
    let (code, text, mut lines) = run("base.json", "base.json");
    assert_eq!(code, 1);
    assert!(
        text.contains("[inv-sub-06/count] protocol_kernels: crate `fchem-protocol` does not exist"),
        "{text}"
    );
    let zero = root.join("zero.json");
    std::fs::write(
        &zero,
        read_fixture("ratchet/enumeration/base.json").replace("\"current\": 4", "\"current\": 0"),
    )
    .expect("zero fixture");
    let (code0, out0, err0) = cli(&[
        "check-ratchet",
        "--workspace-root",
        root.to_str().expect("utf-8"),
        "--ratchet",
        zero.to_str().expect("utf-8"),
        "--no-base",
    ]);
    println!("{out0}{err0}");
    assert_eq!(code0, 0, "absent crates with current 0 pass");
    assert!(
        out0.contains("crate fchem-protocol absent, counts 0")
            && out0.contains("not run (no base read)")
    );
    // A manifest naming fchem-protocol outside the main workspace is unreadable, never 0.
    std::fs::create_dir_all(root.join("workers/side")).expect("dir");
    std::fs::write(
        root.join("workers/side/Cargo.toml"),
        "[package]\nname = \"fchem-protocol\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
    )
    .expect("outside manifest");
    let (code2, out2, err2) = cli(&[
        "check-ratchet",
        "--workspace-root",
        root.to_str().expect("utf-8"),
        "--ratchet",
        zero.to_str().expect("utf-8"),
        "--no-base",
    ]);
    println!("{out2}{err2}");
    assert_eq!(code2, 1);
    assert!(
        err2.contains("[inv-sub-06/unreadable] protocol_kernels")
            && err2.contains("outside the main workspace")
    );
    lines.push(
        RunLine::check(
            "BD-025.02",
            "ratchet/protocol_kernels/absent-and-outside",
            started,
        )
        .input(
            "zero.json",
            digest(std::fs::read(&zero).expect("zero").as_slice()),
        )
        .outcome("PASS")
        .extra("exits", format!("[{code},{code0},{code2}]"))
        .render()
        .expect("line"),
    );
    keep("bd025_02_cli_absent.jsonl", &lines);
}
