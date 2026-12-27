//! FW-81.01: the digest in a result and the calculation use the same bytes.
//!
//! Here a whole run meets a file that changes while the run reads its inputs. `src/sources/tests.rs` changes files
//! after the last one was read.
#![forbid(unsafe_code)]

mod common;

use std::collections::BTreeSet;
use std::io::{Cursor, Read, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use fchem_cli::json::{self, Value};

const RECIPE: &str = "crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml";
const WEIGHED: &str = "crates/fchem-formulation/tests/data/weighings/illustrative-2k-pu-a.toml";

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Standard input that puts other contents into a file as soon as somebody reads from it, and the last ones at its end.
struct Swap<'a> {
    text: Cursor<String>,
    file: &'a Path,
    other: Option<&'a str>,
    back: Option<&'a str>,
}

impl Read for Swap<'_> {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        if let Some(other) = self.other.take() {
            std::fs::write(self.file, other)?;
        }
        let read = self.text.read(out)?;
        if read == 0
            && !out.is_empty()
            && let Some(back) = self.back.take()
        {
            std::fs::write(self.file, back)?;
        }
        Ok(read)
    }
}

/// The digest and the record that `fchem ARGS` gives.
fn run(args: &[&str], stdin: &mut dyn Read) -> [Value; 2] {
    let args: Vec<String> = args.iter().map(|&a| a.to_owned()).collect();
    let reply = fchem_cli::run(&args, stdin, false);
    let envelope = Value::parse(reply.stdout.trim_end()).unwrap();
    assert_eq!(reply.exit, 0, "{}", reply.stdout);
    ["inputs_blake3", "payload"].map(|key| envelope.get(key).unwrap().clone())
}

fn log(case: &str, started: Instant, first: &[Value; 2], second: &[Value; 2]) {
    let digests = [first, second].map(|answer| answer[0].as_str().unwrap().to_owned());
    common::Line {
        bead: "FW-81.01",
        stage: "input-binding",
        detail: format!(
            "\"case\":{},\"expected\":\"the answer to what was read\",\"actual\":\"the same\"",
            json::string(case)
        ),
        inputs: format!(
            "{{\"first_version\":{},\"second_version\":{},\"seed\":0}}",
            json::string(&digests[0]),
            json::string(&digests[1])
        ),
        outcome: "PASS",
        refusal: None,
        git_rev: None,
        elapsed_ms: started.elapsed().as_millis(),
    }
    .print();
}

#[test]
fn a_file_that_changes_during_a_run_gives_one_version_or_the_other() {
    let started = Instant::now();
    let read = |path| std::fs::read_to_string(repository().join(path)).unwrap();
    let (recipe, light) = (read(RECIPE), read(WEIGHED));
    // One more milligram of water on the balance: 0.060 g and 0.061 g.
    assert_eq!(light.matches("\nwater = \"0.06\"\n").count(), 1);
    let heavy = light.replace("\nwater = \"0.06\"\n", "\nwater = \"0.061\"\n");

    let name = format!("input-binding-{}.toml", std::process::id());
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let path = file.to_str().unwrap();
    let steady = |weighed: &str| {
        std::fs::write(&file, weighed).unwrap();
        run(&["formulate", "weighed", "-", path], &mut recipe.as_bytes())
    };
    let [with_light, with_heavy] = [&light, &heavy].map(|weighed| steady(weighed));
    assert_ne!(with_light[0], with_heavy[0]);
    assert_ne!(with_light[1], with_heavy[1]);

    // The weighing file is captured before waiting for the recipe on stdin, even
    // though the recipe is first on the command line. A later swap affects the next run.
    std::fs::write(&file, &light).unwrap();
    let mut stdin = Swap {
        text: Cursor::new(recipe.clone()),
        file: &file,
        other: Some(&heavy),
        back: None,
    };
    let args = ["formulate", "weighed", "-", path];
    assert_eq!(run(&args, &mut stdin), with_light);
    assert!(stdin.other.is_none());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), heavy);
    assert_eq!(run(&args, &mut recipe.as_bytes()), with_heavy);
    log(
        "changed before it was read",
        started,
        &with_light,
        &with_heavy,
    );

    // Now the recipe is the file. It is read first, and it changes before the calculation starts.
    std::fs::write(&file, &recipe).unwrap();
    let args = ["formulate", "weighed", path, "-"];
    let honest = run(&args, &mut light.as_bytes());
    assert_eq!(honest, with_light);
    let mut stdin = Swap {
        text: Cursor::new(light.clone()),
        file: &file,
        other: Some("not a recipe"),
        back: None,
    };
    assert_eq!(run(&args, &mut stdin), honest);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "not a recipe");
    log("changed after it was read", started, &with_light, &honest);

    // Both replacements happen while reading the pipe, after capturing the named input.
    // In each order, the original contents return by EOF. A digest on either side of the run would miss the swap.
    std::fs::write(&file, &recipe).unwrap();
    let mut stdin = Swap {
        text: Cursor::new(light.clone()),
        file: &file,
        other: Some("not a recipe"),
        back: Some(&recipe),
    };
    assert_eq!(run(&args, &mut stdin), honest);
    assert!(stdin.other.is_none() && stdin.back.is_none());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), recipe);
    std::fs::write(&file, &light).unwrap();
    let mut stdin = Swap {
        text: Cursor::new(recipe),
        file: &file,
        other: Some(&heavy),
        back: Some(&light),
    };
    let args = ["formulate", "weighed", "-", path];
    assert_eq!(run(&args, &mut stdin), with_light);
    assert!(stdin.other.is_none() && stdin.back.is_none());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), light);
    log("changed and put back", started, &with_light, &honest);
}

/// Standard input that keeps its reader waiting once.
struct Slow(Cursor<String>, Duration);

impl Read for Slow {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        std::thread::sleep(std::mem::take(&mut self.1));
        self.0.read(out)
    }
}

/// The recipe itself takes a few milliseconds. So with a limit of 1 s, only the wait for its text can use the limit up.
#[test]
fn the_time_spent_on_reading_counts() {
    let recipe = std::fs::read_to_string(repository().join(RECIPE)).unwrap();
    let wait = Duration::from_millis(1100);
    for (limit, exit) in [("1", 3), ("600", 0)] {
        let args = ["formulate", "recipe", "-", "--budget-wall-s", limit].map(str::to_owned);
        let mut stdin = Slow(Cursor::new(recipe.clone()), wait);
        let reply = fchem_cli::run(&args, &mut stdin, false);
        assert_eq!(reply.exit, exit, "{limit} s: {}", reply.stdout);
        let refused = reply.stdout.contains("FCHEM-WK-BUDGET");
        assert_eq!(refused, exit == 3, "{limit} s: {}", reply.stdout);
    }
}

/// Every line in `src` that opens something besides `sources.rs`, and why it needs no digest.
const OTHERS: [(&str, &str, &str); 5] = [
    (
        "envelope.rs",
        "/proc/self/status",
        "the memory that the run used",
    ),
    (
        "journey.rs",
        "read_dir(&crates)",
        "the contracts, which count as surroundings",
    ),
    (
        "journey.rs",
        "CONTRACT.md",
        "the contracts, which count as surroundings",
    ),
    (
        "journey.rs",
        "symlink_metadata(&path)",
        "a baseline in the private copy",
    ),
    (
        "lib.rs",
        "OpenOptions::new()",
        "the new file of --out-receipt",
    ),
];

#[test]
fn only_one_module_reads_inputs() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut left = vec![source.clone()];
    let (mut seen, mut unknown) = (BTreeSet::new(), Vec::new());
    while let Some(folder) = left.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let name = path
                .strip_prefix(&source)
                .unwrap()
                .to_str()
                .unwrap()
                .to_owned();
            if path.is_dir() {
                left.push(path);
                continue;
            }
            if name.starts_with("sources") {
                continue;
            }
            for line in std::fs::read_to_string(&path).unwrap().lines() {
                let opens = [
                    "fs::read",
                    "fs::metadata",
                    "fs::symlink",
                    "File::open",
                    "OpenOptions::",
                    "stdin()",
                ];
                if !opens.iter().any(|call| line.contains(call)) {
                    continue;
                }
                match OTHERS
                    .iter()
                    .position(|(file, call, _)| name == *file && line.contains(call))
                {
                    Some(known) => _ = seen.insert(known),
                    None => unknown.push(format!("{name}: {}", line.trim())),
                }
            }
        }
    }
    // These two read inside the private copy, or hand standard input to `sources`.
    unknown.retain(|line| {
        ![
            "journey.rs: std::fs::read_to_string(path).map_err(|e| unreadable(path, e))",
            "pack.rs: let latch = match std::fs::read_to_string(&latch_path) {",
            "lib.rs: let mut input = std::io::stdin().lock();",
        ]
        .contains(&line.as_str())
    });
    assert_eq!(unknown, Vec::<String>::new());
    assert_eq!(seen.len(), OTHERS.len(), "a line of OTHERS is gone");
}

fn scratch(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let seq = NEXT.fetch_add(1, Ordering::Relaxed);
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let name = format!("input-binding-{name}-{}-{stamp}-{seq}", std::process::id());
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(base).unwrap();
    let dir = base.join(name);
    std::fs::create_dir(&dir).unwrap();
    dir
}

fn run_reply(args: &[&str], stdin: &mut dyn Read) -> (u8, Value) {
    let args: Vec<String> = args.iter().map(|&a| a.to_owned()).collect();
    let reply = fchem_cli::run(&args, stdin, false);
    let env = Value::parse(reply.stdout.trim_end()).unwrap();
    (reply.exit, env)
}

