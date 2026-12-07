//! Mobile-bin support and nonreacting reservoir accounting.
use std::collections::BTreeMap;

use fchem_claim::slot::{AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame};
use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::migration::ConstantDiffusion;
use fchem_rung_meso::migration::inventory::{
    Face, MassLedger, MobileOrigin, MobileSpecies, MobileSpeciesInventory, Reservoir,
};

fn r(value: &str) -> Rational {
    value.parse().unwrap()
}

fn bounds(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(r(lo), r(hi)).unwrap()
}

fn diffusion() -> ConstantDiffusion {
    ConstantDiffusion::new(
        DiffusionSpec::new(
            DiffusionKind::FickMutual,
            FluxFrame::Polymer,
            ConcentrationBasis::MassPerCurrentVolume,
            ["T", "c", "state"]
                .into_iter()
                .map(|axis| AxisId::new(axis).unwrap())
                .collect(),
        )
        .unwrap(),
        QuantityInput::illustrative(
            bounds("1/10000000000000", "1/10000000000000"),
            "synthetic mutual-D control",
        )
        .unwrap(),
        bounds("290", "310"),
        bounds("0", "10000"),
        "fixed cured film".into(),
        "synthetic constant over the declared T,c,state support".into(),
    )
    .unwrap()
}

fn bin(id: &str, origin: MobileOrigin, lo: &str, hi: &str) -> MobileSpecies {
    MobileSpecies::new(
        id,
        origin,
        bounds(lo, hi),
        diffusion(),
        "declared inert fragment-size/chemistry bin, not identified monomers",
        "no reaction or stoichiometric binding is booked",
    )
    .unwrap()
}

#[test]
fn three_chemical_bins_and_additive_keep_distinct_mass_bases_and_sources() {
    let inventory = MobileSpeciesInventory::new(
        r("2"),
        bounds("1/10", "1/10"),
        vec![
            bin("polyol-derived", MobileOrigin::ChemicalSol, "1/50", "1/50"),
            bin(
                "mixed-fragments",
                MobileOrigin::ChemicalSol,
                "3/100",
                "3/100",
            ),
            bin("iso-derived", MobileOrigin::ChemicalSol, "1/20", "1/20"),
            bin("slip-additive", MobileOrigin::Additive, "1/5", "1/5"),
        ],
        "network shares with explicit fragment assumptions plus formulation additive",
    )
    .unwrap();
    assert_eq!(inventory.film_mass_kg(), r("2"));
    assert_eq!(inventory.chemical_sol_mass_kg(), bounds("1/10", "1/10"));
    assert_eq!(
        inventory.chemical_sol_fraction().unwrap(),
        bounds("1/20", "1/20")
    );
    assert_eq!(inventory.species().len(), 4);
    assert!(!inventory.is_underidentified());
    assert!(inventory.source().contains("formulation additive"));
    let additive = inventory
        .species()
        .iter()
        .find(|b| b.id() == "slip-additive")
        .unwrap();
    assert_eq!(additive.origin(), MobileOrigin::Additive);
    assert_eq!(additive.bulk_mass_kg(), bounds("1/5", "1/5"));
    assert!(
        additive
            .bin_assumption()
            .contains("not identified monomers")
    );
    assert!(additive.nonreacting_source().contains("no reaction"));
}

#[test]
fn shared_sol_total_tightens_marginals_without_losing_declared_support() {
    let inventory = MobileSpeciesInventory::new(
        r("1"),
        bounds("3/100", "1/25"),
        vec![
            bin("a", MobileOrigin::ChemicalSol, "1/100", "9/100"),
            bin("b", MobileOrigin::ChemicalSol, "1/100", "9/100"),
        ],
        "unknown two-bin split constrained by extraction chemistry",
    )
    .unwrap();
    for species in inventory.species() {
        assert_eq!(species.bulk_mass_kg(), bounds("1/100", "3/100"));
        assert_eq!(species.declared_bulk_mass_kg(), bounds("1/100", "9/100"));
    }
    assert_eq!(inventory.chemical_sol_mass_kg(), bounds("3/100", "1/25"));
    assert!(inventory.is_underidentified());
    // Each marginal reaches 0.03, but both cannot reach it together: the
    // inventory retains the common total rather than replacing it by 0.06.
    assert!(inventory.chemical_sol_mass_kg().hi() < r("3/50"));
}

#[test]
fn shared_total_can_identify_one_bin_and_intersect_a_wider_total_declaration() {
    let inventory = MobileSpeciesInventory::new(
        r("1"),
        bounds("1/20", "1/20"),
        vec![bin("only", MobileOrigin::ChemicalSol, "0", "9/100")],
        "one-bin conditional inventory",
    )
    .unwrap();
    assert_eq!(
        inventory.species()[0].bulk_mass_kg(),
        bounds("1/20", "1/20")
    );
    assert_eq!(
        inventory.species()[0].declared_bulk_mass_kg(),
        bounds("0", "9/100")
    );
    assert!(!inventory.is_underidentified());

    let wider = MobileSpeciesInventory::new(
        r("1"),
        bounds("1/25", "3/50"),
        vec![bin("only", MobileOrigin::ChemicalSol, "1/20", "1/20")],
        "bin mass supplies the stronger constraint",
    )
    .unwrap();
    assert_eq!(
        wider.declared_chemical_sol_mass_kg(),
        bounds("1/25", "3/50")
    );
    assert_eq!(wider.chemical_sol_mass_kg(), bounds("1/20", "1/20"));
    assert!(!wider.is_underidentified());
}

