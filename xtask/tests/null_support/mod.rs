//! FW-60.02a: keep the interpretation fixed while changing order and serialization.
//! Each gate consumes the bytes also shown to a deliberately wrong byte-for-byte check.

use std::collections::BTreeSet;
use std::time::Instant;
use xtask::journey::b3::digest;
use xtask::journey::run_log::RunLine;

const COUNT: usize = 1024;

pub fn check(
    gate: &str,
    test: &[u8],
    original: &str,
    mut vary: impl FnMut(usize) -> String,
    mut accepts: impl FnMut(&str) -> bool,
) {
    let start = Instant::now();
    assert!(accepts(original), "{gate}: baseline refused");
    let mut seen = BTreeSet::new();
    let mut failures = Vec::new();
    let mut planted = 0;
    for i in 1..=COUNT {
        let text = vary(i);
        assert!(
            seen.insert(digest(text.as_bytes())),
            "{gate}: repeated variant {i}"
        );
        if !accepts(&text) {
            failures.push(i);
        }
        // Plant: require the original spelling instead of the original meaning.
        planted += usize::from(text != original);
    }
    let ok = failures.is_empty() && planted > 0;
    let alarms = failures.len();
    let name = env!("CARGO_CRATE_NAME");
    let row = RunLine::check("BD-001", format!("FW-60.02/{gate}/null-variants"), start)
        .budget(1200, 16384, 1)
        .input("test", digest(test))
        .input("enumerator", digest(include_bytes!("mod.rs")))
        .input("original", digest(original.as_bytes()))
        .input("variants", digest(seen.into_iter().collect::<String>().as_bytes()))
        .outcome(if ok { "PASS" } else { "FAIL" })
        .extra("detail", format!(
            r#"{{"fw_bead":"FW-60.02a","command":"cargo test --locked -j 1 -p xtask --test {name} fw60_null -- --nocapture --test-threads=1","variants":{COUNT},"false_alarms":{alarms},"planted_false_alarms":{planted},"exit_code":{}}}"#,
            u8::from(!ok)
        ))
        .render()
        .expect("valid null-run log");
    println!("FW60_NULL {row}");
    assert!(ok, "{gate}: failed ranks {failures:?}, plant {planted}");
}

/// Use tabs or spaces after structural punctuation only. Never insert a newline
/// into JSONL, or change a string that happens to contain JSON syntax.
#[allow(dead_code)] // Shared by the JSON readers only.
pub fn json(text: &str, rank: usize) -> String {
    let mut out = String::with_capacity(text.len() + 11);
    let (mut quoted, mut escape) = (false, false);
    let mut bit = 1;
    for (at, c) in text.char_indices() {
        out.push(c);
        if escape {
            escape = false;
        } else if quoted && c == '\\' {
            escape = true;
        } else if c == '"' {
            quoted = !quoted;
        } else if !quoted && matches!(c, '{' | ':' | ',' | '[') {
            out.push(if rank & bit == 0 { ' ' } else { '\t' });
            bit *= 2;
            if bit > COUNT {
                out.push_str(&text[at + 1..]);
                return out;
            }
        }
    }
    panic!("expected at least eleven JSON separators")
}

/// Blank and comment lines between records. Keep each existing line intact.
#[allow(dead_code)] // Shared by the Rust and TOML readers only.
pub fn lines(text: &str, rank: usize, comment: &str) -> String {
    let mut out = String::new();
    for (i, line) in text.split_inclusive('\n').enumerate() {
        if i < 11 && rank & (1 << i) != 0 {
            out.push_str(comment);
            out.push_str("\n\n");
        }
        out.push_str(line);
    }
    out
}
