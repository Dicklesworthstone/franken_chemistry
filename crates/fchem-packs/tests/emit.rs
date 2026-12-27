//! BD-052.08: one `material-tsv-v1` emit and its `NormalizedPack` round trip, byte-identical; destination-invariant
//! bytes (INV-DATA-06); a named consumer (INV-DATA-07); nothing written into FrankenSim's tree (NL-03).
//!
//! Green does NOT prove: that FrankenSim's own xtask compiles these TSVs to the same bytes (G-DATA-05; BD-181), or
//! that packs using records outside the M0 subset (curves, joint statistics, semantic quantity kinds) emit: they are
//! refused with FCHEM-DATA-EMIT-FAMILY-LIMIT.

mod support;

use fchem_packs::Rule;
use fchem_packs::emit::material_tsv::{self, TsvFiles};
use fchem_packs::emit::{CARD_FILE, emit, place};
use fchem_packs::import::{self, SEED_TG_PACKS};
use fchem_packs::licence::LicenseTier;
use fchem_registry::{Chemistry, FormulationId, MaterialState, PhaseTag, ProcessRouteId};
use std::path::PathBuf;
use std::time::Instant;
use support::{
    CASES, Line, Rng, b3, case_seed, emit as emit_log, master_seed, material, measured,
    random_scalars, request, scratch, tree, workspace,
};

/// Property: for seeded fixture packs, TSV → NormalizedPack → TSV is byte-identical, and so is the compiled pack.
#[test]
fn emit_normalized_pack_emit_is_byte_identical() {
    let started = Instant::now();
    let master = master_seed(0x5eed_0052_0008);
    for case in 0..CASES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let id = format!("fchem-rt-p{case}");
        let m = material(
            &id,
            "round-trip source",
            "CC-BY-4.0",
            &random_scalars(&mut rng),
        );
        let first = material_tsv::write(&m).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        let read = material_tsv::read(&first).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        let second = material_tsv::write(&read).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        assert_eq!(first, second, "seed {seed}");
        let again = material_tsv::read(&second).expect("re-read");
        assert_eq!(read.pack.to_bytes(), again.pack.to_bytes(), "seed {seed}");
        // The compiled bytes decode back to the same pack.
        let bytes = read.pack.to_bytes();
        let decoded =
            fs_matdb::NormalizedPack::from_bytes_verified(read.pack.content_hash(), &bytes)
                .expect("decode");
        assert_eq!(decoded, read.pack, "seed {seed}");
    }
    let line = Line::check("BD-052.08", "emit/round-trip-property", started)
        .seed(master)
        .extra("cases", CASES.to_string())
        .render();
    emit_log("bd052_08_property.jsonl", &[line]);
}

fn frankensim() -> PathBuf {
    let home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cargo")));
    import::locate_frankensim(
        &workspace(),
        std::env::var_os("FCHEM_FRANKENSIM_ROOT").map(PathBuf::from),
        home,
    )
    .expect("pinned FrankenSim checkout")
}

