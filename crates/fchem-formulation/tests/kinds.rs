//! BD-041.04: the formulator-native kinds and the §31.2 `PU-CONV-1` conversions, each with a receipt.
//!
//! What green does NOT prove: that `PU-CONV-1`'s conventional atomic weights are right for any real material (they are
//! the plan's [U] convention, and O = 15.999 and K = 39.098 lie outside the pinned CIAAW intervals, see
//! `conventional_o_and_k_lie_outside_the_pinned_pack_intervals`); that any datasheet value is true; or that a conversion is
//! admitted (nothing here mints a colour; `fchem-admit` does).

mod support;

use fchem_elements::table::PACK_BLAKE3_HEX;
use fchem_elements::{Rational as R, RationalInterval as I, RefusalCode};
use fchem_formulation::equivalents::{
    achieved_index, conventional_weight_checks, eq_cooh, eq_from_ew, eq_oh, eq_water, ew_nco,
    ew_oh, isocyanate_index, mass_ppm, mass_to_parts, mix_ratio_by_mass, mix_ratio_by_volume,
    parts_to_mass, pcm_capsule_loading_feed, pcm_core_loading, solids_fraction,
};
use fchem_formulation::*;
use std::time::Instant;
use support::{Log, q};

fn spec(lo: &str, hi: &str, nominal: &str) -> QuantityInput {
    QuantityInput::illustrative(
        I::new(q(lo), q(hi)).unwrap(),
        "illustrative datasheet (test)",
    )
    .unwrap()
    .with_nominal(q(nominal))
    .unwrap()
}

fn point(text: &str) -> I {
    I::point(q(text))
}

#[test]
fn pu_conv_1_constants_are_exact_derivations_from_the_conventional_weights() {
    let started = Instant::now();
    let mut log = Log::new("kinds_constants.jsonl", "BD-041.04");
    let c = pu_constants().unwrap();
    assert_eq!(c.m_koh, q("56.105"));
    assert_eq!(c.m_nco, q("42.017"));
    assert_eq!(c.m_h2o, q("18.015"));
    assert_eq!(c.m_co2, q("44.009"));
    assert_eq!(c.ew_water, q("9.0075"), "EW_water is M(H2O)/2 exactly");
    assert_eq!(c.ew_water.checked_mul(R::integer(2)).unwrap(), c.m_h2o);
    let receipt = pu_convention();
    assert_eq!(receipt.atomic_weight_pack_blake3, PACK_BLAKE3_HEX);
    assert!(
        receipt
            .applicability_predicate
            .contains("normal terrestrial")
    );
    assert_eq!(receipt.id, "PU-CONV-1");
    log.case(
        "formulation/kinds/pu-conv-1",
        "PU-CONV-1",
        true,
        None,
        "constants exact",
        started,
    );
    log.emit();
}

#[test]
fn conventional_o_and_k_lie_outside_the_pinned_pack_intervals() {
    // A finding, reported rather than fixed: the plan's O = 15.999 is below the pinned interval [15.99903, 15.99977]
    // and K = 39.098 is outside 39.0983(1). H, C and N lie inside. The convention is kept (it is the plan's [U]
    // default, §31.2) and the check is recorded per element.
    let checks = conventional_weight_checks().unwrap();
    assert_eq!(checks.len(), 5);
    for check in &checks {
        let expected_inside = !matches!(check.element.symbol(), "O" | "K");
        assert_eq!(
            check.inside_pack_interval, expected_inside,
            "{:?}: conventional {} vs pack {}",
            check.element, check.conventional, check.pack_interval
        );
        assert_eq!(
            check.pack_interval.contains(check.conventional),
            check.inside_pack_interval
        );
    }
}

