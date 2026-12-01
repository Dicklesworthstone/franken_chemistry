//! BD-052.09: G-DATA-01 LAUNDER on the emit path. A Computed or Calibrated value emitted as a `material-tsv-v1`
//! observation scalar blocks the pack with FCHEM-DATA-ROLE-DESTINATION; a measured card emits and round-trips.
//!
//! Green does NOT prove: that every NL-01…NL-05/NL-08 rule is enforced (this slice covers the origin/role lint, the
//! sidecar origin field, consumer and destination); that a Measured origin's observation exists (the fixture door
//! issues it; BD-151 owns the production issuer); or G-DATA-01 on any other emit family.

mod support;

use fchem_claim::origin::OriginClass;
use fchem_packs::Rule;
use fchem_packs::emit::{emit, material_tsv};
use fchem_packs::licence::LicenseTier;
use fchem_packs::pack::PackRole;
use std::time::Instant;
use support::{
    CASES, Line, Rng, b3, calibrated, case_seed, computed, emit as emit_log, master_seed, material,
    measured, random_scalars, request,
};

#[test]
fn rung_output_emitted_as_observation_scalar_blocks_the_pack() {
    let started = Instant::now();
    let mut lines = Vec::new();
    for (name, origin) in [("computed", computed(2)), ("calibrated", calibrated(4))] {
        for role in [PackRole::Observation, PackRole::Reference] {
            let m = material(
                "fchem-launder-x",
                "rung output",
                "CC-BY-4.0",
                &[support::Scalar::new("density", "998.2", "kg/m3")],
            );
            let mut req = request(
                "fchem-launder-x",
                m,
                origin.clone(),
                LicenseTier::OpenRedistributable,
            );
            req.role = role;
            let refusal = emit(&req).expect_err(name);
            assert_eq!(
                refusal.code(),
                Some("FCHEM-DATA-ROLE-DESTINATION"),
                "{name} as {}",
                role.as_str()
            );
            lines.push(
                Line::check(
                    "BD-052.09",
                    format!("launder/planted/{name}/{}", role.as_str()),
                    started,
                )
                .input("origin", b3(&origin.encode()))
                .refused(&refusal)
                .render(),
            );
        }
    }
    // A computed value is no calibrated card either; a measured value is not a calibrated card.
    let m = material(
        "fchem-launder-y",
        "fit",
        "CC-BY-4.0",
        &[support::Scalar::new("density", "1", "kg/m3")],
    );
    let mut req = request(
        "fchem-launder-y",
        m,
        computed(6),
        LicenseTier::OpenRedistributable,
    );
    req.role = PackRole::CalibratedModel;
    assert_eq!(
        emit(&req).expect_err("computed card").rule,
        Rule::RoleDestination
    );
    req.origin = measured(6);
    assert_eq!(
        emit(&req).expect_err("measured card").rule,
        Rule::RoleDestination
    );
    req.origin = calibrated(6);
    emit(&req).expect("honest calibrated card");
    emit_log("bd052_09_planted.jsonl", &lines);
}

#[test]
fn measured_card_emits_and_round_trips() {
    let started = Instant::now();
    let scalars = [
        support::Scalar::new("glass_transition_temperature", "323.15", "K").stated("2", "K"),
        support::Scalar::new("density", "1070", "kg/m3").within("temperature", "290", "300", "K"),
    ];
    let m = material(
        "fchem-rosin-measured",
        "measured source",
        "CC-BY-4.0",
        &scalars,
    );
    let pack = emit(&request(
        "fchem-rosin-measured",
        m.clone(),
        measured(8),
        LicenseTier::OpenRedistributable,
    ))
    .expect("measured card emits");
    let sidecar = std::str::from_utf8(&pack.files["sidecar.tsv"]).expect("utf8");
    assert!(sidecar.contains("origin\tMeasured\n"), "{sidecar}");
    let mut files = std::collections::BTreeMap::new();
    for name in ["manifest.tsv", "properties.tsv"] {
        files.insert(name.to_owned(), pack.files[name].clone());
    }
    let read = material_tsv::read(&material_tsv::TsvFiles { files }).expect("emitted TSV reads");
    assert_eq!(
        read.pack.to_bytes(),
        pack.files["pack.bin"],
        "the compiled part is the TSV's reading"
    );
    assert_eq!(
        material_tsv::write(&read).expect("write"),
        material_tsv::write(&m).expect("write")
    );
    let line = Line::check("BD-052.09", "launder/honest/measured", started)
        .input("compiled", b3(&pack.files["pack.bin"]))
        .input("sidecar", b3(sidecar.as_bytes()))
        .render();
    emit_log("bd052_09_honest.jsonl", &[line]);
}

/// Property: over seeded claims and origins, the emit path accepts only Measured-origin values as observation scalars.
#[test]
fn only_measured_origins_emit_as_observation_scalars() {
    let started = Instant::now();
    let master = master_seed(0x5eed_0052_0009);
    let mut seen = [0u64; 3];
    for case in 0..CASES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let b = rng.below(200) as u8;
        let origin = match rng.below(3) {
            0 => computed(b),
            1 => calibrated(b),
            _ => measured(b),
        };
        let class = origin.class();
        seen[class as usize] += 1;
        let id = format!("fchem-launder-p{case}");
        let m = material(
            &id,
            "property source",
            "CC-BY-4.0",
            &random_scalars(&mut rng),
        );
        let mut req = request(&id, m, origin, LicenseTier::OpenRedistributable);
        req.role = if rng.chance(50) {
            PackRole::Observation
        } else {
            PackRole::Reference
        };
        match emit(&req) {
            Ok(_) => assert_eq!(
                class,
                OriginClass::Measured,
                "seed {seed}: {} emitted",
                class.as_str()
            ),
            Err(e) => {
                assert_ne!(
                    class,
                    OriginClass::Measured,
                    "seed {seed}: measured refused: {e}"
                );
                assert_eq!(e.code(), Some("FCHEM-DATA-ROLE-DESTINATION"), "seed {seed}");
            }
        }
    }
    assert!(seen.iter().all(|&n| n > 0), "{seen:?}");
    let line = Line::check("BD-052.09", "launder/property", started)
        .seed(master)
        .extra("cases", CASES.to_string())
        .extra("origins", format!("[{},{},{}]", seen[0], seen[1], seen[2]))
        .render();
    emit_log("bd052_09_property.jsonl", &[line]);
}