/// The finite M0 fixture set: the four seed Tg packs read under the default, re-emitted and re-read.
#[test]
fn seed_packs_round_trip_and_emit_identically_to_every_destination() {
    let started = Instant::now();
    let fs = frankensim();
    let mut lines = Vec::new();
    for (i, (id, ..)) in SEED_TG_PACKS.iter().enumerate() {
        let seed = import::read_seed_pack(&fs, id).expect(id);
        let first = material_tsv::write(&seed.material).expect("write");
        let second =
            material_tsv::write(&material_tsv::read(&first).expect("read")).expect("write again");
        assert_eq!(first, second, "{id}");
        // Emit under an fchem id with a material-card pack, place into two destinations, compare every byte.
        let fchem_id = format!("fchem-seed-tg{i}");
        let mut m = seed.material.clone();
        m.header.pack_id = fchem_id.clone();
        let m = material_tsv::read(&material_tsv::write(&m).expect("rename"))
            .expect("renamed pack reads");
        let mut req = request(&fchem_id, m, measured(9), LicenseTier::OpenRedistributable);
        req.card_state = Some(MaterialState::new(
            Chemistry::Formulation(FormulationId::from_full_bytes([i as u8 + 1; 32])),
            PhaseTag::parse("cured-network").expect("vocabulary tag"),
            ProcessRouteId::from_full_bytes([0x42; 32]),
        ));
        let pack = emit(&req).expect("emit");
        assert!(
            pack.files.contains_key(CARD_FILE),
            "FSMCDPK emitted with a material state"
        );
        let card = fs_matdb::NormalizedMaterialCardPack::from_bytes(&pack.files[CARD_FILE])
            .expect("card decodes");
        assert_eq!(card.pack_id(), fchem_id);
        let again = emit(&req).expect("emit twice");
        assert_eq!(again, pack, "{id}: emit is a function of the request");
        let (a, b) = (
            scratch("emit-dest-a").join("data/chemdb"),
            scratch("emit-dest-b").join("x/y/data/chemdb"),
        );
        let da = place(&pack, &a).expect("place a");
        let db = place(&pack, &b).expect("place b");
        assert_eq!(
            tree(&da),
            tree(&db),
            "{id}: bytes depend on the destination"
        );
        assert_eq!(
            tree(&da),
            pack.files,
            "{id}: placed bytes are the emitted bytes"
        );
        lines.push(
            Line::check("BD-052.08", format!("emit/seed/{id}"), started)
                .input("tsv", b3(&first.files["properties.tsv"]))
                .input("compiled", b3(&pack.files["pack.bin"]))
                .input("composite", b3(&pack.files["COMPOSITE"]))
                .input("card", b3(&pack.files[CARD_FILE]))
                .render(),
        );
    }
    emit_log("bd052_08_seed.jsonl", &lines);
}

#[test]
fn emit_without_consumer_or_into_frankensim_is_refused() {
    let started = Instant::now();
    let m = material(
        "fchem-x-consumer",
        "src",
        "CC-BY-4.0",
        &[support::Scalar::new("density", "1000", "kg/m3")],
    );
    let mut req = request(
        "fchem-x-consumer",
        m,
        measured(1),
        LicenseTier::OpenRedistributable,
    );
    req.consumer = "  ".to_owned();
    let no_consumer = emit(&req).expect_err("no consumer");
    assert_eq!(no_consumer.rule, Rule::ConsumerMissing);
    req.consumer = "fs-matdb material card".to_owned();
    let pack = emit(&req).expect("honest control");
    let ws = scratch("emit-nl03");
    let mut lines = Vec::new();
    for target in [
        "frankensim/data/matdb",
        "deps/frankensim-35f74e1/dca8bbb/data/matdb/seed-v1",
        "vendor/data/matdb",
    ] {
        let refusal = place(&pack, &ws.join(target)).expect_err(target);
        assert_eq!(refusal.rule, Rule::FrankensimTree, "{target}");
        assert!(tree(&ws).is_empty(), "{target}: something was written");
        lines.push(
            Line::check("BD-052.08", format!("emit/nl-03/{target}"), started)
                .input("composite", b3(&pack.files["COMPOSITE"]))
                .refused(&refusal)
                .render(),
        );
    }
    lines.push(
        Line::check("BD-052.08", "emit/consumer-missing", started)
            .input("request", b3(req.material.header.pack_id.as_bytes()))
            .refused(&no_consumer)
            .render(),
    );
    emit_log("bd052_08_refusals.jsonl", &lines);
}

#[test]
fn records_outside_the_m0_subset_refuse_with_family_limit() {
    let t = support::tsv(
        "fchem-x-curve",
        "src",
        "CC-BY-4.0",
        &[support::Scalar::new("density", "1000", "kg/m3")],
    );
    let mut files = t.files.clone();
    let mut src = String::from_utf8(files["properties.tsv"].clone()).expect("utf8");
    src.push_str("curve\tc9\to0\tdensity\ttemperature\tK\tkg/m3\tlinear\t1:2\n");
    files.insert("properties.tsv".to_owned(), src.into_bytes());
    let refusal = material_tsv::read(&TsvFiles { files }).expect_err("curve record");
    assert_eq!(refusal.code(), Some("FCHEM-DATA-EMIT-FAMILY-LIMIT"));
    let mut files = t.files.clone();
    let bad = String::from_utf8(files["properties.tsv"].clone())
        .expect("utf8")
        .replace("1000\tkg/m3", "1000\tfurlong");
    files.insert("properties.tsv".to_owned(), bad.into_bytes());
    assert_eq!(
        material_tsv::read(&TsvFiles { files })
            .expect_err("unit")
            .code(),
        Some("FCHEM-DATA-EMIT-GRAMMAR")
    );
}

