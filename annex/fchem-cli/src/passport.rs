//! The staged Claim Passport, `fchem.passport.v1` (plan §29.4; FW-76.03).
//!
//! It says what stands behind one result: who vouches for it, what kind of claim it is, what blocks its admission and
//! which defined step would help. A refusal has none, because it returns no value.

use fchem_elements::codec::properties::{DeterminismClass, NumericalSemantics, ReplayScope};

use crate::envelope::ClaimClass;
use crate::json::{self, Value};

/// An admission receipt. The type has no values: only `fchem-admit` may issue one, and no staged path calls it. So
/// `authority.admitted` is `null` in every passport, and code that prints anything else does not compile.
#[derive(Clone, Copy, Debug)]
pub enum Admission {}

/// The form of a claim, by its `fchem_claim::form::ClaimForm` name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// It may seed a search or a calibration. It decides nothing.
    Prior,
    /// An order between two things.
    Ordinal,
    /// A value in its own units.
    Absolute,
}

/// What is known about whether the inputs lie where the method applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Domain {
    /// Bookkeeping has no range of validity to leave.
    NotApplicable,
    /// The program refuses outside a range that this repository records.
    Inside,
    /// The program refuses outside a range that the caller declared.
    InsideDeclared,
    /// The method assumes conditions that the program cannot check.
    NotChecked,
}

impl Domain {
    const fn as_str(self) -> &'static str {
        match self {
            Self::NotApplicable => "not-applicable",
            Self::Inside => "inside",
            Self::InsideDeclared => "inside-declared",
            Self::NotChecked => "not-checked",
        }
    }
}

/// A step that the plan defines and that would move a result towards admission.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// A lab protocol of plan §23. The plan gives no number of tests, so none is printed.
    Lab(&'static str),
    /// A threshold that only the owner can set, and the open question that asks for it.
    Owner(&'static str, &'static str),
}

/// What a verb's passport says, whatever the inputs.
#[derive(Clone, Copy, Debug)]
pub struct Stamp {
    /// The payload field that is the answer, and its unit. `None` when the record holds several values.
    pub value: Option<(&'static str, Option<&'static str>)>,
    /// `None` for exact bookkeeping, which claims nothing about a material.
    pub form: Option<Form>,
    pub domain: Domain,
    pub numerical: NumericalSemantics,
    pub class: DeterminismClass,
    /// What stands in the way, besides the missing admission path.
    pub blockers: &'static [&'static str],
    /// At most three, the most useful first.
    pub promote: &'static [Step],
    /// Options whose order means nothing to the verb, with the number of values each takes.
    pub unordered: &'static [(&'static str, usize)],
    /// Files and folders under `--root` that decide the answer, so their bytes count as inputs.
    pub reads: &'static [(&'static str, Which)],
    /// Whatever else decides the answer, as text.
    pub surroundings: Option<fn() -> String>,
}

/// Which files of a folder decide an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    All,
    /// All but the names that start with a dot, which the journey reader skips.
    Visible,
    /// The baselines of the journey ledger. The receipts beside them decide nothing.
    Baselines,
}

impl Which {
    /// Whether the entry `name` of a folder counts.
    #[must_use]
    pub fn takes(self, name: &str, folder: bool) -> bool {
        match self {
            Self::All => true,
            Self::Visible => !name.starts_with('.'),
            Self::Baselines => folder || name.starts_with("baseline"),
        }
    }
}

const NO_PATH: &str = "NoAdmissionPath{annex:fchem}";

/// Formulas, sealed records and the refusal catalogue.
pub const RECORD: Stamp = Stamp {
    value: None,
    form: None,
    domain: Domain::NotApplicable,
    numerical: NumericalSemantics::ExactValue,
    class: DeterminismClass::Exact,
    blockers: &[],
    promote: &[],
    unordered: &[],
    reads: &[],
    surroundings: None,
};

pub const PACK: Stamp = Stamp {
    reads: &[
        ("data/chemdb", Which::All),
        ("data/chemreg", Which::All),
        ("data/inferred", Which::All),
    ],
    ..RECORD
};

