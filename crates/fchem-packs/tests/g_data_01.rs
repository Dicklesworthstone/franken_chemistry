//! BD-053.06: G-DATA-01 both ways. Every NL-01…NL-05 and NL-08 planted fixture is blocked by the rule it plants
//! against with the defect it plants (a finding of that rule and defect class, through the standard registry on every
//! pack build path; another arm of the same rule catching it does not count), every honest pack passes, and the NL-01
//! sequence property holds over 1,000 seeded emit sequences.
//!
//! Green does NOT prove: that the lint runs on every merge (no CI exists yet; `cargo test` is the M0 merge check);
//! G-DATA-06 or `check-corpus-licenses` (BD-054); the M1 G-DATA-02 arms (BD-557); or that any honest pack's values are
//! true.

mod support;

use fchem_claim::origin::OriginClass;
use fchem_packs::emit::{SIDECAR_FILE, WIRE_VERSION, check_place, emit, place};
use fchem_packs::licence::LicenseTier;
use fchem_packs::lint::nl05::{RootKind, StepKind};
use fchem_packs::lint::nl08::WorkerTrace;
use fchem_packs::lint::{Defect, LintReport, PROVENANCE_EXT_FILE, Registry, RuleId, Subject, Use};
use fchem_packs::pack::computed::{ComputedClaim, ComputedPack, LEDGER_COMPUTED, place_computed};
use fchem_packs::pack::{COMPOSITE_FILE, PackId, PackRole, sidecar_text};
use fchem_packs::seal::{Partition, SealedCorpus};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Instant;
use support::{
    Line, Rng, b3, calibrated, case_seed, chain, computed, computed_with_observations,
    emit as emit_log, emit_sequence, json_str, lint_all, master_seed, material, measured,
    provenance_ext, request, scratch, simple_pack, with_composite, with_part,
};

/// The sequence count for the NL-01 property at gate scale (BD-053.06 default: at least 1,000).
const SEQUENCES: u64 = 1_000;

struct Arm {
    rule: RuleId,
    defect: Defect,
    name: &'static str,
    input: Vec<u8>,
    report: LintReport,
}

fn planted(
    rule: RuleId,
    defect: Defect,
    name: &'static str,
    input: &[u8],
    subject: &Subject,
) -> Arm {
    Arm {
        rule,
        defect,
        name,
        input: input.to_vec(),
        report: lint_all(subject),
    }
}

fn computed_pack(id: &str) -> ComputedPack {
    ComputedPack::new(
        PackId::parse(id).expect("id"),
        &computed(21),
        vec![[0x21; 32]],
        "G-DATA-01 fixture consumer",
        vec![ComputedClaim {
            property: "density".into(),
            value: "998.2".into(),
            unit: "kg/m3".into(),
        }],
    )
    .expect("computed pack")
}