fn spawn_fchem(args: &[&str], stdin: &[u8]) -> (i32, Value) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(args)
        .args(["--format", "json"])
        .current_dir(repository())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    if let Err(err) = input.write_all(stdin) {
        assert_eq!(
            err.kind(),
            std::io::ErrorKind::BrokenPipe,
            "{args:?}: {err}"
        );
    }
    drop(input);
    let out = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.is_empty(), "{args:?}: {stderr}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    let env = Value::parse(stdout.trim_end()).unwrap();
    (out.status.code().unwrap(), env)
}

fn spawn_open_stdin(args: &[&str]) -> (i32, Value) {
    // The command may contain '--', after which these would be verb arguments.
    let mut child = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(["--budget-wall-s", "1", "--format", "json"])
        .args(args)
        .current_dir(repository())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Drain both pipes while stdin stays open. If even the child's watchdog regresses,
    // close the writer independently so a blocked reader gets EOF and the test fails.
    let keep_open = child.stdin.take().unwrap();
    let (done, completion) = std::sync::mpsc::channel();
    let writer = std::thread::spawn(move || {
        let finished = completion.recv_timeout(std::time::Duration::from_secs(20));
        drop(keep_open);
        finished
    });
    let out = child.wait_with_output().unwrap();
    let _ = done.send(());
    writer
        .join()
        .unwrap()
        .expect("command waited for EOF on stdin");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.is_empty(), "{args:?}: {stderr}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    let env = Value::parse(stdout.trim_end()).unwrap();
    (out.status.code().unwrap(), env)
}

fn assert_refusal(env: &Value, code: &str, what_part: &str, ctx: &str) {
    assert_eq!(
        env.at("refusal.code").and_then(Value::as_str),
        Some(code),
        "{ctx}: {}",
        env.to_json()
    );
    assert!(
        env.at("refusal.what")
            .and_then(Value::as_str)
            .is_some_and(|w| w.contains(what_part)),
        "{ctx}: {}",
        env.to_json()
    );
}

struct NeverRead;

impl Read for NeverRead {
    fn read(&mut self, _out: &mut [u8]) -> std::io::Result<usize> {
        panic!("stdin must not be read when arguments already refuse it");
    }
}

#[test]
fn bad_single_recipe_questions_do_not_wait_for_the_recipe() {
    let prefix = ["network", "formed", "-", "--functionality", "ester=2"];
    let usage = "FCHEM-IO-SCHEMA-INVALID";
    for (tail, exit, code, reason) in [
        (
            &["--conversion", "0.95"][..],
            2,
            "FCHEM-CLM-UNSTATED-UNCERTAINTY",
            "without a range",
        ),
        (&["--conversion", "0,1"][..], 1, usage, "above zero"),
        (
            &["--functionality", "A:extra=2"][..],
            1,
            usage,
            "expected SLOT=F",
        ),
        (&["--functionality", "ester=3"][..], 1, usage, "twice"),
        (&["--sol-max", "2"][..], 1, usage, "mass fraction"),
        (&["--locate-conversion"][..], 1, usage, "explicit --sol-max"),
        (
            &["--conversion", "0.1,1", "--sol-max", "1e-72"][..],
            2,
            "FCHEM-NUM-OVERFLOW",
            "i128",
        ),
    ] {
        let args = [&prefix, tail].concat();
        let (actual, env) = run_reply(&args, &mut NeverRead);
        assert_eq!(actual, exit, "{}", env.to_json());
        assert_refusal(&env, code, reason, &args.join(" "));
    }
}

#[test]
fn binary_weighing_replays_work_on_stdin_and_keep_text_and_size_guards() {
    let dir = scratch("binary-replay");
    let recipe = repository().join(RECIPE).to_str().unwrap().to_owned();
    let weighed = repository().join(WEIGHED).to_str().unwrap().to_owned();
    let point = "--balance-point 1.01 -0.01 --save-sample \
                 --feed-reading polyester_diol 70 --feed-reading triol 10 --feed-reading solvent 40 \
                 --feed-reading catalyst 0.05 --feed-reading water 0.06 --feed-reading hdi_trimer 41.5 \
                 --article-reading 125";
    let mut saved_bytes = Vec::new();
    for kind in ["point", "sample"] {
        let mut base = vec!["formulate", "weighed", recipe.as_str(), weighed.as_str()];
        let mut checks = ["--check-command", "--check-co2"];
        if kind == "sample" {
            checks.reverse();
        }
        base.extend(checks);

        let bin = dir.join(format!("{kind}.bin"));
        let bin_path = bin.to_str().unwrap();
        let save_flag = format!("--save-{kind}");
        let mut save_args = base.clone();
        save_args.extend([save_flag.as_str(), bin_path]);
        if kind == "sample" {
            save_args.extend(["--empirical", "--save-point", "--count", "2"]);
        }
        save_args.extend(point.split_ascii_whitespace());
        let (save_exit, saved) = run_reply(&save_args, &mut std::io::empty());
        assert_eq!(save_exit, 0, "{kind}: {}", saved.to_json());

        let bytes = std::fs::read(&bin).unwrap();
        assert!(
            std::str::from_utf8(&bytes).is_err(),
            "{kind} replay must be non-UTF-8 binary"
        );

        let replay_flag = format!("--replay-{kind}");
        let file_receipt = dir.join(format!("{kind}-file.json"));
        let stdin_receipt = dir.join(format!("{kind}-stdin.json"));
        let file_receipt_path = file_receipt.to_str().unwrap();
        let stdin_receipt_path = stdin_receipt.to_str().unwrap();

        let (file_exit, from_file) = run_reply(
            &[
                &base[..],
                &[
                    replay_flag.as_str(),
                    bin_path,
                    "--out-receipt",
                    file_receipt_path,
                ],
            ]
            .concat(),
            &mut std::io::empty(),
        );
        let (stdin_exit, from_stdin) = spawn_fchem(
            &[
                &base[..],
                &[
                    replay_flag.as_str(),
                    "-",
                    "--out-receipt",
                    stdin_receipt_path,
                ],
            ]
            .concat(),
            &bytes,
        );
        assert_eq!(file_exit, 0, "{kind}: {}", from_file.to_json());
        assert_eq!(stdin_exit, 0, "{kind}: {}", from_stdin.to_json());
        assert_eq!(from_file.get("payload"), saved.get("payload"));

        // Payload, provenance and source fingerprints agree across file, stdin and saved receipts.
        for key in [
            "payload",
            "inputs_blake3",
            "passport",
            "provenance",
            "claim_class",
            "admitted",
            "five_explicits",
            "run_id",
        ] {
            assert_eq!(
                from_stdin.get(key),
                from_file.get(key),
                "{kind} differed at {key}"
            );
        }
        assert_eq!(
            from_stdin.at("replay_handle.inputs_blake3"),
            from_file.at("replay_handle.inputs_blake3")
        );
        let read_receipt = |path: &Path| {
            let text = std::fs::read_to_string(path).unwrap();
            Value::parse(text.trim_end()).unwrap()
        };
        let saved_file_receipt = read_receipt(&file_receipt);
        let saved_stdin_receipt = read_receipt(&stdin_receipt);
        assert_eq!(saved_file_receipt, from_file);
        assert_eq!(saved_stdin_receipt, from_stdin);
        assert_eq!(
            saved_stdin_receipt.get("inputs_blake3"),
            saved_file_receipt.get("inputs_blake3")
        );

        // Stdin argv records `-`, and receipt replay keeps the established stdin refusal.
        let argv = from_stdin
            .at("replay_handle.argv")
            .and_then(Value::as_array)
            .unwrap();
        assert!(
            argv.windows(2)
                .any(|w| w[0].as_str() == Some(replay_flag.as_str()) && w[1].as_str() == Some("-")),
            "{kind}: {argv:?}"
        );
        let (replayed_file_exit, replayed_file) =
            run_reply(&["replay", file_receipt_path], &mut std::io::empty());
        assert_eq!(replayed_file_exit, 0, "{kind}: {}", replayed_file.to_json());
        assert_eq!(replayed_file.at("payload.same"), Some(&Value::Bool(true)));
        let (replayed_stdin_exit, replayed_stdin) =
            run_reply(&["replay", stdin_receipt_path], &mut std::io::empty());
        assert_eq!(
            replayed_stdin_exit,
            2,
            "{kind}: {}",
            replayed_stdin.to_json()
        );
        assert_refusal(
            &replayed_stdin,
            "FCHEM-GYM-REPLAY-INCOMPLETE",
            "standard input",
            kind,
        );

        // Corrupted binary bytes reach the real decoder and carry their own fingerprint.
        let mut corrupt = bytes.clone();
        *corrupt.last_mut().unwrap() ^= 0x01;
        let corrupt_bin = dir.join(format!("{kind}-corrupt.bin"));
        let corrupt_path = corrupt_bin.to_str().unwrap();
        std::fs::write(&corrupt_bin, &corrupt).unwrap();
        let (corrupt_file_exit, corrupt_file) = run_reply(
            &[&base[..], &[replay_flag.as_str(), corrupt_path]].concat(),
            &mut std::io::empty(),
        );
        let (corrupt_stdin_exit, corrupt_stdin) = run_reply(
            &[&base[..], &[replay_flag.as_str(), "-"]].concat(),
            &mut corrupt.as_slice(),
        );
        assert_eq!(corrupt_file_exit, 2, "{kind}: {}", corrupt_file.to_json());
        assert_eq!(corrupt_stdin_exit, 2, "{kind}: {}", corrupt_stdin.to_json());
        assert_refusal(
            &corrupt_stdin,
            "FCHEM-DATA-COMPOSITION-ENCLOSURE",
            "corrupt weighing replay",
            kind,
        );
        assert_eq!(
            corrupt_stdin.get("inputs_blake3"),
            corrupt_file.get("inputs_blake3")
        );
        assert_ne!(
            corrupt_stdin.get("inputs_blake3"),
            from_file.get("inputs_blake3")
        );

        saved_bytes.push(bytes);
    }

    // Wrong replay kind is diagnosed by the decoder rather than the UTF-8 gate.
    let [point_bytes, sample_bytes] = saved_bytes.as_slice() else {
        unreachable!()
    };
    for (flag, mut bytes) in [
        ("--replay-sample", point_bytes.as_slice()),
        ("--replay-point", sample_bytes.as_slice()),
    ] {
        let (exit, env) = run_reply(
            &[
                "formulate",
                "weighed",
                recipe.as_str(),
                weighed.as_str(),
                flag,
                "-",
            ],
            &mut bytes,
        );
        assert_eq!(exit, 2, "{flag}: {}", env.to_json());
        assert_refusal(
            &env,
            "FCHEM-DATA-COMPOSITION-ENCLOSURE",
            "wrong weighing replay kind",
            flag,
        );
    }

    // Text stdin slots (and malformed replay positions at index 1 or 2) still enforce UTF-8.
    let recipe_stdin = ["formulate", "recipe", "-"];
    let weighed_recipe_stdin = ["formulate", "weighed", "-", weighed.as_str()];
    let weighed_record_stdin = ["formulate", "weighed", recipe.as_str(), "-"];
    let malformed_at_1 = ["formulate", "weighed", "--replay-point", "-"];
    let malformed_at_2 = [
        "formulate",
        "weighed",
        recipe.as_str(),
        "--replay-point",
        "-",
    ];
    for args in [
        &recipe_stdin[..],
        &weighed_recipe_stdin[..],
        &weighed_record_stdin[..],
        &malformed_at_1[..],
        &malformed_at_2[..],
    ] {
        let (exit, env) = run_reply(args, &mut point_bytes.as_slice());
        assert_eq!(exit, 1, "{args:?}: {}", env.to_json());
        assert_refusal(
            &env,
            "FCHEM-IO-SCHEMA-INVALID",
            "standard input is not valid UTF-8",
            &format!("{args:?}"),
        );
    }

    // Binary stdin keeps both the 2 MiB decoder cap and the 16 MiB source cap.
    let replay_args = [
        "formulate",
        "weighed",
        recipe.as_str(),
        weighed.as_str(),
        "--replay-point",
        "-",
    ];
    let mut over_decoder = std::io::repeat(0xff).take((2 << 20) + 1);
    let (exit, env) = run_reply(&replay_args, &mut over_decoder);
    assert_eq!(exit, 2, "{}", env.to_json());
    assert_refusal(
        &env,
        "FCHEM-DATA-COMPOSITION-ENCLOSURE",
        "exceeds 2 MiB",
        "over-decoder",
    );

    let mut over_source = std::io::repeat(0xff).take((16 << 20) + 1);
    let (exit, env) = run_reply(&replay_args, &mut over_source);
    assert_eq!(exit, 3, "{}", env.to_json());
    assert_refusal(&env, "FCHEM-WK-BUDGET", "larger than 16 MiB", "over-source");
}

