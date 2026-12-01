//! BD-053.02: the NL-01 and NL-08 checks. A computed value is never an observation (NL-01: a rung output emitted as a
//! material-tsv-v1 scalar, or encoded as observation rows, is refused; a computed claim has zero observations and
//! run-record provenance), and a computed transient pack carries its `fchem.sidecar.v1` and is never offered as an
//! observation, holdout data or a positive endpoint (NL-08), a worker trace included.
//!
//! Green does NOT prove: the worker-side re-import guard (`fchem-wire`, §43; BD-081.16 runs a real worker trace through
//! this check); that `ClaimOrigin::Measured` cannot be minted outside the ingest capability (fchem-claim's type
//! boundary, BD-047); or anything about any value's truth.

mod support;

use fchem_claim::origin::OriginClass;
use fchem_packs::Rule;
use fchem_packs::emit::{SIDECAR_FILE, WIRE_VERSION, check_place, emit};
use fchem_packs::licence::LicenseTier;
use fchem_packs::lint::nl08::WorkerTrace;
use fchem_packs::lint::{Defect, RuleId, Subject, Use};
use fchem_packs::pack::computed::{
    ComputedClaim, ComputedPack, LEDGER_COMPUTED, check_place_computed, place_computed,
};
use fchem_packs::pack::{COMPOSITE_FILE, PackId, PackRole, sidecar_text};
use std::collections::BTreeMap;
use std::time::Instant;
use support::{
    CASES, Line, Rng, arm_line, b3, case_seed, computed, computed_with_observations, defects,
    emit as emit_log, emit_sequence, finding_lines, lint_all, master_seed, measured, request,
    scratch, simple_pack, with_composite, with_part,
};

fn computed_pack(id: &str, b: u8) -> ComputedPack {
    ComputedPack::new(
        PackId::parse(id).expect("id"),
        &computed(b),
        vec![[b ^ 0x55; 32]],
        "fixture consumer (BD-053.02)",
        vec![ComputedClaim {
            property: "density".to_owned(),
            value: "2650.5".to_owned(),
            unit: "kg/m3".to_owned(),
        }],
    )
    .expect("computed pack")
}

fn trace(b: u8) -> WorkerTrace {
    WorkerTrace {
        run: [b; 32],
        protocol: "fixture protocol".to_owned(),
        trace: [b ^ 0xaa; 32],
    }
}

/// A measured pack's files re-labelled as a rung output: `COMPOSITE` and sidecar both say `Computed` in `role`, the
/// compiled pack keeps its observation rows.
fn relabelled(role: PackRole) -> BTreeMap<String, Vec<u8>> {
    let honest = simple_pack(
        "fchem-material-relabelled",
        "2650",
        LicenseTier::OpenRedistributable,
    );
    let files = with_part(
        &honest.files,
        "sidecar",
        sidecar_text(
            OriginClass::Computed,
            role,
            WIRE_VERSION,
            "fs-matdb material card (J-A-01 stage 2)",
        )
        .as_bytes(),
    );
    with_composite(&files, |c| {
        c.origin = OriginClass::Computed;
        c.role = role;
    })
}

#[test]
fn nl01_unit_rung_output_emitted_as_material_tsv_scalar_is_refused() {
    let started = Instant::now();
    let mut lines = Vec::new();
    // §32.10's planted form through the emitter: refused before any byte is built.
    let id = "fchem-material-rung-scalar";
    let req = request(
        id,
        support::material(
            id,
            "rung output",
            "CC-BY-4.0",
            &[support::Scalar::new("density", "2650", "kg/m3")],
        ),
        computed(3),
        LicenseTier::OpenRedistributable,
    );
    let refusal = emit(&req).expect_err("a rung output as an observation scalar");
    assert_eq!(
        refusal.code(),
        Some("FCHEM-DATA-ROLE-DESTINATION"),
        "{refusal}"
    );
    lines.push(
        Line::check("BD-053.02", "lint/nl-01", started)
            .input("request", b3(format!("{req:?}").as_bytes()))
            .refused(&refusal)
            .extra(
                "arm",
                support::json_str("rung-output-as-material-tsv-scalar/emit"),
            )
            .render(),
    );
    // The same plant written past the emitter (COMPOSITE and sidecar say Computed, role observation): the lint finds
    // it on its own.
    let files = relabelled(PackRole::Observation);
    let report = lint_all(&Subject::from_files(&files, None));
    let found = defects(&report);
    assert!(found.contains(&Defect::ComputedAsObservation), "{found:?}");
    assert!(
        found.contains(&Defect::ComputedWithObservations),
        "{found:?}"
    );
    assert!(
        found.contains(&Defect::ComputedOfferedAsObservation),
        "{found:?}"
    );
    assert_eq!(
        report.for_rule(RuleId::Nl01).next().map(|f| f.code()),
        Some(Some("FCHEM-DATA-ROLE-DESTINATION"))
    );
    lines.push(arm_line(
        "BD-053.02",
        "lint/nl-01",
        &report,
        true,
        &files[COMPOSITE_FILE],
        started,
    ));
    lines.extend(finding_lines("BD-053.02", &report, started));
    emit_log("bd053_02_nl01_scalar.jsonl", &lines);
}

