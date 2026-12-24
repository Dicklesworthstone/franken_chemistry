//! The figures' second set of calls: K-VER admission (fchem-admit), exposure-history identity (fchem-specimen), the
//! recipe example's batch-weighing check, and the interval molar mass the molecule card prints. Each takes the same
//! library calls the crates' own tests make; nothing here computes chemistry of its own.

use super::{decimal, json_string};

fn refusal(code: &str, reason: &str, actions: &[String], extra: &str) -> (String, u8) {
    let actions: Vec<String> = actions.iter().map(|a| json_string(a)).collect();
    (
        format!(
            "{{\"schema\":\"fchem.refusal.v1\",\"ok\":false,\"code\":{},\"reason\":{},\"next_actions\":[{}]{extra}}}",
            json_string(code),
            json_string(reason),
            actions.join(",")
        ),
        2,
    )
}

/// The exact interval molar mass of a formula, as `{"lo","hi","unit"}` with rational endpoints, or `null`.
/// K-VER's own recomputation: the pinned CIAAW intervals times the CODATA molar mass constant.
pub fn molar_mass_json(formula: &str) -> String {
    use fchem_admit::MolarMassUnit;
    use fchem_admit::enclosure::Definition;
    let def = Definition::MolarMass { formula: formula.into(), unit: MolarMassUnit::GramPerMole };
    match def.recompute() {
        Ok(r) => format!(
            "{{\"lo\":\"{}\",\"hi\":\"{}\",\"lo_f64\":{},\"hi_f64\":{},\"unit\":\"g/mol\"}}",
            r.exact.lo(),
            r.exact.hi(),
            r.lo,
            r.hi
        ),
        Err(_) => "null".to_string(),
    }
}

fn checks_json(record: &fchem_admit::AdmissionRecord) -> String {
    let dependencies = |entries: &[(&str, &str)]| {
        entries.iter().map(|(name, hash)| format!("{}:{}", json_string(name), json_string(hash)))
            .collect::<Vec<_>>().join(",")
    };
    let checks = record.independent_checks().iter().map(|check| {
        format!(
            "{{\"checker\":{},\"code\":{{{}}},\"tables\":{{{}}},\"toolchain\":{},\"outcome\":{}}}",
            json_string(check.checker), dependencies(check.code), dependencies(check.tables),
            json_string(check.toolchain), json_string(check.outcome.as_str()),
        )
    }).collect::<Vec<_>>().join(",");
    format!("\"independent_checks\":[{checks}],\"effective_passes\":{}", record.effective_passes())
}