#[test]
fn missing_companions_refuse_without_waiting_for_a_writer() {
    let absent = "annex/fchem-cli/Cargo.toml/no-such-input";
    for args in [
        &["migrate", "film", "--ledger", "-", "--transport", absent][..],
        &["migrate", "film", "--ledger", absent, "--transport", "-"],
        &["polymer", "mwd", "-", "--against", absent],
        &["polymer", "mwd", absent, "--against", "-"],
        &["formulate", "weighed", "-", absent],
    ] {
        let (exit, env) = run_reply(args, &mut NeverRead);
        assert_eq!(exit, 1, "{args:?}: {}", env.to_json());
        let why = format!("cannot read {absent}");
        assert_refusal(&env, "FCHEM-IO-SCHEMA-INVALID", &why, "no stdin read");
        let (exit, env) = spawn_open_stdin(args);
        assert_eq!(exit, 1, "{args:?}: {}", env.to_json());
        assert_refusal(&env, "FCHEM-IO-SCHEMA-INVALID", &why, "open writer");
    }
    let duplicate = ["migrate", "film", "--ledger", "-", "--transport", "-"];
    let (exit, env) = run_reply(&duplicate, &mut NeverRead);
    assert_eq!(exit, 1);
    assert_refusal(
        &env,
        "FCHEM-IO-SCHEMA-INVALID",
        "only one input",
        "two pipes",
    );
}

#[test]
fn film_input_digest_keeps_ledger_before_transport_even_when_the_ledger_is_piped() {
    let ledger = "annex/fchem-durability/examples/inputs/hydrolysis.ledger";
    let transport = "annex/fchem-durability/examples/inputs/hydrolysis-film.transport";
    let film = |first: &str, second: &str, stdin: &[u8]| {
        let (exit, env) = spawn_fchem(
            &["migrate", "film", "--ledger", first, "--transport", second],
            stdin,
        );
        assert_eq!(exit, 0, "{}", env.to_json());
        env.get("inputs_blake3")
            .and_then(Value::as_str)
            .unwrap()
            .to_owned()
    };
    let files = film(ledger, transport, b"");
    let ledger_bytes = std::fs::read(repository().join(ledger)).unwrap();
    let transport_bytes = std::fs::read(repository().join(transport)).unwrap();
    assert_eq!(film("-", transport, &ledger_bytes), files);
    assert_eq!(film(ledger, "-", &transport_bytes), files);
}

#[test]
fn impossible_solution_feeds_refuse_before_source_capture() {
    for (mass, solvent, fraction, what) in [
        ("0", "1", "0.5", "polymer site mass"),
        ("-1", "1", "0.5", "polymer site mass"),
        ("100", "0", "0.5", "solvent segment count"),
        ("100", "-1/2", "0.5", "solvent segment count"),
        ("100", "1", "0", "both polymer and solvent"),
        ("100", "1", "1", "both polymer and solvent"),
        ("100", "1", "-0.01", "both polymer and solvent"),
        ("100", "1", "1.01", "both polymer and solvent"),
    ] {
        for limit in [false, true] {
            let mut args = vec![
                "polymer",
                "solution",
                "-",
                "--segment-g-mol",
                mass,
                "--solvent-segments",
                solvent,
                "--polymer-volume",
                fraction,
                "--chi",
                "0..3",
                "--source",
                "invented solution",
            ];
            if limit {
                args.extend(["--locate-limit", "0.01"]);
            }
            let check = |(exit, env): (u8, Value)| {
                assert_eq!(exit, 2, "{}", env.to_json());
                assert_refusal(&env, "FCHEM-RUNG-OUT-OF-DOMAIN", what, "impossible feed");
                assert!(
                    env.at("refusal.deciding_experiment")
                        .and_then(Value::as_str)
                        .is_some_and(|s| s.contains("chain distribution"))
                );
            };
            let (exit, env) = spawn_open_stdin(&args);
            check((u8::try_from(exit).unwrap(), env));
            check(run_reply(&args, &mut NeverRead));
            args[2] = "/no/such/trace";
            check(run_reply(&args, &mut NeverRead));
        }
    }
}

#[test]
fn an_option_in_the_recipe_position_is_a_usage_error_after_the_separator() {
    // The first separator belongs to the CLI. The second is an argument.
    for (path, why) in [
        ("--", "unknown option \"--\""),
        ("--batch-g", "recipe takes one recipe file"),
        ("--not-a-recipe", "unknown option \"--not-a-recipe\""),
    ] {
        let (exit, env) = run_reply(&["formulate", "recipe", "--", path], &mut NeverRead);
        assert_eq!(exit, 1, "{path}: {}", env.to_json());
        assert_refusal(&env, "FCHEM-IO-SCHEMA-INVALID", why, path);
    }
}

#[test]
fn oversized_batch_sizes_refuse_before_reading_a_recipe() {
    let big = "1".to_owned() + &"0".repeat(40);
    let ask = |size: &str| {
        run_reply(
            &["formulate", "recipe", "-", "--batch-g", size],
            &mut NeverRead,
        )
    };
    for size in [
        "1e40",
        "1e-39",
        big.as_str(),
        &format!("1/{big}"),
        &format!("-{big}/-1"),
    ] {
        let (exit, env) = ask(size);
        assert_eq!(exit, 2, "{}", env.to_json());
        assert_refusal(&env, "FCHEM-NUM-OVERFLOW", "128-bit", size);
    }
    for size in [
        "-1e40",
        "1e99999",
        &format!("{big}/abc"),
        &format!("{big}/-0"),
        &format!("0/{big}"),
        &format!("1/-{big}"),
        &format!("-{big}/1"),
    ] {
        let (exit, env) = ask(size);
        assert_eq!(exit, 1, "{}", env.to_json());
        assert_refusal(&env, "FCHEM-IO-SCHEMA-INVALID", "above zero", size);
    }
}