#[test]
fn ew_oh_and_eq_oh_keep_the_datasheet_range() {
    // OH# equal to M(KOH) in mg gives EW = 1000 g/eq exactly.
    let one = OhNumber::new(QuantityInput::command(q("56.105"))).unwrap();
    assert_eq!(ew_oh(&one).unwrap().value, point("1000"));
    let oh = OhNumber::new(spec("108", "116", "112")).unwrap();
    let ew = ew_oh(&oh).unwrap();
    assert_eq!(
        ew.value,
        I::new(R::new(56105, 116).unwrap(), R::new(56105, 108).unwrap()).unwrap()
    );
    assert!(
        ew.value.contains(R::new(56105, 112).unwrap()),
        "interval brackets the nominal"
    );
    let eq = eq_oh(q("70"), &oh).unwrap();
    assert!(eq.value.contains(R::new(70 * 112, 56105).unwrap()));
    assert_eq!(
        eq.receipt.inputs[1].value.bounds(),
        oh.input().bounds(),
        "the range survives into the receipt"
    );
    assert_eq!(eq.receipt.convention.id, "PU-CONV-1");
    assert!(!eq.admitted() && !eq.receipt.admitted());
    // Planted: an OH number range that includes zero has no equivalent weight.
    let zero =
        OhNumber::new(QuantityInput::illustrative(I::new(q("0"), q("5")).unwrap(), "t").unwrap())
            .unwrap();
    assert!(ew_oh(&zero).is_err());
}

#[test]
fn acid_nco_and_equivalent_weight_conversions() {
    let an = AcidNumber::new(spec("1", "3", "2")).unwrap();
    assert_eq!(
        eq_cooh(q("50"), &an).unwrap().value,
        I::new(
            q("50").checked_div(q("56105")).unwrap(),
            R::new(150, 56105).unwrap()
        )
        .unwrap()
    );
    let nco = NcoContent::new(QuantityInput::command(q("21.8"))).unwrap();
    assert_eq!(
        ew_nco(&nco).unwrap().value,
        I::point(q("4201.7").checked_div(q("21.8")).unwrap())
    );
    let deoa = EquivalentWeight::new(QuantityInput::command(
        q("105.14").checked_div(R::integer(3)).unwrap(),
    ))
    .unwrap();
    let eq = eq_from_ew(q("0.5"), &deoa).unwrap();
    assert_eq!(
        eq.value,
        I::point(R::new(150, 10514).unwrap()),
        "0.5 / (105.14/3)"
    );
    // Water: two equivalents per mole.
    let water = eq_water(&QuantityInput::command(q("1.8"))).unwrap();
    let per_mole = q("1.8")
        .checked_div(q("18.015"))
        .unwrap()
        .checked_mul(R::integer(2))
        .unwrap();
    assert_eq!(water.value, I::point(per_mole));
}

#[test]
fn index_and_achieved_index_reproduce_the_committed_coating_dose() {
    let active_h = I::point(
        R::new(2228, 11221)
            .unwrap()
            .checked_add(R::new(8, 1201).unwrap())
            .unwrap(),
    );
    let nco = NcoContent::new(QuantityInput::command(q("21.8"))).unwrap();
    let dose = R::new(87151535349, 2098471270).unwrap();
    assert_eq!(
        achieved_index(dose, &nco, active_h).unwrap().value,
        point("105")
    );
    assert_eq!(
        isocyanate_index(point("1.05"), point("1")).unwrap().value,
        point("105")
    );
    // Planted: a zero active-H total has no index.
    assert!(isocyanate_index(point("1"), point("0")).is_err());
}