/// The record of one journey run. It claims nothing itself: each stage has its own passport.
pub const JOURNEY: Stamp = Stamp {
    reads: &[
        ("data/chemdb", Which::All),
        ("data/chemreg", Which::All),
        ("data/journeys", Which::Visible),
        ("fchem-claims.json", Which::All),
        ("ledger/invalidations", Which::All),
        ("ledger/journeys", Which::Baselines),
    ],
    surroundings: Some(crate::journey::surroundings),
    ..RECORD
};

/// Recipe arithmetic over declared ranges.
pub const RECIPE: Stamp = Stamp {
    numerical: NumericalSemantics::CertifiedEnclosure,
    ..RECORD
};

pub const COMPARE_INDEX: Stamp = Stamp {
    value: Some(("answer", None)),
    ..RECIPE
};

pub const NETWORK: Stamp = Stamp {
    form: Some(Form::Absolute),
    domain: Domain::NotChecked,
    numerical: NumericalSemantics::EmpiricalEstimate,
    class: DeterminismClass::DeterministicPerIsa,
    blockers: &["NoCalibrationRecord{ideal-network}"],
    promote: &[Step::Lab("PROT-SOL-01"), Step::Lab("PROT-RHEO-01")],
    ..RECORD
};

pub const NETWORK_FORMED: Stamp = Stamp {
    value: Some(("answer", None)),
    form: Some(Form::Prior),
    unordered: &[
        ("--functionality", 1),
        ("--water-network", 1),
        ("--conversion", 1),
        ("--sol-max", 1),
        ("--locate-conversion", 0),
    ],
    ..NETWORK
};

pub const CURE_TG: Stamp = Stamp {
    domain: Domain::InsideDeclared,
    blockers: &["NoCalibrationRecord{dibenedetto}"],
    promote: &[Step::Lab("PROT-DSC-01")],
    ..NETWORK
};

/// The gel points that fit two ingredients known only by averages.
pub const GEL_RANGE: Stamp = Stamp {
    promote: &[Step::Lab("PROT-RHEO-01")],
    ..NETWORK
};

pub const COMPARE_GEL: Stamp = Stamp {
    value: Some(("answer", None)),
    form: Some(Form::Ordinal),
    promote: &[Step::Lab("PROT-RHEO-01")],
    ..NETWORK
};

pub const COMPARE_SOL: Stamp = Stamp {
    promote: &[Step::Lab("PROT-SOL-01")],
    ..COMPARE_GEL
};

pub const COMPARE_LATENT: Stamp = Stamp {
    blockers: &["NoCalibrationRecord{capsule-survival}"],
    promote: &[Step::Lab("PROT-DSC-02")],
    ..COMPARE_GEL
};

/// What is left of one foam batch after its gas has gone, and the most heat its capsules can take up.
pub const FOAM: Stamp = Stamp {
    blockers: &[
        "NoCalibrationRecord{foam-gas-loss}",
        "NoCalibrationRecord{capsule-survival}",
    ],
    promote: &[Step::Lab("PROT-DSC-02")],
    ..NETWORK
};

/// An exact recipe quantity that a journey stage claims for its recipe.
const EXACT_RECIPE: Stamp = Stamp {
    form: Some(Form::Absolute),
    ..RECIPE
};

/// The upper latent budget of a journey: every capsule intact, a full transition.
const LATENT_BUDGET: Stamp = Stamp {
    form: Some(Form::Prior),
    ..COMPARE_LATENT
};

/// The stamp of a journey stage, by its owner crate and name. `None` for a stage this table does not know.
#[must_use]
pub fn stage(owner: &str, name: &str) -> Option<Stamp> {
    Some(match (owner, name) {
        ("fchem-formulation", "identity")
        | ("fchem-claim", "requirement_parse" | "measurement_plan") => RECORD,
        ("fchem-formulation", "recipe" | "stoichiometry") => EXACT_RECIPE,
        ("fchem-claim", "latent_budget") => LATENT_BUDGET,
        _ => return None,
    })
}

pub const THERMAL: Stamp = Stamp {
    domain: Domain::InsideDeclared,
    blockers: &["NoCalibrationRecord{composite-conductivity}"],
    promote: &[Step::Lab("PROT-TOUCH-01")],
    ..NETWORK
};

