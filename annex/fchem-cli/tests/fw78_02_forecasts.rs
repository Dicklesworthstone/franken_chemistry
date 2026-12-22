//! FW-78.02: Evaluate all 10 staged Rust kernels for the three BD-561 author leads (Palle 2023,
//! Serrano 2021, Vevere 2025) and print one canonical JSON line per kernel (`FW78_KERNEL_JSON:`)
//! when run via `cargo test --locked --manifest-path annex/Cargo.toml -p fchem-cli --test fw78_02_forecasts -- --nocapture`.
//!
//! All emitted intervals are strictly `Estimated` and unadmitted; no measured corpus is modified.
#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use fchem_elements::codec::document_hash;
use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::{
    AcidConvention, BasisDecl, CoreDscCard, DscBranch, DscMassBasis, DscScan, FoamGasSupport,
    FormulationSpec, IngredientRef, IsocyanateIndex, LicenseTier, NcoContent, OhNumber,
    OpaqueGrade, PcmLatentBudget, PuBinding, QuantityInput, Role, Slot, SpecRevisionRef, Supplier,
    WaterReaction, compile_bound_pu,
};
use fchem_rung_meso::cellular::CellularModel;
use fchem_rung_meso::conductivity::{self, ConductivityInput};
use fchem_rung_network::plateau::{MeasuredTg, NetworkDensity, PlateauQuery, PlateauResponse};
use fchem_rung_network::{
    DiBenedettoModel, DiBenedettoValidity, NetworkInput, NetworkSpecies, TgParameter,
    rational_enclosure, solve,
};

fn rat(s: &str) -> Rational {
    s.parse().expect("valid rational literal")
}

fn iv(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(rat(lo), rat(hi)).expect("valid rational interval")
}

fn q_ill(lo: &str, hi: &str, source: &str) -> QuantityInput {
    QuantityInput::illustrative(iv(lo, hi), source).expect("illustrative quantity")
}

