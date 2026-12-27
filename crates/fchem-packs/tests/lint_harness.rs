//! BD-053.01: the `fchem-packs lint` harness. One check per no-laundering rule G-DATA-01 names (NL-01, NL-02, NL-03,
//! NL-04, NL-05, NL-08), keyed by rule id; an unknown rule id is refused; any finding blocks the pack on every build
//! path (`emit`, `place`, the seal write, `fchem-pack lint`) and a clean run exits zero; check order never changes the
//! finding set.
//!
//! Green does NOT prove: that each rule's planted fixtures are caught (BD-053.02–.04 and the G-DATA-01/02 gates do
//! that); that the lint runs on every merge in CI (no CI exists yet); or anything about a value's truth.

mod support;

use fchem_claim::origin::OriginClass;
use fchem_packs::Rule;
use fchem_packs::emit::{check_place, emit, place};
use fchem_packs::licence::LicenseTier;
use fchem_packs::lint::nl05::{RootKind, StepKind};
use fchem_packs::lint::{Defect, Part, Registry, RuleId, Subject, Use, standard_checks};
use fchem_packs::pack::{COMPOSITE_FILE, PackRole};
use fchem_packs::seal::{Partition, SealedCorpus};
use std::path::PathBuf;
use std::time::Instant;
use support::{
    CASES, Line, Rng, b3, case_seed, chain, emit as emit_log, fchem_pack, finding_lines, json_str,
    master_seed, material, measured, plant_dir, provenance_ext, request, scratch, simple_pack,
    with_part,
};

#[test]
fn lint_unit_registry_holds_exactly_the_six_nl_checks_and_refuses_unknown_ids() {
    let started = Instant::now();
    let registry = Registry::standard();
    assert_eq!(registry.rules(), RuleId::ALL.to_vec());
    for (rule, text) in RuleId::ALL
        .iter()
        .zip(["NL-01", "NL-02", "NL-03", "NL-04", "NL-05", "NL-08"])
    {
        assert_eq!(rule.as_str(), text);
        assert_eq!(RuleId::parse(text).expect(text), *rule);
        assert_eq!(rule.stage(), format!("lint/{}", text.to_lowercase()));
    }
    let mut lines = Vec::new();
    for unknown in [
        "NL-06",
        "NL-07",
        "NL-70",
        "NL-1",
        "nl-01",
        "NL-01 ",
        "G-DATA-01",
        "",
    ] {
        let refusal = RuleId::parse(unknown).expect_err(unknown);
        assert_eq!(refusal.rule, Rule::LintRule, "{unknown:?}");
        assert_eq!(refusal.code(), None, "no §29.6 code is invented");
        let refusal = Registry::standard().select(&[unknown]).expect_err(unknown);
        assert_eq!(refusal.rule, Rule::LintRule);
        lines.push(
            Line::check("BD-053.01", "lint/registry/unknown-rule", started)
                .input("rule_id", b3(unknown.as_bytes()))
                .refused(&refusal)
                .render(),
        );
    }
    // One check per rule: a second NL-01 is refused.
    let mut checks = standard_checks(None);
    checks.extend(standard_checks(None).into_iter().take(1));
    assert_eq!(
        Registry::from_checks(checks).expect_err("duplicate").rule,
        Rule::LintRule
    );
    // Selection keeps exactly the named rules.
    let some = Registry::standard()
        .select(&["NL-05", "NL-02"])
        .expect("select");
    assert_eq!(some.rules(), vec![RuleId::Nl02, RuleId::Nl05]);
    lines.push(
        Line::check("BD-053.01", "lint/registry/six", started)
            .input("rules", b3(format!("{:?}", registry.rules()).as_bytes()))
            .render(),
    );
    emit_log("bd053_01_registry.jsonl", &lines);
}

