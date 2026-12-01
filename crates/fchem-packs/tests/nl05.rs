//! BD-053.04: the NL-05 lineage walk. `data/chemdb` holds measured, measured-derived or reference data only: a chain
//! rooted in a run receipt, a virtual specimen or a Shadow world, or carrying a forward-prediction or latent-state step,
//! is refused with `FCHEM-DATA-ROLE-DESTINATION`; a claim with no chain to a typed root is refused
//! (`SecondaryCompilation`, INV-DATA-160); a lab-acquisition root with run or fit receipts on its chain is admitted
//! (INV-DATA-94). The walk keys on typed kinds, never on a label.
//!
//! Green does NOT prove: that a declared root is what happened (the root record is a digest the pack carries, not an
//! acquisition this test checks); BD-557's M1 types (`ChainRoot`, `TransformRole`), which replace the M0 kinds here;
//! or the M1 G-DATA-02 arms.

mod support;

use fchem_packs::emit::{check_place, emit};
use fchem_packs::licence::LicenseTier;
use fchem_packs::lint::nl05::{
    ClaimSelector, ProvenanceChain, ProvenanceExt, RootKind, StepKind, walk,
};
use fchem_packs::lint::{Defect, Part, RuleId, Subject};
use fchem_packs::pack::COMPOSITE_FILE;
use std::time::Instant;
use support::{
    CASES, Line, arm_line, b3, chain, defects, emit as emit_log, json_str, lint_all, master_seed,
    material, measured, provenance_ext, receipt_property, relabel_property, request, simple_pack,
    with_part,
};

fn chain_line(chain: &ProvenanceChain, started: Instant) -> Line {
    let root = chain.root.map_or("none", |r| r.kind.as_str());
    Line::check("BD-053.04", "lint/nl-05", started)
        .input(
            "chain",
            b3(ProvenanceExt {
                chains: vec![chain.clone()],
            }
            .encode()
            .as_bytes()),
        )
        .extra("root", json_str(root))
}

/// Emit a one-claim measured pack carrying `chains` as its `provenance_ext`.
fn pack_with(
    id: &str,
    chains: Vec<ProvenanceChain>,
) -> fchem_packs::Result<fchem_packs::emit::EmittedPack> {
    let mut req = request(
        id,
        material(
            id,
            "nl-05 fixture",
            "CC-BY-4.0",
            &[support::Scalar::new("density", "2650", "kg/m3")],
        ),
        measured(5),
        LicenseTier::OpenRedistributable,
    );
    req.extensions = vec![provenance_ext(chains)];
    emit(&req)
}

