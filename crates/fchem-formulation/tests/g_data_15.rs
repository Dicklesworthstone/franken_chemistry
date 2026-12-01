//! BD-041.09: G-DATA-15. §31.5 and §31.6 reproduce bit-identically as exact rationals and their intervals bracket the
//! nominals; three planted recipes (water dropped from the index, pphp as a simplex, f64 sums) are refused.
//!
//! Each expected value is an exact rational built here from the plan's formula (`Exact form` column), independently of
//! the compiler, and also compared with the plan's displayed digits. The §31.6 `final-after-co2` values are DERIVATION
//! rows: the joint `RealizedComposition` and G-DATA-90 are BD-554's (M1). What green does NOT prove: that the
//! illustrative values describe a real product; the registry `gate_evidence` record (not written here); or G-DATA-90.

mod support;

use fchem_elements::{Rational as R, RationalInterval as I};
use fchem_formulation::equivalents::achieved_index;
use fchem_formulation::*;
use std::time::Instant;
use support::{Log, decimal, digest, fixture, input_of, q};

const COATING: &str = "recipes/illustrative-2k-pu-a.toml";
const FOAM: &str = "recipes/illustrative-visco-pcm-b.toml";

fn r(expr: &[(&str, &str)]) -> R {
    // A product of factors: ("*", "a") multiplies, ("/", "a") divides, starting from 1.
    expr.iter().fold(R::ONE, |acc, (op, value)| match *op {
        "*" => acc.checked_mul(q(value)).unwrap(),
        "/" => acc.checked_div(q(value)).unwrap(),
        _ => unreachable!(),
    })
}

fn add(values: &[R]) -> R {
    values
        .iter()
        .try_fold(R::ZERO, |acc, v| acc.checked_add(*v))
        .unwrap()
}

/// The point value of the compile receipt whose first input is `<slot>.mass` (or the water receipt).
fn receipt_value(compiled: &CompiledRecipe, input: &str) -> R {
    let receipt = compiled
        .spec
        .receipts()
        .iter()
        .find(|r| r.inputs.first().is_some_and(|i| i.name == input))
        .unwrap_or_else(|| panic!("no receipt for {input}"));
    assert_eq!(
        receipt.output.lo(),
        receipt.output.hi(),
        "{input} at the nominal is a point"
    );
    receipt.output.lo()
}

fn compile(text: &str) -> Result<CompiledRecipe, FormulationRefusal> {
    RecipeDecl::from_toml(text)?.compile()
}

#[test]
fn section_31_5_reproduces_bit_identically() {
    let started = Instant::now();
    let mut log = Log::new("g_data_15_coating.jsonl", "BD-041.09");
    let text = fixture(COATING);
    let c = compile(&text).unwrap();
    let diol = r(&[("*", "70"), ("*", "112"), ("/", "56105")]);
    let triol = r(&[("*", "10"), ("*", "330"), ("/", "56105")]);
    let water = r(&[("*", "0.06"), ("/", "9.0075")]);
    let ew_nco = r(&[("*", "4201.7"), ("/", "21.8")]);
    assert_eq!(receipt_value(&c, "polyester_diol.mass"), diol);
    assert_eq!(receipt_value(&c, "triol.mass"), triol);
    assert_eq!(receipt_value(&c, "total_participating_water"), water);
    let (d, t, w) = (decimal(diol, 6), decimal(triol, 6), decimal(water, 6));
    assert_eq!(
        (d.as_str(), t.as_str(), w.as_str()),
        ("0.139738", "0.058818", "0.006661")
    );
    assert_eq!(decimal(ew_nco, 3), "192.739");
    let balance = c.balance_nominal.as_ref().unwrap();
    assert_eq!(balance.nco_equivalent_weight, I::point(ew_nco));
    let dose = r(&[("*", "1.05")])
        .checked_mul(add(&[diol, triol, water]))
        .unwrap()
        .checked_mul(ew_nco)
        .unwrap();
    assert_eq!(
        c.spec.amounts()["hdi_trimer"],
        dose,
        "B mass counting water, bit-identical"
    );
    assert_eq!(decimal(dose, 2), "41.53");
    let decl = RecipeDecl::from_toml(&text).unwrap();
    let forgotten = decl
        .counterfactual_without_water()
        .unwrap()
        .required_isocyanate_mass_g;
    let forgotten_dose = r(&[("*", "1.05")])
        .checked_mul(add(&[diol, triol]))
        .unwrap()
        .checked_mul(ew_nco)
        .unwrap();
    assert_eq!(forgotten, I::point(forgotten_dose));
    assert_eq!(decimal(forgotten_dose, 2), "40.18");
    let nco = NcoContent::new(QuantityInput::command(q("21.8"))).unwrap();
    let true_index = achieved_index(forgotten_dose, &nco, I::point(add(&[diol, triol, water])))
        .unwrap()
        .value;
    assert_eq!(
        decimal(true_index.lo(), 1),
        "101.6",
        "the water-forgotten dose's true index"
    );
    let a_total = c.spec.basis_total("package-A").unwrap();
    assert_eq!(a_total, q("120.11"));
    let ratio = mix_ratio(a_total, dose);
    assert_eq!(decimal(ratio, 2), "2.89");
    // Intervals bracket the nominals.
    let range = c.balance_range.as_ref().unwrap();
    assert!(range.required_isocyanate_mass_g.contains(dose));
    assert!(range.hydroxyl_equivalents.contains(add(&[diol, triol])));
    assert!(
        c.achieved_index_range
            .as_ref()
            .unwrap()
            .value
            .contains(q("105"))
    );
    assert_eq!(
        c.achieved_index_nominal.as_ref().unwrap().value,
        I::point(q("105"))
    );
    log.record(
        "g-data-15/illustrative-2k-pu-a/honest",
        vec![("recipe".to_owned(), input_of(&text))],
        vec![("dose_g".to_owned(), support::json_str(&dose.to_string()))],
        "PASS",
        None,
        started,
    );
    log.emit();
}

