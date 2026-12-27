//! The commands of this crate: arguments in, one JSON record and an exit code out.
//!
//! `fchem` runs them (`annex/fchem-cli`), and each is also a program of its own under `examples/`.

pub mod coating_crossing;
pub mod migrant_film;
pub mod migrant_ledger;
pub mod probe_tack;
pub mod tack_panel;

use std::fs::{self, File};
use std::io::{self, Read};
use std::string::FromUtf8Error;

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

/// Open an existing regular file (following symlinks to regular files) without blocking on a named pipe.
///
/// Checking `fs::metadata` (`stat`) before `File::open` avoids blocking in `open(2)` on a FIFO or
/// symlink to a FIFO without adding OS-specific dependencies; re-checking `File::metadata` (`fstat`)
/// after open refuses any non-regular file opened through a concurrent path swap.
fn open_regular_file(path: &str, what: &str, invalid: fn(String) -> Refusal) -> Result<File> {
    let meta = fs::metadata(path).map_err(|e| invalid(format!("cannot open {what}: {e}")))?;
    if !meta.is_file() {
        return Err(invalid(format!("cannot open {what}: not a regular file")));
    }
    let file = File::open(path).map_err(|e| invalid(format!("cannot open {what}: {e}")))?;
    let opened = file
        .metadata()
        .map_err(|e| invalid(format!("cannot open {what}: {e}")))?;
    if !opened.is_file() {
        return Err(invalid(format!("cannot open {what}: not a regular file")));
    }
    Ok(file)
}

/// Read at most `limit` UTF-8 bytes from `reader`, stopping one byte past `limit`.
///
/// Reading raw bytes before UTF-8 decoding keeps exact byte-limit refusals even when a multibyte
/// UTF-8 sequence straddles byte `limit + 1`.
fn read_bounded(
    reader: impl Read,
    limit: usize,
    read_err: impl FnOnce(io::Error) -> Refusal,
    too_large: impl FnOnce() -> Refusal,
    bad_utf8: impl FnOnce(FromUtf8Error) -> Refusal,
) -> Result<String> {
    let mut bytes = Vec::new();
    let take_limit = u64::try_from(limit).unwrap_or(u64::MAX).saturating_add(1);
    reader
        .take(take_limit)
        .read_to_end(&mut bytes)
        .map_err(read_err)?;
    if bytes.len() > limit {
        return Err(too_large());
    }
    String::from_utf8(bytes).map_err(bad_utf8)
}

