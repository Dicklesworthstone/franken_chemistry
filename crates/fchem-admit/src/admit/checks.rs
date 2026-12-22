//! FW-58.04. Count distinct computations of the exact endpoints. The defining
//! publications and the compiler are shared. Neither is a second transcription.

use crate::{Definition, MolarMassUnit, enclosure::Recomputed};
use fchem_elements::RationalInterval;
use fchem_elements::codec::Encoder;

type Dependencies = &'static [(&'static str, &'static str)];
const ADMIT: (&str, &str) = ("fchem-admit", env!("CODE_admit"));
const ELEMENTS: (&str, &str) = ("fchem-elements", env!("CODE_elements"));
const FORMULA: (&str, &str) = ("fchem-formula", env!("CODE_formula"));
const FORMULATION: (&str, &str) = ("fchem-formulation", env!("CODE_formulation"));
const WEIGHTS: (&str, &str) = ("ciaaw-2024.tsv", env!("DATA_WEIGHTS"));
const NUCLIDES: (&str, &str) = ("nuclide-masses-ame2020.tsv", env!("DATA_NUCLIDES"));

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CheckOutcome {
    Passed,
    Disagreed,
    Unavailable(&'static str),
}

impl CheckOutcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Passed => "passed",
            Self::Disagreed => "disagreed",
            Self::Unavailable(code) => code,
        }
    }
}

/// First-party numerical implementations and the actual transcriptions they use.
/// The common toolchain is reported for replay, not used to infer diversity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CheckFingerprint {
    pub checker: &'static str,
    pub code: Dependencies,
    pub tables: Dependencies,
    pub toolchain: &'static str,
    pub outcome: CheckOutcome,
}

impl CheckFingerprint {
    pub(crate) fn encode(&self, e: &mut Encoder) {
        e.str_field(self.checker);
        for entries in [self.code, self.tables] {
            e.field(&(entries.len() as u64));
            for (name, hash) in entries {
                e.str_field(name);
                e.str_field(hash);
            }
        }
        e.str_field(self.toolchain);
        e.str_field(self.outcome.as_str());
    }

    fn disjoint(&self, other: &Self) -> bool {
        // A changed version of a shared crate, or an identical tree under
        // another name, still shares an implementation. Compare tables by bytes.
        !self
            .code
            .iter()
            .any(|(name, hash)| other.code.iter().any(|(n, h)| name == n || hash == h))
            && !self
                .tables
                .iter()
                .any(|(_, hash)| other.tables.iter().any(|(_, h)| hash == h))
    }
}

/// A greedy first pass can exclude two mutually independent later passes.
/// Search both choices on the verifier's closed list (at most two checks today).
pub(super) fn effective_passes(checks: &[CheckFingerprint]) -> usize {
    fn search<'a>(rest: &'a [CheckFingerprint], chosen: &mut Vec<&'a CheckFingerprint>) -> usize {
        let mut best = chosen.len();
        for (i, check) in rest.iter().enumerate() {
            if check.outcome == CheckOutcome::Passed && chosen.iter().all(|x| x.disjoint(check)) {
                chosen.push(check);
                best = best.max(search(&rest[i + 1..], chosen));
                chosen.pop();
            }
        }
        best
    }
    search(checks, &mut Vec::new())
}

/// Parse the original input again, not the main parser's canonical formula.
/// Compare reduced fractions in the requested unit, never rounded floats.
fn compare(formula: &str, unit: MolarMassUnit, exact: RationalInterval) -> CheckOutcome {
    let result = fchem_xcheck::enclosure(formula).and_then(|(lo, hi)| {
        let scale = match unit {
            MolarMassUnit::GramPerMole => fchem_xcheck::Rational::ONE,
            MolarMassUnit::KilogramPerMole => fchem_xcheck::Rational::new(1, 1000)?,
        };
        Ok([
            lo.checked_mul(scale)?.to_pair(),
            hi.checked_mul(scale)?.to_pair(),
        ])
    });
    let expected = [exact.lo(), exact.hi()].map(|r| (r.numerator(), r.denominator()));
    match result {
        Ok(pair) if pair == expected => CheckOutcome::Passed,
        Ok(_) => CheckOutcome::Disagreed,
        Err(error) => CheckOutcome::Unavailable(error.code()),
    }
}

