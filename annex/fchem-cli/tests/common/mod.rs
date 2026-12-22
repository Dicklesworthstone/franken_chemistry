//! One plan §56.0 log line, for the test files that report what they ran.
//!
//! `cargo xtask check-log` reads these lines. It accepts `BD-` bead ids only, so an FW bead goes in `detail`, under
//! BD-107 as in `docs/delivery/FW-51/log.jsonl`.

use fchem_cli::json;

/// `detail` holds the members of a JSON object. `inputs` is a whole one: `b3:` digests and a `seed`.
pub struct Line<'a> {
    pub bead: &'a str,
    pub stage: &'a str,
    pub detail: String,
    pub inputs: String,
    pub outcome: &'a str,
    pub refusal: Option<&'a str>,
    pub git_rev: Option<&'a str>,
    pub elapsed_ms: u128,
}

/// The §56.0 revision names the base commit. Keep the build's complete identifier in
/// `detail.binary_rev`, including the marker for any uncommitted changes. Never turn a
/// malformed or missing revision into a reportable one.
pub fn log_revision(rev: &str) -> &str {
    let base = rev.strip_suffix("-dirty").unwrap_or(rev);
    if base.len() == 40
        && base
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        base
    } else {
        "unrecorded"
    }
}

impl Line<'_> {
    pub fn print(&self) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let days = now / 86_400;
        // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
        let z = days + 719_468;
        let (era, doe) = (z / 146_097, z % 146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let (day, month) = (
            doy - (153 * mp + 2) / 5 + 1,
            if mp < 10 { mp + 3 } else { mp - 9 },
        );
        let year = yoe + era * 400 + u64::from(month <= 2);
        let (h, m, s) = (now % 86_400 / 3600, now % 3600 / 60, now % 60);
        // A table has no envelope to read the revision from. The tests and the binary come from one build.
        let revision = self
            .git_rev
            .or(option_env!("FCHEM_GIT_REV"))
            .unwrap_or("unrecorded");
        // `FW-51.09` starts runs named `fw51-09-...`.
        let run = self.bead.replace("FW-", "fw").replace('.', "-");
        println!(
            "{{\"bead\":\"BD-107\",\"budget\":{{\"cores\":1,\"rss_mib\":16384,\"wall_s\":3600}},\"colour\":null,\"crate\":\"fchem-cli\",\"detail\":{{\"fw_bead\":{},\"binary_rev\":{},{}}},\"elapsed_ms\":{},\"git_rev\":{},\"grants\":[],\"inputs\":{},\"journey\":null,\"outcome\":{},\"policy\":null,\"refusal\":{},\"run\":\"{run}-{now}\",\"stage\":{},\"ts\":\"{year:04}-{month:02}-{day:02}T{h:02}:{m:02}:{s:02}+00:00\"}}",
            json::string(self.bead),
            json::string(revision),
            self.detail,
            self.elapsed_ms,
            json::string(log_revision(revision)),
            self.inputs,
            json::string(self.outcome),
            json::optional(self.refusal),
            json::string(self.stage),
        );
    }
}