#[test]
fn malformed_trace_options_refuse_before_opening_a_file_or_pipe() {
    for (args, why) in [
        (
            &["polymer", "mwd", "-", "--below-g-mol", "--against", "-"][..],
            "cannot read this as a number",
        ),
        (
            &["formulate", "recipe", "-", "--batch-g", "0"],
            "--batch-g needs a number above zero",
        ),
        (
            &["formulate", "recipe", "-", "--batch-g"],
            "recipe takes one recipe file",
        ),
        (
            &["formulate", "recipe", "-", "--", "--format", "json"],
            "recipe takes one recipe file",
        ),
        (
            &["formulate", "limits", "-", "--", "--format", "json"],
            "unknown option --format",
        ),
        (
            &["formulate", "limits", "-", "--highest"],
            "--highest needs a target name",
        ),
        (
            &[
                "formulate",
                "limits",
                "-",
                "--lowest",
                "x",
                "--highest",
                "x",
            ],
            "pass at most one of --lowest or --highest",
        ),
        (
            &["formulate", "limits", "-", "--bad"],
            "unknown option --bad",
        ),
        (
            &["formulate", "weighed", "-"],
            "weighed takes a recipe file and a weighing record",
        ),
        (
            &["polymer", "mwd", "-", "--against", "--below-g-mol"],
            "--against needs a second trace",
        ),
        (
            &["polymer", "uptake", "-", "--other"],
            "give one mass trace",
        ),
        (
            &["polymer", "uptake", "-", "--fit", "--fit"],
            "give one mass trace",
        ),
        (
            &["polymer", "solution", "-", "--chi"],
            "--chi lacks a value",
        ),
        (
            &[
                "polymer", "solution", "-", "--phases", "--source", "demo", "--chi", "2..3",
            ],
            "one chi",
        ),
        (
            &[
                "polymer",
                "solution",
                "-",
                "--chi",
                "2..3",
                "--locate-limit",
                "0",
                "--segment-g-mol",
                "100",
                "--solvent-segments",
                "1",
                "--polymer-volume",
                "0.01",
                "--source",
                "invented solution",
            ],
            "positive absolute width",
        ),
        (
            &["meso", "touch", "--source", "--instantaneous-scan", "-"],
            "--source takes one value",
        ),
        (
            &["decide", "touch", "joint", "-", "--unknown"],
            "unknown argument --unknown",
        ),
        (
            &["decide", "touch", "joint", "-", "--screen"],
            "--screen takes one file, once",
        ),
        (
            &["decide", "touch", "joint", "--screen", "-", "--bad"],
            "unknown argument --bad",
        ),
        (
            &[
                "decide", "touch", "joint", "-", "--screen", "a", "--screen", "b",
            ],
            "--screen takes one file, once",
        ),
        (
            &["durability", "screen", "-", "--bad"],
            "unknown argument --bad",
        ),
        (
            &["durability", "screen", "-", "--plan"],
            "expected one requirement file",
        ),
        (&["tack", "trace", "-", "--bad"], "unknown argument --bad"),
        (&["tack", "trace", "-", "second"], "expected one trace"),
        (
            &["tack", "panel", "-"],
            "expected the traces of the schedule",
        ),
        (&["tack", "panel", "-", "--bad"], "unknown argument --bad"),
        (
            &["durability", "retention", "-", "--through-k", "bad"],
            "invalid --through-k",
        ),
        (
            &[
                "durability",
                "retention",
                "-",
                "--between-k",
                "0",
                "20",
                "--offset-k",
                "a",
                "1",
            ],
            "invalid --offset-k",
        ),
        (
            &["durability", "crossing", "-", "-"],
            "this command reads one document and nothing else",
        ),
        (
            &["durability", "crossing", "-", "--bad"],
            "unknown option --bad",
        ),
    ] {
        let (exit, env) = spawn_open_stdin(args);
        assert_eq!(exit, 1, "{args:?}: {}", env.to_json());
        assert_refusal(&env, "FCHEM-IO-SCHEMA-INVALID", why, "open pipe");
        for file in ["-", "/no/such/trace"] {
            let line: Vec<_> = args
                .iter()
                .map(|&v| if v == "-" { file } else { v })
                .collect();
            let (exit, env) = run_reply(&line, &mut NeverRead);
            assert_eq!(exit, 1, "{line:?}: {}", env.to_json());
            assert_refusal(&env, "FCHEM-IO-SCHEMA-INVALID", why, file);
        }
    }
}

#[test]
fn product_verdict_needs_the_owner_limit_before_any_trace() {
    for args in [
        &["decide", "touch", "joint", "-", "--product"][..],
        &["decide", "touch", "joint", "--screen", "-", "--product"],
        &["decide", "touch", "joint", "--product", "--screen", "-"],
        &["tack", "trace", "-", "--product"],
        &["tack", "trace", "--product", "-"],
        &["tack", "panel", "-", "/no/such/trace", "--product"],
        &["tack", "panel", "--product", "/no/such/trace", "-"],
        &[
            "decide",
            "touch",
            "joint",
            "-",
            "--screen",
            "/no/such/trace",
            "--product",
        ],
    ] {
        let (exit, env) = spawn_open_stdin(args);
        assert_eq!(exit, 2, "{args:?}: {}", env.to_json());
        assert_refusal(
            &env,
            "FCHEM-GYM-THRESHOLD-UNSET",
            "OPEN-OWN-11",
            "open pipe",
        );
        for file in ["-", "/no/such/trace"] {
            let line: Vec<_> = args
                .iter()
                .map(|&v| if v == "-" { file } else { v })
                .collect();
            let (exit, env) = run_reply(&line, &mut NeverRead);
            assert_eq!(exit, 2, "{line:?}: {}", env.to_json());
            assert_refusal(&env, "FCHEM-GYM-THRESHOLD-UNSET", "OPEN-OWN-11", file);
        }
    }
    for double in [
        &[
            "decide",
            "touch",
            "joint",
            "-",
            "--screen",
            "-",
            "--product",
        ][..],
        &["tack", "panel", "-", "-", "--product"],
        &["tack", "panel", "--product", "-", "-"],
    ] {
        let (exit, env) = run_reply(double, &mut NeverRead);
        assert_eq!(exit, 1);
        assert_refusal(
            &env,
            "FCHEM-IO-SCHEMA-INVALID",
            "only one input can be standard input",
            "two pipes",
        );
    }
}

#[test]
fn duplicate_stdin_arguments_refuse_before_reading_an_open_pipe() {
    let recipe = repository().join(RECIPE).to_str().unwrap().to_owned();
    let weighed = repository().join(WEIGHED).to_str().unwrap().to_owned();
    let dash_dash = ["formulate", "weighed", "-", "-"];
    let record_and_replay = [
        "formulate",
        "weighed",
        recipe.as_str(),
        "-",
        "--replay-point",
        "-",
    ];
    let two_replays = [
        "formulate",
        "weighed",
        recipe.as_str(),
        weighed.as_str(),
        "--replay-point",
        "-",
        "--replay-sample",
        "-",
    ];
    let no_stdin_verb = ["compare", "index", "-", "-"];

    // Real subprocess with open stdin: blocks until wall limit (exit 3) if it tries to read.
    let (exit, env) = spawn_open_stdin(&dash_dash);
    assert_eq!(exit, 1, "{}", env.to_json());
    assert_refusal(
        &env,
        "FCHEM-IO-SCHEMA-INVALID",
        "only one input can be standard input",
        "open-pipe",
    );

    // Deterministic zero-read proof for duplicate stdin and no-stdin verbs.
    for (args, expected_what) in [
        (&dash_dash[..], "only one input can be standard input"),
        (
            &record_and_replay[..],
            "only one input can be standard input",
        ),
        (&two_replays[..], "only one input can be standard input"),
        (&no_stdin_verb[..], "does not read standard input"),
    ] {
        let (exit, env) = run_reply(args, &mut NeverRead);
        assert_eq!(exit, 1, "{args:?}: {}", env.to_json());
        assert_refusal(
            &env,
            "FCHEM-IO-SCHEMA-INVALID",
            expected_what,
            &format!("{args:?}"),
        );
    }
}

#[test]
fn failed_reads_past_wall_limit_refuse_budget_while_immediate_errors_stay_usage() {
    struct TimedRead<R> {
        delay: Duration,
        inner: R,
    }

    impl<R: Read> Read for TimedRead<R> {
        fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
            let wait = std::mem::take(&mut self.delay);
            if !wait.is_zero() {
                std::thread::sleep(wait);
            }
            self.inner.read(out)
        }
    }

    struct FailRead(&'static str);

    impl Read for FailRead {
        fn read(&mut self, _out: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::new(std::io::ErrorKind::BrokenPipe, self.0))
        }
    }

    let args = ["formulate", "recipe", "-", "--budget-wall-s", "1"];
    let wait = Duration::from_millis(1100);
    let invalid = [0xff_u8, 0xfe];

    // Immediate controls: failing within the wall limit preserves exit 1 and its diagnostic.
    let (early_utf8_exit, early_utf8) = run_reply(
        &args,
        &mut TimedRead {
            delay: Duration::ZERO,
            inner: invalid.as_slice(),
        },
    );
    assert_eq!(early_utf8_exit, 1, "{}", early_utf8.to_json());
    assert_refusal(
        &early_utf8,
        "FCHEM-IO-SCHEMA-INVALID",
        "standard input is not valid UTF-8",
        "immediate-invalid-utf8",
    );

    let (early_io_exit, early_io) = run_reply(
        &args,
        &mut TimedRead {
            delay: Duration::ZERO,
            inner: FailRead("simulated read failure"),
        },
    );
    assert_eq!(early_io_exit, 1, "{}", early_io.to_json());
    assert_refusal(
        &early_io,
        "FCHEM-IO-SCHEMA-INVALID",
        "cannot read standard input: simulated read failure",
        "immediate-io-error",
    );
    assert_eq!(
        early_utf8.get("inputs_blake3"),
        early_io.get("inputs_blake3")
    );

    // Late invalid UTF-8 and deterministic late I/O failure both count towards --budget-wall-s.
    let late_cases = [
        (
            "late-invalid-utf8",
            run_reply(
                &args,
                &mut TimedRead {
                    delay: wait,
                    inner: invalid.as_slice(),
                },
            ),
        ),
        (
            "late-io-error",
            run_reply(
                &args,
                &mut TimedRead {
                    delay: wait,
                    inner: FailRead("simulated read failure"),
                },
            ),
        ),
    ];
    for (label, (exit, env)) in late_cases {
        assert_eq!(exit, 3, "{label}: {}", env.to_json());
        assert_eq!(
            env.get("claim_class").and_then(Value::as_str),
            Some("Refused"),
            "{label}"
        );
        assert_eq!(env.get("admitted"), Some(&Value::Bool(false)), "{label}");
        assert_eq!(env.get("passport"), Some(&Value::Null), "{label}");
        assert_eq!(
            env.at("budget_used.limit_wall_s"),
            Some(&Value::Number("1".to_owned())),
            "{label}"
        );
        let wall_ms = match env.at("budget_used.wall_ms") {
            Some(Value::Number(text)) => text.parse::<u128>().unwrap(),
            other => panic!("{label}: unexpected wall_ms {other:?}"),
        };
        assert!(wall_ms >= 1000, "{label}: wall_ms={wall_ms}");
        assert_refusal(
            &env,
            "FCHEM-WK-BUDGET",
            "the run took longer than its limit of 1 s",
            label,
        );
        // Unreadable inputs still bind only the arguments, matching immediate and watchdog refusals.
        assert_eq!(
            env.get("inputs_blake3"),
            early_utf8.get("inputs_blake3"),
            "{label}"
        );
    }

    // Valid early input still succeeds with its content digest, and help still bypasses reading.
    let recipe = std::fs::read(repository().join(RECIPE)).unwrap();
    let (valid_exit, valid) = run_reply(&args, &mut recipe.as_slice());
    assert_eq!(valid_exit, 0, "{}", valid.to_json());
    assert_ne!(valid.get("inputs_blake3"), early_utf8.get("inputs_blake3"));

    let (help_exit, help) = run_reply(
        &["formulate", "recipe", "-", "--help", "--budget-wall-s", "1"],
        &mut NeverRead,
    );
    assert_eq!(help_exit, 0, "{}", help.to_json());
    assert_eq!(
        help.get("claim_class").and_then(Value::as_str),
        Some("NoClaim")
    );
}