fn mix_ratio(a: R, b: R) -> R {
    fchem_formulation::equivalents::mix_ratio_by_mass(a, b)
        .unwrap()
        .value
        .lo()
}

#[test]
fn section_31_6_reproduces_bit_identically() {
    let started = Instant::now();
    let mut log = Log::new("g_data_15_foam.jsonl", "BD-041.09");
    let text = fixture(FOAM);
    let c = compile(&text).unwrap();
    let a = r(&[("*", "70"), ("*", "56"), ("/", "56105")]);
    let b = r(&[("*", "30"), ("*", "170"), ("/", "56105")]);
    let water = r(&[("*", "1.8"), ("/", "9.0075")]);
    let deoa = q("0.5")
        .checked_div(r(&[("*", "105.14"), ("/", "3")]))
        .unwrap();
    assert_eq!(receipt_value(&c, "polyol_a.mass"), a);
    assert_eq!(receipt_value(&c, "polyol_b.mass"), b);
    assert_eq!(receipt_value(&c, "total_participating_water"), water);
    assert_eq!(receipt_value(&c, "deoa.mass"), deoa);
    let shown: Vec<String> = [a, b, water, deoa].iter().map(|v| decimal(*v, 6)).collect();
    assert_eq!(shown, ["0.069869", "0.090901", "0.199833", "0.014267"]);
    let total = add(&[a, b, water, deoa]);
    assert_eq!(decimal(total, 6), "0.374870");
    assert_eq!(
        decimal(
            water
                .checked_div(total)
                .unwrap()
                .checked_mul(R::integer(100))
                .unwrap(),
            0
        ),
        "53"
    );
    let ew_pmdi = r(&[("*", "4201.7"), ("/", "31.0")]);
    let pmdi = r(&[("*", "0.90")])
        .checked_mul(total)
        .unwrap()
        .checked_mul(ew_pmdi)
        .unwrap();
    assert_eq!(
        c.spec.amounts()["pmdi"],
        pmdi,
        "pMDI at index 90, bit-identical"
    );
    assert_eq!(
        (decimal(pmdi, 4), decimal(pmdi, 2)),
        ("45.7285".to_owned(), "45.73".to_owned())
    );
    let forgotten = r(&[("*", "0.90")])
        .checked_mul(add(&[a, b, deoa]))
        .unwrap()
        .checked_mul(ew_pmdi)
        .unwrap();
    let decl = RecipeDecl::from_toml(&text).unwrap();
    assert_eq!(
        decl.counterfactual_without_water()
            .unwrap()
            .required_isocyanate_mass_g,
        I::point(forgotten)
    );
    assert_eq!(decimal(forgotten, 2), "21.35");
    assert_eq!(
        decimal(pmdi.checked_div(forgotten).unwrap(), 2),
        "2.14",
        "the under-dose factor"
    );

    // final-after-co2 derivation rows.
    let rows = c.final_after_co2_rows("mpcm").unwrap();
    assert!(rows.derivation_only() && !rows.admitted());
    let co2_hi = r(&[("*", "1.8"), ("/", "18.015"), ("*", "44.009")]);
    let co2_lo = r(&[("*", "0.9")])
        .checked_mul(total)
        .unwrap()
        .checked_sub(add(&[a, b, deoa]))
        .unwrap()
        .checked_div(R::integer(2))
        .unwrap()
        .checked_mul(q("44.009"))
        .unwrap();
    assert_eq!(rows.co2_loss, I::new(co2_lo, co2_hi).unwrap());
    assert_eq!(
        (decimal(co2_lo, 4), decimal(co2_hi, 4)),
        ("3.5724".to_owned(), "4.3972".to_owned())
    );
    assert_eq!(
        (decimal(co2_lo, 2), decimal(co2_hi, 2)),
        ("3.57".to_owned(), "4.40".to_owned())
    );
    let feed_total = add(&[q("118.6"), pmdi]);
    assert_eq!(
        rows.final_mass,
        I::new(
            feed_total.checked_sub(co2_hi).unwrap(),
            feed_total.checked_sub(co2_lo).unwrap()
        )
        .unwrap()
    );
    assert_eq!(
        (
            decimal(rows.final_mass.lo(), 4),
            decimal(rows.final_mass.hi(), 4)
        ),
        ("159.9312".to_owned(), "160.7561".to_owned())
    );
    let cap_lo = q("15")
        .checked_div(feed_total.checked_sub(co2_lo).unwrap())
        .unwrap();
    let cap_hi = q("15")
        .checked_div(feed_total.checked_sub(co2_hi).unwrap())
        .unwrap();
    assert_eq!(rows.capsule_fraction, I::new(cap_lo, cap_hi).unwrap());
    assert_eq!(
        (decimal(cap_lo, 7), decimal(cap_hi, 7)),
        ("0.0933090".to_owned(), "0.0937903".to_owned())
    );
    assert_eq!(rows.capsule_fraction_complete_conversion, cap_hi);
    assert_eq!(decimal(cap_hi, 4), "0.0938");
    let core = I::new(
        cap_lo.checked_mul(q("0.80")).unwrap(),
        cap_hi.checked_mul(q("0.90")).unwrap(),
    )
    .unwrap();
    assert_eq!(rows.core_fraction, core);
    assert_eq!(
        (decimal(core.lo(), 7), decimal(core.hi(), 7)),
        ("0.0746472".to_owned(), "0.0844113".to_owned())
    );
    assert_eq!(decimal(rows.core_fraction_nominal, 4), "0.0797");
    // Intervals bracket the nominals; the commanded feed basis is not the final basis.
    assert!(
        rows.capsule_fraction
            .contains(rows.capsule_fraction_complete_conversion)
    );
    assert!(rows.core_fraction.contains(rows.core_fraction_nominal));
    let feed_capsule = c
        .spec
        .basis(fchem_formulation::basis::FEED)
        .unwrap()
        .fractions()["mpcm"];
    assert!(
        !rows.capsule_fraction.contains(feed_capsule),
        "feed fraction is not the final fraction"
    );
    assert!(
        c.balance_range
            .as_ref()
            .unwrap()
            .required_isocyanate_mass_g
            .contains(pmdi)
    );
    assert!(rows.receipts.iter().all(|r| r.convention.id == "PU-CONV-1"));
    log.record(
        "g-data-15/illustrative-visco-pcm-b/honest",
        vec![("recipe".to_owned(), input_of(&text))],
        vec![("pmdi_pphp".to_owned(), support::json_str(&pmdi.to_string()))],
        "PASS",
        None,
        started,
    );
    log.emit();
}

