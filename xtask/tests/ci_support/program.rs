//! New programs for tests.

use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

/// Its own process writes the file, so that no thread of the test program ever has it open for writing.
const WRITE: &str = "import os, sys\npath = sys.argv[1]\nwith open(path, 'wb') as f:\n    \
                     f.write(sys.stdin.buffer.read())\nos.chmod(path, 0o755)\n";

/// Writes an executable file that can be started at once.
///
/// With `std::fs::write` it sometimes cannot (fc-bd-001-9oq0o). A child that another test is starting has a copy of every open
/// file until its `exec`, and Linux refuses to run a program that somebody has open for writing: "Text file busy".
pub fn write(path: &Path, text: &str) {
    let mut writer = Command::new("python3")
        .args(["-I", "-c", WRITE])
        .arg(path)
        .stdin(Stdio::piped())
        .spawn()
        .expect("python3");
    let mut pipe = writer.stdin.take().expect("a pipe");
    pipe.write_all(text.as_bytes()).expect("written");
    drop(pipe);
    assert!(writer.wait().expect("python3").success());
}