/// Read a regular file, or standard input for `-`, bounded to `limit` UTF-8 bytes.
/// `what` names the input when it cannot be opened, and when it cannot be read.
fn read_text(
    path: &str,
    limit: usize,
    what: [&str; 2],
    too_large: &str,
    invalid: fn(String) -> Refusal,
) -> Result<String> {
    let read_err = |e: io::Error| invalid(format!("cannot read {}: {e}", what[1]));
    let oversize = || invalid(too_large.to_owned());
    let bad_utf8 = |e: FromUtf8Error| invalid(format!("cannot read {}: {e}", what[1]));
    if path == "-" {
        read_bounded(io::stdin().lock(), limit, read_err, oversize, bad_utf8)
    } else {
        let file = open_regular_file(path, what[0], invalid)?;
        read_bounded(file, limit, read_err, oversize, bad_utf8)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::crossing::path_refusal;

    #[test]
    fn bounded_reader_enforces_exact_limit_on_endless_and_boundary_streams() {
        let read = |reader: &mut dyn Read, limit: usize| {
            read_bounded(
                reader,
                limit,
                |e| path_refusal(format!("cannot read input: {e}")),
                || path_refusal("document exceeds limit"),
                |e| path_refusal(format!("cannot read UTF-8 input: {e}")),
            )
        };

        let exact = vec![b'a'; 1000];
        assert_eq!(read(&mut exact.as_slice(), 1000).unwrap().len(), 1000);
        let over = vec![b'a'; 1001];
        assert_eq!(
            read(&mut over.as_slice(), 1000).unwrap_err().reason,
            "document exceeds limit"
        );
        // Endless stream (e.g. unbounded stdin) stops at limit + 1 without exhausting memory.
        let mut endless = io::repeat(b'a');
        assert_eq!(
            read(&mut endless, 1000).unwrap_err().reason,
            "document exceeds limit"
        );
        // Multibyte UTF-8 straddling byte limit + 1 still refuses on size rather than UTF-8.
        let mut straddle = "a".repeat(1000);
        straddle.push('µ');
        assert_eq!(straddle.len(), 1002);
        assert_eq!(
            read(&mut straddle.as_bytes(), 1000).unwrap_err().reason,
            "document exceeds limit"
        );
        assert!(
            read(&mut &b"\xff"[..], 1000)
                .unwrap_err()
                .reason
                .starts_with("cannot read UTF-8 input: ")
        );
        assert_eq!(read(&mut &b""[..], 0).unwrap(), "");
        assert_eq!(
            read(&mut &b"x"[..], 0).unwrap_err().reason,
            "document exceeds limit"
        );

        struct ShortReader<'a> {
            data: &'a [u8],
            pos: usize,
            calls: usize,
            reads: usize,
        }
        impl Read for ShortReader<'_> {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                self.calls += 1;
                if self.calls % 3 == 1 {
                    return Err(io::Error::new(io::ErrorKind::Interrupted, "retry"));
                }
                if self.pos >= self.data.len() || buf.is_empty() {
                    return Ok(0);
                }
                let n = (self.calls % 3 + 1)
                    .min(buf.len())
                    .min(self.data.len() - self.pos);
                buf[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
                self.pos += n;
                self.reads += n;
                Ok(n)
            }
        }

        // Multibyte UTF-8 split across 1–3 byte short reads and EINTR reassembles at exact limit.
        let split_utf8 = "aµbµcµdµeµfµgh";
        assert_eq!(split_utf8.len(), 20);
        let mut exact_short = ShortReader {
            data: split_utf8.as_bytes(),
            pos: 0,
            calls: 0,
            reads: 0,
        };
        assert_eq!(read(&mut exact_short, 20).unwrap(), split_utf8);
        assert_eq!(exact_short.reads, 20);

        // Short reads past limit stop at limit + 1 bytes without draining the rest.
        let excess = vec![b'z'; 50];
        let mut over_short = ShortReader {
            data: &excess,
            pos: 0,
            calls: 0,
            reads: 0,
        };
        assert_eq!(
            read(&mut over_short, 20).unwrap_err().reason,
            "document exceeds limit"
        );
        assert_eq!(over_short.reads, 21);

        let ledger_text = include_str!("../../examples/inputs/hydrolysis.ledger");
        let mut ledger_short = ShortReader {
            data: ledger_text.as_bytes(),
            pos: 0,
            calls: 0,
            reads: 0,
        };
        assert_eq!(
            migrant_ledger::read_document(&mut ledger_short).unwrap(),
            ledger_text
        );
        assert_eq!(ledger_short.reads, ledger_text.len());
    }

    #[test]
    fn regular_file_reader_accepts_ordinary_record_and_rejects_directories() {
        let dir = env!("CARGO_MANIFEST_DIR");
        let fixture_path = Path::new(dir)
            .join("examples")
            .join("inputs")
            .join("hydrolysis.ledger");
        let fixture = fixture_path.to_str().unwrap();
        let expected = include_str!("../../examples/inputs/hydrolysis.ledger");

        let exact = read_text(
            fixture,
            expected.len(),
            ["input document"; 2],
            "too large",
            path_refusal,
        )
        .unwrap();
        assert_eq!(exact, expected);
        assert_eq!(
            read_text(
                fixture,
                expected.len() - 1,
                ["input document"; 2],
                "too large",
                path_refusal,
            )
            .unwrap_err()
            .reason,
            "too large"
        );

        let dir_err = read_text(dir, 1000, ["trace", "UTF-8 trace"], "too large", path_refusal)
            .unwrap_err();
        assert_eq!(dir_err.reason, "cannot open trace: not a regular file");

        let ledger_ok = migrant_ledger::execute(&["--input".into(), fixture.into()]);
        assert_eq!(ledger_ok.exit_code, 0, "{}", ledger_ok.output);
        let ledger_dir = migrant_ledger::execute(&["--input".into(), dir.into()]);
        assert_eq!(ledger_dir.exit_code, 2, "{}", ledger_dir.output);
        assert!(
            ledger_dir
                .output
                .contains("cannot open input document: not a regular file"),
            "{}",
            ledger_dir.output
        );

        let film_dir = migrant_film::execute(&[
            "--ledger".into(),
            fixture.into(),
            "--transport".into(),
            dir.into(),
        ]);
        assert_eq!(film_dir.exit_code, 2, "{}", film_dir.output);
        assert!(
            film_dir
                .output
                .contains("cannot open input: not a regular file"),
            "{}",
            film_dir.output
        );

        let panel_dir = tack_panel::run(&[dir.into(), fixture.into()]).unwrap_err();
        assert_eq!(
            panel_dir.reason,
            "cannot open panel input: not a regular file"
        );
    }

    #[cfg(unix)]
    #[test]
    fn unix_device_nodes_and_absent_paths_are_refused() {
        for device in ["/dev/zero", "/dev/null"] {
            let err = read_text(device, 1000, ["trace", "UTF-8 trace"], "too large", path_refusal)
                .unwrap_err();
            assert_eq!(
                err.reason, "cannot open trace: not a regular file",
                "{device}"
            );
            let ledger = migrant_ledger::execute(&["--input".into(), device.into()]);
            assert_eq!(ledger.exit_code, 2, "{device}: {}", ledger.output);
            assert!(
                ledger
                    .output
                    .contains("cannot open input document: not a regular file"),
                "{device}: {}",
                ledger.output
            );
            let film = migrant_film::execute(&[
                "--ledger".into(),
                device.into(),
                "--transport".into(),
                device.into(),
            ]);
            assert_eq!(film.exit_code, 2, "{device}: {}", film.output);
            assert!(
                film.output
                    .contains("cannot open input: not a regular file"),
                "{device}: {}",
                film.output
            );
        }

        let absent = read_text(
            "/dev/null/absent",
            1000,
            ["trace", "UTF-8 trace"],
            "too large",
            path_refusal,
        )
        .unwrap_err();
        assert!(
            absent.reason.starts_with("cannot open trace: "),
            "{}",
            absent.reason
        );
        assert!(
            !absent.reason.contains("not a regular file"),
            "{}",
            absent.reason
        );
    }
}