pub(crate) fn record(definition: &Definition, result: &Recomputed) -> Vec<CheckFingerprint> {
    let mut kver = CheckFingerprint {
        checker: "K-VER",
        code: &[ADMIT, ELEMENTS],
        tables: &[],
        toolchain: env!("CHECK_TOOLCHAIN"),
        outcome: CheckOutcome::Passed,
    };
    match definition {
        Definition::MolarMass { formula, unit }
        | Definition::MaterialMolarMass { formula, unit, .. } => {
            kver.code = &[ADMIT, ELEMENTS, FORMULA];
            kver.tables = if result.proposition.nuclide_table.is_some() {
                &[WEIGHTS, NUCLIDES]
            } else {
                &[WEIGHTS]
            };
            let second = CheckFingerprint {
                checker: "fchem-xcheck",
                code: &[("fchem-xcheck", env!("CODE_xcheck"))],
                tables: &[
                    ("ciaaw-2024-second.tsv", env!("DATA_SECOND")),
                    ("codata-2022-mu.tsv", env!("DATA_MU")),
                ],
                toolchain: env!("CHECK_TOOLCHAIN"),
                outcome: compare(formula, *unit, result.exact),
            };
            return vec![kver, second];
        }
        Definition::SimplexFraction { .. } | Definition::PuStoichiometry { .. } => {
            kver.code = &[ADMIT, ELEMENTS, FORMULATION];
        }
        Definition::ReactionBalance { .. } => kver.code = &[ADMIT, ELEMENTS, FORMULA],
        Definition::MassUnitConversion { .. } => {}
    }
    vec![kver]
}

#[cfg(test)]
mod tests {
    use super::*;
    use MolarMassUnit::GramPerMole;

    fn water() -> Recomputed {
        Definition::MolarMass {
            formula: "H2O".into(),
            unit: GramPerMole,
        }
        .recompute()
        .unwrap()
    }

    #[test]
    fn repeat_code_or_a_copied_table_never_adds_a_pass() {
        let def = Definition::MolarMass {
            formula: "H2O".into(),
            unit: GramPerMole,
        };
        let checks = record(&def, &water());
        let (kver, second) = (checks[0], checks[1]);
        assert_eq!(effective_passes(&checks), 2);
        let reused = CheckFingerprint {
            code: &[ELEMENTS],
            ..second
        };
        let copy = CheckFingerprint {
            tables: &[("copy.tsv", WEIGHTS.1)],
            ..second
        };
        assert_eq!(effective_passes(&[kver, reused]), 1);
        assert_eq!(effective_passes(&[kver, copy]), 1);
        assert_eq!(effective_passes(&[second, kver, second, kver]), 2);
        // The first check conflicts with both others, which are disjoint from one another.
        assert_eq!(effective_passes(&[reused, kver, second]), 2);
        assert_eq!(effective_passes(&[]), 0);
    }

    #[test]
    fn either_changed_endpoint_loses_the_second_pass() {
        let def = Definition::MolarMass {
            formula: "H2O".into(),
            unit: GramPerMole,
        };
        let mut result = water();
        for endpoint in [result.exact.lo(), result.exact.hi()] {
            result.exact = RationalInterval::point(endpoint);
            let checks = record(&def, &result);
            assert_eq!(checks[1].outcome, CheckOutcome::Disagreed);
            assert_eq!(effective_passes(&checks), 1);
        }
    }

    /// Kills `CheckFingerprint::encode -> ()` (46), `disjoint`'s `name == n || hash == h -> &&` (64),
    /// and `effective_passes::search`'s `&rest[i + 1..] -> &rest[i * 1..]` (80).
    #[test]
    fn encode_disjoint_half_matches_and_empty_dependency_search_are_pinned() {
        let def = Definition::MolarMass {
            formula: "H2O".into(),
            unit: GramPerMole,
        };
        let checks = record(&def, &water());
        let (kver, second) = (checks[0], checks[1]);

        let mut e1 = Encoder::new();
        kver.encode(&mut e1);
        let b1 = e1.finish();
        let mut e2 = Encoder::new();
        second.encode(&mut e2);
        let b2 = e2.finish();
        assert!(!b1.is_empty());
        assert_ne!(b1, b2);

        // Same crate name with different hash, and different crate name with same hash, must both conflict (64).
        let same_name_diff_hash = CheckFingerprint {
            code: &[("fchem-elements", "0000000000000000")],
            ..second
        };
        let diff_name_same_hash = CheckFingerprint {
            code: &[("renamed-elements", ELEMENTS.1)],
            ..second
        };
        assert_eq!(effective_passes(&[kver, same_name_diff_hash]), 1);
        assert_eq!(effective_passes(&[kver, diff_name_same_hash]), 1);

        // Empty-dependency check in a 1-element slice must terminate and count as 1 pass (80: i+1 -> i*1 recurses infinitely).
        let empty = CheckFingerprint {
            checker: "empty-dep",
            code: &[],
            tables: &[],
            toolchain: "t",
            outcome: CheckOutcome::Passed,
        };
        assert_eq!(effective_passes(&[empty]), 1);
    }
}
