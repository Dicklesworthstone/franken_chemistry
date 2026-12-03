//! §56.0 JSON-lines for the grant-layer tests, in `docs/delivery/LOG_SCHEMA.md` form: the shared `CheckLine` fields
//! plus `grants` (kind and basis per entry) and `policy` (the permission-policy fingerprint in force on a line that
//! records a grant decision, as §56.0's GR-7 sample line does; `null` otherwise). The fingerprint is also an input.

use crate::permission::GrantSet;
use crate::test_support::{git_rev, json_str, rfc3339_now};
use std::fmt::Write as _;
use std::time::Instant;

pub(crate) struct GrantLine {
    pub(crate) bead: &'static str,
    pub(crate) stage: String,
    pub(crate) inputs: Vec<(String, String)>,
    pub(crate) outcome: &'static str,
    pub(crate) refusal: Option<String>,
    pub(crate) colour: Option<&'static str>,
    pub(crate) grants: String,
    pub(crate) policy: Option<String>,
    pub(crate) extra: Vec<(String, String)>,
    pub(crate) started: Instant,
}

impl GrantLine {
    pub(crate) fn new(bead: &'static str, stage: impl Into<String>, started: Instant) -> Self {
        Self {
            bead,
            stage: stage.into(),
            inputs: Vec::new(),
            outcome: "PASS",
            refusal: None,
            colour: None,
            grants: "[]".into(),
            policy: None,
            extra: Vec::new(),
            started,
        }
    }

    pub(crate) fn input(mut self, name: &str, value: String) -> Self {
        self.inputs.push((name.to_owned(), value));
        self
    }

    pub(crate) fn seed(self, seed: u64) -> Self {
        self.input("seed", format!("seed:{seed}"))
    }

    pub(crate) fn outcome(mut self, pass: bool) -> Self {
        self.outcome = if pass { "PASS" } else { "FAIL" };
        self
    }

    /// A deferred arm: listed, never PASS (§54.0 rule 2).
    pub(crate) fn pending(mut self) -> Self {
        self.outcome = "PENDING";
        self
    }

    pub(crate) fn refusal(mut self, code: Option<&str>) -> Self {
        self.refusal = code.map(str::to_owned);
        self
    }

    pub(crate) fn colour(mut self, colour: &'static str) -> Self {
        self.colour = Some(colour);
        self
    }

    /// Record a grant decision: its grants, and the policy fingerprint in `policy` and `inputs`.
    pub(crate) fn granted(mut self, set: &GrantSet) -> Self {
        self.grants = set.summary_json();
        self.policy = Some(set.policy_fingerprint().to_owned());
        self.inputs.push((
            "permission_policy".into(),
            set.policy_fingerprint().to_owned(),
        ));
        self
    }

    pub(crate) fn extra(mut self, name: &str, json: String) -> Self {
        self.extra.push((name.to_owned(), json));
        self
    }

    pub(crate) fn render(&self) -> String {
        assert!(["PASS", "FAIL", "PENDING"].contains(&self.outcome));
        assert!(
            !self.inputs.is_empty(),
            "inputs must name what the case read"
        );
        for (name, value) in &self.inputs {
            let ok = value.strip_prefix("b3:").is_some_and(|h| h.len() == 64)
                || (name == "seed"
                    && value
                        .strip_prefix("seed:")
                        .is_some_and(|s| s.parse::<u64>().is_ok()));
            assert!(
                ok,
                "input {name} = {value:?} is neither b3:<hex64> nor a seed"
            );
        }
        if let Some(p) = &self.policy {
            assert!(p.starts_with("b3:") && p.len() == 67, "policy {p}");
        }
        let inputs: Vec<String> = self
            .inputs
            .iter()
            .map(|(n, v)| format!("{}:{}", json_str(n), json_str(v)))
            .collect();
        let run = std::env::var("FCHEM_RUN_ID")
            .unwrap_or_else(|_| format!("fchem-claim-bd450-{}", std::process::id()));
        let mut line = format!(
            "{{\"ts\":{},\"run\":{},\"bead\":{},\"journey\":null,\"stage\":{},\"crate\":\"fchem-claim\",\"git_rev\":{},\
             \"inputs\":{{{}}},\"outcome\":{},\"refusal\":{},\"colour\":{},\"grants\":{},\"policy\":{},\
             \"budget\":{{\"wall_s\":3600,\"rss_mib\":16384,\"cores\":8}},\"elapsed_ms\":{}",
            json_str(&rfc3339_now()),
            json_str(&run),
            json_str(self.bead),
            json_str(&self.stage),
            json_str(&git_rev()),
            inputs.join(","),
            json_str(self.outcome),
            self.refusal.as_deref().map_or("null".to_owned(), json_str),
            self.colour.map_or("null".to_owned(), json_str),
            self.grants,
            self.policy.as_deref().map_or("null".to_owned(), json_str),
            self.started.elapsed().as_millis(),
        );
        for (name, json) in &self.extra {
            let _ = write!(line, ",{}:{json}", json_str(name));
        }
        line.push('}');
        line
    }
}

/// `b3:<hex64>` of a debug rendering (what a case read).
pub(crate) fn b3_of(text: &str) -> String {
    crate::test_support::b3(text.as_bytes())
}