fn spawn_fchem_in(dir: &Path, args: &[&str]) -> (i32, Value) {
    let out = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(args)
        .args(["--format", "json"])
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.is_empty(), "{args:?}: {stderr}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    let env = Value::parse(stdout.trim_end()).unwrap();
    (out.status.code().unwrap(), env)
}

#[test]
fn dashed_file_arguments_are_captured_digested_and_isolated() {
    let dir = scratch("dashed-files");
    let read = |path: &str| std::fs::read_to_string(repository().join(path)).unwrap();

    // 1. `network` with `--bound-pu --recipe --illustrative` and literal `--source` / `--exclude` equal to `--recipe`.
    let recipe_a = read(RECIPE);
    assert_eq!(recipe_a.matches("value = \"105\"").count(), 1);
    let recipe_b = recipe_a.replace("value = \"105\"", "value = \"108\"");
    std::fs::write(dir.join("--illustrative"), &recipe_a).unwrap();
    let net_args = [
        "network",
        "--conversion",
        "0.95",
        "1",
        "illustrative",
        "--recipe",
        "--functionality",
        "polyester_diol",
        "2",
        "x",
        "--functionality",
        "triol",
        "3",
        "x",
        "--functionality",
        "hdi_trimer",
        "3",
        "x",
        "--select-nominals",
        "--water-network",
        "bifunctional-linker",
        "--bound-pu",
        "--recipe",
        "--illustrative",
        "--residual-water-g",
        "0",
        "0",
        "illustrative",
        "x",
        "--exclude",
        "solvent",
        "--recipe",
        "--exclude",
        "catalyst",
        "x",
    ];
    let (exit1, net1) = spawn_fchem_in(&dir, &net_args);
    assert_eq!(exit1, 0, "{}", net1.to_json());
    assert_eq!(
        net1.at("payload.binding.conversion_a.source")
            .and_then(Value::as_str),
        Some("--recipe")
    );
    assert_eq!(
        net1.at("payload.bound_pu.design.input_mode")
            .and_then(Value::as_str),
        Some("recipe-file")
    );
    std::fs::write(dir.join("--illustrative"), &recipe_b).unwrap();
    let (exit2, net2) = spawn_fchem_in(&dir, &net_args);
    assert_eq!(exit2, 0, "{}", net2.to_json());
    assert_ne!(net1.get("inputs_blake3"), net2.get("inputs_blake3"));
    assert_ne!(net1.get("payload"), net2.get("payload"));

    // Explicit `./--illustrative` stays captured and gives the same calculated network as bare `--illustrative`.
    let mut explicit_args = net_args;
    let recipe_at = explicit_args
        .iter()
        .position(|&word| word == "--illustrative")
        .unwrap();
    explicit_args[recipe_at] = "./--illustrative";
    let (exp_exit2, exp2) = spawn_fchem_in(&dir, &explicit_args);
    assert_eq!(exp_exit2, 0, "{}", exp2.to_json());
    assert_eq!(exp2.at("payload.network"), net2.at("payload.network"));
    assert_eq!(exp2.at("payload.gel_point"), net2.at("payload.gel_point"));
    std::fs::write(dir.join("--illustrative"), &recipe_a).unwrap();
    let (exp_exit1, exp1) = spawn_fchem_in(&dir, &explicit_args);
    assert_eq!(exp_exit1, 0, "{}", exp1.to_json());
    assert_eq!(exp1.at("payload.network"), net1.at("payload.network"));
    assert_eq!(exp1.at("payload.gel_point"), net1.at("payload.gel_point"));
    assert_ne!(exp1.get("inputs_blake3"), exp2.get("inputs_blake3"));

    // A directory named `--not-a-file` is rejected by `Sources::read` before the wrapped command runs.
    std::fs::create_dir(dir.join("--not-a-file")).unwrap();
    let mut dir_args = net_args;
    dir_args[recipe_at] = "--not-a-file";
    let (dir_exit, dir_env) = spawn_fchem_in(&dir, &dir_args);
    assert_eq!(dir_exit, 1, "{}", dir_env.to_json());
    assert_refusal(
        &dir_env,
        "FCHEM-IO-SCHEMA-INVALID",
        "cannot read --not-a-file: it is not a regular file",
        "dashed-directory",
    );

    // 2. `migrate ledger --input --ledger-doc` and `migrate film --ledger --ledger-doc --transport --transport-doc`.
    let ledger = read("annex/fchem-durability/examples/inputs/hydrolysis.ledger");
    let transport = read("annex/fchem-durability/examples/inputs/hydrolysis-film.transport");
    std::fs::write(dir.join("--ledger-doc"), &ledger).unwrap();
    std::fs::write(dir.join("--transport-doc"), &transport).unwrap();
    let (le1, l1) = spawn_fchem_in(&dir, &["migrate", "ledger", "--input", "--ledger-doc"]);
    assert_eq!(le1, 0, "{}", l1.to_json());
    std::fs::write(dir.join("--ledger-doc"), format!("{ledger}\n# changed\n")).unwrap();
    let (le2, l2) = spawn_fchem_in(&dir, &["migrate", "ledger", "--input", "--ledger-doc"]);
    assert_eq!(le2, 0, "{}", l2.to_json());
    assert_ne!(l1.get("inputs_blake3"), l2.get("inputs_blake3"));

    let film_args = [
        "migrate",
        "film",
        "--ledger",
        "--ledger-doc",
        "--transport",
        "--transport-doc",
    ];
    let (fe1, f1) = spawn_fchem_in(&dir, &film_args);
    assert_eq!(fe1, 0, "{}", f1.to_json());
    std::fs::write(
        dir.join("--transport-doc"),
        format!("{transport}\n# changed\n"),
    )
    .unwrap();
    let (fe2, f2) = spawn_fchem_in(&dir, &film_args);
    assert_eq!(fe2, 0, "{}", f2.to_json());
    assert_ne!(f1.get("inputs_blake3"), f2.get("inputs_blake3"));

    // 3. `network gel-range --input --gel-doc`.
    let gel = read("annex/fchem-rung-network/examples/inputs/ambiguity-gel.input");
    std::fs::write(dir.join("--gel-doc"), &gel).unwrap();
    let (ge1, g1) = spawn_fchem_in(&dir, &["network", "gel-range", "--input", "--gel-doc"]);
    assert_eq!(ge1, 0, "{}", g1.to_json());
    std::fs::write(dir.join("--gel-doc"), format!("{gel}\n# changed\n")).unwrap();
    let (ge2, g2) = spawn_fchem_in(&dir, &["network", "gel-range", "--input", "--gel-doc"]);
    assert_eq!(ge2, 0, "{}", g2.to_json());
    assert_ne!(g1.get("inputs_blake3"), g2.get("inputs_blake3"));

    // 4. `meso foam-recharge` with a literal `--recipe` value followed by a real path (`decoy.txt`)
    // beside `--weighed-article --foam-recipe --foam-weighing`: decoy.txt is untouched data, while the
    // dashed weighed-article files are captured and digested.
    let foam_recipe =
        read("crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml");
    let foam_weighing = read("docs/examples/recipe_coupled_weighing.toml");
    std::fs::write(dir.join("decoy.txt"), "unrelated file v1\n").unwrap();
    std::fs::write(dir.join("--foam-recipe"), &foam_recipe).unwrap();
    std::fs::write(dir.join("--foam-weighing"), &foam_weighing).unwrap();
    let recharge_args = [
        "meso",
        "foam-recharge",
        "--population-binding",
        "mpcm",
        "fchem:ingredient:54ec90cb7f71cc39dd1fc5869330aa62bf041288c2693ed558b88a853637c3d0",
        "2",
        "--recipe",
        "decoy.txt",
        "--thermal-reduction",
        "core",
        "290",
        "300",
        "0",
        "30000",
        "0.01",
        "0.01",
        "x",
        "--feedback-ratio",
        "0.001",
        "0.002",
        "illustrative",
        "x",
        "--relaxation-ratio",
        "0.001",
        "0.002",
        "illustrative",
        "x",
        "--class",
        "only",
        "1",
        "0.000005",
        "0.000005",
        "illustrative",
        "x",
        "x",
        "--growth-linear",
        "only",
        "90",
        "90",
        "illustrative",
        "x",
        "290",
        "300",
        "--stage",
        "cool",
        "60",
        "60",
        "illustrative",
        "x",
        "294",
        "294",
        "illustrative",
        "x",
        "--hazard",
        "cool",
        "only",
        "0.000005",
        "290",
        "300",
        "0.000001",
        "0.000005",
        "1/30",
        "1/30",
        "illustrative",
        "x",
        "0",
        "0",
        "illustrative",
        "x",
        "0",
        "0",
        "illustrative",
        "x",
        "--weighed-article",
        "--foam-recipe",
        "--foam-weighing",
    ];
    let (re1, r1) = spawn_fchem_in(&dir, &recharge_args);
    assert_eq!(re1, 0, "{}", r1.to_json());
    assert_eq!(
        r1.at("payload.schema").and_then(Value::as_str),
        Some("fchem.weighed-article-recharge.v1")
    );
    assert_eq!(
        r1.at("payload.population_binding.specimen_state")
            .and_then(Value::as_str),
        Some("--recipe")
    );
    assert_eq!(
        r1.at("payload.population_binding.transfer_assumption")
            .and_then(Value::as_str),
        Some("decoy.txt")
    );
    std::fs::write(dir.join("decoy.txt"), "unrelated file v2\n").unwrap();
    let (re_decoy, r_decoy) = spawn_fchem_in(&dir, &recharge_args);
    assert_eq!(re_decoy, 0, "{}", r_decoy.to_json());
    assert_eq!(r1.get("inputs_blake3"), r_decoy.get("inputs_blake3"));
    std::fs::write(
        dir.join("--foam-weighing"),
        format!("{foam_weighing}\n# changed\n"),
    )
    .unwrap();
    let (re2, r2) = spawn_fchem_in(&dir, &recharge_args);
    assert_eq!(re2, 0, "{}", r2.to_json());
    assert_ne!(r1.get("inputs_blake3"), r2.get("inputs_blake3"));

    // Option-boundary grammar disambiguates both `--weighed-article --weighed-article` forms end-to-end:
    // (a) option-boundary `--weighed-article` opens `--weighed-article` + `--foam-weighing` with `--check-co2`
    //     and matches `./--weighed-article`;
    std::fs::write(dir.join("--weighed-article"), &foam_recipe).unwrap();
    let mut boundary_args = recharge_args.to_vec();
    let wa_at = boundary_args.len() - 3;
    boundary_args.splice(
        wa_at..,
        [
            "--weighed-article",
            "--weighed-article",
            "--foam-weighing",
            "--check-co2",
        ],
    );
    let (be1, b1) = spawn_fchem_in(&dir, &boundary_args);
    assert_eq!(be1, 0, "{}", b1.to_json());
    assert_eq!(
        b1.at("payload.schema").and_then(Value::as_str),
        Some("fchem.weighed-article-recharge.v1")
    );
    std::fs::write(
        dir.join("--weighed-article"),
        format!("{foam_recipe}\n# changed\n"),
    )
    .unwrap();
    let (be2, b2) = spawn_fchem_in(&dir, &boundary_args);
    assert_eq!(be2, 0, "{}", b2.to_json());
    assert_ne!(b1.get("inputs_blake3"), b2.get("inputs_blake3"));

    boundary_args[wa_at + 1] = "./--weighed-article";
    let (res_exit, res_env) = spawn_fchem_in(&dir, &boundary_args);
    assert_eq!(res_exit, 0, "{}", res_env.to_json());
    assert_eq!(
        res_env.at("payload.schema").and_then(Value::as_str),
        Some("fchem.weighed-article-recharge.v1")
    );

    // (b) `--weighed-article` as `--population-binding`'s 5th value leaves the second `--weighed-article`
    //     at the option boundary, capturing `--foam-recipe` and a weighing file named `--check-co2`.
    std::fs::write(dir.join("--check-co2"), &foam_weighing).unwrap();
    let tr_at = recharge_args
        .iter()
        .position(|&word| word == "--thermal-reduction")
        .unwrap();
    let mut value_wa_args = vec!["meso", "foam-recharge"];
    value_wa_args.extend_from_slice(&recharge_args[tr_at..wa_at]);
    value_wa_args.extend_from_slice(&[
        "--population-binding",
        "mpcm",
        "fchem:ingredient:54ec90cb7f71cc39dd1fc5869330aa62bf041288c2693ed558b88a853637c3d0",
        "2",
        "x",
        "--weighed-article",
        "--weighed-article",
        "--foam-recipe",
        "--check-co2",
    ]);
    let (ve1, v1) = spawn_fchem_in(&dir, &value_wa_args);
    assert_eq!(ve1, 0, "{}", v1.to_json());
    assert_eq!(
        v1.at("payload.population_binding.transfer_assumption")
            .and_then(Value::as_str),
        Some("--weighed-article")
    );
    std::fs::write(
        dir.join("--weighed-article"),
        format!("{foam_recipe}\n# untouched\n"),
    )
    .unwrap();
    let (ve_same, v_same) = spawn_fchem_in(&dir, &value_wa_args);
    assert_eq!(ve_same, 0, "{}", v_same.to_json());
    assert_eq!(v1.get("inputs_blake3"), v_same.get("inputs_blake3"));
    std::fs::write(
        dir.join("--check-co2"),
        format!("{foam_weighing}\n# changed\n"),
    )
    .unwrap();
    let (ve2, v2) = spawn_fchem_in(&dir, &value_wa_args);
    assert_eq!(ve2, 0, "{}", v2.to_json());
    assert_ne!(v1.get("inputs_blake3"), v2.get("inputs_blake3"));
}

