#![forbid(unsafe_code)]
//! BD-064.08: `xtask journey run` end to end on the test-only fixture journey J-Z-01 (one `Evaluated`, one `Refused`,
//! one `Absent` stage on real public operations of fchem-claim and fchem-packs). The fixture is checked in under
//! `xtask/tests/fixtures/journeys/`, staged into a scratch `data/journeys/` root, and run there; the runner builds and
//! runs the `fchem-vv` `journeys` target with `cargo test` in this workspace. The maintained `data/journeys/` tree and
//! its `INDEX.toml` are digested before and after the run and must be byte-identical.
//!
//! Run it with the target prebuilt, e.g. `cargo test -p xtask -p fchem-vv --features fchem-vv/gauntlet`, so the
//! nested `cargo test` finds the `journeys` binary fresh.
//!
//! The maintained-input cases check the public JSON projection and withholding for the two illustrative recipes.
//! Green establishes no physical prediction, that a stage stayed inside its memory or core caps, or that the nested build ran on a
//! particular host class (the receipt records the class the target saw).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use xtask::journey::b3;
use xtask::journey::log::validate_log_line;
use xtask::journey::run::{bundle_files, encode_bundle};
use xtask::journey::run_log::{RunLine, emit};
use xtask::json::{JsonValue, format_json_string as jstr, parse_json};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
}

/// Every file under `dir` (dotfiles included) by relative path.
fn tree(dir: &Path, prefix: &str, out: &mut BTreeMap<String, Vec<u8>>) {
    for e in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("read {}: {e}", dir.display())) {
        let e = e.expect("entry");
        let name = e.file_name().into_string().expect("utf-8 name");
        let rel = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        let kind = e.file_type().expect("stat");
        if kind.is_dir() {
            tree(&e.path(), &rel, out);
        } else {
            out.insert(rel, std::fs::read(e.path()).expect("read"));
        }
    }
}

fn digest_tree(dir: &Path) -> (String, BTreeMap<String, String>) {
    let mut files = BTreeMap::new();
    tree(dir, "", &mut files);
    let per: BTreeMap<String, String> = files
        .iter()
        .map(|(k, v)| (k.clone(), b3::digest(v)))
        .collect();
    let mut all = String::new();
    for (k, d) in &per {
        all.push_str(k);
        all.push('\0');
        all.push_str(d);
        all.push('\n');
    }
    (b3::digest(all.as_bytes()), per)
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("mkdir");
    for e in std::fs::read_dir(from).expect("read fixture") {
        let e = e.expect("entry");
        let dest = to.join(e.file_name());
        if e.file_type().expect("stat").is_dir() {
            copy_dir(&e.path(), &dest);
        } else {
            std::fs::copy(e.path(), dest).expect("copy");
        }
    }
}

fn obj<'a>(v: &'a JsonValue, k: &str) -> &'a JsonValue {
    v.as_object()
        .and_then(|o| o.get(k))
        .unwrap_or_else(|| panic!("receipt field `{k}` missing"))
}

fn strs(v: &JsonValue) -> Vec<String> {
    v.as_array()
        .expect("array")
        .iter()
        .map(|x| x.as_str().expect("string").to_owned())
        .collect()
}

