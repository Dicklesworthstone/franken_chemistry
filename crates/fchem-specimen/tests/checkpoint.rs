//! BD-045.03: parent-bound `StateCheckpointRef` (kind `checkpoint`) and the `FCHEM-ID-HISTORY-MISMATCH` refusal.
//!
//! Green proves: each hashed field (parent, specimen, applied history, time, age reference, reservoirs, schema) moves
//! the id; the pack-safe form is 81 bytes; a chain verifies against its own specimen and history; a chain offered with
//! another history or specimen, a tampered link, or an advance past the history's end refuses
//! `FCHEM-ID-HISTORY-MISMATCH`; over 1,000 seeded random histories, after a swap of two distinct segments every
//! checkpoint from the first divergent segment on changes and none before it; encode -> decode -> encode holds.
//! Green does NOT prove: any reservoir value (no state model runs here), nor the consumer rule that a readout is never
//! pooled across checkpoints (INV-GYM-13), which the gym enforces.

mod support;

use fchem_elements::codec;
use fchem_specimen::{
    CheckpointParent, ExposureHistory, Reservoirs, SpecimenRef, StateCheckpointRef,
};
use std::time::Instant;
use support::make::{hot, random_history, random_virtual, rat, wet};
use support::{LogLine, Rng, b3, case_seed, master_seed};

const BEAD: &str = "BD-045.03";
const CASES: u64 = 1_000;

fn specimen() -> SpecimenRef {
    random_virtual(&mut Rng::new(11))
}

fn chain(s: &SpecimenRef, h: &ExposureHistory) -> Vec<StateCheckpointRef> {
    StateCheckpointRef::chain(s, h, "end-of-cure", "toy-ms.v1").expect("chain")
}