#[test]
fn option_boundary_capture_handles_decoy_flags_and_blocks_invalid_reads() {
    let dir = scratch("option-boundary");
    let read = |path: &str| std::fs::read_to_string(repository().join(path)).unwrap();

    // 1. `migrate recipe-history` with pre-`--bound-pu` literal values matching `--bound-pu --recipe ... --film`
    //    and scientific exponents captures only the real coating recipe.
    let coating =
        read("annex/fchem-rung-meso/tests/data/recipe-network-migration/illustrative-ratio.toml");
    std::fs::write(dir.join("--coating-recipe"), &coating).unwrap();
    std::fs::write(dir.join("--inventory-source"), "unrelated v1\n").unwrap();
    let history_args = [
        "migrate",
        "recipe-history",
        "--film-basis",
        "retained-batch",
        "made up: nothing evaporates",
        "--conversion",
        "0.8",
        "0.95",
        "illustrative",
        "made up: share of the groups that have reacted",
        "--functionality",
        "isocyanate",
        "3",
        "a trimer",
        "--diffusion-semantics",
        "fick-mutual",
        "polymer",
        "mass-per-current-volume",
        "--network-bin",
        "polyol",
        "3",
        "loose-polyol",
        "1e-17",
        "1E-15",
        "illustrative",
        "made up",
        "--bin-support",
        "loose-polyol",
        "290",
        "310",
        "0",
        "100",
        "cured",
        "made up",
        "--network-bin",
        "isocyanate",
        "3",
        "loose-isocyanate",
        "1/100000000000000000",
        "1/1000000000000000",
        "illustrative",
        "made up",
        "--bin-support",
        "loose-isocyanate",
        "290",
        "310",
        "0",
        "100",
        "cured",
        "made up",
        "--bin-assumption",
        "loose-isocyanate",
        "moves as a whole molecule",
        "no longer reacts",
        "--bin-assumption",
        "loose-polyol",
        "--bound-pu",
        "--recipe",
        "--inventory-source",
        "--residual-water-g",
        "--select-nominals",
        "--functionality",
        "polyol",
        "3",
        "--film",
        "--bound-pu",
        "--recipe",
        "--coating-recipe",
        "--batch-g",
        "300",
        "--residual-water-g",
        "0",
        "0",
        "illustrative",
        "made up: dry ingredients",
        "--film",
        "--area-m2",
        "5.5",
        "--thickness-m",
        "0.00005",
        "--cells",
        "32",
        "--temperature-k",
        "300",
        "--state",
        "cured",
        "--geometry-source",
        "made up: one even coat",
        "--fixed-domain",
        "1",
        "1",
        "1",
        "0",
        "does not swell",
        "--time-s",
        "2592000",
        "--time-control",
        "1",
        "43200",
        "0.001",
        "1e-6",
        "1e-12",
        "1e-12",
        "100000",
        "--select",
        "loose-polyol",
        "most",
        "1/1000000000000000",
        "the least complete cure, and one coefficient from the range",
        "--stable-gamma",
        "loose-polyol",
        "1",
        "1",
        "illustrative",
        "made up: stays mixed with the film",
        "--sealed",
        "loose-polyol",
        "substrate",
        "the part below lets nothing through",
        "--reservoir",
        "loose-polyol",
        "top",
        "counterface",
        "0.000275",
        "0",
        "1",
        "0.000001",
        "made up: a foil as thick as the film",
        "--select",
        "loose-isocyanate",
        "most",
        "1/5000000000000000",
        "the least complete cure, and one coefficient from the range",
        "--stable-gamma",
        "loose-isocyanate",
        "1",
        "1",
        "illustrative",
        "made up: stays mixed with the film",
        "--sealed",
        "loose-isocyanate",
        "substrate",
        "the part below lets nothing through",
        "--reservoir",
        "loose-isocyanate",
        "top",
        "counterface",
        "0.000275",
        "0",
        "1",
        "0.000001",
        "made up: a foil as thick as the film",
    ];
    // The decoy "--bound-pu --recipe" is an assumption and a source.
    // It must not turn the actual recipe filename into an unknown flag
    // when the binding itself is refused before file capture.
    let batch_at = history_args
        .iter()
        .position(|word| *word == "--batch-g")
        .unwrap();
    let mut bad = history_args;
    bad[batch_at + 1] = "0";
    let (exit, env) = run_reply(&bad, &mut NeverRead);
    assert_eq!(exit, 2, "{}", env.to_json());
    assert_refusal(
        &env,
        "FCHEM-ID-COMPOSITION-UNCLOSED",
        "physical batch mass must be strictly positive",
        "decoy before invalid batch",
    );
    bad[batch_at] = "--batch-gg";
    let (exit, env) = run_reply(&bad, &mut NeverRead);
    assert_eq!(exit, 1, "{}", env.to_json());
    assert_refusal(
        &env,
        "FCHEM-IO-SCHEMA-INVALID",
        "unknown option \"--batch-gg\"",
        "real typo after decoy",
    );

    let (he1, h1) = spawn_fchem_in(&dir, &history_args);
    assert_eq!(he1, 0, "{}", h1.to_json());
    assert_eq!(
        h1.at("payload.recipe_inventory.mobile_inventory.source")
            .and_then(Value::as_str),
        Some("--residual-water-g")
    );
    std::fs::write(dir.join("--inventory-source"), "unrelated v2\n").unwrap();
    let (he_same, h_same) = spawn_fchem_in(&dir, &history_args);
    assert_eq!(he_same, 0, "{}", h_same.to_json());
    assert_eq!(h1.get("inputs_blake3"), h_same.get("inputs_blake3"));
    std::fs::write(
        dir.join("--coating-recipe"),
        format!("{coating}\n# changed\n"),
    )
    .unwrap();
    let (he2, h2) = spawn_fchem_in(&dir, &history_args);
    assert_eq!(he2, 0, "{}", h2.to_json());
    assert_ne!(h1.get("inputs_blake3"), h2.get("inputs_blake3"));

    // The file path and the source can both look like the film delimiter. Only
    // numeric operands of the actual binding receive exponent expansion.
    let mut film = history_args;
    let path = film.iter().position(|w| *w == "--coating-recipe").unwrap();
    film[path..path + 8].copy_from_slice(&[
        "--film",
        "--batch-g",
        "3e2",
        "--residual-water-g",
        "0e0",
        "0e0",
        "illustrative",
        "--film",
    ]);
    std::fs::write(dir.join("--film"), &coating).unwrap();
    let (exit, first) = spawn_fchem_in(&dir, &film);
    assert_eq!(exit, 0, "{}", first.to_json());
    std::fs::write(dir.join("--film"), format!("{coating}\n# changed\n")).unwrap();
    let (exit, changed) = spawn_fchem_in(&dir, &film);
    assert_eq!(exit, 0, "{}", changed.to_json());
    assert_ne!(first.get("inputs_blake3"), changed.get("inputs_blake3"));

    film[path] = "-";
    let (exit, piped) = spawn_fchem(&film, coating.as_bytes());
    assert_eq!(exit, 0, "{}", piped.to_json());
    for result in [&first, &piped] {
        assert_eq!(
            result
                .at("payload.recipe_inventory.bound_pu.batch_mass_g")
                .and_then(Value::as_str),
            Some("300")
        );
    }

    // 2. `meso foam-recharge` with `--bound-pu --recipe` in `--population-binding` and `--residual-water-g`
    //    as class name before `--weighed-article` captures both real files and ignores `--growth-instantaneous`.
    let foam_recipe =
        read("crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml");
    let foam_weighing = read("docs/examples/recipe_coupled_weighing.toml");
    std::fs::write(dir.join("--foam-recipe"), &foam_recipe).unwrap();
    std::fs::write(dir.join("--foam-weighing"), &foam_weighing).unwrap();
    std::fs::write(dir.join("--growth-instantaneous"), "unrelated v1\n").unwrap();
    let recharge_decoy = [
        "meso",
        "foam-recharge",
        "--thermal-reduction",
        "core",
        "290",
        "300",
        "0",
        "30000",
        "0.01",
        "0.01",
        "x",
        "--feedback-ratio",
        "0.001",
        "0.002",
        "illustrative",
        "x",
        "--relaxation-ratio",
        "0.001",
        "0.002",
        "illustrative",
        "x",
        "--class",
        "--residual-water-g",
        "1",
        "5e-6",
        "5e-6",
        "illustrative",
        "x",
        "x",
        "--stage",
        "cool",
        "60",
        "60",
        "illustrative",
        "x",
        "294",
        "294",
        "illustrative",
        "x",
        "--hazard",
        "cool",
        "--residual-water-g",
        "5e-6",
        "290",
        "300",
        "1e-6",
        "5e-6",
        "1/30",
        "1/30",
        "illustrative",
        "x",
        "0",
        "0",
        "illustrative",
        "x",
        "0",
        "0",
        "illustrative",
        "x",
        "--population-binding",
        "mpcm",
        "fchem:ingredient:54ec90cb7f71cc39dd1fc5869330aa62bf041288c2693ed558b88a853637c3d0",
        "2",
        "--bound-pu",
        "--recipe",
        "--growth-instantaneous",
        "--residual-water-g",
        "x",
        "--weighed-article",
        "--foam-recipe",
        "--foam-weighing",
    ];
    let (re1, r1) = spawn_fchem_in(&dir, &recharge_decoy);
    assert_eq!(re1, 0, "{}", r1.to_json());
    assert_eq!(
        r1.at("payload.population_binding.specimen_state")
            .and_then(Value::as_str),
        Some("--bound-pu")
    );
    assert_eq!(
        r1.at("payload.population_binding.transfer_assumption")
            .and_then(Value::as_str),
        Some("--recipe")
    );
    std::fs::write(dir.join("--growth-instantaneous"), "unrelated v2\n").unwrap();
    let (re_same, r_same) = spawn_fchem_in(&dir, &recharge_decoy);
    assert_eq!(re_same, 0, "{}", r_same.to_json());
    assert_eq!(r1.get("inputs_blake3"), r_same.get("inputs_blake3"));
    std::fs::write(
        dir.join("--foam-weighing"),
        format!("{foam_weighing}\n# changed\n"),
    )
    .unwrap();
    let (re2, r2) = spawn_fchem_in(&dir, &recharge_decoy);
    assert_eq!(re2, 0, "{}", r2.to_json());
    assert_ne!(r1.get("inputs_blake3"), r2.get("inputs_blake3"));

    // 3. Invalid commands with `--bound-pu --recipe -`, `--weighed-article - -`, or misplaced
    //    `--input`/`--ledger`/`--transport` must never touch stdin before the owning parser refuses.
    for (label, args, expected_exit, expected_code, expected_what) in [
        (
            "history-decoy-stdin",
            &[
                "migrate",
                "recipe-history",
                "--inventory-source",
                "--bound-pu",
                "--recipe",
                "-",
                "--residual-water-g",
                "0",
                "0",
                "illustrative",
                "--lab-run-0",
                "--film",
                "y",
            ][..],
            2_u8,
            "FCHEM-RUNG-SOURCE-UNRESOLVED",
            "unknown recipe inventory option \"--recipe\"",
        ),
        (
            "network-decoy-stdin",
            &[
                "network",
                "--conversion",
                "0.9",
                "0.9",
                "illustrative",
                "--bound-pu",
                "--recipe",
                "-",
                "--residual-water-g",
                "0",
                "0",
                "illustrative",
                "--lab-run-0",
            ][..],
            2_u8,
            "FCHEM-ID-COMPOSITION-UNCLOSED",
            "unknown network option \"--recipe\"",
        ),
        (
            "recharge-decoy-stdin",
            &[
                "meso",
                "foam-recharge",
                "--class",
                "c",
                "1",
                "5e-6",
                "5e-6",
                "--weighed-article",
                "-",
                "-",
            ][..],
            2_u8,
            "FCHEM-ID-COMPOSITION-UNCLOSED",
            "source kind must be specification, measurement or illustrative",
        ),
        (
            "film-missing-ledger-stdin",
            &["migrate", "film", "--ledger", "--transport", "-"][..],
            2_u8,
            "FCHEM-RUNG-SOURCE-UNRESOLVED",
            "expected --ledger PATH|- --transport PATH|-",
        ),
        (
            "ledger-extra-flag-stdin",
            &["migrate", "ledger", "--extra", "--input", "-"][..],
            1_u8,
            "FCHEM-IO-SCHEMA-INVALID",
            "unknown option \"--extra\"",
        ),
        (
            "gel-range-extra-flag-stdin",
            &["network", "gel-range", "--extra", "--input", "-"][..],
            1_u8,
            "FCHEM-IO-SCHEMA-INVALID",
            "unknown option \"--extra\"",
        ),
    ] {
        let (exit, env) = run_reply(args, &mut NeverRead);
        assert_eq!(exit, expected_exit, "{label}: {}", env.to_json());
        assert_refusal(&env, expected_code, expected_what, label);
    }
}