#[test]
fn multi_observation_scalar_sorts_and_deduplicates_observation_ids() {
    // Distinct pack IDs vary source_hash and therefore flip ObservationId BLAKE3 order
    // between o0 and o1 across seeds; material_tsv::read must canonicalize in ObservationId
    // order (not TSV label order) and deduplicate identical-content aliases.
    for idx in 0..16 {
        let id = format!("fchem-multi-obs-{idx}");
        let mut files = support::tsv(
            &id,
            &format!("multi-obs source {idx}"),
            "CC-BY-4.0",
            &[support::Scalar::new("contact_temperature", "305", "K").stated("1", "K")],
        );
        let src = String::from_utf8(files.files["properties.tsv"].clone()).expect("utf8");
        let replaced = src
            .replace(
                "observation\to0\tspecimen 0\tmethod 0\tnone",
                "observation\to0\tspecimen 0\tmethod 0\tfirst\nobservation\to1\tspecimen 0\tmethod 0\tsecond",
            )
            .replace("scalar\tc0\to0\t", "scalar\tc0\to0,o1\t");
        files
            .files
            .insert("properties.tsv".to_owned(), replaced.into_bytes());
        let read = material_tsv::read(&files).unwrap_or_else(|e| panic!("{id}: {e}"));
        let claims: Vec<_> = read.pack.claims().claims_ordered().collect();
        assert_eq!(claims.len(), 1, "{id}");
        assert_eq!(claims[0].1.observations.len(), 2, "{id}");
        assert!(
            claims[0].1.observations[0] < claims[0].1.observations[1],
            "{id}: observation ids must be strictly increasing"
        );
        let written = material_tsv::write(&read).expect("write");
        let reread = material_tsv::read(&written).expect("re-read");
        let written_again = material_tsv::write(&reread).expect("write again");
        assert_eq!(written, written_again, "{id}: canonical TSV round-trip");
        let reread_again = material_tsv::read(&written_again).expect("re-read again");
        assert_eq!(
            reread.pack.to_bytes(),
            reread_again.pack.to_bytes(),
            "{id}: canonical compiled round-trip bytes"
        );
    }

    // Two distinct TSV aliases with identical (specimen, method, caveats) collapse to one ObservationId.
    let mut alias_files = support::tsv(
        "fchem-multi-obs-alias",
        "alias source",
        "CC-BY-4.0",
        &[support::Scalar::new("contact_temperature", "305", "K").stated("1", "K")],
    );
    let src = String::from_utf8(alias_files.files["properties.tsv"].clone()).expect("utf8");
    let replaced = src
        .replace(
            "observation\to0\tspecimen 0\tmethod 0\tnone",
            "observation\to0\tspecimen 0\tmethod 0\tsame\nobservation\to1\tspecimen 0\tmethod 0\tsame",
        )
        .replace("scalar\tc0\to0\t", "scalar\tc0\to0,o1\t");
    alias_files
        .files
        .insert("properties.tsv".to_owned(), replaced.into_bytes());
    let deduped = material_tsv::read(&alias_files).expect("duplicate-content aliases deduplicate");
    let claims: Vec<_> = deduped.pack.claims().claims_ordered().collect();
    assert_eq!(claims[0].1.observations.len(), 1);
}