#[test]
fn lint_unit_a_finding_blocks_emit_place_seal_and_the_cli_and_a_clean_run_exits_zero() {
    let started = Instant::now();
    let ws = scratch("lint-cli");
    let chemdb = ws.join("data/chemdb");
    let root = ws.to_str().expect("utf-8");
    let mut lines = Vec::new();

    // Passing run: an honest pack places, seals and lints clean; the binary exits zero.
    let honest = simple_pack(
        "fchem-lint-honest",
        "1000",
        LicenseTier::OpenRedistributable,
    );
    place(&honest, &chemdb).expect("honest pack places");
    let (code, out, err) = fchem_pack(&["lint", "--root", root]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(out.contains("pass\tfchem-lint-honest\n"), "{out}");
    assert!(out.contains("lint\tpacks=1\tfindings=0\n"), "{out}");
    let (code, out, err) = fchem_pack(&["seal", "--root", root, "--write"]);
    assert_eq!(code, Some(0), "{out}{err}");
    lines.push(
        Line::check("BD-053.01", "lint/run/honest", started)
            .input("pack", b3(&honest.files[COMPOSITE_FILE]))
            .extra("exit", "0".to_owned())
            .render(),
    );

    // Failing run, in a second workspace holding an honest pack and a planted one: a run-rooted chain. The library
    // build refuses it (emit), placement refuses it, and a pack planted on disk with a consistent COMPOSITE (so the
    // seal scan accepts it) blocks the seal write and the CLI.
    let ws = scratch("lint-cli-planted");
    let chemdb = ws.join("data/chemdb");
    let root = ws.to_str().expect("utf-8");
    place(&honest, &chemdb).expect("honest pack places");
    let id = "fchem-lint-planted";
    let mut req = request(
        id,
        material(
            id,
            "planted",
            "CC-BY-4.0",
            &[support::Scalar::new("density", "2", "kg/m3")],
        ),
        measured(4),
        LicenseTier::OpenRedistributable,
    );
    req.extensions = vec![provenance_ext(vec![chain(
        Some(RootKind::RunReceipt),
        4,
        &[],
    )])];
    let refusal = emit(&req).expect_err("emit lints the built pack");
    assert_eq!(
        refusal.code(),
        Some("FCHEM-DATA-ROLE-DESTINATION"),
        "{refusal}"
    );
    let honest_twin = {
        let mut r = req.clone();
        r.extensions = vec![support::lab_provenance()];
        emit(&r).expect("honest twin emits")
    };
    let run_rooted = provenance_ext(vec![chain(Some(RootKind::RunReceipt), 4, &[])]);
    let planted_files = with_part(&honest_twin.files, "provenance_ext", &run_rooted.bytes);
    let planted = fchem_packs::emit::EmittedPack {
        files: planted_files.clone(),
        ..honest_twin.clone()
    };
    let refusal = check_place(&planted, &chemdb).expect_err("place lints the pack at its target");
    assert_eq!(refusal.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
    plant_dir(&chemdb.join(id), &planted_files);
    let corpus =
        SealedCorpus::scan(&chemdb, Partition::Root).expect("the planted pack is consistent");
    let blocked = corpus
        .write_seal_file()
        .expect_err("the seal write lints every pack");
    assert_eq!(blocked.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
    assert!(!chemdb.join("SEAL").exists(), "a blocked seal wrote SEAL");
    let (code, out, err) = fchem_pack(&["seal", "--root", root, "--write"]);
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(
        out.contains(&format!(
            "finding\tNL-05\t{id}\trun-rooted\tFCHEM-DATA-ROLE-DESTINATION\t"
        )),
        "{out}"
    );
    let (code, out, err) = fchem_pack(&["lint", "--root", root]);
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(out.contains("pass\tfchem-lint-honest\n"), "{out}");
    assert!(out.contains("lint\tpacks=2\tfindings=1\n"), "{out}");
    // Selection: without NL-05 the planted pack is clean; an unknown rule id is refused.
    let (code, out, err) = fchem_pack(&[
        "lint",
        "--root",
        root,
        "--rules",
        "NL-01,NL-02,NL-03,NL-04,NL-08",
    ]);
    assert_eq!(code, Some(0), "{out}{err}");
    let (code, out, err) = fchem_pack(&["lint", "--root", root, "--rules", "NL-99"]);
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(err.contains("BD-053.01 lint rule"), "{err}");
    // A named pack directory lints alone.
    let planted_dir = chemdb.join(id);
    let (code, out, _) = fchem_pack(&["lint", planted_dir.to_str().expect("utf-8")]);
    assert_eq!(code, Some(1), "{out}");
    let report = Registry::standard().run(
        &Subject::from_dir(&planted_dir)
            .expect("read")
            .with_target(chemdb.clone()),
    );
    assert!(report.blocked());
    lines.extend(finding_lines("BD-053.01", &report, started));
    lines.push(
        Line::check("BD-053.01", "lint/run/planted", started)
            .input("pack", b3(&planted_files[COMPOSITE_FILE]))
            .refused(&blocked)
            .extra("exit", "1".to_owned())
            .render(),
    );
    emit_log("bd053_01_runs.jsonl", &lines);
}

/// Argument handling fails closed: an unknown option (`--root=<ws>`, a misspelt `--wirte`) and a positional argument
/// to a command that takes none are usage errors (exit 2), never a run over the current directory that passes the lint
/// or verifies an empty corpus.
#[test]
fn lint_unit_cli_unknown_options_and_stray_arguments_are_usage_errors() {
    let started = Instant::now();
    let ws = scratch("lint-cli-usage");
    let chemdb = ws.join("data/chemdb");
    let root = ws.to_str().expect("utf-8");
    // A workspace with a finding (a run-rooted pack planted past emit) and no SEAL: a run that ignored the root
    // and read the test's own directory would see an empty corpus and pass.
    let id = "fchem-lint-usage";
    let honest = emit(&request(
        id,
        material(
            id,
            "usage",
            "CC-BY-4.0",
            &[support::Scalar::new("density", "3", "kg/m3")],
        ),
        measured(5),
        LicenseTier::OpenRedistributable,
    ))
    .expect("honest twin emits");
    let run_rooted = provenance_ext(vec![chain(Some(RootKind::RunReceipt), 5, &[])]);
    plant_dir(
        &chemdb.join(id),
        &with_part(&honest.files, "provenance_ext", &run_rooted.bytes),
    );
    let (code, out, err) = fchem_pack(&["lint", "--root", root]);
    assert_eq!(code, Some(1), "the planted finding is visible: {out}{err}");
    let root_eq = format!("--root={root}");
    let mut lines = Vec::new();
    for args in [
        vec!["lint", root_eq.as_str()],
        vec!["lint", "--rule", "NL-05", "--root", root],
        vec!["seal", root],
        vec!["seal", "--root", root, "--wirte"],
        vec!["parity", root],
        vec!["lint", "--rules"],
    ] {
        let (code, out, err) = fchem_pack(&args);
        assert_eq!(code, Some(2), "{args:?}: {out}{err}");
        assert!(err.contains("usage: fchem-pack"), "{args:?}: {err}");
        lines.push(
            Line::check("BD-053.01", "lint/cli/usage", started)
                .input("args", b3(args.join(" ").as_bytes()))
                .extra("exit", "2".to_owned())
                .render(),
        );
    }
    emit_log("bd053_01_cli_usage.jsonl", &lines);
}

/// `fchem-pack lint --root <ws>` refuses an entry of a partition it cannot stat (a dangling symlink in `data/chemdb`)
/// instead of skipping it: skipped, whatever it named was never linted, and the empty partition passed with exit 0.
#[cfg(unix)]
#[test]
fn lint_unit_cli_refuses_an_unreadable_partition_entry() {
    let started = Instant::now();
    let ws = scratch("lint-cli-dangling");
    let chemdb = ws.join("data/chemdb");
    std::fs::create_dir_all(&chemdb).expect("create data/chemdb");
    std::os::unix::fs::symlink(
        ws.join("absent-pack"),
        chemdb.join("fchem-material-dangling"),
    )
    .expect("symlink");
    let root = ws.to_str().expect("utf-8");
    let (code, out, err) = fchem_pack(&["lint", "--root", root]);
    assert_eq!(code, Some(1), "a refusal, not a pass: {out}{err}");
    assert!(err.contains("fchem-material-dangling"), "{err}");
    assert!(
        !out.contains("lint\tpacks="),
        "no summary over a partition it could not read: {out}"
    );
    let line = Line::check("BD-053.01", "lint/cli/unreadable-entry", started)
        .input("entry", b3(b"data/chemdb/fchem-material-dangling"))
        .extra("exit", "1".to_owned())
        .render();
    emit_log("bd053_01_cli_unreadable_entry.jsonl", &[line]);
}

/// A partition or a licence map is absent only when nothing is there, and a workspace root must be a directory. A
/// `--root` with nothing there (a typo), or a dangling symlink at `data/chemdb` (a corpus on an unmounted volume) or at
/// `data/chemreg/licence-map.toml`, refuses with exit 1: read as absent, `lint --root` passed zero packs, `seal`
/// reported "0 packs, SEAL agrees", `seal --write` "empty, no SEAL written", and NL-04 ran without the map, so a
/// T-FACTS pack under the map's T-OPEN row passed. Honest controls: the committed map, copied in, is read (that T-FACTS
/// pack is a `tier-disagrees-with-map` finding and its T-OPEN twin passes), and a workspace with no `data/chemreg` at
/// all still lints without a map.
#[cfg(unix)]
#[test]
fn lint_unit_cli_refuses_a_missing_root_or_a_dangling_partition_or_licence_map() {
    let started = Instant::now();
    let mut lines = Vec::new();
    let log = |stage: &str, input: &[u8], exit: Option<i32>| {
        Line::check("BD-053.01", stage, started)
            .input("case", b3(input))
            .extra("exit", exit.map_or("null".to_owned(), |c| c.to_string()))
            .render()
    };
    // Every arm that reads a missing root or a dangling path as absent is collected, so one run shows them all.
    let mut fail_open: Vec<String> = Vec::new();
    let parted = scratch("lint-cli-dangling-partition");
    std::fs::create_dir_all(parted.join("data")).expect("create data");
    std::os::unix::fs::symlink(parted.join("absent-volume"), parted.join("data/chemdb"))
        .expect("symlink");
    let root = parted.to_str().expect("utf-8");
    if let Ok(corpus) = SealedCorpus::scan(&parted.join("data/chemdb"), Partition::Root) {
        fail_open.push(format!(
            "scan: a dangling partition scanned as a corpus of {} packs",
            corpus.packs.len()
        ));
    }
    for args in [
        vec!["lint", "--root", root],
        vec!["seal", "--root", root],
        vec!["seal", "--root", root, "--write"],
    ] {
        let (code, out, err) = fchem_pack(&args);
        let refused = code == Some(1)
            && err.contains("data/chemdb")
            && !out.contains("lint\tpacks=")
            && !out.contains("SEAL agrees")
            && !out.contains("empty");
        if !refused {
            fail_open.push(format!(
                "{args:?}: exit {code:?}, stdout {out:?}, stderr {err:?}"
            ));
        }
        lines.push(log(
            "lint/cli/dangling-partition",
            args.join(" ").as_bytes(),
            code,
        ));
    }
    // A --root with nothing there lints and seals nothing; it refuses instead of passing.
    let missing = parted.join("no-such-workspace");
    let missing = missing.to_str().expect("utf-8");
    for args in [
        vec!["lint", "--root", missing],
        vec!["seal", "--root", missing],
        vec!["seal", "--root", missing, "--write"],
    ] {
        let (code, out, err) = fchem_pack(&args);
        if code != Some(1) || !err.contains("no-such-workspace") || !out.is_empty() {
            fail_open.push(format!(
                "{args:?}: exit {code:?}, stdout {out:?}, stderr {err:?}"
            ));
        }
        lines.push(log(
            "lint/cli/missing-root",
            args.join(" ").as_bytes(),
            code,
        ));
    }
    let facts_id = "fchem-material-map-facts";
    let open_id = "fchem-material-map-open";
    let facts = support::simple_pack(facts_id, "7", LicenseTier::AttributedFactsBounded);
    let open = support::simple_pack(open_id, "7", LicenseTier::OpenRedistributable);
    let workspace = |name: &str, map: Option<&str>| {
        let ws = scratch(name);
        plant_dir(&ws.join("data/chemdb").join(facts_id), &facts.files);
        plant_dir(&ws.join("data/chemdb").join(open_id), &open.files);
        if let Some(map) = map {
            std::fs::create_dir_all(ws.join("data/chemreg")).expect("create data/chemreg");
            let to = ws.join("data/chemreg/licence-map.toml");
            if map == "dangling" {
                std::os::unix::fs::symlink(ws.join("absent-map.toml"), &to).expect("symlink");
            } else {
                std::fs::copy(support::workspace().join(map), &to).expect("copy the map");
            }
        }
        ws
    };
    let dangling = workspace("lint-cli-dangling-map", Some("dangling"));
    let (code, out, err) = fchem_pack(&["lint", "--root", dangling.to_str().expect("utf-8")]);
    if code != Some(1) || !err.contains("licence map") || out.contains("pass\t") {
        fail_open.push(format!(
            "lint over a dangling licence map (NL-04 ran without it): exit {code:?}, stdout {out:?}, stderr {err:?}"
        ));
    }
    lines.push(log("lint/cli/dangling-licence-map", b"dangling", code));
    assert!(fail_open.is_empty(), "{}", fail_open.join("\n"));
    // Honest controls.
    let mapped = workspace("lint-cli-mapped", Some("data/chemreg/licence-map.toml"));
    let (code, out, err) = fchem_pack(&["lint", "--root", mapped.to_str().expect("utf-8")]);
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(
        out.contains(&format!(
            "finding\tNL-04\t{facts_id}\ttier-disagrees-with-map\tuncatalogued\t"
        )),
        "{out}"
    );
    assert!(out.contains(&format!("pass\t{open_id}\n")), "{out}");
    assert!(out.contains("lint\tpacks=2\tfindings=1\n"), "{out}");
    lines.push(log("lint/cli/licence-map", b"committed", code));
    let unmapped = workspace("lint-cli-no-map", None);
    let (code, out, err) = fchem_pack(&["lint", "--root", unmapped.to_str().expect("utf-8")]);
    assert_eq!(code, Some(0), "no map, no comparison: {out}{err}");
    lines.push(log("lint/cli/no-licence-map", b"absent", code));
    emit_log("bd053_01_cli_dangling.jsonl", &lines);
}

/// A seeded variation of a subject: each field flips with some chance, so cases with and without findings occur.
fn vary(rng: &mut Rng, base: &Subject) -> Subject {
    let mut s = base.clone();
    if rng.chance(20) {
        s.origin = [
            None,
            Some(OriginClass::Computed),
            Some(OriginClass::Calibrated),
        ][rng.index(3)];
    }
    if rng.chance(15) {
        s.role = Some(
            [
                PackRole::Observation,
                PackRole::Reference,
                PackRole::CalibratedModel,
            ][rng.index(3)],
        );
    }
    if rng.chance(15) {
        s.pack_id = ["seed-v1-x", "fchem-ok-slug", "fchem-Bad-x", ""][rng.index(4)].to_owned();
    }
    if rng.chance(15) {
        s.target = Some(PathBuf::from(
            [
                "data/chemdb",
                "frankensim/data/matdb",
                "x/data/matdb",
                "ledger/computed",
            ][rng.index(4)],
        ));
    }
    if rng.chance(15)
        && let Some(r) = &mut s.rights
    {
        r.licence =
            ["CC-BY-4.0", "CC-BY-NC-4.0", "NIST SRD 69", "PoLyInfo terms"][rng.index(4)].to_owned();
    }
    if rng.chance(10) {
        s.rights = None;
    }
    if rng.chance(20) {
        let root = [
            None,
            Some(RootKind::LabAcquisition),
            Some(RootKind::ShadowWorld),
        ][rng.index(3)];
        let steps: &[StepKind] = [
            &[][..],
            &[StepKind::LatentStateInference][..],
            &[StepKind::FitReceipt][..],
        ][rng.index(3)];
        s.provenance = Part::Present(fchem_packs::lint::nl05::ProvenanceExt {
            chains: vec![chain(root, 9, steps)],
        });
    }
    if rng.chance(10) {
        s.provenance = Part::Absent;
    }
    if rng.chance(10) {
        s.sidecar = Part::Absent;
    }
    if rng.chance(15) {
        s.uses.insert(Use::ALL[rng.index(3)]);
    }
    s
}

/// Property: for seeded subjects (fixture packs with and without findings, varied field by field), every seeded
/// permutation of the registered checks yields the same finding set as the canonical order.
#[test]
fn lint_property_check_order_does_not_change_the_finding_set() {
    let started = Instant::now();
    let master = master_seed(0x5eed_0053_0001);
    let measured_pack = simple_pack("fchem-order-m", "1", LicenseTier::OpenRedistributable);
    let bases = [
        Subject::from_files(&measured_pack.files, None),
        Subject::from_files(&measured_pack.files, None).with_target(PathBuf::from("data/chemdb")),
    ];
    let canonical = Registry::standard();
    let (mut with, mut without) = (0u64, 0u64);
    for case in 0..CASES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let base = &bases[rng.index(bases.len())];
        let subject = vary(&mut rng, base);
        let mut order: Vec<usize> = (0..6).collect();
        rng.shuffle(&mut order);
        let mut checks: Vec<_> = standard_checks(None).into_iter().map(Some).collect();
        let permuted = Registry::from_checks(
            order
                .iter()
                .map(|&i| checks[i].take().expect("each once"))
                .collect(),
        )
        .expect("six distinct rules");
        let a = canonical.run(&subject);
        let b = permuted.run(&subject);
        assert_eq!(
            a.findings, b.findings,
            "seed {seed}: order {order:?} changed the finding set"
        );
        if a.blocked() {
            with += 1;
        } else {
            without += 1;
        }
    }
    assert!(
        with > 0 && without > 0,
        "cases with findings {with}, without {without}"
    );
    let line = Line::check("BD-053.01", "lint/property/order", started)
        .seed(master)
        .extra("cases", CASES.to_string())
        .extra("with_findings", with.to_string())
        .extra("without_findings", without.to_string())
        .render();
    emit_log("bd053_01_property.jsonl", &[line]);
}

/// Every defect class the harness can report has a distinct stable name (the JSON `defect` field).
#[test]
fn lint_unit_defect_names_are_distinct() {
    let all = [
        Defect::ComputedAsObservation,
        Defect::InferencePlacement,
        Defect::OriginUndeclared,
        Defect::ComputedWithObservations,
        Defect::ComputedWithoutRun,
        Defect::PackId,
        Defect::FrankensimTarget,
        Defect::NoTier,
        Defect::HardReject,
        Defect::RestrictedLicence,
        Defect::TierDisagreesWithMap,
        Defect::Rootless,
        Defect::RunRooted,
        Defect::VirtualRooted,
        Defect::ShadowRooted,
        Defect::ForwardPredictionStep,
        Defect::LatentStateStep,
        Defect::MissingInference,
        Defect::SidecarMissing,
        Defect::SidecarMalformed,
        Defect::SidecarDisagrees,
        Defect::ComputedOfferedAsObservation,
        Defect::ComputedOfferedAsHoldout,
        Defect::ComputedOfferedAsPositiveEndpoint,
        Defect::ComputedOutsideLedger,
        Defect::ClaimsUnreadable,
    ];
    let names: std::collections::BTreeSet<&str> = all.iter().map(|d| d.as_str()).collect();
    assert_eq!(names.len(), all.len());
    assert!(
        names.iter().all(|n| json_str(n) == format!("\"{n}\"")),
        "names are plain JSON strings"
    );
}

/// The lint runs over packs BD-052's slice reads, not only those it emits: each OPEN-DATA-10 seed Tg pack
/// (parity-unverified, read from the pinned FrankenSim checkout) is linted from its pinned files, and offering one as
/// an fchem chemdb pack is blocked (no `fchem-` id, no origin, no tier, no chain, no sidecar).
#[test]
fn lint_unit_runs_over_read_parity_unverified_seed_packs() {
    let started = Instant::now();
    let home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cargo")));
    let fs = fchem_packs::import::locate_frankensim(
        &support::workspace(),
        std::env::var_os("FCHEM_FRANKENSIM_ROOT").map(PathBuf::from),
        home,
    )
    .expect("pinned FrankenSim checkout");
    let mut lines = Vec::new();
    for (id, ..) in fchem_packs::import::SEED_TG_PACKS {
        let (pack, tsv) = fchem_packs::import::read_seed_files(&fs, id).expect(id);
        let report = Registry::standard().run(&Subject::from_files(&tsv.files, Some(id)));
        let rules: std::collections::BTreeSet<RuleId> =
            report.findings.iter().map(|f| f.rule).collect();
        for rule in [
            RuleId::Nl01,
            RuleId::Nl02,
            RuleId::Nl04,
            RuleId::Nl05,
            RuleId::Nl08,
        ] {
            assert!(
                rules.contains(&rule),
                "{id}: {} silent: {:#?}",
                rule.as_str(),
                report.findings
            );
        }
        assert_eq!(report.pack, pack.pack_id);
        lines.extend(finding_lines("BD-053.01", &report, started));
    }
    emit_log("bd053_01_seed_packs.jsonl", &lines);
}