/// Ask K-VER to admit a molar-mass claim as `Verified`.
///
/// Lines: `formula F`, `unit g/mol|kg/mol`, `submit honest|wide|narrow|shift|model`. `honest` submits K-VER's own
/// recomputed interval; `wide` and `narrow` move one bound by one floating-point step; `shift` moves the whole interval
/// by its width; `model` submits the honest interval with a model card attached. Only `honest` is admitted.
pub fn admit(text: &str) -> (String, u8) {
    use fchem_admit::enclosure::Definition;
    use fchem_admit::{Admitter, KVerRequest, MolarMassUnit};
    use fchem_claim::claim::{ClaimSubject, MaturityLevel, QuantityKind, SubjectRef};
    use fchem_claim::origin::ModelSource;
    use fchem_claim::refs::{CandidateDesignRef, RunReceiptRef, RungId};
    use fchem_claim::{ChemClaim, ClaimForm, ClaimKey, ClaimParts, EstimatedDeclaration};
    use fs_evidence::{Color, Evidence, NumericalCertificate, ProvenanceHash};

    let invalid = |reason: &str| {
        refusal("FCHEM-IO-BRIDGE", reason, &["Supply one formula and at most one unit and submission mode.".into()], "")
    };
    let (mut formula, mut unit, mut submit) = (None, None, None);
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        match line.split_once(' ') {
            // Keep the original formula bytes. The parser decides syntax.
            Some(("formula", v)) if formula.is_none() => formula = Some(v),
            Some(("unit", "g/mol")) if unit.is_none() => unit = Some(MolarMassUnit::GramPerMole),
            Some(("unit", "kg/mol")) if unit.is_none() => unit = Some(MolarMassUnit::KilogramPerMole),
            Some(("submit", v)) if submit.is_none() => submit = Some(v),
            _ => return invalid("unknown or repeated admission field"),
        }
    }
    let Some(formula) = formula else { return invalid("missing formula") };
    let unit = unit.unwrap_or(MolarMassUnit::GramPerMole);
    let submit = submit.unwrap_or("honest");
    let def = Definition::MolarMass { formula: formula.into(), unit };
    let recomputed = match def.recompute() {
        Ok(r) => r,
        Err(e) => return refusal(&e.code.to_string(), &e.reason, &e.next_actions, ""),
    };
    let (lo, hi) = (recomputed.lo, recomputed.hi);
    let width = hi - lo;
    let (value, sub_lo, sub_hi, cards): (f64, f64, f64, Vec<String>) = match submit {
        "honest" => (lo, lo, hi, vec![]),
        "wide" => (lo, lo.next_down(), hi, vec![]),
        "narrow" => (hi, lo.next_up(), hi, vec![]),
        "shift" => (lo + width, lo + width, hi + width, vec![]),
        "model" => (lo, lo, hi, vec!["fchem:gc-model".to_string()]),
        _ => return invalid("use honest, wide, narrow, shift or model as the submission mode"),
    };
    let declared = match EstimatedDeclaration::new(Color::Estimated { estimator: "fchem:web-figure".into(), dispersion: 0.0 }) {
        Ok(d) => d,
        Err(e) => return refusal("FCHEM-IO-BRIDGE", &format!("{e}"), &[], ""),
    };
    let Some(key) = ClaimKey::new("molar-mass.web") else {
        return refusal("FCHEM-IO-BRIDGE", "the claim key is not valid", &[], "");
    };
    let mut evidence = Evidence::exact(value, ProvenanceHash(7));
    evidence.numerical = if sub_lo.to_bits() == sub_hi.to_bits() {
        NumericalCertificate::exact(sub_lo)
    } else {
        NumericalCertificate::enclosure(sub_lo, sub_hi)
    };
    evidence.model.cards = cards.clone();
    let claim = ChemClaim::computed(
        ClaimParts {
            key,
            subject: ClaimSubject { subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes([1; 32])), checkpoint: None },
            evidence,
            form: ClaimForm::Absolute,
            quantity: QuantityKind::Definitional,
            provider_level: MaturityLevel::L2,
        },
        ModelSource::Rung(RungId::from_full_bytes([2; 32])),
        RunReceiptRef::from_full_bytes([3; 32]),
        declared,
    );
    let numbers = format!(
        ",\"definition\":{},\"semantics\":{},\"recomputed\":{{\"lo\":{lo},\"hi\":{hi},\"exact_lo\":\"{}\",\"exact_hi\":\"{}\"}},\"submitted\":{{\"lo\":{sub_lo},\"hi\":{sub_hi},\"model_cards\":[{}]}},\"unit\":\"{}\"",
        json_string(&def.id().to_string()),
        json_string(recomputed.semantics.as_str()),
        recomputed.exact.lo(),
        recomputed.exact.hi(),
        cards.iter().map(|c| json_string(c)).collect::<Vec<_>>().join(","),
        unit.symbol()
    );
    let mut admitter = Admitter::new();
    let request = KVerRequest::new(&claim, &def, admitter.policy());
    match admitter.admit_kver(&request) {
        Ok(admission) => {
            let (a_lo, a_hi) = match admission.colour().admitted_color() {
                Color::Verified { lo, hi } => (*lo, *hi),
                _ => return refusal("FCHEM-IO-BRIDGE", "the admitted colour is not Verified", &[], &numbers),
            };
            let receipt = admission.handle().receipt();
            let Some(record) = admitter.record(receipt) else {
                return invalid("missing K-VER receipt");
            };
            let p = record.proposition();
            let table = p.table.as_ref().map_or_else(|| "null".to_string(), |t| json_string(&t.display()));
            let predicate = json_string(&p.predicate);
            let inputs = p.inputs.len();
            (
                format!(
                    "{{\"schema\":\"fchem.admit.v1\",\"ok\":true,\"colour\":\"Verified\",\"admitted\":{{\"lo\":{a_lo},\"hi\":{a_hi}}},\"receipt\":{},\"policy\":{},\"table\":{table},\"predicate\":{predicate},\"inputs\":{inputs},{}{numbers}}}",
                    json_string(&receipt.to_string()),
                    json_string(&admitter.policy().display()),
                    checks_json(record),
                ),
                0,
            )
        }
        Err(e) => refusal(&e.code.to_string(), &e.reason, &e.next_actions, &numbers),
    }
}

/// The identity of an ordered exposure history. One segment per line:
/// `exposure|recovery DURATION_S TEMPERATURE_K AMBIENT_RH MEDIUM STRAIN IRRADIANCE_W_M2`, all exact decimals.
pub fn history(text: &str) -> (String, u8) {
    use fchem_specimen::{ExposureHistory, ExposureSegment, SegmentKind, SegmentSpec};
    let mut segments = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        let [kind, duration, temperature, rh, medium, strain, irradiance] = parts[..] else {
            return refusal("FCHEM-IO-BRIDGE", &format!("the segment {line:?} needs seven fields"), &[], "");
        };
        let kind = match kind {
            "exposure" => SegmentKind::Exposure,
            "recovery" => SegmentKind::Recovery,
            other => return refusal("FCHEM-IO-BRIDGE", &format!("unknown segment kind {other:?}"), &[], ""),
        };
        let number = |v: &str| decimal(v);
        let (Some(duration_s), Some(temperature_k), Some(ambient_rh), Some(strain), Some(irradiance_w_m2)) =
            (number(duration), number(temperature), number(rh), number(strain), number(irradiance))
        else {
            return refusal("FCHEM-IO-BRIDGE", &format!("the segment {line:?} has a value that is not an exact decimal"), &[], "");
        };
        let spec = SegmentSpec { kind, duration_s, temperature_k, ambient_rh, medium: medium.to_string(), strain, irradiance_w_m2 };
        match ExposureSegment::new(spec) {
            Ok(s) => segments.push(s),
            Err(e) => {
                let code = e.code().map_or("FCHEM-ID-OUT-OF-DOMAIN".to_string(), |c| c.as_str().to_string());
                let reason = format!("segment {}: {e}", segments.len() + 1);
                return refusal(&code, &reason, &[e.repair().to_string()], "");
            }
        }
    }
    let history = ExposureHistory::new(segments);
    let total = history.total_duration_s().map_or_else(|| "null".to_string(), |t| json_string(&t.to_string()));
    (
        format!(
            "{{\"schema\":\"fchem.history.v1\",\"ok\":true,\"id\":{},\"segments\":{},\"total_duration_s\":{total}}}",
            json_string(&history.display()),
            history.len()
        ),
        0,
    )
}