#[test]
fn checkpoint_unit_fields_parent_binding_and_81_byte_pack_safe_form() {
    let started = Instant::now();
    let s = specimen();
    let h = ExposureHistory::new(vec![wet(), hot()]);
    let c = chain(&s, &h);
    assert_eq!(c.len(), 3);
    assert_eq!(c[0].parent(), CheckpointParent::Specimen(s.id()));
    assert_eq!(c[1].parent(), CheckpointParent::Checkpoint(c[0].id()));
    assert_eq!(c[2].parent(), CheckpointParent::Checkpoint(c[1].id()));
    assert_eq!(c[2].time_s(), rat(172_800, 1));
    assert_eq!(c[2].exposure(), h.id());
    assert_eq!(c[0].exposure(), ExposureHistory::default().id());
    for link in &c {
        assert_eq!(
            link.pack_safe().len(),
            81,
            "§30.1: the checkpoint pack-safe form is 81 bytes"
        );
        assert_eq!(
            link.display(),
            format!("fchem:checkpoint:{}", link.id().content_hash().to_hex())
        );
    }
    StateCheckpointRef::verify_chain(&c, &s, &h).expect("honest chain");

    let mut moisture = Reservoirs::new();
    moisture.insert("specimen_moisture".to_owned(), rat(3, 100));
    let root = |age: &str, schema: &str, r: Reservoirs, sp: &SpecimenRef| {
        StateCheckpointRef::root(sp, age, schema, r).expect("root")
    };
    let base = root("end-of-cure", "toy-ms.v1", Reservoirs::new(), &s);
    assert_eq!(base, c[0]);
    let other_specimen = random_virtual(&mut Rng::new(12));
    let variants = [
        (
            "age reference",
            root("as-received", "toy-ms.v1", Reservoirs::new(), &s),
        ),
        (
            "schema",
            root("end-of-cure", "toy-ms.v2", Reservoirs::new(), &s),
        ),
        (
            "reservoirs",
            root("end-of-cure", "toy-ms.v1", moisture.clone(), &s),
        ),
        (
            "specimen",
            root(
                "end-of-cure",
                "toy-ms.v1",
                Reservoirs::new(),
                &other_specimen,
            ),
        ),
    ];
    for (field, v) in &variants {
        assert_ne!(v.id(), base.id(), "{field} did not move the root id");
    }
    // A parent change moves the child: advancing a different root over the same history.
    let child_a = base.advance(&h, Reservoirs::new()).unwrap();
    let child_b = variants[2].1.advance(&h, Reservoirs::new()).unwrap();
    assert_eq!(child_a.time_s(), child_b.time_s());
    assert_eq!(child_a.exposure(), child_b.exposure());
    assert_ne!(
        child_a.id(),
        child_b.id(),
        "the parent hash did not move the child id"
    );
    assert_ne!(
        base.advance(&h, moisture).unwrap().id(),
        child_a.id(),
        "reservoirs did not move the id"
    );

    for link in &c {
        let bytes = codec::encode(link);
        let back: StateCheckpointRef = codec::decode(&bytes).expect("decode");
        assert_eq!(&back, link);
        assert_eq!(codec::encode(&back), bytes);
    }
    let line = LogLine::check(BEAD, "checkpoint/fields-and-parent", started)
        .input("history", b3(&codec::encode(&h)))
        .extra(
            "chain",
            format!(
                "[{}]",
                c.iter()
                    .map(|x| support::json_str(&x.display()))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        );
    support::emit("bd-045-03-checkpoint-unit.jsonl", &[line.render()]);
}

#[test]
fn checkpoint_unit_history_mismatch_refusals() {
    let started = Instant::now();
    let s = specimen();
    let wet_hot = ExposureHistory::new(vec![wet(), hot()]);
    let hot_wet = ExposureHistory::new(vec![hot(), wet()]);
    let c = chain(&s, &wet_hot);
    let tampered = {
        let mut t = c.clone();
        t.swap(1, 2);
        t
    };
    let other = random_virtual(&mut Rng::new(13));
    let planted: Vec<(&str, Result<(), fchem_specimen::Refusal>)> = vec![
        (
            "other-history",
            StateCheckpointRef::verify_chain(&c, &s, &hot_wet),
        ),
        (
            "other-specimen",
            StateCheckpointRef::verify_chain(&c, &other, &wet_hot),
        ),
        (
            "reordered-links",
            StateCheckpointRef::verify_chain(&tampered, &s, &wet_hot),
        ),
        (
            "too-long",
            StateCheckpointRef::verify_chain(&c, &s, &wet_hot.prefix(1).unwrap()),
        ),
        (
            "empty-chain",
            StateCheckpointRef::verify_chain(&[], &s, &wet_hot),
        ),
        (
            "skipped-root",
            StateCheckpointRef::verify_chain(&c[1..], &s, &wet_hot),
        ),
    ];
    let mut lines = Vec::new();
    for (case, result) in planted {
        let refusal = result.expect_err(case);
        assert_eq!(
            refusal.code.as_str(),
            "FCHEM-ID-HISTORY-MISMATCH",
            "{case}: {refusal}"
        );
        let mut line = LogLine::check(BEAD, format!("checkpoint/{case}"), started)
            .input("history", b3(&codec::encode(&wet_hot)))
            .extra("reason", support::json_str(&refusal.reason));
        line.refusal = Some("FCHEM-ID-HISTORY-MISMATCH".to_owned());
        lines.push(line.render());
    }
    // Advancing a wet->hot checkpoint along hot->wet, or past the end, refuses.
    for (case, err) in [
        (
            "advance-other-history",
            c[1].advance(&hot_wet, Reservoirs::new()).unwrap_err(),
        ),
        (
            "advance-past-end",
            c[2].advance(&wet_hot, Reservoirs::new()).unwrap_err(),
        ),
    ] {
        assert_eq!(
            err.code().map(|c| c.as_str()),
            Some("FCHEM-ID-HISTORY-MISMATCH"),
            "{case}: {err}"
        );
        let mut line = LogLine::check(BEAD, format!("checkpoint/{case}"), started)
            .input("history", b3(&codec::encode(&hot_wet)));
        line.refusal = Some("FCHEM-ID-HISTORY-MISMATCH".to_owned());
        lines.push(line.render());
    }
    // Blank root fields refuse MISSING-AXIS.
    for (age, schema) in [("", "s"), ("a", " ")] {
        let err = StateCheckpointRef::root(&s, age, schema, Reservoirs::new()).unwrap_err();
        assert_eq!(
            err.code().map(|c| c.as_str()),
            Some("FCHEM-ID-MISSING-AXIS")
        );
    }
    // Honest control: each history's own chain verifies.
    StateCheckpointRef::verify_chain(&chain(&s, &hot_wet), &s, &hot_wet).expect("honest");
    StateCheckpointRef::verify_chain(&c[..2], &s, &wet_hot)
        .expect("a prefix of the chain verifies");
    support::emit("bd-045-03-checkpoint-refusals.jsonl", &lines);
}

#[test]
fn checkpoint_property_chains_diverge_exactly_at_the_first_divergent_segment() {
    let master = master_seed(0xc4ec_0003);
    let mut lines = Vec::new();
    for index in 0..CASES {
        let started = Instant::now();
        let seed = case_seed(master, index);
        let mut rng = Rng::new(seed);
        let s = random_virtual(&mut rng);
        let h = random_history(&mut rng, 2, 6);
        let n = h.len();
        let i = rng.below(n as u64) as usize;
        let j = (i + 1 + rng.below(n as u64 - 1) as usize) % n;
        let mut segments = h.segments().to_vec();
        segments.swap(i, j);
        let p = ExposureHistory::new(segments);
        let first = h
            .segments()
            .iter()
            .zip(p.segments())
            .position(|(a, b)| a != b);
        let (a, b) = (chain(&s, &h), chain(&s, &p));
        match first {
            None => assert_eq!(a, b, "seed {seed}: identical histories, different chains"),
            Some(d) => {
                for k in 0..=n {
                    if k <= d {
                        assert_eq!(
                            a[k].id(),
                            b[k].id(),
                            "seed {seed}: checkpoint {k} moved before divergence {d}"
                        );
                    } else {
                        assert_ne!(
                            a[k].id(),
                            b[k].id(),
                            "seed {seed}: checkpoint {k} unchanged after divergence {d}"
                        );
                    }
                }
                assert!(
                    StateCheckpointRef::verify_chain(&a, &s, &p).is_err(),
                    "seed {seed}: mismatch accepted"
                );
            }
        }
        lines.push(
            LogLine::check(BEAD, "checkpoint/reorder-divergence", started)
                .input("seed", format!("seed:{seed}"))
                .extra("segments", n.to_string())
                .extra("swap", format!("[{i},{j}]"))
                .extra(
                    "first_divergent",
                    first.map_or("null".to_owned(), |d| d.to_string()),
                )
                .render(),
        );
    }
    support::emit("bd-045-03-checkpoint-divergence.jsonl", &lines);
}

fn encode_raw_checkpoint_fields(
    parent: CheckpointParent,
    specimen: fchem_specimen::SpecimenId,
    exposure: fchem_specimen::ExposureHistoryId,
    depth: u64,
    time_s: fchem_elements::Rational,
) -> Vec<u8> {
    let mut enc = codec::Encoder::new();
    enc.str_field(&codec::domain_tag::<StateCheckpointRef>());
    enc.field(&parent);
    enc.field(&specimen);
    enc.field(&exposure);
    enc.field(&depth);
    enc.field(&time_s);
    enc.str_field("end-of-cure");
    enc.field(&Reservoirs::new());
    enc.str_field("toy-ms.v1");
    enc.finish()
}

#[test]
fn decode_refuses_forged_root_and_child_checkpoint_invariants() {
    let s1 = random_virtual(&mut Rng::new(71));
    let s2 = random_virtual(&mut Rng::new(72));
    let empty_hist = ExposureHistory::default();
    let nonempty_hist = ExposureHistory::new(vec![wet()]);
    let root = StateCheckpointRef::root(&s1, "end-of-cure", "toy-ms.v1", Reservoirs::new())
        .expect("honest root");
    let child = root
        .advance(&nonempty_hist, Reservoirs::new())
        .expect("honest child");

    // Positive controls: raw helper produces byte-exact canonical encodings for honest root and child.
    let honest_root_bytes = encode_raw_checkpoint_fields(
        CheckpointParent::Specimen(s1.id()),
        s1.id(),
        empty_hist.id(),
        0,
        rat(0, 1),
    );
    assert_eq!(honest_root_bytes, codec::encode(&root));
    assert_eq!(
        codec::decode::<StateCheckpointRef>(&honest_root_bytes).expect("honest root decodes"),
        root
    );
    let honest_child_bytes = encode_raw_checkpoint_fields(
        CheckpointParent::Checkpoint(root.id()),
        s1.id(),
        nonempty_hist.id(),
        1,
        wet().duration_s(),
    );
    assert_eq!(honest_child_bytes, codec::encode(&child));
    assert_eq!(
        codec::decode::<StateCheckpointRef>(&honest_child_bytes).expect("honest child decodes"),
        child
    );

    let forged_cases = [
        (
            "root-parent-other-specimen",
            "parent must be its own specimen",
            encode_raw_checkpoint_fields(
                CheckpointParent::Specimen(s2.id()),
                s1.id(),
                empty_hist.id(),
                0,
                rat(0, 1),
            ),
        ),
        (
            "root-nonempty-exposure",
            "empty history",
            encode_raw_checkpoint_fields(
                CheckpointParent::Specimen(s1.id()),
                s1.id(),
                nonempty_hist.id(),
                0,
                rat(0, 1),
            ),
        ),
        (
            "root-nonzero-time",
            "elapsed time must be 0",
            encode_raw_checkpoint_fields(
                CheckpointParent::Specimen(s1.id()),
                s1.id(),
                empty_hist.id(),
                0,
                rat(60, 1),
            ),
        ),
        (
            "root-negative-time",
            "elapsed time must be 0",
            encode_raw_checkpoint_fields(
                CheckpointParent::Specimen(s1.id()),
                s1.id(),
                empty_hist.id(),
                0,
                rat(-60, 1),
            ),
        ),
        (
            "child-zero-time",
            "strictly positive",
            encode_raw_checkpoint_fields(
                CheckpointParent::Checkpoint(root.id()),
                s1.id(),
                nonempty_hist.id(),
                1,
                rat(0, 1),
            ),
        ),
        (
            "child-negative-time",
            "strictly positive",
            encode_raw_checkpoint_fields(
                CheckpointParent::Checkpoint(root.id()),
                s1.id(),
                nonempty_hist.id(),
                1,
                rat(-10, 1),
            ),
        ),
        (
            "child-empty-exposure",
            "empty exposure history",
            encode_raw_checkpoint_fields(
                CheckpointParent::Checkpoint(root.id()),
                s1.id(),
                empty_hist.id(),
                1,
                rat(86_400, 1),
            ),
        ),
    ];

    for (label, expected_reason, bytes) in forged_cases {
        let err = codec::decode::<StateCheckpointRef>(&bytes)
            .expect_err(&format!("forged checkpoint `{label}` must fail decode"));
        assert!(
            err.reason.contains(expected_reason),
            "forged checkpoint `{label}` failed for unexpected reason: {}",
            err.reason
        );
    }
}