// Compare the user-visible JSON to the ledger before examining a single quantity.
fn run_json(case: &str, cmd: &mut Command, exit: i32) -> JsonValue {
    let out = cmd.output().expect("journey command");
    let stdout = String::from_utf8(out.stdout).expect("summary");
    eprintln!("{case} {stdout}{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(exit), "{case}");
    let summary = parse_json(&stdout).expect("JSON");
    let read =
        |field| std::fs::read_to_string(obj(&summary, field).as_str().unwrap()).expect("ledger");
    let receipt = read("receipt");
    let log = read("log");
    assert!(!log.is_empty());
    assert_eq!(
        obj(&summary, "result"),
        &parse_json(&receipt).expect("receipt")
    );
    for (field, bytes) in [
        ("receipt_digest", receipt.as_bytes()),
        ("log_digest", log.as_bytes()),
    ] {
        assert_eq!(
            obj(&summary, field).as_str(),
            Some(b3::digest(bytes).as_str())
        );
    }
    print!("{log}");
    summary
}

/// Exercise the same binary, bundles, claims reader and ledger as the user. Keep the failed runs
/// alongside the positive cases so a suppressed quantity cannot reappear through the JSON summary.
#[test]
fn illustrative_quantities_and_withholding_survive_the_json_boundary() {
    let scratch = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("journey-recipes-{}", std::process::id()));
    for (case, id, bead, expected_exit) in [
        ("coating", "J-B-01", "BD-027.09", 0),
        ("withheld", "J-B-01", "BD-027.09", 1),
        ("foam", "J-A-01", "BD-027.11", 0),
        ("real-anchor", "J-A-01", "BD-067.08", 0),
        ("missing", "J-A-01", "BD-027.11", 1),
        ("unrelated", "J-A-01", "BD-027.11", 1),
    ] {
        let out_root = scratch.join(case);
        let foam = id == "J-A-01";
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_xtask"));
        cmd.current_dir(root())
            .args(["journey", "run", id, "--json", "--bead", bead, "--out-root"])
            .arg(&out_root);
        if case == "real-anchor" {
            cmd.args(["--profile", "real-anchor"]);
        } else if foam {
            cmd.args(["--profile", "known-answer"]);
        }
        if matches!(case, "withheld" | "missing" | "unrelated") {
            let staged = out_root.join("journeys");
            copy_dir(&root().join("data/journeys"), &staged);
            let file = staged.join(if foam {
                "j-a-01-touch/ingredients.toml"
            } else {
                "j-b-01-network/recipe.toml"
            });
            let source = std::fs::read_to_string(&file).expect("input");
            let changed = if case == "unrelated" {
                source.replace(
                    "pcm-composite/sr0-full-transition/latent-budget-j-per-kg-composite",
                    "pcm-composite/wk-phase-composite-dsc/dsc-integrated-enthalpy",
                )
            } else {
                source
                    .lines()
                    .filter(|line| !line.contains("_claims_row ="))
                    .collect::<Vec<_>>()
                    .join("\n")
                    + "\n"
            };
            assert_ne!(source, changed);
            std::fs::write(file, changed).expect("plant binding change");
            cmd.arg("--journeys-dir").arg(staged);
        }
        let summary = run_json(case, &mut cmd, expected_exit);
        let receipt = obj(&summary, "result");
        let properties = obj(receipt, "properties").as_object().expect("properties");
        let stages = obj(receipt, "stages").as_array().expect("stages");
        let value = |key: &str| properties.get(key).and_then(JsonValue::as_str);
        if case == "real-anchor" {
            // The seal omits the FSRI matrix because no grant covers obtaining it. No synthetic fallback is allowed.
            assert_eq!(obj(receipt, "profile").as_str(), Some("real-anchor"));
            let identity = obj(&stages[0], "outcome");
            assert_eq!(obj(identity, "kind").as_str(), Some("Refused"));
            assert_eq!(
                obj(identity, "code").as_str(),
                Some("FCHEM-DATA-RIGHTS-PURPOSE")
            );
            let decides = obj(identity, "decides").as_str().unwrap();
            for part in [
                "fchem-matrix-fsri-memory-foam-pad-2022",
                "data/chemdb seal",
                "fsri-materials",
            ] {
                assert!(decides.contains(part), "{decides}");
            }
            // The stages that need its output refuse with the same code, and nothing is evaluated (BD-027.12).
            for later in &stages[1..3] {
                let outcome = obj(later, "outcome");
                assert_eq!(
                    obj(outcome, "code").as_str(),
                    Some("FCHEM-DATA-RIGHTS-PURPOSE")
                );
                assert!(
                    obj(outcome, "decides")
                        .as_str()
                        .is_some_and(|d| d.contains("stage `identity`"))
                );
            }
            assert!(properties.is_empty(), "{properties:?}");
        } else if foam {
            assert_eq!(value("w_pcm"), Some("3/10"));
            assert_eq!(
                value("latent_heat_budget_j_kg"),
                (case == "foam").then_some("60000")
            );
            if case == "foam" {
                assert_eq!(obj(&stages[2], "claim_colour").as_str(), Some("Estimated"));
                let passport = value("claim_passport_fragment").unwrap();
                assert!(passport.starts_with("budget Prior;"));
                assert!(passport.contains("unscored") && passport.contains("J/kg composite"));
            }
        } else {
            assert_eq!(
                value("exact_equivalents_balance"),
                (case == "coating").then_some("2765596/13476421")
            );
            assert_eq!(
                value("nco_oh_index"),
                (case == "coating").then_some("6100465829017/58101023566")
            );
        }
        let count = if foam { 3 } else { 2 };
        assert!(stages.len() > count);
        for s in &stages[count..] {
            assert_eq!(obj(obj(s, "outcome"), "kind").as_str(), Some("Absent"));
        }
    }
}