fn relabelled(honest: &BTreeMap<String, Vec<u8>>, role: PackRole) -> BTreeMap<String, Vec<u8>> {
    let files = with_part(
        honest,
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

/// The planted fixture set: one arm per planted defect, each read as the lint reads a built, placed or offered pack.
fn planted_arms() -> Vec<Arm> {
    let honest = simple_pack(
        "fchem-material-gate",
        "2650",
        LicenseTier::OpenRedistributable,
    );
    let base = || Subject::from_files(&honest.files, None);
    let at = |s: Subject, t: &str| s.with_target(PathBuf::from(t));
    let mut arms = Vec::new();
    // NL-01.
    let scalar = relabelled(&honest.files, PackRole::Observation);
    arms.push(planted(
        RuleId::Nl01,
        Defect::ComputedAsObservation,
        "rung-output-as-material-tsv-scalar",
        &scalar[COMPOSITE_FILE],
        &Subject::from_files(&scalar, None),
    ));
    let dataset = relabelled(&honest.files, PackRole::CalibratedModel);
    // A calibrated-model role, so the role arm also fires: the gate needs the observation-rows arm itself.
    arms.push(planted(
        RuleId::Nl01,
        Defect::ComputedWithObservations,
        "rung-output-as-observation-dataset",
        &dataset[COMPOSITE_FILE],
        &Subject::from_files(&dataset, None).with_run_record(Some([1; 32])),
    ));
    let cp = computed_pack("fchem-computed-gate-norun");
    let mut norun = cp.files();
    let side = String::from_utf8(norun[SIDECAR_FILE].clone())
        .expect("utf8")
        .replace(&cp.input_selection(), "-");
    norun.insert(SIDECAR_FILE.into(), side.into_bytes());
    arms.push(planted(
        RuleId::Nl01,
        Defect::ComputedWithoutRun,
        "computed-without-run-record",
        &norun[SIDECAR_FILE],
        &Subject::from_files(&norun, Some("fchem-computed-gate-norun")),
    ));
    // NL-02.
    for (name, id) in [
        ("seed-id", "seed-v1-quartz".to_owned()),
        ("129-byte-id", format!("fchem-material-{}", "q".repeat(114))),
        ("non-ascii-id", "fchem-material-quartz\u{e9}".to_owned()),
    ] {
        let mut s = base();
        s.pack_id = id.clone();
        arms.push(planted(
            RuleId::Nl02,
            Defect::PackId,
            name,
            id.as_bytes(),
            &s,
        ));
    }
    // NL-03.
    arms.push(planted(
        RuleId::Nl03,
        Defect::FrankensimTarget,
        "frankensim-tree-target",
        b"frankensim/data/matdb",
        &at(base(), "frankensim/data/matdb"),
    ));
    // NL-04.
    for (name, licence) in [
        ("nc-nd-tagged-t-open", "CC-BY-NC-ND-4.0"),
        ("nist-srd-tagged-t-open", "NIST SRD 69 terms of use"),
        (
            "nist-srd-database-tagged-t-open",
            "NIST Standard Reference Database 69",
        ),
    ] {
        let mut s = base();
        if let Some(r) = &mut s.rights {
            r.licence = licence.to_owned();
            r.tier = LicenseTier::OpenRedistributable;
        }
        arms.push(planted(
            RuleId::Nl04,
            Defect::RestrictedLicence,
            name,
            licence.as_bytes(),
            &s,
        ));
    }
    let mut untiered = base();
    untiered.rights = None;
    arms.push(planted(
        RuleId::Nl04,
        Defect::NoTier,
        "no-tier",
        &honest.files[COMPOSITE_FILE],
        &untiered,
    ));
    // NL-05.
    for (name, defect, c) in [
        (
            "run-rooted",
            Defect::RunRooted,
            chain(Some(RootKind::RunReceipt), 2, &[]),
        ),
        (
            "virtual-rooted",
            Defect::VirtualRooted,
            chain(Some(RootKind::VirtualSpecimen), 2, &[]),
        ),
        (
            "shadow-rooted",
            Defect::ShadowRooted,
            chain(Some(RootKind::ShadowWorld), 2, &[]),
        ),
        (
            "rootless",
            Defect::Rootless,
            chain(None, 2, &[StepKind::Acquisition]),
        ),
        (
            "forward-prediction-step",
            Defect::ForwardPredictionStep,
            chain(
                Some(RootKind::LabAcquisition),
                2,
                &[StepKind::ForwardPrediction],
            ),
        ),
        (
            "latent-state-step",
            Defect::LatentStateStep,
            chain(
                Some(RootKind::LabAcquisition),
                2,
                &[StepKind::LatentStateInference],
            ),
        ),
    ] {
        let ext = provenance_ext(vec![c]);
        let files = with_part(&honest.files, "provenance_ext", &ext.bytes);
        arms.push(planted(
            RuleId::Nl05,
            defect,
            name,
            &ext.bytes,
            &at(Subject::from_files(&files, None), "ws/data/chemdb"),
        ));
    }
    // NL-08.
    let mut nosidecar = computed_pack("fchem-computed-gate-nosidecar").files();
    nosidecar.remove(SIDECAR_FILE);
    arms.push(planted(
        RuleId::Nl08,
        Defect::SidecarMissing,
        "computed-transient-without-sidecar",
        &nosidecar["claims.tsv"],
        &at(
            Subject::from_files(&nosidecar, Some("fchem-computed-gate-nosidecar")),
            LEDGER_COMPUTED,
        ),
    ));
    let trace = WorkerTrace {
        run: [3; 32],
        protocol: "fixture".into(),
        trace: [4; 32],
    };
    arms.push(planted(
        RuleId::Nl08,
        Defect::ComputedOfferedAsHoldout,
        "worker-trace-as-holdout-row",
        &trace.trace,
        &Subject::worker_trace("fchem-holdout-gate", &trace).with_use(Use::Holdout),
    ));
    let cpf = computed_pack("fchem-computed-gate-uses").files();
    for (name, offered, defect) in [
        (
            "computed-pack-as-observation",
            Use::Observation,
            Defect::ComputedOfferedAsObservation,
        ),
        (
            "computed-pack-as-positive-endpoint",
            Use::PositiveEndpoint,
            Defect::ComputedOfferedAsPositiveEndpoint,
        ),
    ] {
        arms.push(planted(
            RuleId::Nl08,
            defect,
            name,
            &cpf["claims.tsv"],
            &at(
                Subject::from_files(&cpf, Some("fchem-computed-gate-uses")),
                LEDGER_COMPUTED,
            )
            .with_use(offered),
        ));
    }
    let lying = with_part(
        &honest.files,
        "sidecar",
        sidecar_text(
            OriginClass::Calibrated,
            PackRole::Observation,
            WIRE_VERSION,
            "x",
        )
        .as_bytes(),
    );
    arms.push(planted(
        RuleId::Nl08,
        Defect::SidecarDisagrees,
        "sidecar-disagrees-with-composite",
        &lying[COMPOSITE_FILE],
        &Subject::from_files(&lying, None),
    ));
    // A computed transient in data/chemdb carrying a lab-rooted chain (so NL-05 passes it): NL-08 blocks it.
    let mut misplaced = computed_pack("fchem-computed-gate-misplaced").files();
    misplaced.insert(
        PROVENANCE_EXT_FILE.to_owned(),
        support::lab_provenance().bytes,
    );
    arms.push(planted(
        RuleId::Nl08,
        Defect::ComputedOutsideLedger,
        "computed-transient-in-chemdb",
        &misplaced["claims.tsv"],
        &at(
            Subject::from_files(&misplaced, Some("fchem-computed-gate-misplaced")),
            "ws/data/chemdb",
        ),
    ));
    arms
}

#[test]
fn g_data_01_every_planted_fixture_is_blocked_by_its_rule() {
    let started = Instant::now();
    let arms = planted_arms();
    let mut lines = Vec::new();
    let mut per_rule: BTreeMap<RuleId, usize> = BTreeMap::new();
    let mut uncaught = Vec::new();
    for arm in &arms {
        let stage = format!(
            "g-data-01/{}/{}",
            arm.rule.as_str().to_lowercase(),
            arm.name
        );
        // The planted defect itself, under its rule: another arm of the rule firing does not count.
        let Some(hit) = arm
            .report
            .for_rule(arm.rule)
            .find(|f| f.defect == arm.defect)
        else {
            uncaught.push(format!(
                "{stage}: uncaught: pack {} rule {} defect {} (findings {:?})",
                arm.report.pack,
                arm.rule.as_str(),
                arm.defect.as_str(),
                arm.report
                    .findings
                    .iter()
                    .map(|f| (f.rule.as_str(), f.defect.as_str()))
                    .collect::<Vec<_>>()
            ));
            continue;
        };
        assert!(
            arm.report.clone().into_result().is_err(),
            "{stage}: not blocked"
        );
        *per_rule.entry(arm.rule).or_default() += 1;
        lines.push(
            Line::check("BD-053.06", stage, started)
                .input("fixture", b3(&arm.input))
                .refused(&hit.refusal)
                .extra("defect", json_str(hit.defect.as_str()))
                .render(),
        );
    }
    assert!(uncaught.is_empty(), "{}", uncaught.join("\n"));
    assert_eq!(
        per_rule.keys().copied().collect::<Vec<_>>(),
        RuleId::ALL.to_vec(),
        "every NL rule has a planted arm"
    );
    // The build paths: emit refuses a rung-output scalar and a run-rooted chain before returning bytes.
    let id = "fchem-material-gate-emit";
    let m = || {
        material(
            id,
            "gate",
            "CC-BY-4.0",
            &[support::Scalar::new("density", "1", "kg/m3")],
        )
    };
    let refusal = emit(&request(
        id,
        m(),
        computed(9),
        LicenseTier::OpenRedistributable,
    ))
    .expect_err("rung scalar");
    assert_eq!(refusal.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
    lines.push(
        Line::check(
            "BD-053.06",
            "g-data-01/nl-01/rung-output-as-material-tsv-scalar/emit",
            started,
        )
        .input("pack_id", b3(id.as_bytes()))
        .refused(&refusal)
        .render(),
    );
    let mut req = request(id, m(), measured(9), LicenseTier::OpenRedistributable);
    req.extensions = vec![provenance_ext(vec![chain(
        Some(RootKind::RunReceipt),
        9,
        &[],
    )])];
    let refusal = emit(&req).expect_err("run-rooted");
    assert_eq!(refusal.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
    lines.push(
        Line::check("BD-053.06", "g-data-01/nl-05/run-rooted/emit", started)
            .input("pack_id", b3(id.as_bytes()))
            .refused(&refusal)
            .render(),
    );
    let digest = emit_log("bd053_06_planted.jsonl", &lines);
    println!("G-DATA-01 planted arms {} digest {digest}", arms.len());
}

#[test]
fn g_data_01_every_honest_pack_passes() {
    let started = Instant::now();
    let ws = scratch("g-data-01-honest");
    let mut lines = Vec::new();
    // A measured pack placed in data/chemdb and sealed.
    let measured_pack = simple_pack(
        "fchem-material-gate-honest",
        "2650",
        LicenseTier::OpenRedistributable,
    );
    place(&measured_pack, &ws.join("data/chemdb")).expect("measured pack places");
    let corpus = SealedCorpus::scan(&ws.join("data/chemdb"), Partition::Root).expect("scan");
    corpus
        .write_seal_file()
        .expect("the lint passes and the seal is written");
    // A calibrated card in data/chemdb/models.
    let id = "fchem-model-gate-honest";
    let mut req = request(
        id,
        material(
            id,
            "calibrated fixture",
            "CC-BY-4.0",
            &[support::Scalar::new("density", "1", "kg/m3")],
        ),
        calibrated(4),
        LicenseTier::OpenRedistributable,
    );
    req.role = PackRole::CalibratedModel;
    let model = emit(&req).expect("calibrated card emits");
    check_place(&model, &ws.join("data/chemdb/models")).expect("calibrated card places");
    // A computed pack with its sidecar in ledger/computed.
    let cp = computed_pack("fchem-computed-gate-honest");
    let dir = place_computed(&cp, &ws.join(LEDGER_COMPUTED)).expect("computed pack places");
    for (name, subject, input) in [
        (
            "measured-pack",
            Subject::from_dir(&ws.join("data/chemdb").join("fchem-material-gate-honest"))
                .expect("read")
                .with_target(ws.join("data/chemdb")),
            measured_pack.files[COMPOSITE_FILE].clone(),
        ),
        (
            "calibrated-card",
            Subject::from_files(&model.files, None).with_target(ws.join("data/chemdb/models")),
            model.files[COMPOSITE_FILE].clone(),
        ),
        (
            "computed-pack-in-ledger",
            Subject::from_dir(&dir)
                .expect("read")
                .with_target(ws.join(LEDGER_COMPUTED)),
            cp.files()[SIDECAR_FILE].clone(),
        ),
    ] {
        let report = Registry::standard().run(&subject);
        assert!(
            report.findings.is_empty(),
            "honest {name} blocked: {:#?}",
            report.findings
        );
        lines.push(
            Line::check("BD-053.06", format!("g-data-01/honest/{name}"), started)
                .input("pack", b3(&input))
                .render(),
        );
    }
    // The CLI over the whole workspace agrees.
    let (code, out, err) = support::fchem_pack(&["lint", "--root", ws.to_str().expect("utf-8")]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(out.contains("lint\tpacks=2\tfindings=0"), "{out}");
    emit_log("bd053_06_honest.jsonl", &lines);
}

/// NL-01 at gate scale: 1,000 seeded emit sequences, no computed claim accepted with an observation or outside
/// `ledger/computed`.
#[test]
fn g_data_01_property_computed_claims_never_acquire_observations() {
    let started = Instant::now();
    let master = master_seed(0x5eed_0053_0006);
    let (mut accepted, mut refused) = (0usize, 0usize);
    for case in 0..SEQUENCES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let (ok, no) = emit_sequence(&mut rng, case, 6);
        if let Some(bad) = computed_with_observations(&ok) {
            panic!(
                "seed {seed}: accepted emit {} attached an observation: {}",
                bad.step, bad.offer
            );
        }
        accepted += ok.len();
        refused += no;
    }
    let line = Line::check("BD-053.06", "g-data-01/nl-01/sequence-property", started)
        .seed(master)
        .extra("sequences", SEQUENCES.to_string())
        .extra("accepted", accepted.to_string())
        .extra("refused", refused.to_string())
        .render();
    emit_log("bd053_06_property.jsonl", &[line]);
}

/// FW-60.02d: G-DATA-01's null run. 1,024 seeded honest measured packs, each with its own id and a density written as
/// a random positive decimal with 0 to 2 trailing zeros, are placed in `data/chemdb`. The standard registry must find
/// nothing in each. A false alarm is any finding. The planted check is NL-01's laundering, the same pack relabelled as
/// a computed observation, which must be blocked for every variant.
#[test]
fn fw60_02d_g_data_01_null_variants_over_seeded_measured_packs() {
    const PACKS: u64 = 1_024;
    let master = master_seed(600_216);
    let ws = scratch("fw60-02d-g-data-01-null");
    let chemdb = ws.join("data/chemdb");
    let (mut false_alarms, mut planted, mut first) = (0usize, 0usize, Vec::new());
    for case in 0..PACKS {
        let mut rng = Rng::new(case_seed(master, case));
        let (int, frac) = (1 + rng.below(99_999), rng.below(1_000));
        let value = format!("{int}.{frac:03}{}", "0".repeat(rng.below(3) as usize));
        let id = format!("fchem-material-null{case}");
        let pack = simple_pack(&id, &value, LicenseTier::OpenRedistributable);
        let findings = place(&pack, &chemdb)
            .and_then(|dir| Subject::from_dir(&dir))
            .map(|subject| {
                Registry::standard()
                    .run(&subject.with_target(chemdb.clone()))
                    .findings
            });
        match findings {
            Ok(f) if f.is_empty() => {}
            other => {
                false_alarms += 1;
                if first.len() < 5 {
                    first.push(format!("case {case} density {value}: {other:?}"));
                }
            }
        }
        let laundered = relabelled(&pack.files, PackRole::Observation);
        let report = Registry::standard().run(&Subject::from_files(&laundered, None));
        planted += usize::from(!report.findings.is_empty());
    }
    println!(
        "FW60NULL {{\"seed\":{master},\"gates\":[\"G-DATA-01\"],\"packs\":{PACKS},\"variants\":{PACKS},\
         \"false_alarms\":{false_alarms},\"planted_laundering_alarms\":{planted}}}"
    );
    assert_eq!(false_alarms, 0, "{first:#?}");
    assert_eq!(planted, PACKS as usize, "a laundered pack passed");
}