/// All inputs are declared on the command line. Exact replay describes
/// the arithmetic only. The coupon and instrument remain synthetic.
pub const DSC: Stamp = Stamp {
    domain: Domain::Inside,
    class: DeterminismClass::Exact,
    blockers: &["NoCalibrationRecord{synthetic-melt-scan}"],
    promote: &[Step::Lab("PROT-DSC-02")],
    unordered: &[
        ("--pcm-fraction", 1),
        ("--mass-mg", 1),
        ("--area-mm2", 1),
        ("--rate-k-min", 1),
        ("--through-k", 1),
        ("--lag-s", 1),
        ("--gain", 1),
    ],
    ..NETWORK
};

pub const RECHARGE: Stamp = Stamp {
    blockers: &["NoCalibrationRecord{capsule-crystallisation}"],
    promote: &[Step::Lab("PROT-DSC-60"), Step::Lab("PROT-DSC-02")],
    ..THERMAL
};

/// The equilibrium comparison is conditional on the two pure caloric records.
pub const MELT_WINDOW: Stamp = Stamp {
    blockers: &["NoCalibrationRecord{ideal-binary-melt}"],
    promote: &[Step::Lab("PROT-DSC-02")],
    unordered: crate::melt_window::FLAGS,
    ..NETWORK
};

/// The plan names no protocol that measures whether a blend stays one phase.
pub const PHASE: Stamp = Stamp {
    domain: Domain::NotChecked,
    blockers: &["NoCalibrationRecord{flory-huggins}"],
    promote: &[],
    ..NETWORK
};

pub const UPTAKE: Stamp = Stamp {
    blockers: &["NoCalibrationRecord{water-vapour-step}"],
    promote: &[Step::Lab("PROT-SORP-01")],
    ..NETWORK
};

pub const SOLUTION: Stamp = Stamp {
    unordered: crate::polymer::solution::FLAGS,
    ..PHASE
};

pub const MIGRATE: Stamp = Stamp {
    domain: Domain::InsideDeclared,
    blockers: &["NoCalibrationRecord{migrant-transport}"],
    promote: &[Step::Lab("PROT-MIG-01")],
    ..NETWORK
};

/// What an ideal network leaves loose, and how much of that a declared diffusion coefficient lets out of the film.
pub const MIGRATE_RECIPE: Stamp = Stamp {
    blockers: &[
        "NoCalibrationRecord{ideal-network}",
        "NoCalibrationRecord{migrant-transport}",
    ],
    promote: &[Step::Lab("PROT-SOL-01"), Step::Lab("PROT-MIG-01")],
    ..MIGRATE
};

/// Exact balances of transfers that the caller declared. Nothing checks that they happen.
pub const MIGRATE_LEDGER: Stamp = Stamp {
    domain: Domain::NotChecked,
    numerical: NumericalSemantics::ExactValue,
    class: DeterminismClass::Exact,
    blockers: &["NoCalibrationRecord{migrant-extents}"],
    ..MIGRATE
};

pub const FUSION: Stamp = Stamp {
    class: DeterminismClass::Exact,
    blockers: &["NoCalibrationRecord{phase-functions}"],
    promote: &[Step::Lab("PROT-DSC-02")],
    unordered: &[("--origin", 1), ("--source", 1)],
    ..NETWORK
};

pub const LIQUIDUS: Stamp = Stamp {
    unordered: &[
        ("--origin", 1),
        ("--source", 1),
        ("--fractions", 0),
        ("--solidus", 0),
        ("--heat-from", 1),
        (crate::batch::OPTION, 1),
    ],
    blockers: &[
        "NoCalibrationRecord{phase-functions}",
        "NoCalibrationRecord{liquid-activity-pure-crystals}",
    ],
    ..FUSION
};

pub const MELTING: Stamp = Stamp {
    value: Some(("tm_K", Some("K"))),
    domain: Domain::Inside,
    class: DeterminismClass::Exact,
    blockers: &["NoCalibrationRecord{neighbour-melting-rule}"],
    promote: &[Step::Lab("PROT-DSC-02")],
    unordered: &[("--reference", 1), ("--exploratory", 0)],
    ..NETWORK
};

/// A graph-bound research calculation. The queried temperature range limits the
/// numerical calculation. There is no calibrated physical domain for this gas.
pub const VIRIAL: Stamp = Stamp {
    value: Some(("primary.B2_cm3_mol", Some("cm^3/mol"))),
    blockers: &["NoCalibrationRecord{rigid-pair-virial}"],
    promote: &[],
    unordered: &[("--kelvin", 1)],
    ..NETWORK
};

