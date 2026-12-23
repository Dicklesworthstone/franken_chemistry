//! The commands of this crate: arguments in, one JSON record and an exit code out.
//!
//! `fchem` runs them (`annex/fchem-cli`), and each is also a program of its own under `examples/`.

pub mod coating_crossing;
pub mod migrant_film;
pub mod migrant_ledger;
pub mod probe_tack;
pub mod tack_panel;

use std::fs::File;
use std::io::{self, Read};

use crate::{Refusal, Result};
use migrant_film::CliOutcome;
use migrant_ledger::string;

/// The record of a finished command, or its refusal in the same place.
fn outcome(result: Result<String>) -> CliOutcome {
    match result {
        Ok(output) => CliOutcome {
            output,
            exit_code: 0,
        },
        Err(error) => CliOutcome {
            output: format!(
                "{{\"refusal\":{},\"reason\":{},\"repair\":{}}}",
                string(error.code.as_str()),
                string(&error.reason),
                string(&error.next_actions.join(" "))
            ),
            exit_code: 1,
        },
    }
}

/// Read a file, or standard input for `-`, and stop one byte after `limit`. The caller refuses what is longer.
/// `what` names the input when it cannot be opened, and when it cannot be read.
fn read_text(
    path: &str,
    limit: usize,
    what: [&str; 2],
    invalid: fn(String) -> Refusal,
) -> Result<String> {
    let input: Box<dyn Read> = if path == "-" {
        Box::new(io::stdin())
    } else {
        Box::new(File::open(path).map_err(|e| invalid(format!("cannot open {}: {e}", what[0])))?)
    };
    let mut document = String::new();
    input
        .take(limit as u64 + 1)
        .read_to_string(&mut document)
        .map_err(|e| invalid(format!("cannot read {}: {e}", what[1])))?;
    Ok(document)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::crossing::path_refusal;

    #[test]
    fn an_endless_file_is_read_one_byte_past_its_limit() {
        let text = read_text("/dev/zero", 1000, ["zeros"; 2], path_refusal).unwrap();
        assert_eq!(text.len(), 1001);
        let absent = read_text(
            "/dev/null/absent",
            1000,
            ["trace", "UTF-8 trace"],
            path_refusal,
        );
        assert!(
            absent
                .unwrap_err()
                .reason
                .starts_with("cannot open trace: ")
        );
    }
}