#[test]
fn coating_partial_and_revoked_receipts_do_not_publish_the_affected_quantities() {
    const INDEX: &str = "formulation/sr0-pu-conv-1/commanded-isocyanate-index";
    const BALANCE: &str = "formulation/sr0-pu-conv-1/active-hydrogen-equivalents";
    const DSC: &str = "pcm-composite/wk-phase-composite-dsc/dsc-integrated-enthalpy";
    let scratch =
        PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("coating-{}", std::process::id()));
    let command = |id: &str, dir: &Path| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_xtask"));
        cmd.current_dir(root())
            .args([
                "journey",
                "run",
                id,
                "--json",
                "--bead",
                "BD-027.10",
                "--out-root",
            ])
            .arg(dir);
        cmd
    };
    let baseline = scratch.join("default");
    let first = run_json("default", &mut command("J-B-01", &baseline), 0);
    let initial = obj(&first, "result");
    let props = obj(initial, "properties");
    fn stages(r: &JsonValue) -> &[JsonValue] {
        obj(r, "stages").as_array().expect("stages")
    }
    let active = &stages(initial)[1];
    let replay = run_json("repeat", &mut command("J-B-01", &baseline), 0);
    let again = obj(&replay, "result");
    for field in ["spec_hash", "properties", "host"] {
        assert_eq!(obj(initial, field), obj(again, field));
    }
    for field in ["claim_colour", "admission_policy", "produced", "consumed"] {
        assert_eq!(obj(active, field), obj(&stages(again)[1], field));
    }
    let dir = root().join("data/journeys");
    let slots = [
        ("nco_oh_index", INDEX, "6100465829017/58101023566"),
        ("exact_equivalents_balance", BALANCE, "2765596/13476421"),
    ];
    for (key, _, exact) in slots {
        assert_eq!(obj(props, key).as_str(), Some(exact), "{key}");
        assert!(
            obj(active, "consumed")
                .as_array()
                .unwrap()
                .iter()
                .any(|c| obj(c, "target").as_str() == Some(key)
                    && obj(c, "crate").as_str() == Some("fchem-admit"))
        );
    }
    for (case, index, balance) in [
        ("index-only", Some(INDEX), None),
        ("balance-only", None, Some(BALANCE)),
        ("neither", None, None),
        ("swapped", Some(BALANCE), Some(INDEX)),
        ("duplicate", Some(INDEX), Some(INDEX)),
        ("unknown", Some("unknown"), Some(BALANCE)),
        ("wrong-role", Some(INDEX), Some(DSC)),
    ] {
        let target = scratch.join(case);
        let staged = target.join("journeys");
        copy_dir(&dir, &staged);
        let file = staged.join("j-b-01-network/recipe.toml");
        let mut source = std::fs::read_to_string(&file)
            .unwrap()
            .lines()
            .filter(|l| !l.contains("_claims_row ="))
            .collect::<Vec<_>>()
            .join("\n");
        for (field, row) in [("index", index), ("equivalents", balance)] {
            if let Some(row) = row {
                source.push_str(&format!("\n{field}_claims_row = \"{row}\""));
            }
        }
        std::fs::write(file, source).unwrap();
        let result = run_json(
            case,
            command("J-B-01", &target).arg("--journeys-dir").arg(staged),
            1,
        );
        let receipt = obj(&result, "result");
        let stage = &stages(receipt)[1];
        let valid = index.is_none_or(|r| r == INDEX) && balance.is_none_or(|r| r == BALANCE);
        assert_eq!(obj(obj(stage, "verdict"), "colour").as_str(), Some("red"));
        assert_eq!(
            obj(obj(stage, "outcome"), "kind").as_str(),
            Some(if valid { "Evaluated" } else { "Failed" })
        );
        let produced = obj(stage, "produced").as_array().unwrap();
        if !valid {
            assert!(produced.is_empty());
        }
        for ((key, row, exact), binding) in slots.into_iter().zip([index, balance]) {
            let value = (valid && binding == Some(row)).then_some(exact);
            assert_eq!(
                obj(receipt, "properties")
                    .as_object()
                    .unwrap()
                    .get(key)
                    .and_then(JsonValue::as_str),
                value
            );
            if valid {
                let p = produced
                    .iter()
                    .find(|p| obj(p, "key").as_str() == Some(key))
                    .unwrap();
                assert_eq!(obj(p, "value").as_str(), value);
                assert_eq!(obj(p, "claims_row").as_str(), binding);
            }
        }
    }

    // Changing only the cited card's source comment preserves all numbers. The old digest
    // must still fail. Rebinding it changes the card, formulation and admission identities.
    let staged = scratch.join("revised-card");
    copy_dir(&dir, &staged);
    let network = staged.join("j-b-01-network");
    let card = network.join("cards/illustrative-ester-diol.toml");
    let original = std::fs::read_to_string(&card).unwrap();
    let revised = format!("{original}\n# Illustrative card revision\n");
    std::fs::write(card, &revised).unwrap();
    let stale = run_json(
        "stale",
        command("J-B-01", &scratch.join("stale"))
            .arg("--journeys-dir")
            .arg(&staged),
        1,
    );
    let stale = obj(&stale, "result");
    assert_eq!(
        obj(obj(&stages(stale)[0], "verdict"), "colour").as_str(),
        Some("red")
    );
    assert!(
        !obj(stale, "properties")
            .as_object()
            .unwrap()
            .contains_key("nco_oh_index")
    );
    let recipe = network.join("recipes/network.toml");
    let text = std::fs::read_to_string(&recipe).unwrap();
    let hex = |s: &str| b3::hex(&b3::hash(s.as_bytes()));
    std::fs::write(recipe, text.replace(&hex(&original), &hex(&revised))).unwrap();
    let rebound = run_json(
        "rebound",
        command("J-B-01", &scratch.join("rebound"))
            .arg("--journeys-dir")
            .arg(staged),
        0,
    );
    let rebound = obj(&rebound, "result");
    assert_ne!(obj(initial, "spec_hash"), obj(rebound, "spec_hash"));
    for key in ["formulation_id", "kver_receipt", "balance_receipt"] {
        assert_ne!(obj(props, key), obj(obj(rebound, "properties"), key));
    }
    for (key, _, _) in slots {
        assert_eq!(obj(props, key), obj(obj(rebound, "properties"), key));
    }

    let receipt = obj(props, "balance_receipt").as_str().unwrap();
    let event = format!(
        "fchem.invalidation-event.v1\nversion\t1\nkind\trevocation\ntarget\t{receipt}\nsuperseded\t-\nauthor\tfixture\nreviewer\treview-fixture\nrationale\twithdraw balance\nderives\tRefused(FCHEM-CLM-NO-ADMISSION)\n"
    );
    let ledger = baseline.join("ledger/invalidations");
    std::fs::create_dir_all(&ledger).unwrap();
    std::fs::write(ledger.join(format!("{}.event", hex(&event))), &event).unwrap();
    let revoked = run_json("revoked", &mut command("J-B-01", &baseline), 0);
    let withdrawn = obj(&revoked, "result");
    let stage = &stages(withdrawn)[1];
    let outcome = obj(stage, "outcome");
    assert_eq!(
        obj(outcome, "code").as_str(),
        Some("FCHEM-CLM-NO-ADMISSION")
    );
    assert!(
        obj(outcome, "decides")
            .as_str()
            .unwrap()
            .contains(&hex(&event))
    );
    assert!(obj(stage, "produced").as_array().unwrap().is_empty());
    assert_eq!(
        obj(obj(withdrawn, "integrity"), "status").as_str(),
        Some("pass")
    );
    assert_eq!(obj(&revoked, "baseline_updated"), &JsonValue::Bool(false));
    // Different ledger events can change a verdict without changing the bundle or Git revision.
    // The original trace, its replay and the revocation must all remain independently readable.
    let mut paths = std::collections::BTreeSet::new();
    for result in [&first, &replay, &revoked] {
        for field in ["receipt", "log"] {
            let file = obj(result, field).as_str().unwrap();
            assert!(paths.insert(file), "overwritten ledger entry {file}");
            let bytes = std::fs::read(file).expect("retained ledger entry");
            assert_eq!(
                obj(result, &format!("{field}_digest")).as_str(),
                Some(b3::digest(&bytes).as_str())
            );
        }
    }
    let last_clean = std::fs::read_to_string(baseline.join("ledger/journeys/J-B-01/baseline.json"))
        .expect("last clean baseline");
    assert_eq!(parse_json(&last_clean).unwrap(), *again);

    let refusal = run_json(
        "durability",
        &mut command("J-B-02", &scratch.join("durability")),
        0,
    );
    let receipt = obj(&refusal, "result");
    assert_eq!(
        obj(obj(&stages(receipt)[1], "outcome"), "code").as_str(),
        Some("FCHEM-DUR-SERVICE-LIFE")
    );
    let plan = obj(receipt, "properties");
    assert_eq!(
        obj(plan, "evidence_action_plan_digest"),
        obj(plan, "refusal_fix_digest")
    );
    assert!(
        obj(plan, "cited_protocols")
            .as_str()
            .unwrap()
            .contains("PROT-TACK-01")
    );
}