#[test]
fn nl01_unit_rung_output_encoded_as_observation_dataset_is_refused() {
    let started = Instant::now();
    // A calibrated-model role so the role check is not what refuses it: the observation rows are.
    let files = relabelled(PackRole::CalibratedModel);
    let subject = Subject::from_files(&files, None).with_run_record(Some([7; 32]));
    assert!(
        subject.claims.iter().any(|c| c.observations > 0),
        "the plant carries observation rows"
    );
    let report = lint_all(&subject);
    let nl01: Vec<Defect> = report.for_rule(RuleId::Nl01).map(|f| f.defect).collect();
    assert!(nl01.contains(&Defect::ComputedWithObservations), "{nl01:?}");
    assert!(
        !nl01.contains(&Defect::ComputedWithoutRun),
        "the run receipt is bound: {nl01:?}"
    );
    // One finding per claim that carries observation rows.
    let rows = report
        .for_rule(RuleId::Nl01)
        .filter(|f| f.defect == Defect::ComputedWithObservations)
        .count();
    assert_eq!(
        rows,
        subject.claims.iter().filter(|c| c.observations > 0).count()
    );
    let line = arm_line(
        "BD-053.02",
        "lint/nl-01",
        &report,
        true,
        &files[COMPOSITE_FILE],
        started,
    );
    emit_log("bd053_02_nl01_dataset.jsonl", &[line]);
}

#[test]
fn nl01_unit_computed_claim_without_run_record_and_undeclared_origin_are_refused() {
    let started = Instant::now();
    let mut lines = Vec::new();
    // A computed transient whose sidecar names no run receipt.
    let pack = computed_pack("fchem-computed-no-run", 5);
    let mut files = pack.files();
    let text = String::from_utf8(files[SIDECAR_FILE].clone()).expect("utf8");
    let stripped: String = text
        .lines()
        .map(|l| {
            if l.starts_with("input_selection\t") {
                "input_selection\t-"
            } else {
                l
            }
        })
        .map(|l| format!("{l}\n"))
        .collect();
    files.insert(SIDECAR_FILE.to_owned(), stripped.into_bytes());
    let report = lint_all(&Subject::from_files(&files, Some("fchem-computed-no-run")));
    let found = defects(&report);
    assert!(found.contains(&Defect::ComputedWithoutRun), "{found:?}");
    let f = report.for_rule(RuleId::Nl01).next().expect("NL-01 finding");
    assert_eq!(f.refusal.rule, Rule::RunProvenance);
    assert_eq!(
        f.code(),
        None,
        "the plan names no §29.6 code for the run-provenance arm"
    );
    lines.push(arm_line(
        "BD-053.02",
        "lint/nl-01",
        &report,
        true,
        &files[SIDECAR_FILE],
        started,
    ));
    // A corpus pack whose COMPOSITE declares no origin.
    let honest = simple_pack(
        "fchem-material-no-origin",
        "1",
        LicenseTier::OpenRedistributable,
    );
    let mut files = honest.files.clone();
    let composite = String::from_utf8(files[COMPOSITE_FILE].clone()).expect("utf8");
    let without: String = composite
        .lines()
        .filter(|l| !l.starts_with("origin\t"))
        .map(|l| format!("{l}\n"))
        .collect();
    files.insert(COMPOSITE_FILE.to_owned(), without.into_bytes());
    let report = lint_all(&Subject::from_files(&files, None));
    assert!(
        defects(&report).contains(&Defect::OriginUndeclared),
        "{report:?}"
    );
    lines.push(arm_line(
        "BD-053.02",
        "lint/nl-01",
        &report,
        true,
        &files[COMPOSITE_FILE],
        started,
    ));
    emit_log("bd053_02_nl01_run.jsonl", &lines);
}

