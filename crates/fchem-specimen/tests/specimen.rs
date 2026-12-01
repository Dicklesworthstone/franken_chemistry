//! BD-045.01: `SpecimenRef` (kind `specimen`) over the §30.2 content, virtual specimens marked synthetic, and the §24.1
//! refusals.
//!
//! Green proves: the id is 32 bytes with display and pack-safe forms; each hashed field (recipe, recipe revision, lot,
//! route receipt, solver version, seed, conditioning, geometry, cut, parents) moves the id; a virtual specimen without
//! a solver version or seed refuses `FCHEM-ID-MISSING-AXIS` and without a conditioning stage refuses
//! `FCHEM-PROT-NO-CONDITIONING`; virtual specimens are synthetic with no lot, measured ones are not; over 1,000 seeded
//! random specimens per origin, encode -> decode -> encode is byte-identical, the same inputs give the same id (C1
//! replay) and sibling seeds give distinct ids; malformed bytes refuse on decode.
//! Green does NOT prove: BD-041's `CandidateDesign` (the design here is an interim pair of ids), the ingest capability
//! gate on measured specimens (BD-151), or the replicate-set pairing rule (the gym's, §24.1). The no-foil-role rule
//! is the `compile_fail` doctest in `src/specimen.rs`, not a runtime test.

mod support;

use fchem_elements::codec::{self, Encoder};
use fchem_specimen::{CandidateDesign, SpecimenRef};
use fs_blake3::ContentHash;
use std::time::Instant;
use support::make::{conditioning, hot, random_design, random_measured, random_virtual, wet};
use support::{LogLine, Rng, b3, case_seed, master_seed};

const BEAD: &str = "BD-045.01";
const CASES: u64 = 1_000;

fn design() -> CandidateDesign {
    random_design(&mut Rng::new(7))
}

fn base() -> SpecimenRef {
    SpecimenRef::virtual_specimen(design(), "plaque-2mm")
        .recipe_revision(1)
        .solver("fsim-thermal", "0.4.1")
        .seed(42)
        .conditioning(conditioning())
        .build()
        .expect("honest virtual specimen")
}

fn measured() -> SpecimenRef {
    SpecimenRef::measured(
        design(),
        1,
        "LOT-2026-11-A",
        ContentHash([9; 32]),
        "plaque-2mm",
    )
    .expect("honest measured specimen")
}