#[test]
fn recipe_binding_tail_validation_blocks_bad_reads_and_keeps_exponents_and_decoys() {
    // Invalid `--bound-pu --recipe ... --film` tails (bad source kind, duplicate options,
    //    swapped bounds) must refuse via the shared binding parser without blocking open stdin,
    //    opening a missing real path, or reading process stdin during diagnostic retries.
    let history_prefix = [
        "migrate",
        "recipe-history",
        "--film-basis",
        "retained-batch",
        "x",
        "--inventory-source",
        "x",
        "--conversion",
        "0.8",
        "0.95",
        "illustrative",
        "x",
        "--diffusion-semantics",
        "fick-mutual",
        "polymer",
        "mass-per-current-volume",
        "--bound-pu",
        "--recipe",
    ];
    for (label, tail, expected_exit, expected_code, expected_what) in [
        (
            "invalid-source-kind",
            "--residual-water-g 0 0 bogus x",
            2_u8,
            "FCHEM-ID-COMPOSITION-UNCLOSED",
            "source kind must be specification, measurement or illustrative",
        ),
        (
            "zero-batch",
            "--batch-g 0 --residual-water-g 0 0 illustrative x",
            2_u8,
            "FCHEM-ID-COMPOSITION-UNCLOSED",
            "physical batch mass must be strictly positive",
        ),
        (
            "negative-batch",
            "--batch-g -1e2 --residual-water-g 0 0 illustrative x",
            2_u8,
            "FCHEM-ID-COMPOSITION-UNCLOSED",
            "physical batch mass must be strictly positive",
        ),
        (
            "negative-moisture",
            "--residual-water-g -1/4 0 illustrative x",
            2_u8,
            "FCHEM-ID-COMPOSITION-UNCLOSED",
            "residual water mass must be nonnegative",
        ),
        (
            "duplicate-batch-g",
            "--batch-g 300 --batch-g 300 --residual-water-g 0 0 illustrative x",
            2_u8,
            "FCHEM-ID-COMPOSITION-UNCLOSED",
            "--batch-g may occur only once",
        ),
        (
            "duplicate-residual-water",
            "--residual-water-g 0 0 illustrative x --residual-water-g 0 0 illustrative x",
            2_u8,
            "FCHEM-ID-COMPOSITION-UNCLOSED",
            "--residual-water-g may occur only once",
        ),
        (
            "duplicate-exclude",
            "--residual-water-g 0 0 illustrative x --exclude solvent a --exclude solvent b",
            2_u8,
            "FCHEM-ID-COMPOSITION-UNCLOSED",
            "duplicate exclusion for recipe slot \"solvent\"",
        ),
        (
            "swapped-residual-water",
            "--residual-water-g 1 0 illustrative x",
            1_u8,
            "FCHEM-IO-SCHEMA-INVALID",
            "the range \"1 0\" after --residual-water-g has its lower end last",
        ),
        (
            "zero-denominator-residual-water",
            "--residual-water-g 1/0 0 illustrative x",
            1_u8,
            "FCHEM-IO-SCHEMA-INVALID",
            "cannot read this as a number: \"1/0\" after --residual-water-g",
        ),
    ] {
        let mut tail: Vec<_> = tail.split_ascii_whitespace().collect();
        tail.extend(["--film", "--area-m2", "5.5"]);
        let mut piped_args = history_prefix.to_vec();
        piped_args.push("-");
        piped_args.extend_from_slice(&tail);

        let (open_exit, open_env) = spawn_open_stdin(&piped_args);
        assert_eq!(
            open_exit,
            i32::from(expected_exit),
            "{label} open pipe: {}",
            open_env.to_json()
        );
        assert_refusal(&open_env, expected_code, expected_what, label);

        for path in ["-", "/no/such/recipe.toml"] {
            let mut args = history_prefix.to_vec();
            args.push(path);
            args.extend_from_slice(&tail);
            let (exit, env) = run_reply(&args, &mut NeverRead);
            assert_eq!(exit, expected_exit, "{label} {path}: {}", env.to_json());
            assert_refusal(&env, expected_code, expected_what, label);
        }
    }

    for (slot, reason, field) in [
        (" ", "inert", "slot name"),
        ("solvent", " ", "accounting exclusion rationale for solvent"),
    ] {
        let mut args = history_prefix.to_vec();
        args.extend([
            "-",
            "--residual-water-g",
            "0",
            "0",
            "illustrative",
            "x",
            "--exclude",
            slot,
            reason,
            "--film",
            "--area-m2",
            "5.5",
        ]);
        let (exit, env) = run_reply(&args, &mut NeverRead);
        assert_eq!(exit, 2, "{}", env.to_json());
        assert_refusal(
            &env,
            "FCHEM-ID-COMPOSITION-UNCLOSED",
            field,
            "empty exclusion",
        );
    }

    // The prefix alone names a recipe, but geometry is incomplete. Neither
    // the source reader nor the solver has any reason to wait on that pipe.
    let mut incomplete = history_prefix.to_vec();
    incomplete.extend([
        "-",
        "--residual-water-g",
        "0",
        "0",
        "illustrative",
        "x",
        "--film",
        "--area-m2",
        "1",
    ]);
    let (exit, env) = spawn_open_stdin(&incomplete);
    assert_eq!(exit, 2, "{}", env.to_json());
    assert_refusal(
        &env,
        "FCHEM-ID-MISSING-AXIS",
        "--thickness-m",
        "missing film geometry",
    );
    // The film and action readers can reject a malformed tail without
    // opening the recipe. The first "--film" is the moisture source.
    for (suffix, expected_exit, expected_code, what) in [
        (
            &["--area-m2", "1e-3", "--wrong-film"][..],
            1_u8,
            "FCHEM-IO-SCHEMA-INVALID",
            "unknown option \"--wrong-film\"",
        ),
        (
            &[
                "--geometry-source",
                "--history",
                "--history",
                "--wrong-film",
            ][..],
            1_u8,
            "FCHEM-IO-SCHEMA-INVALID",
            "unknown option \"--wrong-film\"",
        ),
        (
            &["--geometry-source", "--lab-run-1", "--wrong-film"][..],
            1_u8,
            "FCHEM-IO-SCHEMA-INVALID",
            "unknown option \"--wrong-film\"",
        ),
        (
            &[
                "--geometry-source",
                "--lab-run-1",
                "--history",
                "--replace-receiver",
                "top",
                "0.5",
                "--lab-run-2",
                "--wrong-action",
            ][..],
            1_u8,
            "FCHEM-IO-SCHEMA-INVALID",
            "unknown option \"--wrong-action\"",
        ),
        (
            &["--geometry-source", "--lab-run-1", "--area-m2", "1"][..],
            2_u8,
            "FCHEM-ID-MISSING-AXIS",
            "--thickness-m",
        ),
    ] {
        for path in ["-", "/no/such/recipe.toml"] {
            let mut args = history_prefix.to_vec();
            args.extend([
                path,
                "--residual-water-g",
                "0",
                "0",
                "illustrative",
                "--film",
                "--film",
            ]);
            args.extend_from_slice(suffix);
            let (exit, env) = run_reply(&args, &mut NeverRead);
            assert_eq!(exit, expected_exit, "{}", env.to_json());
            assert_refusal(&env, expected_code, what, path);
            if path == "-" {
                let (exit, env) = spawn_open_stdin(&args);
                assert_eq!(exit, i32::from(expected_exit), "{}", env.to_json());
                assert_refusal(&env, expected_code, what, "film tail on open pipe");
            }
        }
    }

    // A known film option misplaced before `--film` must keep the binding refusal
    // even when a dashed source appears later in the film section.
    for path in ["-", "/no/such/recipe.toml"] {
        let mut args = history_prefix.to_vec();
        args.extend([
            path,
            "--area-m2",
            "1",
            "--residual-water-g",
            "0",
            "0",
            "illustrative",
            "x",
            "--film",
            "--geometry-source",
            "--lab-run-1",
        ]);
        let what = "unknown recipe binding option \"--area-m2\"";
        let (exit, env) = run_reply(&args, &mut NeverRead);
        assert_eq!(exit, 2, "{path}: {}", env.to_json());
        assert_refusal(&env, "FCHEM-RUNG-SOURCE-UNRESOLVED", what, path);
        if path == "-" {
            let (exit, env) = spawn_open_stdin(&args);
            assert_eq!(exit, 2, "{}", env.to_json());
            assert_refusal(
                &env,
                "FCHEM-RUNG-SOURCE-UNRESOLVED",
                what,
                "wrong section before --film on open pipe",
            );
        }
    }

    // Valid nonzero exponent (`1e-5`) in `--residual-water-g` plus literal `--film` and
    //    exponent-shaped (`5E12`) non-numeric values stay intact on stdin.
    let recipe_bytes = std::fs::read(repository().join(RECIPE)).unwrap();
    let net_args: Vec<_> = "network --conversion 0.95 1 illustrative x \
        --functionality polyester_diol 2 x --functionality triol 3 x \
        --functionality hdi_trimer 3 x --select-nominals --water-network bifunctional-linker \
        --residual-water polyester_diol 1e-6 --bound-pu --recipe - \
        --residual-water-g 0 1e-5 illustrative --film --exclude solvent --film --exclude catalyst 5E12"
        .split_ascii_whitespace()
        .collect();
    let (ne, n_env) = spawn_fchem(&net_args, &recipe_bytes);
    assert_eq!(ne, 0, "{}", n_env.to_json());
    assert_eq!(
        n_env
            .at("payload.bound_pu.exclusions.solvent")
            .and_then(Value::as_str),
        Some("--film")
    );
    assert_eq!(
        n_env
            .at("payload.bound_pu.exclusions.catalyst")
            .and_then(Value::as_str),
        Some("5E12")
    );
    assert_eq!(
        n_env
            .at("payload.binding.attributed_residual_water_g.polyester_diol")
            .and_then(Value::as_str),
        Some("1/1000000")
    );
}