#[test]
fn nl01_unit_measured_pack_with_ingest_capability_origin_passes() {
    let started = Instant::now();
    // `measured` mints its origin through the ingest capability's fixture door (fchem-claim BD-047).
    let pack = simple_pack(
        "fchem-material-honest",
        "2650",
        LicenseTier::OpenRedistributable,
    );
    let subject = Subject::from_files(&pack.files, None);
    assert_eq!(subject.origin, Some(OriginClass::Measured));
    assert!(subject.claims.iter().all(|c| c.observations > 0));
    let report = lint_all(&subject.with_target("ws/data/chemdb".into()));
    let line = arm_line(
        "BD-053.02",
        "lint/nl-01",
        &report,
        false,
        &pack.files[COMPOSITE_FILE],
        started,
    );
    emit_log("bd053_02_nl01_honest.jsonl", &[line]);
}

#[test]
fn nl08_unit_computed_transient_without_sidecar_is_refused() {
    let started = Instant::now();
    let pack = computed_pack("fchem-computed-no-sidecar", 6);
    let mut files = pack.files();
    files.remove(SIDECAR_FILE);
    let report = lint_all(
        &Subject::from_files(&files, Some("fchem-computed-no-sidecar"))
            .with_target(LEDGER_COMPUTED.into()),
    );
    assert_eq!(
        report
            .for_rule(RuleId::Nl08)
            .map(|f| f.defect)
            .collect::<Vec<_>>(),
        vec![Defect::SidecarMissing]
    );
    let f = report.for_rule(RuleId::Nl08).next().expect("finding");
    assert_eq!((f.refusal.rule, f.code()), (Rule::Sidecar, None));
    // A corpus pack whose sidecar disagrees with its COMPOSITE (sidecar says Computed).
    let honest = simple_pack(
        "fchem-material-sidecar",
        "1",
        LicenseTier::OpenRedistributable,
    );
    let lying = with_part(
        &honest.files,
        "sidecar",
        sidecar_text(
            OriginClass::Computed,
            PackRole::Observation,
            WIRE_VERSION,
            "x",
        )
        .as_bytes(),
    );
    let disagree = lint_all(&Subject::from_files(&lying, None));
    assert!(
        defects(&disagree).contains(&Defect::SidecarDisagrees),
        "{disagree:?}"
    );
    let lines = vec![
        arm_line(
            "BD-053.02",
            "lint/nl-08",
            &report,
            true,
            &files["claims.tsv"],
            started,
        ),
        arm_line(
            "BD-053.02",
            "lint/nl-08",
            &disagree,
            true,
            &lying[COMPOSITE_FILE],
            started,
        ),
    ];
    emit_log("bd053_02_nl08_sidecar.jsonl", &lines);
}

#[test]
fn nl08_unit_worker_trace_reimported_as_holdout_row_is_refused() {
    let started = Instant::now();
    let report =
        lint_all(&Subject::worker_trace("fchem-holdout-set", &trace(8)).with_use(Use::Holdout));
    assert_eq!(defects(&report), vec![Defect::ComputedOfferedAsHoldout]);
    assert_eq!(report.findings[0].refusal.rule, Rule::ComputedUse);
    let line = arm_line(
        "BD-053.02",
        "lint/nl-08",
        &report,
        true,
        &trace(8).trace,
        started,
    );
    emit_log("bd053_02_nl08_holdout.jsonl", &[line]);
}

/// §7.4's three uses, for a sidecar-carrying computed pack and a worker trace: each use is its own finding.
#[test]
fn nl08_unit_three_uses_refused_for_a_computed_pack_and_a_worker_trace() {
    let started = Instant::now();
    let pack = computed_pack("fchem-computed-uses", 9);
    let files = pack.files();
    let mut lines = Vec::new();
    for (offered, defect) in [
        (Use::Observation, Defect::ComputedOfferedAsObservation),
        (Use::Holdout, Defect::ComputedOfferedAsHoldout),
        (
            Use::PositiveEndpoint,
            Defect::ComputedOfferedAsPositiveEndpoint,
        ),
    ] {
        let as_pack = lint_all(
            &Subject::from_files(&files, Some("fchem-computed-uses"))
                .with_target(LEDGER_COMPUTED.into())
                .with_use(offered),
        );
        assert_eq!(
            defects(&as_pack),
            vec![defect],
            "computed pack as {}",
            offered.as_str()
        );
        let as_trace =
            lint_all(&Subject::worker_trace("fchem-holdout-reimport", &trace(9)).with_use(offered));
        assert_eq!(
            defects(&as_trace),
            vec![defect],
            "worker trace as {}",
            offered.as_str()
        );
        lines.push(arm_line(
            "BD-053.02",
            "lint/nl-08",
            &as_pack,
            true,
            &files["claims.tsv"],
            started,
        ));
        lines.push(arm_line(
            "BD-053.02",
            "lint/nl-08",
            &as_trace,
            true,
            &trace(9).trace,
            started,
        ));
    }
    emit_log("bd053_02_nl08_uses.jsonl", &lines);
}

