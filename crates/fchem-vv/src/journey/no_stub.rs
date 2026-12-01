//! The INV-WEDGE-02 no-stub check (BD-064.05; §37.1): every run stage produces at least one observable that was not
//! one of its inputs. A stage that hands back only what it was given is a stub, and the journey is red.
//!
//! The observables of a run stage are the keys it produced plus, for a refusal, `refusal:<CODE>` (a recorded typed
//! refusal is an observable the inputs did not hold). `Absent` stages did not run and are not checked; a `Failed`
//! stage is already red. Green does NOT prove the new observable is meaningful, only that it is new: a stage that
//! renames an input passes this check, and the stage adapters' own tests are what pin values.

use std::fmt;

/// A stub finding: the stage, its inputs and what it produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StubFinding {
    /// The stage.
    pub stage: String,
    /// Its input keys.
    pub inputs: Vec<String>,
    /// Its observables.
    pub observables: Vec<String>,
}

impl fmt::Display for StubFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "INV-WEDGE-02: stage `{}` produced no observable outside its inputs (inputs {:?}, observables {:?})",
            self.stage, self.inputs, self.observables
        )
    }
}

/// The observables of a run stage: its produced keys, and `refusal:<code>` when it refused.
#[must_use]
pub fn observables(produced: &[String], refusal: Option<&str>) -> Vec<String> {
    let mut out: Vec<String> = produced.to_vec();
    if let Some(code) = refusal {
        out.push(format!("refusal:{code}"));
    }
    out
}

/// Fail when no observable is new relative to `inputs`.
pub fn check(stage: &str, inputs: &[String], observables: &[String]) -> Result<(), StubFinding> {
    if observables.iter().any(|o| !inputs.contains(o)) {
        Ok(())
    } else {
        Err(StubFinding {
            stage: stage.to_owned(),
            inputs: inputs.to_vec(),
            observables: observables.to_vec(),
        })
    }
}
