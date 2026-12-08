//! Dilute, closed aqueous titration at 25 °C (FW-52.07, benchmark C).
//! Volumes add and NaOH dissociates completely. All concentrations are mol/L.

pub const PKW: f64 = 13.997;
const MAX_IONIC_STRENGTH_M: f64 = 0.05;

#[derive(Clone, Copy, Debug)]
pub enum Acid {
    Acetic,
    Carbonic,
    Phosphoric,
}

impl Acid {
    pub fn species(self) -> &'static [&'static str] {
        match self {
            Self::Acetic => &["CH3COOH", "CH3COO-"],
            Self::Carbonic => &["CO2(aq)+H2CO3", "HCO3-", "CO3^2-"],
            Self::Phosphoric => &["H3PO4", "H2PO4-", "HPO4^2-", "PO4^3-"],
        }
    }

    pub fn pka(self) -> &'static [f64] {
        match self {
            // Chemistry LibreTexts, E1: Acid Dissociation Constants at 25 °C.
            Self::Acetic => &[4.756],
            // Loeppert & Suarez, Carbonate and Gypsum, p. 468. Closed dissolved
            // inorganic carbon inventory; the first pKa is the apparent CO2* pKa.
            Self::Carbonic => &[6.35, 10.33],
            // FW-52.07 pinned phosphate and water constants.
            Self::Phosphoric => &[2.148, 7.198, 12.319],
        }
    }
}

#[derive(Debug)]
pub struct Point {
    pub ph: f64,
    pub hydrogen_m: f64,
    pub hydroxide_m: f64,
    pub sodium_m: f64,
    pub acid_species_m: [f64; 4],
    pub residual_m: f64,
    pub ionic_strength_m: f64,
}

#[derive(Debug, PartialEq)]
pub enum Refusal {
    InvalidMixture,
    OutsideBracket,
    IonicStrength,
    ChargeBalance,
}

impl Refusal {
    pub fn message(&self) -> &'static str {
        match self {
            Self::InvalidMixture => {
                "Supply finite, nonnegative molarities and volumes and a positive acid-solution volume."
            }
            Self::OutsideBracket => {
                "The mixture lies outside the pH 0 to 14 bracket. Dilute it or use an activity model for the requested regime."
            }
            Self::IonicStrength => {
                "Ionic strength exceeds 0.05 mol/L. Dilute the mixture or use independently supported activity coefficients."
            }
            Self::ChargeBalance => {
                "The solver missed the 1e-14 mol/L charge tolerance. Check the stock values and repeat with higher precision."
            }
        }
    }
}