/// The heat that a layer with the user's own values takes up.
pub const TOUCH_SLAB: Stamp = Stamp {
    blockers: &["NoCalibrationRecord{melting-slab}"],
    promote: &[Step::Lab("PROT-TOUCH-02"), Step::Lab("PROT-DSC-02")],
    ..NETWORK
};

pub const TOUCH_CONTACT: Stamp = Stamp {
    value: Some(("verdict", None)),
    form: Some(Form::Ordinal),
    domain: Domain::Inside,
    class: DeterminismClass::Exact,
    blockers: &["NoCalibrationRecord{melting-slab}"],
    promote: &[Step::Lab("PROT-TOUCH-02"), Step::Lab("PROT-DSC-02")],
    unordered: &[("--errors", 2), ("--reference-errors", 2), ("--seconds", 1)],
    ..NETWORK
};

pub const TOUCH_RECHARGE: Stamp = Stamp {
    form: Some(Form::Absolute),
    blockers: &[
        "ThresholdUnset{recharge-target}",
        "NoCalibrationRecord{melting-slab}",
    ],
    promote: &[
        Step::Owner("recharge-target", "OPEN-OWN-11"),
        Step::Lab("PROT-DSC-60"),
        Step::Lab("PROT-DSC-02"),
    ],
    unordered: &[
        ("--errors", 2),
        ("--supercooling", 1),
        ("--supercooling-error", 1),
        ("--threshold", 1),
    ],
    ..TOUCH_CONTACT
};

/// Contact and recharge of one foam. The lots and ranges come from a file.
pub const TOUCH_JOINT: Stamp = Stamp {
    blockers: &[
        "ThresholdUnset{contact-and-recharge-targets}",
        "NoCalibrationRecord{melting-slab}",
    ],
    promote: &[
        Step::Owner("recharge-target", "OPEN-OWN-11"),
        Step::Lab("PROT-TOUCH-02"),
        Step::Lab("PROT-DSC-60"),
    ],
    unordered: &[("--screen", 1)],
    ..TOUCH_RECHARGE
};

/// Exact reduction of supplied melting traces, conditional on the declared acquisition bounds.
pub const RETENTION: Stamp = Stamp {
    class: DeterminismClass::Exact,
    blockers: &[
        "ThresholdUnset{pcm-latent-retention}",
        "NoCalibrationRecord{composite-cycling}",
    ],
    promote: &[
        Step::Owner("pcm-latent-retention", "OPEN-OWN-11"),
        Step::Lab("PROT-DSC-03"),
    ],
    ..NETWORK
};

/// Numbers of recorded pull-offs, or counts of the inspected specimens. Nobody has set a limit for tack.
pub const TACK: Stamp = Stamp {
    domain: Domain::NotChecked,
    blockers: &["ThresholdUnset{instrumental-tack-limit}"],
    promote: &[
        Step::Owner("instrumental-tack-limit", "OPEN-OWN-11"),
        Step::Lab("PROT-TACK-01"),
    ],
    ..RECIPE
};

/// The score of a sealed forecast. The order of seal and data has no witness (UA-16).
pub const SCORE: Stamp = Stamp {
    blockers: &["NoSealWitness{ua-16}"],
    promote: &[],
    ..NETWORK
};

impl Form {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Prior => "Prior",
            Self::Ordinal => "Ordinal",
            Self::Absolute => "Absolute",
        }
    }
}

impl Step {
    fn text(self) -> String {
        match self {
            Self::Lab(protocol) => format!("lab.sheet {protocol}"),
            Self::Owner(threshold, question) => format!("owner sets {threshold} ({question})"),
        }
    }

    fn json(self) -> String {
        let cost = match self {
            Self::Lab(_) => "null",
            Self::Owner(..) => "{\"lab_tests\":0}",
        };
        format!(
            "{{\"cost\":{cost},\"step\":{}}}",
            json::string(&self.text())
        )
    }
}

impl Stamp {
    fn replay(&self) -> ReplayScope {
        self.class.replay_scope().unwrap_or(ReplayScope::None)
    }