#[test]
fn scalar_sol_and_inconsistent_bin_totals_are_unresolved_sources() {
    let scalar = MobileSpeciesInventory::new(
        r("1"),
        bounds("1/20", "1/20"),
        vec![],
        "scalar chemical sol only",
    )
    .unwrap_err();
    assert_eq!(scalar.code, RefusalCode::SourceUnresolved);
    let impossible = MobileSpeciesInventory::new(
        r("1"),
        bounds("1/20", "1/20"),
        vec![bin("a", MobileOrigin::ChemicalSol, "1/10", "1/5")],
        "inconsistent amount declarations",
    )
    .unwrap_err();
    assert_eq!(impossible.code, RefusalCode::SourceUnresolved);
    assert!(
        MobileSpeciesInventory::new(
            r("1"),
            bounds("0", "0"),
            vec![],
            "explicitly no mobile material",
        )
        .is_ok()
    );
}

#[test]
fn film_bound_uses_feasible_shared_total_and_rejects_overlapping_mass_support() {
    // Both bins individually permit the whole film, but their shared total
    // permits only 0.1 kg. Summing their upper bounds would falsely refuse.
    let constrained = MobileSpeciesInventory::new(
        r("1/10"),
        bounds("1/10", "1/10"),
        vec![
            bin("a", MobileOrigin::ChemicalSol, "0", "1/10"),
            bin("b", MobileOrigin::ChemicalSol, "0", "1/10"),
        ],
        "fixed total, unresolved split",
    );
    assert!(constrained.is_ok());
    // Even though a low-additive realization fits, the declared support as a
    // whole must fit. Independent unsupported realizations are not hidden.
    assert!(
        MobileSpeciesInventory::new(
            r("1"),
            bounds("1/20", "1/20"),
            vec![
                bin("sol", MobileOrigin::ChemicalSol, "1/20", "1/20"),
                bin("additive", MobileOrigin::Additive, "9/10", "49/50"),
            ],
            "incompatible film inventory support",
        )
        .is_err()
    );
}

#[test]
fn duplicate_bins_negative_amounts_and_missing_premises_refuse() {
    let duplicate = bin("a", MobileOrigin::ChemicalSol, "1/40", "1/40");
    assert!(
        MobileSpeciesInventory::new(
            r("1"),
            bounds("1/20", "1/20"),
            vec![duplicate.clone(), duplicate],
            "double-counted bin",
        )
        .is_err()
    );
    for mass in [bounds("-1/10", "1/10"), bounds("0", "0")] {
        assert!(
            MobileSpecies::new(
                "bad",
                MobileOrigin::Additive,
                mass,
                diffusion(),
                "declared chemistry and fragment-size bin",
                "no reactions",
            )
            .is_err()
        );
    }
    assert!(
        MobileSpecies::new(
            "bad",
            MobileOrigin::ChemicalSol,
            bounds("1/20", "1/20"),
            diffusion(),
            "",
            "no reactions",
        )
        .is_err()
    );
    assert!(
        MobileSpecies::new(
            "bad",
            MobileOrigin::ChemicalSol,
            bounds("1/20", "1/20"),
            diffusion(),
            "declared fragment bin",
            "",
        )
        .is_err()
    );
}

#[test]
fn external_material_needs_its_intake_face_and_counts_inside_current_film() {
    let missing = MobileOrigin::external(None).unwrap_err();
    assert_eq!(missing.code, RefusalCode::SourceUnresolved);
    let external = MobileOrigin::external(Some(Face::Substrate)).unwrap();
    let inventory = MobileSpeciesInventory::new(
        r("1"),
        bounds("0", "0"),
        vec![bin("migrant", external, "1/10", "1/10")],
        "already-entered material at the declared initial time",
    )
    .unwrap();
    assert_eq!(
        inventory.species()[0].origin(),
        MobileOrigin::External {
            face: Face::Substrate
        }
    );
    assert_eq!(inventory.chemical_sol_fraction().unwrap(), bounds("0", "0"));
    assert!(!inventory.is_underidentified());
}

#[test]
fn uncertain_additive_remains_underidentified_with_exact_chemical_sol() {
    let inventory = MobileSpeciesInventory::new(
        r("1"),
        bounds("0", "0"),
        vec![bin("additive", MobileOrigin::Additive, "1/100", "1/50")],
        "independent additive support",
    )
    .unwrap();
    assert!(inventory.is_underidentified());
}