#[test]
fn mapped_validity_axis_collision_refuses_while_distinct_and_cross_claim_aliases_parse() {
    use std::fmt::Write as _;

    let v3_with_axes =
        |pack_id: &str, scalars: &[support::Scalar], axes: &[(&str, &str, &str)]| -> TsvFiles {
            let mut files = support::tsv(pack_id, "axis mapping source", "CC-BY-4.0", scalars);
            let mut manifest = String::from_utf8(files.files["manifest.tsv"].clone())
                .expect("utf8")
                .replace(
                    "frankensim.matdb-manifest.v1",
                    "frankensim.matdb-manifest.v3",
                );
            for (source, target, kind) in axes {
                let _ = writeln!(manifest, "axis\t{source}\t{target}\t{kind}");
            }
            files
                .files
                .insert("manifest.tsv".to_owned(), manifest.into_bytes());
            files
        };

    // Two distinct source axes on one scalar mapped to the same target must refuse.
    let two_mapped = v3_with_axes(
        "fchem-axis-two-mapped",
        &[support::Scalar::new("density", "1000", "kg/m3")
            .within("t_a", "280", "300", "K")
            .within("t_b", "310", "330", "K")],
        &[
            ("t_a", "temperature", "absolute-temperature"),
            ("t_b", "temperature", "absolute-temperature"),
        ],
    );
    let err = material_tsv::read(&two_mapped).expect_err("two mapped aliases on one claim");
    assert_eq!(err.rule, Rule::EmitGrammar);
    let reason = &err.reason;
    assert!(
        reason.contains("duplicate validity axis"),
        "unexpected reason: {reason}"
    );

    // One mapped source axis plus the implicit target name on one scalar must refuse.
    let mapped_and_implicit = v3_with_axes(
        "fchem-axis-mapped-implicit",
        &[support::Scalar::new("density", "1000", "kg/m3")
            .within("t_a", "280", "300", "K")
            .within("temperature", "310", "330", "K")],
        &[("t_a", "temperature", "absolute-temperature")],
    );
    let err = material_tsv::read(&mapped_and_implicit)
        .expect_err("mapped and implicit axis on one claim");
    assert_eq!(err.rule, Rule::EmitGrammar);
    let reason = &err.reason;
    assert!(
        reason.contains("duplicate validity axis"),
        "unexpected reason: {reason}"
    );

    // Honest distinct mapped axes on one scalar parse and retain both bounds.
    let distinct = v3_with_axes(
        "fchem-axis-distinct",
        &[support::Scalar::new("density", "1000", "kg/m3")
            .within("t_a", "280", "300", "K")
            .within("p_a", "100", "200", "kPa")],
        &[
            ("t_a", "temperature", "absolute-temperature"),
            ("p_a", "pressure", "pressure"),
        ],
    );
    let parsed = material_tsv::read(&distinct).expect("distinct mapped axes parse");
    let claims: Vec<_> = parsed.pack.claims().claims_ordered().collect();
    assert_eq!(claims.len(), 1);
    assert_eq!(
        claims[0].1.validity.bound("temperature"),
        Some((280.0, 300.0))
    );
    assert_eq!(
        claims[0].1.validity.bound("pressure"),
        Some((100_000.0, 200_000.0))
    );

    // Aliases mapping to the same target on separate claims parse without collision.
    let separate_claims = v3_with_axes(
        "fchem-axis-separate-claims",
        &[
            support::Scalar::new("density", "1000", "kg/m3").within("t_a", "280", "300", "K"),
            support::Scalar::new("density", "990", "kg/m3").within("t_b", "310", "330", "K"),
        ],
        &[
            ("t_a", "temperature", "absolute-temperature"),
            ("t_b", "temperature", "absolute-temperature"),
        ],
    );
    let parsed = material_tsv::read(&separate_claims).expect("separate-claim aliases parse");
    let bounds: Vec<_> = parsed
        .pack
        .claims()
        .claims_ordered()
        .map(|(_, c)| c.validity.bound("temperature"))
        .collect();
    assert_eq!(bounds.len(), 2);
    assert!(bounds.contains(&Some((280.0, 300.0))));
    assert!(bounds.contains(&Some((310.0, 330.0))));
}