#[test]
fn specimen_unit_hashed_fields_forms_and_synthetic_mark() {
    let started = Instant::now();
    let virt = base();
    assert!(virt.is_synthetic(), "a virtual specimen is synthetic");
    assert_eq!(virt.lot(), None, "a virtual specimen has no lot");
    assert_eq!(virt.route_receipt(), None);
    let (solvers, seed, cond) = virt.virtual_binding().expect("virtual binding");
    assert_eq!(
        solvers.get("fsim-thermal").map(String::as_str),
        Some("0.4.1")
    );
    assert_eq!(seed, 42);
    assert_eq!(cond.len(), 1);
    let meas = measured();
    assert!(!meas.is_synthetic());
    assert_eq!(meas.lot(), Some("LOT-2026-11-A"));
    assert!(meas.virtual_binding().is_none());
    assert_ne!(virt.id(), meas.id(), "origin enters the id");

    for s in [&virt, &meas] {
        assert_eq!(s.id().as_bytes().len(), 32);
        assert_eq!(
            s.display(),
            format!("fchem:specimen:{}", s.id().content_hash().to_hex())
        );
        assert_eq!(s.pack_safe().len(), "fchem.specimen.".len() + 64);
        assert!(s.pack_safe().starts_with("fchem.specimen."));
    }

    // Every hashed field moves the id.
    let other = random_design(&mut Rng::new(8));
    let build = |f: &dyn Fn(fchem_specimen::VirtualSpecimen) -> fchem_specimen::VirtualSpecimen| {
        f(SpecimenRef::virtual_specimen(design(), "plaque-2mm")
            .recipe_revision(1)
            .solver("fsim-thermal", "0.4.1")
            .seed(42)
            .conditioning(conditioning()))
        .build()
        .expect("variant")
    };
    let variants: Vec<(&str, SpecimenRef)> = vec![
        (
            "formulation",
            SpecimenRef::virtual_specimen(
                CandidateDesign {
                    formulation: other.formulation,
                    route: design().route,
                },
                "plaque-2mm",
            )
            .recipe_revision(1)
            .solver("fsim-thermal", "0.4.1")
            .seed(42)
            .conditioning(conditioning())
            .build()
            .unwrap(),
        ),
        (
            "route",
            SpecimenRef::virtual_specimen(
                CandidateDesign {
                    formulation: design().formulation,
                    route: other.route,
                },
                "plaque-2mm",
            )
            .recipe_revision(1)
            .solver("fsim-thermal", "0.4.1")
            .seed(42)
            .conditioning(conditioning())
            .build()
            .unwrap(),
        ),
        ("recipe revision", build(&|b| b.recipe_revision(2))),
        (
            "solver version",
            build(&|b| b.solver("fsim-thermal", "0.4.2")),
        ),
        ("second solver", build(&|b| b.solver("fsim-visco", "1.0"))),
        ("seed", build(&|b| b.seed(43))),
        ("conditioning", build(&|b| b.conditioning(vec![wet()]))),
        (
            "geometry",
            SpecimenRef::virtual_specimen(design(), "plaque-3mm")
                .recipe_revision(1)
                .solver("fsim-thermal", "0.4.1")
                .seed(42)
                .conditioning(conditioning())
                .build()
                .unwrap(),
        ),
        ("cut", virt.cut("edge-strip").unwrap()),
    ];
    for (field, variant) in &variants {
        assert_ne!(variant.id(), virt.id(), "{field} did not move the id");
    }
    let cut = virt.cut("edge-strip").unwrap();
    assert_eq!(cut.parents(), &[virt.id()], "a cut links its parent");
    assert_eq!(cut.cut_label(), Some("edge-strip"));
    assert_ne!(
        cut.id(),
        virt.cut("centre-strip").unwrap().id(),
        "the cut label enters the id"
    );
    assert_ne!(
        cut.cut("edge-strip").unwrap().id(),
        cut.id(),
        "the parent link enters the id"
    );
    for (field, variant) in [
        (
            "lot",
            SpecimenRef::measured(design(), 1, "LOT-B", ContentHash([9; 32]), "plaque-2mm"),
        ),
        (
            "route receipt",
            SpecimenRef::measured(
                design(),
                1,
                "LOT-2026-11-A",
                ContentHash([8; 32]),
                "plaque-2mm",
            ),
        ),
    ] {
        assert_ne!(
            variant.unwrap().id(),
            meas.id(),
            "{field} did not move the id"
        );
    }

    let line = LogLine::check(BEAD, "specimen/hashed-fields", started)
        .input("specimen", b3(&codec::encode(&virt)))
        .extra("fields_checked", (variants.len() + 4).to_string());
    support::emit("bd-045-01-specimen-fields.jsonl", &[line.render()]);
}

#[test]
fn specimen_unit_virtual_refusals_name_the_missing_input() {
    let started = Instant::now();
    let start = || SpecimenRef::virtual_specimen(design(), "plaque-2mm");
    let planted = [
        (
            "no-solver",
            start().seed(1).conditioning(conditioning()).build(),
            "FCHEM-ID-MISSING-AXIS",
        ),
        (
            "no-seed",
            start()
                .solver("s", "1")
                .conditioning(conditioning())
                .build(),
            "FCHEM-ID-MISSING-AXIS",
        ),
        (
            "blank-version",
            start()
                .solver("s", " ")
                .seed(1)
                .conditioning(conditioning())
                .build(),
            "FCHEM-ID-MISSING-AXIS",
        ),
        (
            "no-conditioning",
            start().solver("s", "1").seed(1).build(),
            "FCHEM-PROT-NO-CONDITIONING",
        ),
        (
            "empty-conditioning",
            start()
                .solver("s", "1")
                .seed(1)
                .conditioning(Vec::new())
                .build(),
            "FCHEM-PROT-NO-CONDITIONING",
        ),
        (
            "blank-geometry",
            SpecimenRef::virtual_specimen(design(), "")
                .solver("s", "1")
                .seed(1)
                .conditioning(conditioning())
                .build(),
            "FCHEM-ID-MISSING-AXIS",
        ),
        (
            "blank-lot",
            SpecimenRef::measured(design(), 0, " ", ContentHash([1; 32]), "g"),
            "FCHEM-ID-MISSING-AXIS",
        ),
        ("blank-cut", base().cut(""), "FCHEM-ID-MISSING-AXIS"),
    ];
    let mut lines = Vec::new();
    for (case, result, code) in planted {
        let refusal = result.expect_err(case);
        assert_eq!(refusal.code.as_str(), code, "{case}: {refusal}");
        assert!(!refusal.next_actions.is_empty(), "{case}: no repair");
        let mut line = LogLine::check(BEAD, format!("specimen/{case}"), started)
            .input("design", b3(format!("{:?}", design()).as_bytes()));
        line.refusal = Some(code.to_owned());
        lines.push(line.render());
    }
    // Honest control: the same builder with every input succeeds and is synthetic.
    assert!(
        start()
            .solver("s", "1")
            .seed(1)
            .conditioning(conditioning())
            .build()
            .unwrap()
            .is_synthetic()
    );
    support::emit("bd-045-01-specimen-refusals.jsonl", &lines);
}

