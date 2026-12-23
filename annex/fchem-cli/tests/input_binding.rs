//! FW-81.01: the digest in a result and the calculation use the same bytes.
//!
//! Here a whole run meets a file that changes while the run reads its inputs. `src/sources/tests.rs` changes files
//! after the last one was read.
#![forbid(unsafe_code)]

mod common;

use std::collections::BTreeSet;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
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

    // The recipe on standard input is read first. So the weighing changes before it is read, and counts as changed.
    std::fs::write(&file, &light).unwrap();
    let mut stdin = Swap {
        text: Cursor::new(recipe.clone()),
        file: &file,
        other: Some(&heavy),
        back: None,
    };
    let args = ["formulate", "weighed", "-", path];
    assert_eq!(run(&args, &mut stdin), with_heavy);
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

    // The first contents come back within the same run. Two digests of the file, before and after, would show nothing.
    // With the weighing in the file, it is `light`, then `heavy`, then `light` again when the file is read.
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
            "lib.rs: run_with(&args, &mut std::io::stdin().lock(), terminal, &claim)",
        ]
        .contains(&line.as_str())
    });
    assert_eq!(unknown, Vec::<String>::new());
    assert_eq!(seen.len(), OTHERS.len(), "a line of OTHERS is gone");
}
