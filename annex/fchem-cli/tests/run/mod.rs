//! Run the built `fchem` and check the envelopes it prints, for the test files that look at whole answers.

use std::io::Write as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Instant;

use fchem_cli::json::Value;

pub struct Ran {
    pub exit: i32,
    pub envelope: Value,
    /// The one line of JSON it printed.
    pub line: String,
    pub elapsed_ms: u128,
}

impl Ran {
    pub fn text(&self, path: &str) -> Option<&str> {
        self.envelope.at(path).and_then(Value::as_str)
    }

    pub fn code(&self) -> &str {
        self.text("refusal.code").unwrap_or("none")
    }

    pub fn payload(&self) -> &Value {
        self.envelope.get("payload").unwrap()
    }
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Use the same repository-relative example paths for table and JSON requests.
pub fn fchem_command() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_fchem"));
    command.current_dir(root());
    command
}

/// Run `fchem ARGS --format json` at the repository root.
pub fn fchem(args: &[&str]) -> Ran {
    fchem_input(args, None)
}

/// As `fchem`, with optional text on standard input. Close the pipe before
/// waiting so a reader consuming the complete document sees EOF.
pub fn fchem_input(args: &[&str], input: Option<&str>) -> Ran {
    let mut words = args.to_vec();
    words.extend(["--format", "json"]);
    fchem_exact(&words, input)
}

/// Run literal arguments, including verb arguments after a global `--`.
pub fn fchem_exact(args: &[&str], input: Option<&str>) -> Ran {
    let start = Instant::now();
    let mut command = fchem_command();
    command.args(args);
    let out = if let Some(text) = input {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    } else {
        command.output().unwrap()
    };
    let elapsed_ms = start.elapsed().as_millis();
    let line = String::from_utf8(out.stdout).unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(said.is_empty(), "{args:?}: {said}");
    Ran {
        exit: out.status.code().unwrap(),
        envelope: Value::parse(line.trim_end()).unwrap(),
        line,
        elapsed_ms,
    }
}

/// What the published validator says against these envelopes, if anything.
pub fn validate(lines: &[String]) -> Result<(), String> {
    let mut child = Command::new("python3")
        .args(["-I", "docs/delivery/FW-51/validate_envelope_v1.py", "-"])
        .current_dir(root())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("these tests need python3");
    // The validator stops at the first bad line, so the end of a long input may find no reader.
    let mut input = child.stdin.take().unwrap();
    let sent = input.write_all(lines.concat().as_bytes());
    drop(input);
    let out = child.wait_with_output().unwrap();
    let said = String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned();
    if sent.is_ok()
        && out.status.success()
        && said.contains(&format!("PASS {} envelopes", lines.len()))
    {
        Ok(())
    } else {
        Err(said)
    }
}

pub fn assert_valid(lines: &[String]) {
    assert_eq!(validate(lines), Ok(()));
}