#[test]
fn specimen_property_round_trip_c1_replay_and_sibling_seeds() {
    let started = Instant::now();
    let master = master_seed(0x5bec_1000);
    let mut ids = std::collections::BTreeSet::new();
    for index in 0..CASES {
        let seed = case_seed(master, index);
        let mut rng = Rng::new(seed);
        let specimen = if index % 2 == 0 {
            random_virtual(&mut rng)
        } else {
            random_measured(&mut rng)
        };
        let specimen = if index % 5 == 0 {
            specimen.cut(&format!("cut-{index}")).unwrap()
        } else {
            specimen
        };
        let bytes = codec::encode(&specimen);
        let back: SpecimenRef = codec::decode(&bytes)
            .unwrap_or_else(|e| panic!("seed {seed}: decode refused {e:?} for {specimen:?}"));
        assert_eq!(back, specimen, "seed {seed}");
        assert_eq!(
            codec::encode(&back),
            bytes,
            "seed {seed}: re-encode differs"
        );
        // C1 replay: the same generator seed rebuilds the same specimen and id.
        let mut again = Rng::new(seed);
        let replay = if index % 2 == 0 {
            random_virtual(&mut again)
        } else {
            random_measured(&mut again)
        };
        let replay = if index % 5 == 0 {
            replay.cut(&format!("cut-{index}")).unwrap()
        } else {
            replay
        };
        assert_eq!(
            replay.id(),
            specimen.id(),
            "seed {seed}: C1 replay gave another id"
        );
        assert!(
            ids.insert(specimen.id()),
            "seed {seed}: two random specimens share an id"
        );
        // Siblings: one design, versions and conditioning, distinct seeds.
        if let Some((solvers, s, cond)) = specimen
            .virtual_binding()
            .filter(|_| specimen.parents().is_empty())
        {
            let sibling = solvers
                .iter()
                .fold(
                    SpecimenRef::virtual_specimen(specimen.design(), specimen.geometry()),
                    |b, (n, v)| b.solver(n, v),
                )
                .recipe_revision(specimen.recipe_revision())
                .conditioning(cond.segments().to_vec());
            let same = sibling.clone().seed(s).build().unwrap();
            assert_eq!(
                same.id(),
                specimen.id(),
                "seed {seed}: rebuilt sibling differs"
            );
            let other = sibling.seed(s.wrapping_add(1)).build().unwrap();
            assert_ne!(
                other.id(),
                specimen.id(),
                "seed {seed}: sibling seeds collide"
            );
        }
    }
    // Planted: bytes the encoder could not write refuse.
    let honest = codec::encode(&base());
    let mut origin = honest.clone();
    // Framed tag, formulation (8+32), route (8+32), recipe revision (8+4), then the origin byte's own frame (8).
    let at = 8 + codec::domain_tag::<SpecimenRef>().len() + 4 * 8 + 32 + 32 + 4;
    assert_eq!(origin[at], 2, "virtual origin byte");
    origin[at] = 3;
    assert!(
        codec::decode::<SpecimenRef>(&origin).is_err(),
        "origin byte 3 decoded"
    );
    let mut trailing = honest.clone();
    trailing.push(0);
    assert!(
        codec::decode::<SpecimenRef>(&trailing).is_err(),
        "trailing byte decoded"
    );
    let mut no_seed_bytes = Encoder::new();
    no_seed_bytes.str_field("org.franken-chemistry.specimen.v1");
    assert!(
        codec::decode::<SpecimenRef>(&no_seed_bytes.finish()).is_err(),
        "truncated record decoded"
    );

    let line = LogLine::check(BEAD, "specimen/round-trip-c1-replay", started)
        .input("seed", format!("seed:{master}"))
        .extra("cases", CASES.to_string())
        .extra("distinct_ids", ids.len().to_string());
    support::emit("bd-045-01-specimen-property.jsonl", &[line.render()]);
}

#[test]
fn specimen_conditioning_is_ordered_and_bound() {
    let a = SpecimenRef::virtual_specimen(design(), "film")
        .solver("s", "1")
        .seed(1)
        .conditioning(vec![wet(), hot()])
        .build()
        .unwrap();
    let b = SpecimenRef::virtual_specimen(design(), "film")
        .solver("s", "1")
        .seed(1)
        .conditioning(vec![hot(), wet()])
        .build()
        .unwrap();
    assert_ne!(a.conditioning_id(), b.conditioning_id());
    assert_ne!(a.id(), b.id(), "conditioning order enters the specimen id");
    assert_eq!(measured().conditioning_id(), None);
}
