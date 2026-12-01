//! Check (7): oracle fixtures carry tool, version, input hash and convention vector (BD-054.06; plan §33.4,
//! §33.6; G-VV-CGO-02, PD-61).
//!
//! An oracle fixture is declared by any TOML file under `data/` whose root table sets `role = "oracle"` ([U] default).
//! It must carry non-blank `tool` and `version` strings, an `input_hash` of the form `b3:<64 lower hex>` or
//! `sha256:<64 lower hex>`, and a non-empty `convention_vector` (a table or an array). The oracle policy gates
//! CGO-01…04 stay BD-061's: this check reads the fields only.

use super::corpus::Corpus;
use super::{CheckId, CheckRun, Finding};
use crate::registry_toml::TomlValue;

fn digest_ok(s: &str) -> bool {
    let hex = s.strip_prefix("b3:").or_else(|| s.strip_prefix("sha256:"));
    hex.is_some_and(|h| h.len() == 64 && h.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
}

#[must_use]
pub fn check(corpus: &Corpus) -> CheckRun {
    let mut run = CheckRun::default();
    for m in corpus.data_manifests.iter().filter(|m| m.role == "oracle") {
        run.cases += 1;
        let Ok(t) = &m.table else { continue };
        let blank = |k: &str| {
            t.get(k)
                .and_then(TomlValue::as_str)
                .is_none_or(|s| s.trim().is_empty())
        };
        let mut missing = Vec::new();
        for k in ["tool", "version"] {
            if blank(k) {
                missing.push(k.to_owned());
            }
        }
        if !t
            .get("input_hash")
            .and_then(TomlValue::as_str)
            .is_some_and(digest_ok)
        {
            missing.push("input_hash (b3:<hex64> or sha256:<hex64>)".to_owned());
        }
        let cv_ok = match t.get("convention_vector") {
            Some(TomlValue::Table(cv)) => !cv.is_empty(),
            Some(TomlValue::Array(cv)) => !cv.is_empty(),
            _ => false,
        };
        if !cv_ok {
            missing.push("convention_vector".to_owned());
        }
        for field in missing {
            run.findings.push(
                Finding::new(
                    CheckId::Oracle,
                    "oracle-field-missing",
                    m.path.clone(),
                    "tool, version, input hash and convention vector (G-VV-CGO-02)",
                    format!("missing or malformed {field}"),
                )
                .with_input(m.digest),
            );
        }
    }
    run.findings.sort();
    run
}