fn fmt_f64(v: f64) -> String {
    assert!(v.is_finite(), "non-finite kernel bound: {v}");
    let s = format!("{v:.6}");
    let trimmed = s.trim_end_matches('0').trim_end_matches('.');
    if trimmed.is_empty() || trimmed == "-0" {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn emit_line(entry_id: &str, kernel: &str, lo: f64, hi: f64, inputs_json: &str, note: &str) {
    assert!(
        lo.is_finite() && hi.is_finite() && lo <= hi,
        "{entry_id}: invalid interval [{lo}, {hi}]"
    );
    let lo_s = fmt_f64(lo);
    let hi_s = fmt_f64(hi);
    println!(
        "FW78_KERNEL_JSON:{{\"entry_id\":\"{entry_id}\",\"hi\":\"{hi_s}\",\"inputs\":{inputs_json},\"kernel\":\"{kernel}\",\"level\":\"0.90\",\"lo\":\"{lo_s}\",\"note\":\"{note}\"}}"
    );
}

fn grade(name: &str) -> IngredientRef {
    let decl = format!("FW-78.02 pre-data prior grade specification: {name}");
    let spec = SpecRevisionRef::new(
        document_hash(&decl),
        "fw78-02-prior-1",
        LicenseTier::OpenRedistributable,
    )
    .expect("spec");
    IngredientRef::OpaqueGrade(OpaqueGrade::new(Supplier::NOT_NAMED_BY_SPEC, name, spec).expect("grade"))
}

/// Evaluate `PcmLatentBudget::from_foam` at one declared PCM loading (grams in 100 g batch) and
/// return `(lo_j_per_kg, hi_j_per_kg)` from its exact `LatentEnclosure::per_final_g_j`.
fn foam_latent_j_per_kg(
    pcm_g: i128,
    core_share: (&str, &str),
    core_enthalpy_jg: (&str, &str),
    retained_co2: (&str, &str),
) -> (f64, f64) {
    let core = grade("fw78-paraffin-core");
    let capsule = IngredientRef::pcm_subassembly(
        core.clone(),
        grade("fw78-capsule-shell"),
        iv(core_share.0, core_share.1),
    )
    .expect("capsule");
    let water = fchem_molgraph::read_smiles("O")
        .and_then(|m| m.id())
        .expect("water molecule id");

    let mut slots = BTreeMap::new();
    for (name, ing, role, pkg) in [
        ("polyol", grade("fw78-rigid-polyol"), Role::Polyol, "A"),
        ("pcm", capsule, Role::PcmCapsule, "A"),
        ("water", IngredientRef::Molecule(water), Role::Water, "A"),
        ("iso", grade("fw78-pmdi"), Role::Isocyanate, "B"),
    ] {
        slots.insert(
            name.to_owned(),
            Slot::new(ing, role, Some(pkg.to_owned()), None).expect("slot"),
        );
    }
    let polyol_g = 90 - pcm_g;
    let amounts = BTreeMap::from([
        ("polyol".to_owned(), Rational::integer(polyol_g)),
        ("pcm".to_owned(), Rational::integer(pcm_g)),
        ("water".to_owned(), Rational::integer(1)),
        ("iso".to_owned(), Rational::integer(9)),
    ]);
    let recipe = FormulationSpec::from_amounts(slots, amounts, BasisDecl::MassGrams).expect("recipe");
    let binding = PuBinding {
        expected_formulation: recipe.id(),
        isocyanate_slot: "iso".to_owned(),
        nco_content: NcoContent::new(q_ill("31", "31", "prior PMDI NCO wt%")).expect("nco"),
        target_index: IsocyanateIndex::new(Rational::integer(105)).expect("index"),
        hydroxyl: BTreeMap::from([(
            "polyol".to_owned(),
            OhNumber::new(q_ill("112", "112", "prior rigid-foam polyol OH")).expect("oh"),
        )]),
        active_h: BTreeMap::new(),
        acids: BTreeMap::new(),
        acid_convention: AcidConvention::CountActiveHydrogen,
        inactive: BTreeMap::from([("pcm".to_owned(), "inert conserved PCM capsule".to_owned())]),
        residual_water_g: Some(QuantityInput::command(Rational::ZERO)),
    };
    let bound = compile_bound_pu(&recipe, Rational::integer(100), &binding).expect("bound pu");
    let gas = FoamGasSupport::from_bound(
        &bound,
        WaterReaction::ExhaustLimitingReagent,
        q_ill(retained_co2.0, retained_co2.1, "prior retained CO2 fraction"),
    )
    .expect("gas");
    let dsc_decl = format!(
        "FW-78.02 pre-data PCM core DSC prior [{}, {}] J/g",
        core_enthalpy_jg.0, core_enthalpy_jg.1
    );
    let dsc = CoreDscCard::new(
        core,
        SpecRevisionRef::new(
            document_hash(&dsc_decl),
            "fw78-02-dsc-prior",
            LicenseTier::OpenRedistributable,
        )
        .expect("dsc spec"),
        QuantityInput::measured(iv(core_enthalpy_jg.0, core_enthalpy_jg.1), &dsc_decl)
            .expect("dsc qty"),
        DscMassBasis::Core,
        DscScan {
            branch: DscBranch::Melting,
            scan_rate_k_per_min: Rational::integer(10),
            cycle_index: 0,
            thermal_history: "pre-data prior full first melt".to_owned(),
        },
    )
    .expect("dsc card");
    let budget = PcmLatentBudget::from_foam(&gas, "pcm", dsc).expect("budget");
    let enc = budget.enclosure().expect("enclosure");
    let lo = rational_enclosure(enc.per_final_g_j.lo()).lo() * 1000.0;
    let hi = rational_enclosure(enc.per_final_g_j.hi()).hi() * 1000.0;
    (lo, hi)
}

#[test]
fn fw78_02_emit_all_ten_staged_rust_kernel_forecasts() {
    // 1. palle-2023/tg-dma-tan-delta via DiBenedettoModel
    {
        let tg0 = TgParameter::new(
            "palle-bio-pu-film",
            "tg_dma_tan_delta_peak",
            q_ill("225", "255", "FW-50 PU uncured soft-segment prior"),
        )
        .expect("tg0");
        let tgf = TgParameter::new(
            "palle-bio-pu-film",
            "tg_dma_tan_delta_peak",
            q_ill("345", "405", "lignin/urethane cured network prior"),
        )
        .expect("tgf");
        let lambda = q_ill("3/10", "7/10", "DiBenedetto lambda thermoset prior");
        let validity = DiBenedettoValidity::single_phase_thermoset_cure(
            iv("0", "1"),
            "FW-78.02 pre-data single-phase DiBenedetto prior",
        )
        .expect("validity");
        let model = DiBenedettoModel::new(tg0, tgf, lambda, validity).expect("dibenedetto");
        let pred = model
            .predict(q_ill("1/2", "4/5", "effective crosslink index proxy NCO/OH 0.5..0.8"))
            .expect("predict");
        let bounds = pred.temperature_k().bounds();
        let lo = rational_enclosure(bounds.lo()).lo();
        let hi = rational_enclosure(bounds.hi()).hi();
        emit_line(
            "palle-2023/tg-dma-tan-delta",
            "annex:fchem-rung-network::tg",
            lo,
            hi,
            "{\"conversion\":\"[0.5,0.8]\",\"lambda\":\"[0.3,0.7]\",\"tg0_K\":\"[225,255]\",\"tginf_K\":\"[345,405]\"}",
            "DiBenedetto single-phase envelope across NCO/OH 0.5-0.8 prior.",
        );
    }

    // 2, 3, 4. palle-2023 sol-fraction, crosslink-density-dma, storage-modulus-dma across NCO/OH = 0.5..0.8
    {
        let ratios = [("1/2", "0.5"), ("3/5", "0.6"), ("7/10", "0.7"), ("4/5", "0.8")];
        let mut sol_lo = f64::INFINITY;
        let mut sol_hi = f64::NEG_INFINITY;
        let mut nu_lo = f64::INFINITY;
        let mut nu_hi = f64::NEG_INFINITY;
        let mut ep_lo = f64::INFINITY;
        let mut ep_hi = f64::NEG_INFINITY;

        for (r_str, _label) in ratios {
            let r = rat(r_str);
            // Family A: isocyanate (50 mol% f=2, 50 mol% f=3 -> average 2.5 eq/mol; total A groups = r mol).
            // With n_a2 = n_a3 = r/5 mol each, A groups = 2*(r/5) + 3*(r/5) = r mol; mass ~ 135 g/eq.
            let n_a = r.checked_div(Rational::integer(5)).expect("n_a");
            let m_a2 = n_a.checked_mul(Rational::integer(250)).expect("m_a2");
            let m_a3 = n_a.checked_mul(Rational::integer(380)).expect("m_a3");
            // Family B: liquefied-wood polyol (50 mol% f=3, 50 mol% f=4 -> 7/2 eq/mol; total B groups = 1 mol).
            // With n_b3 = n_b4 = 1/7 mol each, B groups = 3/7 + 4/7 = 1 mol; mass ~ 300 g/eq.
            let n_b = Rational::new(1, 7).expect("n_b");
            let m_b3 = n_b.checked_mul(Rational::integer(900)).expect("m_b3");
            let m_b4 = n_b.checked_mul(Rational::integer(1200)).expect("m_b4");

            let a_species = vec![
                NetworkSpecies::new("iso-f2", 2, n_a, m_a2).expect("a2"),
                NetworkSpecies::new("iso-f3", 3, n_a, m_a3).expect("a3"),
            ];
            let b_species = vec![
                NetworkSpecies::new("wood-polyol-f3", 3, n_b, m_b3).expect("b3"),
                NetworkSpecies::new("wood-polyol-f4", 4, n_b, m_b4).expect("b4"),
            ];
            let input = NetworkInput::new(
                a_species,
                b_species,
                q_ill("17/20", "19/20", "cured NCO conversion prior [0.85, 0.95]"),
            )
            .expect("network input");
            let sol = solve(&input).expect("network solve");
            let sf = sol.sol_fraction();
            sol_lo = sol_lo.min(sf.lo());
            sol_hi = sol_hi.max(sf.hi());

            let total_mass_g = input.total_mass_g();
            let v_lo = total_mass_g
                .checked_div(Rational::integer(1_250_000))
                .expect("v_lo");
            let v_hi = total_mass_g
                .checked_div(Rational::integer(1_100_000))
                .expect("v_hi");
            let ref_vol = QuantityInput::illustrative(
                RationalInterval::new(v_lo, v_hi).expect("vol iv"),
                "dry PU film volume from rho in [1100, 1250] kg/m^3",
            )
            .expect("ref vol");
            let density = NetworkDensity::from_solution(&sol, ref_vol).expect("density");
            let strands = density.strand_mol_m3();
            nu_lo = nu_lo.min(strands.lo());
            nu_hi = nu_hi.max(strands.hi());

            let meas_tg = MeasuredTg::new(
                "palle-bio-pu-film",
                "tg_dma_tan_delta_peak",
                QuantityInput::measured(
                    iv("250", "350"),
                    "FW-50 PU class Tg prior (polym13081255 + ijms23147904)",
                )
                .expect("tg qty"),
            )
            .expect("meas tg");
            let query = PlateauQuery::new(
                "palle-bio-pu-film",
                q_ill("395", "425", "rubbery plateau query T above Tg + 30 K"),
                iv("10", "10"),
                Some(meas_tg),
                Some(rat("30")),
            )
            .expect("plateau query");
            let resp = PlateauResponse::from_density(density, query).expect("plateau");
            // Incompressible conversion E' = 3 * G_e spanning phantom lower to affine upper.
            ep_lo = ep_lo.min(3.0 * resp.phantom_permanent_shear_pa().lo());
            ep_hi = ep_hi.max(3.0 * resp.affine_permanent_shear_pa().hi());
        }

        emit_line(
            "palle-2023/sol-fraction",
            "annex:fchem-rung-network::recursion",
            sol_lo,
            sol_hi,
            "{\"conversion\":\"[0.85,0.95]\",\"nco_oh\":[\"0.5\",\"0.6\",\"0.7\",\"0.8\"]}",
            "Miller-Macosko ideal step-growth chemical sol fraction across NCO/OH 0.5-0.8.",
        );
        emit_line(
            "palle-2023/crosslink-density-dma",
            "annex:fchem-rung-network::recursion",
            nu_lo,
            nu_hi,
            "{\"conversion\":\"[0.85,0.95]\",\"nco_oh\":[\"0.5\",\"0.6\",\"0.7\",\"0.8\"],\"rho_kg_m3\":\"[1100,1250]\"}",
            "Miller-Macosko effective strand density nu_e (IndirectUnderModel conditional check only).",
        );
        emit_line(
            "palle-2023/storage-modulus-dma",
            "annex:fchem-rung-network::plateau",
            ep_lo,
            ep_hi,
            "{\"freq_hz\":\"10\",\"nco_oh\":[\"0.5\",\"0.6\",\"0.7\",\"0.8\"],\"nu_assumption\":\"0.5\",\"use_T_K\":\"[395,425]\"}",
            "Phantom-to-affine rubbery plateau modulus E'=3*G_e across NCO/OH 0.5-0.8.",
        );
    }

    // 5. serrano-2021/compressive-modulus-astm-d1621 via CellularModel::closed_cell
    {
        let model = CellularModel::closed_cell(
            q_ill("1", "1", "Gibson-Ashby C1=1"),
            q_ill("1/2", "1", "Gibson-Ashby closed-cell face coefficient [0.5, 1.0]"),
            q_ill("3/5", "4/5", "edge solid fraction phi in [0.6, 0.8]"),
            rat("1/2"),
        )
        .expect("cellular model");
        let scaling = model
            .evaluate(q_ill("3/100", "11/100", "rigid PU+PCM foam relative density [0.03, 0.11]"))
            .expect("scaling");
        let factor = scaling.factor();
        let lo = rational_enclosure(factor.lo()).lo() * 8.6e8;
        let hi = rational_enclosure(factor.hi()).hi() * 2.2e9;
        emit_line(
            "serrano-2021/compressive-modulus-astm-d1621",
            "annex:fchem-rung-meso::cellular",
            lo,
            hi,
            "{\"E_solid_Pa\":\"[8.6e8,2.2e9]\",\"phi\":\"[0.6,0.8]\",\"rel_density\":\"[0.03,0.11]\"}",
            "Gibson-Ashby closed-cell elastic modulus scaling across atm/800/700 mbar relative densities.",
        );
    }

    // 6. serrano-2021/dsc-enthalpy via PcmLatentBudget::from_foam
    {
        let (lo_5, hi_5) = foam_latent_j_per_kg(5, ("7/10", "17/20"), ("103", "200"), ("1/5", "4/5"));
        let (lo_30, hi_30) = foam_latent_j_per_kg(30, ("7/10", "17/20"), ("103", "200"), ("1/5", "4/5"));
        emit_line(
            "serrano-2021/dsc-enthalpy",
            "annex:fchem-rung-meso::pcm_inventory",
            lo_5.min(lo_30),
            hi_5.max(hi_30),
            "{\"core_enthalpy_J_g\":\"[103,200]\",\"core_share\":\"[0.70,0.85]\",\"pcm_wt_pct\":\"[5,30]\"}",
            "Conserved recipe-bound PCM melting enthalpy upper limit on final foam mass basis.",
        );
    }

    // 7. serrano-2021/effective-k via conductivity::evaluate
    {
        let input = ConductivityInput::new(
            q_ill("24/1000", "44/1000", "rigid PU foam baseline k [0.024, 0.044] W/(m*K)"),
            q_ill("15/100", "25/100", "microencapsulated paraffin PCM k [0.15, 0.25] W/(m*K)"),
            q_ill("1/100", "15/100", "PCM volume fraction [0.01, 0.15]"),
        )
        .expect("cond input");
        let bounds = conductivity::evaluate(&input).expect("cond eval");
        let enc = bounds.enclosure();
        let lo = rational_enclosure(enc.lo()).lo();
        let hi = rational_enclosure(enc.hi()).hi();
        emit_line(
            "serrano-2021/effective-k",
            "annex:fchem-rung-meso::conductivity",
            lo,
            hi,
            "{\"k_foam_W_mK\":\"[0.024,0.044]\",\"k_pcm_W_mK\":\"[0.15,0.25]\",\"phi_pcm\":\"[0.01,0.15]\"}",
            "Two-phase Hashin-Shtrikman / Maxwell-Eucken conductivity enclosure for rigid PU+PCM foam.",
        );
    }

    // 8. vevere-2025/dsc-enthalpy via PcmLatentBudget::from_foam
    {
        let (lo_5, hi_5) = foam_latent_j_per_kg(5, ("7/10", "1"), ("100", "220"), ("1/5", "4/5"));
        let (lo_25, hi_25) = foam_latent_j_per_kg(25, ("7/10", "1"), ("100", "220"), ("1/5", "4/5"));
        emit_line(
            "vevere-2025/dsc-enthalpy",
            "annex:fchem-rung-meso::pcm_inventory",
            lo_5.min(lo_25),
            hi_5.max(hi_25),
            "{\"core_enthalpy_J_g\":\"[100,220]\",\"core_share\":\"[0.70,1.0]\",\"pcm_wt_pct\":\"[5,25]\"}",
            "Conserved recipe-bound PCM heat of fusion for poured/sprayed cryogenic rigid foam loadings.",
        );
    }

    // 9. vevere-2025/dma-storage-modulus via CellularModel::closed_cell
    {
        let model = CellularModel::closed_cell(
            q_ill("1", "1", "Gibson-Ashby C1=1"),
            q_ill("1/2", "1", "Gibson-Ashby closed-cell face coefficient [0.5, 1.0]"),
            q_ill("3/5", "4/5", "edge solid fraction phi in [0.6, 0.8]"),
            rat("1/2"),
        )
        .expect("cellular model");
        let scaling = model
            .evaluate(q_ill("3/100", "12/100", "cryogenic rigid PU+PCM foam relative density [0.03, 0.12]"))
            .expect("scaling");
        let factor = scaling.factor();
        let lo = rational_enclosure(factor.lo()).lo() * 8.6e8;
        let hi = rational_enclosure(factor.hi()).hi() * 3.0e9;
        emit_line(
            "vevere-2025/dma-storage-modulus",
            "annex:fchem-rung-meso::cellular",
            lo,
            hi,
            "{\"E_solid_Pa\":\"[8.6e8,3.0e9]\",\"phi\":\"[0.6,0.8]\",\"rel_density\":\"[0.03,0.12]\"}",
            "Gibson-Ashby closed-cell storage modulus scaling across cryogenic-to-ambient rigid PU+PCM foam.",
        );
    }

    // 10. vevere-2025/k-iso-8301 via conductivity::evaluate
    {
        let input = ConductivityInput::new(
            q_ill("18/1000", "35/1000", "cryogenic rigid PU foam baseline k [0.018, 0.035] W/(m*K)"),
            q_ill("15/100", "25/100", "PCM filler k [0.15, 0.25] W/(m*K)"),
            q_ill("1/100", "12/100", "PCM volume fraction [0.01, 0.12]"),
        )
        .expect("cond input");
        let bounds = conductivity::evaluate(&input).expect("cond eval");
        let enc = bounds.enclosure();
        let lo = rational_enclosure(enc.lo()).lo();
        let hi = rational_enclosure(enc.hi()).hi();
        emit_line(
            "vevere-2025/k-iso-8301",
            "annex:fchem-rung-meso::conductivity",
            lo,
            hi,
            "{\"k_foam_W_mK\":\"[0.018,0.035]\",\"k_pcm_W_mK\":\"[0.15,0.25]\",\"phi_pcm\":\"[0.01,0.12]\"}",
            "Two-phase Hashin-Shtrikman / Maxwell-Eucken conductivity enclosure for cryogenic rigid PU+PCM foam.",
        );
    }
}