#[test]
fn journey_run_writes_the_fixture_receipt_and_leaves_the_maintained_tree_untouched() {
    let started = Instant::now();
    let maintained = root().join("data/journeys");
    let (before, before_files) = digest_tree(&maintained);
    let index_before =
        b3::digest(&std::fs::read(maintained.join("INDEX.toml")).expect("INDEX.toml"));

    let scratch = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("journey-e2e-{}", std::process::id()));
    let staged = scratch.join("data/journeys");
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/journeys"),
        &staged,
    );

    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(root())
        .args(["journey", "run", "J-Z-01", "--json", "--journeys-dir"])
        .arg(&staged)
        .arg("--out-root")
        .arg(&scratch)
        .arg("--workspace-root")
        .arg(root())
        .output()
        .expect("run xtask journey run");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    eprintln!(
        "=== xtask journey run (code {:?})\n{stdout}\n{stderr}",
        out.status.code()
    );
    assert_eq!(out.status.code(), Some(0), "journey run failed");

    let summary = parse_json(stdout.trim()).expect("JSON summary");
    let receipt_path = PathBuf::from(obj(&summary, "receipt").as_str().expect("path"));
    let log_path = PathBuf::from(obj(&summary, "log").as_str().expect("path"));
    assert!(
        receipt_path.starts_with(scratch.join("ledger/journeys/J-Z-01")),
        "{}",
        receipt_path.display()
    );
    let receipt_text = std::fs::read_to_string(&receipt_path).expect("receipt written");
    let log_text = std::fs::read_to_string(&log_path).expect("log written");
    let receipt = parse_json(&receipt_text).expect("receipt JSON");
    assert_eq!(obj(&summary, "result"), &receipt);
    for (key, bytes) in [
        ("receipt_digest", receipt_text.as_bytes()),
        ("log_digest", log_text.as_bytes()),
    ] {
        assert_eq!(
            obj(&summary, key).as_str(),
            Some(b3::digest(bytes).as_str())
        );
    }

    // spec_hash: xtask's BLAKE3 of the staged bundle equals the target's (fs-blake3) value.
    let bundle = encode_bundle(&bundle_files(&staged.join("j-z-01-fixture")).expect("bundle"));
    let spec_hash = b3::hex(&b3::hash(&bundle));
    let mut checks: Vec<(String, bool, String)> = Vec::new();
    let mut expect =
        |what: &str, ok: bool, detail: String| checks.push((what.to_owned(), ok, detail));
    expect(
        "spec_hash",
        obj(&receipt, "spec_hash").as_str() == Some(spec_hash.as_str()),
        format!("{:?} vs {spec_hash}", obj(&receipt, "spec_hash")),
    );
    let stages = obj(&receipt, "stages").as_array().expect("stages");
    let want = [
        ("origin-class", "fchem-claim", "Evaluated", None, "green"),
        (
            "pack-role-check",
            "fchem-packs",
            "Refused",
            Some("FCHEM-DATA-ROLE-DESTINATION"),
            "green",
        ),
        ("verdict", "fchem-arena", "Absent", None, "neither"),
    ];
    expect(
        "stage count",
        stages.len() == want.len(),
        format!("{}", stages.len()),
    );
    let mut stage_lines = Vec::new();
    for (s, (name, owner, kind, code, colour)) in stages.iter().zip(want) {
        let outcome = obj(s, "outcome");
        let got_kind = obj(outcome, "kind").as_str().unwrap_or("");
        let got_code = outcome
            .as_object()
            .and_then(|o| o.get("code"))
            .and_then(JsonValue::as_str);
        let got_colour = obj(obj(s, "verdict"), "colour").as_str().unwrap_or("");
        let ok = obj(s, "name").as_str() == Some(name)
            && obj(s, "owner_crate").as_str() == Some(owner)
            && got_kind == kind
            && got_code == code
            && got_colour == colour;
        expect(
            &format!("stage {name}"),
            ok,
            format!(
                "{kind}/{code:?}/{colour} expected; observed {got_kind}/{got_code:?}/{got_colour}"
            ),
        );
        stage_lines.push((name, owner, kind, code, ok));
    }
    expect(
        "crates_exercised",
        strs(obj(&receipt, "crates_exercised")) == ["fchem-claim", "fchem-packs"],
        format!("{:?}", strs(obj(&receipt, "crates_exercised"))),
    );
    let linked = strs(obj(&receipt, "crates_linked"));
    expect(
        "crates_linked",
        linked
            == [
                "fchem-admit",
                "fchem-claim",
                "fchem-formulation",
                "fchem-packs",
                "fchem-runtime",
                "fchem-specimen",
            ],
        format!("{linked:?}"),
    );
    expect(
        "verdict",
        obj(obj(&receipt, "verdict"), "colour").as_str() == Some("green"),
        format!("{:?}", obj(&receipt, "verdict")),
    );
    expect(
        "coverage",
        strs(obj(obj(&receipt, "coverage"), "absent")) == ["verdict"],
        format!("{:?}", obj(&receipt, "coverage")),
    );
    expect(
        "properties",
        obj(obj(&receipt, "properties"), "origin_class").as_str() == Some("Computed"),
        format!("{:?}", obj(&receipt, "properties")),
    );

    // The runner's log: every line passes check-log's reader; one BD-064.06 line per stage.
    let mut runner_lines = 0;
    for (i, l) in log_text.lines().enumerate() {
        let bad: Vec<String> = validate_log_line(i + 1, l)
            .into_iter()
            .filter(|f| !(f.field == "git_rev" && l.contains("\"git_rev\":\"unrecorded\"")))
            .map(|f| f.rule)
            .collect();
        expect(
            &format!("log line {}", i + 1),
            bad.is_empty(),
            format!("{bad:?}"),
        );
        runner_lines += usize::from(
            l.contains("\"bead\":\"BD-064.06\"") && l.contains("\"journey\":\"J-Z-01\""),
        );
    }
    expect(
        "BD-064.06 stage lines",
        runner_lines == 3,
        format!("{runner_lines}"),
    );
    // The target's first and last journey lines (the spec-hash and receipt lines) are in the log: the first follows
    // libtest's `test … ... ` prefix on stdout and was once dropped there without any check failing.
    for stage in ["spec-hash", "receipt"] {
        let found = log_text.lines().any(|l| {
            l.contains(&format!("\"stage\":\"{stage}\"")) && l.contains("\"journey\":\"J-Z-01\"")
        });
        expect(&format!("{stage} line"), found, log_text.clone());
    }

    // The maintained tree is byte-identical.
    let (after, after_files) = digest_tree(&maintained);
    let index_after =
        b3::digest(&std::fs::read(maintained.join("INDEX.toml")).expect("INDEX.toml"));
    let changed: Vec<&String> = before_files
        .keys()
        .chain(after_files.keys())
        .filter(|k| before_files.get(*k) != after_files.get(*k))
        .collect();
    expect(
        "maintained data/journeys/",
        before == after && changed.is_empty(),
        format!("changed: {changed:?}"),
    );
    expect(
        "maintained INDEX.toml",
        index_before == index_after,
        format!("{index_before} -> {index_after}"),
    );

    let receipt_digest = b3::digest(receipt_text.as_bytes());
    let log_digest = b3::digest(log_text.as_bytes());
    let mut lines = vec![
        RunLine::check("BD-064.08", "e2e/maintained-tree", started)
            .input("data_journeys_before", before.clone())
            .input("data_journeys_after", after.clone())
            .input("index_before", index_before.clone())
            .input("index_after", index_after.clone())
            .outcome(if before == after && index_before == index_after {
                "PASS"
            } else {
                "FAIL"
            })
            .render()
            .expect("line"),
        RunLine::check("BD-064.08", "e2e/receipt", started)
            .input("receipt", receipt_digest.clone())
            .input("runner_log", log_digest.clone())
            .input("bundle", b3::digest(&bundle))
            .outcome(if checks.iter().all(|c| c.1) {
                "PASS"
            } else {
                "FAIL"
            })
            .extra(
                "receipt_path",
                jstr(&receipt_path.strip_prefix(&scratch).map_or_else(
                    |_| receipt_path.display().to_string(),
                    |p| p.display().to_string(),
                )),
            )
            .extra(
                "crates_exercised",
                "[\"fchem-claim\",\"fchem-packs\"]".into(),
            )
            .render()
            .expect("line"),
    ];
    for (name, owner, kind, code, ok) in stage_lines {
        let l = RunLine::check("BD-064.08", name, started)
            .journey("J-Z-01", owner)
            .outcome(kind)
            .refusal(code)
            .input("receipt", receipt_digest.clone())
            .extra("as_expected", ok.to_string())
            .render()
            .expect("journey line");
        lines.push(l);
    }
    emit(
        Path::new(env!("CARGO_TARGET_TMPDIR")),
        "bd064_08_e2e.jsonl",
        &lines,
    )
    .expect("log");
    let failed: Vec<String> = checks
        .iter()
        .filter(|c| !c.1)
        .map(|c| format!("{}: {}", c.0, c.2))
        .collect();
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