#[test]
fn the_three_planted_recipes_are_refused() {
    let started = Instant::now();
    let mut log = Log::new("g_data_15_planted.jsonl", "BD-041.09");
    let plants = [
        (
            "water-dropped",
            "FCHEM-CLM-UNSTATED-UNCERTAINTY",
            "count_water",
        ),
        (
            "pphp-as-simplex",
            "FCHEM-ID-COMPOSITION-UNCLOSED",
            "never normalized",
        ),
        ("f64-sums", "FCHEM-ID-COMPOSITION-UNCLOSED", "unquoted"),
    ];
    for (name, code, reason) in plants {
        let text = fixture(&format!("recipes/planted/{name}.toml"));
        let outcome = compile(&text);
        let detected =
            matches!(&outcome, Err(r) if r.code.as_str() == code && r.reason.contains(reason));
        if !detected {
            println!("plant not detected: {name}: {outcome:?}");
        }
        log.record(
            &format!("g-data-15/{name}/planted"),
            vec![("recipe".to_owned(), input_of(&text))],
            vec![(
                "digest".to_owned(),
                support::json_str(&digest(text.as_bytes())),
            )],
            if detected { "PASS" } else { "FAIL" },
            outcome.as_ref().err().map(|r| r.code.as_str()),
            started,
        );
        assert!(detected, "plant {name} not detected: {outcome:?}");
    }
    log.emit();
}

#[test]
fn the_fixture_spec_hashes_are_the_datasheet_hashes() {
    // Every grade's `spec` is the BLAKE3 of the illustrative datasheet kept beside the fixtures.
    for file in [COATING, FOAM] {
        let text = fixture(file);
        for line in text.lines() {
            for part in line.split("grade = \"").skip(1) {
                let grade = &part[..part.find('"').unwrap()];
                let hash = &part[part.find("blake3:").unwrap() + 7..][..64];
                let sheet = fixture(&format!("recipes/specs/{grade}.txt"));
                assert_eq!(digest(sheet.as_bytes()), hash, "{grade}");
            }
        }
    }
}