#[test]
fn nl05_unit_run_virtual_and_shadow_roots_are_refused() {
    let started = Instant::now();
    let mut lines = Vec::new();
    for (kind, defect) in [
        (RootKind::RunReceipt, Defect::RunRooted),
        (RootKind::VirtualSpecimen, Defect::VirtualRooted),
        (RootKind::ShadowWorld, Defect::ShadowRooted),
    ] {
        let c = chain(Some(kind), 3, &[StepKind::ObservableExtraction]);
        let (found, refusal) = walk(&c).expect_err(kind.as_str());
        assert_eq!(found, defect);
        assert_eq!(refusal.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
        let emitted = pack_with(
            &format!("fchem-material-{}", kind.as_str()),
            vec![c.clone()],
        )
        .expect_err("emit refuses the chain");
        assert_eq!(
            emitted.code(),
            Some("FCHEM-DATA-ROLE-DESTINATION"),
            "{emitted}"
        );
        lines.push(chain_line(&c, started).refused(&refusal).render());
    }
    emit_log("bd053_04_roots.jsonl", &lines);
}

#[test]
fn nl05_unit_forward_prediction_and_latent_state_steps_are_refused() {
    let started = Instant::now();
    let mut lines = Vec::new();
    for (kind, defect) in [
        (StepKind::ForwardPrediction, Defect::ForwardPredictionStep),
        (StepKind::LatentStateInference, Defect::LatentStateStep),
    ] {
        let c = chain(
            Some(RootKind::LabAcquisition),
            4,
            &[StepKind::Acquisition, kind, StepKind::FitReceipt],
        );
        let (found, refusal) = walk(&c).expect_err(kind.as_str());
        assert_eq!(found, defect);
        assert_eq!(refusal.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
        lines.push(chain_line(&c, started).refused(&refusal).render());
    }
    emit_log("bd053_04_steps.jsonl", &lines);
}

#[test]
fn nl05_unit_lab_root_with_fit_receipt_is_admitted() {
    let started = Instant::now();
    let c = chain(
        Some(RootKind::LabAcquisition),
        6,
        &[
            StepKind::Acquisition,
            StepKind::InstrumentCorrection,
            StepKind::ObservableExtraction,
            StepKind::FitReceipt,
            StepKind::RunReceipt,
        ],
    );
    walk(&c).expect("a lab root with a fit receipt is admitted");
    let pack = pack_with("fchem-material-lab-fit", vec![c.clone()]).expect("emits");
    check_place(&pack, std::path::Path::new("ws/data/chemdb")).expect("places in data/chemdb");
    let report = lint_all(&Subject::from_files(&pack.files, None));
    let lines = vec![
        chain_line(&c, started).render(),
        arm_line(
            "BD-053.04",
            "lint/nl-05",
            &report,
            false,
            &pack.files[COMPOSITE_FILE],
            started,
        ),
    ];
    emit_log("bd053_04_lab.jsonl", &lines);
}

/// INV-DATA-160 (`SecondaryCompilation`): a chain with no typed root, a pack with no `provenance_ext`, a malformed one,
/// and a pack whose chains do not cover every claim are each refused.
#[test]
fn nl05_unit_rootless_values_are_refused() {
    let started = Instant::now();
    let honest = simple_pack(
        "fchem-material-rootless",
        "2650",
        LicenseTier::OpenRedistributable,
    );
    let mut lines = Vec::new();
    let rootless = chain(None, 7, &[StepKind::Acquisition]);
    assert_eq!(walk(&rootless).expect_err("rootless").0, Defect::Rootless);
    let mut cases = Vec::new();
    cases.push((
        "rootless-chain",
        with_part(
            &honest.files,
            "provenance_ext",
            &provenance_ext(vec![rootless]).bytes,
        ),
    ));
    let mut absent = honest.files.clone();
    absent.remove("provenance_ext.bin");
    cases.push(("no-provenance-ext", absent));
    cases.push((
        "malformed",
        with_part(
            &honest.files,
            "provenance_ext",
            b"fchem.provenance-ext.v1\nchain\tnonsense\n",
        ),
    ));
    let uncovered = ProvenanceChain {
        claims: ClaimSelector::Claim([0xee; 32]),
        ..chain(Some(RootKind::LabAcquisition), 8, &[])
    };
    cases.push((
        "uncovered-claim",
        with_part(
            &honest.files,
            "provenance_ext",
            &provenance_ext(vec![uncovered]).bytes,
        ),
    ));
    for (name, files) in cases {
        let subject = Subject::from_files(&files, None);
        if name == "malformed" {
            assert!(
                matches!(subject.provenance, Part::Malformed(_)),
                "{:?}",
                subject.provenance
            );
        }
        let report = lint_all(&subject);
        assert_eq!(
            report
                .for_rule(RuleId::Nl05)
                .map(|f| f.defect)
                .collect::<Vec<_>>(),
            vec![Defect::Rootless],
            "{name}"
        );
        assert_eq!(
            defects(&report),
            vec![Defect::Rootless],
            "{name}: only NL-05 fires"
        );
        lines.push(arm_line(
            "BD-053.04",
            "lint/nl-05",
            &report,
            true,
            &files[COMPOSITE_FILE],
            started,
        ));
    }
    // A claim-specific chain naming the pack's real claim id covers it.
    let claim = Subject::from_files(&honest.files, None).claims[0]
        .id
        .clone();
    let mut id = [0u8; 32];
    for (i, byte) in id.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&claim[2 * i..2 * i + 2], 16).expect("hex claim id");
    }
    let covered = ProvenanceChain {
        claims: ClaimSelector::Claim(id),
        ..chain(Some(RootKind::LabAcquisition), 9, &[])
    };
    let files = with_part(
        &honest.files,
        "provenance_ext",
        &provenance_ext(vec![covered]).bytes,
    );
    let report = lint_all(&Subject::from_files(&files, None));
    lines.push(arm_line(
        "BD-053.04",
        "lint/nl-05",
        &report,
        false,
        &files[COMPOSITE_FILE],
        started,
    ));
    emit_log("bd053_04_rootless.jsonl", &lines);
}