fn actual_total(ledger: &MassLedger) -> Rational {
    ledger
        .amounts_kg()
        .values()
        .copied()
        .try_fold(Rational::ZERO, |a, b| a.checked_add(b))
        .unwrap()
}

#[test]
fn exact_transfers_cover_all_six_reservoirs_and_preserve_each_bin() {
    let mut first = MassLedger::all_bulk("first", r("1"), "inert bin").unwrap();
    for reservoir in [
        Reservoir::Surface,
        Reservoir::Wipe,
        Reservoir::Counterface,
        Reservoir::ExternalMedium,
        Reservoir::Vapour,
    ] {
        first
            .transfer(Reservoir::Bulk, reservoir, r("1/10"), "declared transfer")
            .unwrap();
        assert_eq!(actual_total(&first), r("1"));
    }
    assert_eq!(first.amount_kg(Reservoir::Bulk), r("1/2"));
    first
        .transfer(
            Reservoir::Surface,
            Reservoir::Counterface,
            r("1/20"),
            "contact transfer",
        )
        .unwrap();
    first
        .transfer(
            Reservoir::Counterface,
            Reservoir::Wipe,
            r("1/40"),
            "counterface wipe",
        )
        .unwrap();
    first
        .transfer(
            Reservoir::Vapour,
            Reservoir::ExternalMedium,
            r("1/30"),
            "captured vapour",
        )
        .unwrap();
    assert_eq!(actual_total(&first), r("1"));
    assert_eq!(first.total_mass_kg(), r("1"));
    assert_eq!(first.amount_kg(Reservoir::Counterface), r("1/8"));
    assert_eq!(first.amounts_kg().len(), 6);
    assert_eq!(first.initial_amounts_kg()[&Reservoir::Bulk], r("1"));
    assert_eq!(first.transfers()[5].source(), "contact transfer");
    assert_eq!(first.transfers()[5].amount_kg(), r("1/20"));
    assert_eq!(first.transfers()[5].from(), Reservoir::Surface);
    assert_eq!(first.transfers()[5].to(), Reservoir::Counterface);

    let mut second = MassLedger::new(
        "second",
        BTreeMap::from([
            (Reservoir::Bulk, r("2/3")),
            (Reservoir::ExternalMedium, r("1/3")),
        ]),
        "second independent nonreacting bin",
    )
    .unwrap();
    second
        .transfer(
            Reservoir::ExternalMedium,
            Reservoir::Bulk,
            r("1/6"),
            "declared uptake",
        )
        .unwrap();
    assert_eq!(actual_total(&second), r("1"));
    assert_eq!(second.amount_kg(Reservoir::Bulk), r("5/6"));
    assert_eq!(actual_total(&first), r("1"));
}

#[test]
fn refused_transfers_leave_amounts_and_history_unchanged() {
    let mut ledger = MassLedger::all_bulk("inert", r("1"), "no reactions or binding").unwrap();
    ledger
        .transfer(
            Reservoir::Bulk,
            Reservoir::Surface,
            r("1/4"),
            "first transfer",
        )
        .unwrap();
    let before = ledger.clone();
    for (from, to, amount, source) in [
        (Reservoir::Bulk, Reservoir::Surface, r("1"), "overdraw"),
        (
            Reservoir::Bulk,
            Reservoir::Surface,
            r("-1/10"),
            "negative transfer",
        ),
        (
            Reservoir::Surface,
            Reservoir::Surface,
            r("1/10"),
            "same reservoir",
        ),
        (Reservoir::Bulk, Reservoir::Wipe, r("1/10"), ""),
    ] {
        assert!(ledger.transfer(from, to, amount, source).is_err());
        assert_eq!(ledger, before);
    }
}

#[test]
fn fallible_arithmetic_cannot_partially_apply_a_transfer() {
    let mut ledger = MassLedger::new(
        "inert",
        BTreeMap::from([
            (Reservoir::Bulk, r("1/2")),
            (Reservoir::Surface, r("1/3")),
            (Reservoir::Wipe, r("1/6")),
        ]),
        "no reactions",
    )
    .unwrap();
    let before = ledger.clone();
    // 2p fits i128, while 3p does not; the recipient sum is not representable
    // even though the physical total is one kilogram.
    let p = i128::MAX / 2 - 2;
    assert!(
        ledger
            .transfer(
                Reservoir::Bulk,
                Reservoir::Surface,
                Rational::new(1, p).unwrap(),
                "unrepresentable exact denominator",
            )
            .is_err()
    );
    assert_eq!(ledger, before);
    assert_eq!(actual_total(&ledger), r("1"));
}

#[test]
fn negative_initial_reservoir_or_blank_nonreacting_premise_refuses() {
    assert!(
        MassLedger::new(
            "bad",
            BTreeMap::from([(Reservoir::ExternalMedium, r("-1"))]),
            "inert",
        )
        .is_err()
    );
    assert!(MassLedger::all_bulk("bad", r("1"), "").is_err());
}