#[test]
fn material_validity_underflow_and_signed_zero_refuse_while_positive_zero_exponent_parses() {
    // The smallest scale here is 10^-24. Both source bounds fit as nonzero
    // normal f64s, but multiplying by that scale would turn them into zeros.
    let read = |lo, hi, unit| {
        material_tsv::read(&support::tsv(
            "fchem-validity-zero",
            "zero control",
            "CC-BY-4.0",
            &[support::Scalar::new("density", "1000", "kg/m3").within("range", lo, hi, unit)],
        ))
    };
    for (lo, hi, unit, rule) in [
        ("1e-301", "2e-301", "pm^2", Rule::Overflow),
        ("+1e-400", "300", "K", Rule::EmitGrammar),
        ("-0.0", "300", "K", Rule::EmitGrammar),
    ] {
        assert_eq!(read(lo, hi, unit).expect_err(lo).rule, rule);
    }
    let parsed = read("+0.0e-400", "+0e+0", "pm^2").expect("true zero");
    let claims: Vec<_> = parsed.pack.claims().claims_ordered().collect();
    assert_eq!(claims.len(), 1);
    let (lo, hi) = claims[0].1.validity.bound("range").expect("range");
    assert_eq!((lo.to_bits(), hi.to_bits()), (0, 0));
}

#[test]
fn composite_unit_dimensions_past_twelve_round_trip_while_single_factor_m13_refuses() {
    for (pack_id, unit) in [
        ("fchem-unit-roundtrip-w5", "W^5"),
        ("fchem-unit-roundtrip-m7m6", "m^7*m^6"),
    ] {
        let raw = support::tsv(
            pack_id,
            "composite exponent round-trip",
            "CC-BY-4.0",
            &[support::Scalar::new("composite_metric", "2", unit)
                .stated("0.25", unit)
                .within("range", "1", "3", unit)],
        );
        let read = material_tsv::read(&raw).unwrap_or_else(|e| panic!("{unit} read: {e}"));
        let written = material_tsv::write(&read).expect("write");
        let reread = material_tsv::read(&written).unwrap_or_else(|e| panic!("{unit} re-read: {e}"));

        let first_claims: Vec<_> = read.pack.claims().claims_ordered().collect();
        let reread_claims: Vec<_> = reread.pack.claims().claims_ordered().collect();
        assert_eq!(first_claims.len(), 1, "{unit}");
        assert_eq!(reread_claims.len(), 1, "{unit}");
        assert_eq!(reread_claims[0].1.key, first_claims[0].1.key, "{unit}: key");
        assert_eq!(
            reread_claims[0].1.value, first_claims[0].1.value,
            "{unit}: value"
        );
        assert_eq!(
            reread_claims[0].1.validity, first_claims[0].1.validity,
            "{unit}: validity"
        );
        assert_eq!(
            reread_claims[0].1.uncertainty, first_claims[0].1.uncertainty,
            "{unit}: uncertainty"
        );

        let written_again = material_tsv::write(&reread).expect("write again");
        assert_eq!(written, written_again, "{unit}: canonical TSV round-trip");
        let reread_again = material_tsv::read(&written_again).expect("re-read again");
        assert_eq!(
            reread.pack.to_bytes(),
            reread_again.pack.to_bytes(),
            "{unit}: canonical compiled round-trip bytes"
        );
    }

    // The compact source fits the wire format. Its power-by-power SI
    // expansion is 67 bytes, so a writer cannot return it as valid TSV.
    let raw = support::tsv(
        "fchem-unit-long-expansion",
        "large composite",
        "CC-BY-4.0",
        &[support::Scalar::new("composite_metric", "2", "W^12*W^12")],
    );
    let large = material_tsv::read(&raw).expect("two legal factors");
    let err = material_tsv::write(&large).expect_err("overlong SI expansion");
    assert_eq!(err.rule, Rule::EmitGrammar);

    // A single factor exponent past ±12 must still refuse as input on both validity and scalar.
    for (pack_id, scalar) in [
        (
            "fchem-unit-refuse-m13-validity",
            support::Scalar::new("density", "1000", "kg/m3").within("range", "1", "3", "m^13"),
        ),
        (
            "fchem-unit-refuse-m13-scalar",
            support::Scalar::new("composite_metric", "2", "m^13").stated("0.25", "m^13"),
        ),
    ] {
        let raw = support::tsv(
            pack_id,
            "single-factor exponent cap",
            "CC-BY-4.0",
            &[scalar],
        );
        let err = material_tsv::read(&raw).expect_err("single factor m^13 must refuse");
        assert_eq!(err.rule, Rule::EmitGrammar, "{pack_id}");
    }
}