/// `ProvenanceExt::parse` refuses a label holding a control character (its documented contract), so a malformed
/// extension reads as `Rootless`; the same chain with clean labels parses.
#[test]
fn nl05_unit_provenance_ext_refuses_a_label_with_a_control_character() {
    let started = Instant::now();
    let mut c = chain(
        Some(RootKind::LabAcquisition),
        0x2b,
        &[StepKind::Acquisition],
    );
    let clean = ProvenanceExt {
        chains: vec![c.clone()],
    }
    .encode();
    ProvenanceExt::parse(&clean).expect("clean labels parse");
    let mut lines = vec![chain_line(&c, started).render()];
    for (root_label, step_label) in [
        ("bell\u{7}", "acquired"),
        ("lab", "escape\u{1b}[2J"),
        ("lab", "nul\u{0}"),
        ("mid\rline", "acquired"),
    ] {
        c.root_label = root_label.to_owned();
        c.steps[0].label = step_label.to_owned();
        let text = ProvenanceExt {
            chains: vec![c.clone()],
        }
        .encode();
        let refusal =
            ProvenanceExt::parse(&text).expect_err(&format!("{root_label:?} {step_label:?}"));
        assert_eq!(
            refusal.code(),
            Some("FCHEM-DATA-ROLE-DESTINATION"),
            "{refusal}"
        );
        lines.push(chain_line(&c, started).refused(&refusal).render());
    }
    emit_log("bd053_04_labels.jsonl", &lines);
}

/// Relabelling (G-DATA-02's planted renamed-string form): renaming every provenance string never changes the verdict.
#[test]
fn nl05_property_relabelling_never_changes_the_verdict() {
    let started = Instant::now();
    let master = master_seed(0x5eed_0053_0004);
    let (refused, admitted) = relabel_property(master, CASES);
    assert!(
        refused > 0 && admitted > 0,
        "{refused} refused, {admitted} admitted"
    );
    let line = Line::check("BD-053.04", "lint/nl-05", started)
        .seed(master)
        .extra("property", json_str("relabel"))
        .extra("cases", CASES.to_string())
        .extra("refused", refused.to_string())
        .extra("admitted", admitted.to_string())
        .render();
    emit_log("bd053_04_relabel.jsonl", &[line]);
}

/// INV-DATA-94: appending a run or fit receipt to an admitted lab-rooted chain never by itself refuses it.
#[test]
fn nl05_property_a_run_or_fit_receipt_never_refuses_a_lab_rooted_chain() {
    let started = Instant::now();
    let master = master_seed(0x5eed_0053_0005);
    let inserted = receipt_property(master, CASES);
    let line = Line::check("BD-053.04", "lint/nl-05", started)
        .seed(master)
        .extra("property", json_str("receipt-insertion"))
        .extra("cases", CASES.to_string())
        .extra("receipts_inserted", inserted.to_string())
        .render();
    emit_log("bd053_04_receipts.jsonl", &[line]);
}