#[test]
fn pphp_phr_ppm_and_solids_are_exact_ratios_with_receipts() {
    let mass = parts_to_mass(q("45.7285"), q("250"), Unit::PartsPerHundredPolyol).unwrap();
    assert_eq!(
        mass.value,
        I::point(q("45.7285").checked_mul(q("2.5")).unwrap())
    );
    let parts = mass_to_parts(mass.value.lo(), q("250"), Unit::PartsPerHundredPolyol).unwrap();
    assert_eq!(
        parts.value,
        point("45.7285"),
        "pphp -> mass -> pphp is exact"
    );
    assert!(parts_to_mass(q("1"), q("100"), Unit::PartsPerHundredResin).is_ok());
    assert!(
        parts_to_mass(q("1"), q("100"), Unit::Grams).is_err(),
        "only pphp/phr are parts units"
    );
    let ppm = mass_ppm(q("0.05"), q("120.11")).unwrap();
    assert_eq!(
        ppm.value,
        I::point(q("50000").checked_div(q("120.11")).unwrap())
    );
    let solids = solids_fraction(q("80.11"), q("120.11")).unwrap();
    assert_eq!(
        solids.value,
        I::point(q("80.11").checked_div(q("120.11")).unwrap())
    );
    assert!(
        solids_fraction(q("130"), q("120.11")).is_err(),
        "solids above the total refuse"
    );
    for c in [&mass, &parts, &ppm, &solids] {
        assert_eq!(c.receipt.convention.id, "PU-CONV-1");
    }
}

#[test]
fn mix_ratio_by_volume_needs_both_densities_at_one_temperature() {
    let started = Instant::now();
    let mut log = Log::new("kinds_mix_ratio.jsonl", "BD-041.04");
    let by_mass = mix_ratio_by_mass(q("120.11"), q("41.53")).unwrap();
    assert_eq!(
        by_mass.value,
        I::point(q("120.11").checked_div(q("41.53")).unwrap())
    );
    let rho_a = Density::new(spec("1.00", "1.04", "1.02"), q("298.15")).unwrap();
    let rho_b = Density::new(spec("1.10", "1.14", "1.12"), q("298.15")).unwrap();
    let rho_b_hot = Density::new(spec("1.10", "1.14", "1.12"), q("323.15")).unwrap();
    let refused = mix_ratio_by_volume(q("120.11"), q("41.53"), Some(&rho_a), None).unwrap_err();
    assert_eq!(refused.code, RefusalCode::MissingAxis);
    let refused_t =
        mix_ratio_by_volume(q("120.11"), q("41.53"), Some(&rho_a), Some(&rho_b_hot)).unwrap_err();
    assert_eq!(refused_t.code, RefusalCode::MissingAxis);
    let ratio = mix_ratio_by_volume(q("120.11"), q("41.53"), Some(&rho_a), Some(&rho_b)).unwrap();
    assert!(
        ratio.value.lo() < ratio.value.hi(),
        "density ranges give an interval, never a point"
    );
    let at_nominal = q("120.11")
        .checked_div(q("1.02"))
        .unwrap()
        .checked_div(q("41.53").checked_div(q("1.12")).unwrap())
        .unwrap();
    assert!(ratio.value.contains(at_nominal));
    log.case(
        "formulation/kinds/mix-ratio-volume",
        "missing density",
        true,
        Some(refused.code.as_str()),
        "refused without both densities",
        started,
    );
    log.emit();
}

#[test]
fn a_nominal_is_labelled_and_never_a_midpoint() {
    let bare = QuantityInput::illustrative(I::new(q("108"), q("116")).unwrap(), "t").unwrap();
    let refused = bare.at_nominal().unwrap_err();
    assert_eq!(
        refused.code,
        RefusalCode::UnstatedUncertainty,
        "no nominal, no midpoint"
    );
    assert!(
        bare.clone().with_nominal(q("120")).is_err(),
        "nominal outside the range"
    );
    let labelled = bare.with_nominal(q("112")).unwrap();
    assert_eq!(
        labelled.bounds(),
        I::new(q("108"), q("116")).unwrap(),
        "the range is kept"
    );
    assert_eq!(labelled.at_nominal().unwrap().bounds(), point("112"));
    assert_eq!(
        labelled.at_nominal().unwrap().kind(),
        InputKind::Illustrative
    );
    assert_eq!(QuantityInput::command(q("70")).nominal(), Some(q("70")));
}