pub fn titrate(
    acid: Acid,
    acid_m: f64,
    acid_ml: f64,
    base_m: f64,
    base_ml: f64,
) -> Result<Point, Refusal> {
    if acid_ml <= 0.0
        || ![acid_m, acid_ml, base_m, base_ml]
            .iter()
            .all(|x| x.is_finite() && *x >= 0.0)
    {
        return Err(Refusal::InvalidMixture);
    }
    // Compute volume fractions before multiplying by stock concentrations.
    let scale = acid_ml.max(base_ml);
    let va = acid_ml / scale;
    let vb = base_ml / scale;
    let total_acid_m = acid_m * (va / (va + vb));
    let sodium_m = base_m * (vb / (va + vb));
    // By electroneutrality and |z| <= z², I >= [Na+] independently of speciation.
    if sodium_m > MAX_IONIC_STRENGTH_M {
        return Err(Refusal::IonicStrength);
    }

    let at_ph = |ph: f64| {
        let hydrogen_m = 10_f64.powf(-ph);
        let hydroxide_m = 10_f64.powf(ph - PKW);
        // The ratio of adjacent ionization states is 10^(pH-pKa_i).
        let mut species = [0.0; 4];
        species[0] = 1.0;
        for (i, pka) in acid.pka().iter().enumerate() {
            species[i + 1] = species[i] * 10_f64.powf(ph - pka);
        }
        let sum: f64 = species.iter().sum();
        let mut residual_m = hydrogen_m + sodium_m - hydroxide_m;
        let mut twice_i = hydrogen_m + sodium_m + hydroxide_m;
        for (i, c) in species.iter_mut().enumerate() {
            *c = (*c / sum) * total_acid_m;
            let charge = i as f64;
            residual_m -= charge * *c;
            twice_i += charge * charge * *c;
        }
        Point {
            ph,
            hydrogen_m,
            hydroxide_m,
            sodium_m,
            acid_species_m: species,
            residual_m,
            ionic_strength_m: 0.5 * twice_i,
        }
    };

    // Positive charge falls and negative charge rises with pH. A residual-only stopping
    // test would lose pH precision near neutral, so refine until the endpoints coincide
    // with the rounded midpoint and then accept only a charge-balanced solution.
    let mut lo = at_ph(0.0);
    let mut hi = at_ph(14.0);
    if lo.residual_m < 0.0 || hi.residual_m > 0.0 {
        return Err(Refusal::OutsideBracket);
    }
    for _ in 0..100 {
        let mid = (lo.ph + hi.ph) / 2.0;
        if mid == lo.ph || mid == hi.ph {
            break;
        }
        let point = at_ph(mid);
        if point.residual_m > 0.0 {
            lo = point;
        } else {
            hi = point;
        }
    }
    let point = if lo.residual_m.abs() < hi.residual_m.abs() {
        lo
    } else {
        hi
    };
    if point.ionic_strength_m > MAX_IONIC_STRENGTH_M {
        return Err(Refusal::IonicStrength);
    }
    if !point.residual_m.is_finite() || point.residual_m.abs() >= 1e-14 {
        return Err(Refusal::ChargeBalance);
    }
    Ok(point)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_water_and_strong_base_match_analytic_roots() {
        let neutral = titrate(Acid::Phosphoric, 0.0, 25.0, 0.0, 0.0).unwrap();
        assert!((neutral.ph - PKW / 2.0).abs() < 1e-13);
        let base = titrate(Acid::Acetic, 0.0, 10.0, 0.01, 10.0).unwrap();
        let kw = 10_f64.powf(-PKW);
        let oh = (0.005 + (0.005_f64.powi(2) + 4.0 * kw).sqrt()) / 2.0;
        assert!((base.ph - (PKW + oh.log10())).abs() < 1e-13);
    }

    #[test]
    fn buffer_midpoints_and_ideal_acetate_equivalence() {
        let half = titrate(Acid::Acetic, 0.01, 25.0, 0.01, 12.5).unwrap();
        assert!((half.ph - 4.756).abs() < 0.01);
        let phosphate = titrate(Acid::Phosphoric, 0.01, 25.0, 0.01, 37.5).unwrap();
        assert!((phosphate.ph - 7.198).abs() < 0.001);
        let carbonate = titrate(Acid::Carbonic, 0.01, 25.0, 0.01, 12.5).unwrap();
        assert!((carbonate.ph - 6.35).abs() < 0.002);
        let eq = titrate(Acid::Acetic, 0.01, 25.0, 0.01, 25.0).unwrap();
        assert!((eq.ph - 0.5 * (PKW + 4.756 + 0.005_f64.log10())).abs() < 0.002);
    }

    #[test]
    fn phosphate_crosses_each_pka_at_equal_adjacent_species() {
        // Prepare charge-balanced target mixtures at each pKa. At pKa1, the free
        // hydrogen concentration is substantial; half an equivalent of NaOH alone
        // does not put a dilute phosphate stock at its first pKa.
        let acid = Acid::Phosphoric;
        let [ka1, ka2, ka3] = [2.148, 7.198, 12.319].map(|p| 10_f64.powf(-p));
        for (i, &ph) in acid.pka().iter().enumerate() {
            let acid_total = if i == 0 { 0.016 } else { 0.001 };
            let h = 10_f64.powf(-ph);
            let weights = [h.powi(3), ka1 * h * h, ka1 * ka2 * h, ka1 * ka2 * ka3];
            let mean_charge =
                (weights[1] + 2.0 * weights[2] + 3.0 * weights[3]) / weights.iter().sum::<f64>();
            let na = acid_total * mean_charge + 10_f64.powf(-PKW) / h - h;
            let point = titrate(acid, 2.0 * acid_total, 10.0, 2.0 * na, 10.0).unwrap();
            assert!((point.ph - ph).abs() < 1e-12);
            assert!((point.acid_species_m[i] / point.acid_species_m[i + 1] - 1.0).abs() < 1e-11);
        }
    }

    #[test]
    fn curves_conserve_acid_and_charge_and_are_volume_scale_invariant() {
        for acid in [Acid::Acetic, Acid::Carbonic, Acid::Phosphoric] {
            let mut previous_ph = 0.0;
            for quarter in 0..=16 {
                let v = 25.0 * quarter as f64 / 4.0;
                let p = titrate(acid, 0.01, 25.0, 0.01, v).unwrap();
                assert!(p.ph > previous_ph);
                previous_ph = p.ph;
                assert!(
                    (p.acid_species_m.iter().sum::<f64>() - 0.01 * 25.0 / (25.0 + v)).abs() < 1e-16
                );
                let [_, a, b, c] = p.acid_species_m;
                assert!(
                    (p.hydrogen_m + p.sodium_m - p.hydroxide_m - a - 2.0 * b - 3.0 * c).abs()
                        < 1e-14
                );
                let scaled = titrate(acid, 0.01, 250.0, 0.01, v * 10.0).unwrap();
                assert!((scaled.ph - p.ph).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn refuses_invalid_inputs_and_counts_multivalent_ions_in_ionic_strength() {
        for invalid in [-1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(
                titrate(Acid::Acetic, invalid, 1.0, 0.0, 0.0).unwrap_err(),
                Refusal::InvalidMixture
            );
        }
        assert_eq!(
            titrate(Acid::Acetic, 0.01, 0.0, 0.0, 0.0).unwrap_err(),
            Refusal::InvalidMixture
        );
        // At the second equivalence, [Na+] = 0.04 M, but divalent HPO4 brings I close to 0.06 M.
        assert_eq!(
            titrate(Acid::Phosphoric, 0.04, 25.0, 0.08, 25.0).unwrap_err(),
            Refusal::IonicStrength
        );
        assert_eq!(
            titrate(Acid::Acetic, 0.0, 25.0, 1.0, 25.0).unwrap_err(),
            Refusal::IonicStrength
        );
    }
}