    /// The colour a result declares for itself. Exact bookkeeping declares none.
    const fn declared(class: ClaimClass) -> Option<&'static str> {
        match class {
            ClaimClass::NoClaim => None,
            ClaimClass::Estimated => Some("Estimated"),
        }
    }

    fn domain(&self, payload: &Value) -> &'static str {
        // Bounds on the conductivity of a composite take no temperature range, unlike the other thermal operations.
        let no_range = self.domain == Domain::InsideDeclared
            && payload.get("operation").and_then(Value::as_str) == Some("conductivity");
        if payload.get("exploratory") == Some(&Value::Bool(true)) {
            "exploratory"
        } else if no_range {
            Domain::NotChecked.as_str()
        } else {
            self.domain.as_str()
        }
    }

    fn steps(&self, declared: Option<&str>) -> Vec<String> {
        if self.promote.is_empty() && declared == Some("Estimated") {
            // Plan §29.4: print it as such, not as an empty list.
            return vec!["{\"cost\":null,\"step\":\"NoKnownIdentifyingAction\"}".to_owned()];
        }
        self.promote.iter().map(|step| step.json()).collect()
    }

    fn blockers(&self, payload: &Value) -> Vec<&'static str> {
        let mut missing: Vec<_> = std::iter::once(NO_PATH)
            .chain(self.blockers.iter().copied())
            .collect();
        // The paired contact also depends on the ideal phase diagram.
        if payload.get("schema").and_then(Value::as_str) == Some("fchem.meso-touch-pair.v1") {
            missing.extend_from_slice(MELT_WINDOW.blockers);
        }
        missing
    }

    /// The passport of one result, with sorted keys. `provenance` identifies the inputs.
    #[must_use]
    pub fn json(&self, class: ClaimClass, payload: &Value, provenance: &str) -> String {
        let value = self.value.and_then(|(path, unit)| {
            let q = match payload.at(path)? {
                Value::Number(text) | Value::Text(text) => json::string(text),
                _ => return None,
            };
            let path = json::string(&format!("payload.{path}"));
            let unit = json::optional(unit);
            Some(format!("{{\"path\":{path},\"q\":{q},\"unit\":{unit}}}"))
        });
        let domain = self.domain(payload);
        self.record(
            Self::declared(class),
            domain,
            value.as_deref(),
            provenance,
            &self.blockers(payload),
        )
    }

    /// The passport of one evaluated journey stage. `declared` is the colour that the stage's own record states.
    #[must_use]
    pub fn stage_json(&self, declared: Option<&str>, provenance: &str) -> String {
        self.record(
            declared,
            self.domain.as_str(),
            None,
            provenance,
            &self.blockers(&Value::Null),
        )
    }

    fn record(
        &self,
        declared: Option<&str>,
        domain: &str,
        value: Option<&str>,
        provenance: &str,
        blockers: &[&str],
    ) -> String {
        let admitted: Option<Admission> = None;
        let admitted = match admitted {
            None => "null",
            Some(receipt) => match receipt {},
        };
        let value = value.unwrap_or("null");
        format!(
            "{{\"authority\":{{\"admitted\":{admitted},\"declared\":{}}},\"blockers\":{},\"domain\":{},\"form\":{},\"grants\":[],\"guarantee\":null,\"policy\":null,\"promote\":[{}],\"properties\":{{\"numerical\":{},\"replay\":{}}},\"provenance\":{},\"schema\":\"fchem.passport.v1\",\"selection\":\"exploratory: selection not covered\",\"value\":{value}}}",
            json::optional(declared),
            json::strings(blockers),
            json::string(domain),
            json::optional(self.form.map(Form::as_str)),
            self.steps(declared).join(","),
            json::string(self.numerical.token()),
            json::string(self.replay().token()),
            json::string(provenance),
        )
    }

    /// The short form for a table.
    #[must_use]
    pub fn table(&self, class: ClaimClass, payload: &Value) -> String {
        let mut out = format!(
            "Passport: declared {} | form {} | domain {} | replay {}\nNot admitted because: {}\n",
            Self::declared(class).unwrap_or("nothing"),
            self.form.map_or("none", Form::as_str),
            self.domain(payload),
            self.replay().token(),
            self.blockers(payload).join(", "),
        );
        if class == ClaimClass::Estimated {
            let steps: Vec<String> = self.promote.iter().map(|step| step.text()).collect();
            let steps = if steps.is_empty() {
                "no step is known (NoKnownIdentifyingAction)".to_owned()
            } else {
                steps.join("; ")
            };
            out += &format!("What would help: {steps}\n");
        }
        out
    }
}