#[test]
fn nl08_unit_computed_transient_with_sidecar_under_ledger_computed_passes() {
    let started = Instant::now();
    let ws = scratch("nl08-ledger");
    let pack = computed_pack("fchem-computed-honest", 10);
    let dir =
        place_computed(&pack, &ws.join(LEDGER_COMPUTED)).expect("honest computed pack places");
    let subject = Subject::from_dir(&dir)
        .expect("read")
        .with_target(ws.join(LEDGER_COMPUTED));
    assert_eq!(subject.run_record, Some(pack.run()));
    assert!(
        subject.claims.iter().all(|c| c.observations == 0),
        "zero observations"
    );
    let report = lint_all(&subject);
    let mut lines = vec![arm_line(
        "BD-053.02",
        "lint/nl-08",
        &report,
        false,
        &pack.files()[SIDECAR_FILE],
        started,
    )];
    // The same pack offered to a corpus partition or the FrankenSim tree is refused before anything is written.
    for target in ["data/chemdb", "frankensim/data/matdb", "data/chemdb/models"] {
        let refusal = check_place_computed(&pack, &ws.join(target)).expect_err(target);
        assert_eq!(refusal.rule, Rule::ComputedUse, "{target}: {refusal}");
        lines.push(
            Line::check("BD-053.02", "lint/nl-08", started)
                .input("pack", b3(&pack.files()[SIDECAR_FILE]))
                .refused(&refusal)
                .extra("target", support::json_str(target))
                .render(),
        );
    }
    // A measured pack is no computed transient.
    assert_eq!(
        ComputedPack::new(
            PackId::parse("fchem-computed-measured").expect("id"),
            &measured(1),
            Vec::new(),
            "c",
            vec![ComputedClaim {
                property: "p".into(),
                value: "1".into(),
                unit: "K".into()
            }],
        )
        .expect_err("measured origin")
        .code(),
        Some("FCHEM-DATA-ROLE-DESTINATION")
    );
    // Placement of an honest measured pack in data/chemdb also passes the lint at its target.
    let honest = simple_pack(
        "fchem-material-placed",
        "3",
        LicenseTier::OpenRedistributable,
    );
    check_place(&honest, &ws.join("data/chemdb")).expect("honest pack passes at its target");
    emit_log("bd053_02_nl08_honest.jsonl", &lines);
}

/// Property (NL-01): over seeded emit sequences of computed, calibrated and measured claims with random pack kinds,
/// roles, tiers, chains, uses and destinations, no computed claim is ever accepted with an observation or outside
/// `ledger/computed`.
#[test]
fn nl01_property_a_computed_claim_never_acquires_observations() {
    let started = Instant::now();
    let master = master_seed(0x5eed_0053_0002);
    let (mut accepted, mut refused, mut computed_accepted) = (0usize, 0usize, 0usize);
    for case in 0..CASES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let (ok, no) = emit_sequence(&mut rng, case, 8);
        if let Some(bad) = computed_with_observations(&ok) {
            panic!(
                "seed {seed}: accepted emit {} attached an observation: {}",
                bad.step, bad.offer
            );
        }
        computed_accepted += ok
            .iter()
            .filter(|a| a.origin == OriginClass::Computed)
            .count();
        accepted += ok.len();
        refused += no;
    }
    assert!(
        accepted > 0 && refused > 0 && computed_accepted > 0,
        "{accepted} {refused} {computed_accepted}"
    );
    let line = Line::check("BD-053.02", "lint/nl-01", started)
        .seed(master)
        .extra("cases", CASES.to_string())
        .extra("accepted", accepted.to_string())
        .extra("refused", refused.to_string())
        .extra("computed_accepted", computed_accepted.to_string())
        .render();
    emit_log("bd053_02_property.jsonl", &[line]);
}