#[test]
fn pcm_loading_on_the_feed_basis_and_core_loading() {
    let feed = pcm_capsule_loading_feed(q("15"), q("164.3285")).unwrap();
    assert_eq!(
        feed.value,
        I::point(q("15").checked_div(q("164.3285")).unwrap())
    );
    assert!(
        pcm_capsule_loading_feed(q("200"), q("164.3285")).is_err(),
        "capsule above the feed total"
    );
    let core = CoreMassFraction::new(spec("0.80", "0.90", "0.85")).unwrap();
    let cap = I::new(q("0.0933"), q("0.0938")).unwrap();
    let loading = pcm_core_loading(cap, &core).unwrap();
    assert_eq!(
        loading.value,
        I::new(
            q("0.0933").checked_mul(q("0.80")).unwrap(),
            q("0.0938").checked_mul(q("0.90")).unwrap()
        )
        .unwrap()
    );
    assert!(
        CoreMassFraction::new(spec("0.8", "1.2", "0.9")).is_err(),
        "core fraction above 1"
    );
}

#[test]
fn units_keep_their_sr0_spellings() {
    assert_eq!(Unit::Grams.symbol(), "g");
    assert_eq!(Unit::MilligramsKohPerGram.symbol(), "mg KOH/g");
    assert_eq!(Unit::MassPercent.symbol(), "mass %");
    assert_eq!(Unit::GramsPerEquivalent.symbol(), "g/eq");
    assert_eq!(Unit::Equivalents.symbol(), "eq");
    assert_eq!(Unit::Index.symbol(), "index");
}

fn peo_spec() -> fchem_polymer::PolymerSpec {
    use fchem_molgraph::read_smiles;
    use fchem_polymer::*;
    let typed = |psmiles: &str, types: &[SiteType]| {
        let molecule = read_smiles(psmiles).unwrap();
        let sites = molecule.graph().attachment_sites();
        (
            molecule,
            sites
                .into_iter()
                .zip(types.iter().copied())
                .collect::<Vec<_>>(),
        )
    };
    let (unit, unit_sites) = typed("*CCO*", &[SiteType::Lt, SiteType::Gt]);
    let (h, h_sites) = typed("*[H]", &[SiteType::Lt]);
    let (oh, oh_sites) = typed("*O", &[SiteType::Gt]);
    PolymerSpec::new(
        vec![RepeatUnit::new(unit, unit_sites).unwrap()],
        Architecture::Linear,
        EndGroups::Stated(vec![
            EndGroup::new(h, h_sites).unwrap(),
            EndGroup::new(oh, oh_sites).unwrap(),
        ]),
        Mwd::new(
            MwdBasis::Number,
            MwdForm::Parametric {
                family: ParametricFamily::SchulzZimm,
                moments: Moments::MnMw {
                    mn: MolarMass::exact(q("2000")),
                    mw: MolarMass::exact(q("2200")),
                },
            },
        )
        .unwrap(),
    )
    .unwrap()
}

#[test]
fn functionality_comes_from_the_polymer_artefacts_only() {
    use fchem_formulation::equivalents::{
        functionality_distribution, functionality_group_weighted, functionality_number_average,
        functionality_number_from_distribution,
    };
    let spec = peo_spec();
    let ew = EquivalentWeight::new(QuantityInput::command(q("1000"))).unwrap();
    assert_eq!(
        functionality_number_average(&spec, &ew).unwrap().value,
        point("2"),
        "f = M_n / EW"
    );
    // Planted: a linear spec has no distribution artefact, so no f_w is inferred from an average (PD-64).
    assert_eq!(
        functionality_distribution(&spec).unwrap_err().code,
        RefusalCode::MissingAxis
    );
    let half = R::new(1, 2).unwrap();
    let distribution =
        fchem_polymer::FunctionalityDistribution::new([(2, half), (3, half)]).unwrap();
    assert_eq!(
        functionality_number_from_distribution(&distribution)
            .unwrap()
            .value,
        point("2.5")
    );
    // f_w = (4·½ + 9·½) / 2.5 = 2.6; a mass- or number-weighted average would give 2.5.
    let fw = functionality_group_weighted(&distribution).unwrap();
    assert_eq!(fw.value, point("2.6"));
    assert_eq!(
        fw.receipt.inputs.len(),
        2,
        "the receipt names every number fraction"
    );
}
