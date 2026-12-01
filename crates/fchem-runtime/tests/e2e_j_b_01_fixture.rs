//! BD-029.09: a fixture closure over the committed `data/journeys/j-b-01-network/` inputs enters through `enter`
//! under RULE 1.1 and runs behind `run_bounded` inside the journey's declared per-run envelope, with the envelope
//! and the core grant in §56.0 lines (checked against `docs/delivery/LOG_SCHEMA.md`) and the log digest recorded.
//!
//! Green proves the entry path end to end on the production runtime over the journey's own input files: the
//! journey id and per-run budget are read from `journey.toml`, the kernel's envelope is that budget met with
//! RULE 1.1, the ingredient roles and the recipe's target index are read from the scaffold, and a closure needing
//! more wall than its envelope is stopped. It does not run the J0-network stage (BD-065 owns it; the recipe is
//! still a scaffold without amounts), and the conversion it reports comes from a toy one-step urethane rate law
//! with unit rate constant. That number is a smoke value, not a chemistry result. Nothing here is a claim, colour
//! or grant.

mod common;

use std::path::PathBuf;
use std::time::Duration;

use asupersync::{Budget, Cx, Outcome};
use common::{Case, read, workspace_root};
use fchem_runtime::profile::RuntimeProfile;
use fchem_runtime::{Envelope, LineageId, RULE_1_1, RuntimeConfig, enter_attested, run_bounded};

fn journey_dir() -> PathBuf {
    workspace_root().join("data/journeys/j-b-01-network")
}

/// The value of `key` inside `[section]` (`""` for the top level), unquoted. It handles only the flat scalar
/// lines these files use and is not a TOML parser.
fn scalar(text: &str, section: &str, key: &str) -> Option<String> {
    let mut current = String::new();
    for line in text.lines().map(str::trim) {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        if line.starts_with('[') {
            current = line.trim_matches(|c| c == '[' || c == ']').to_string();
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        if current == section && k.trim() == key {
            return Some(unquote(v));
        }
    }
    None
}

/// Every value of `key`, in any section.
fn all(text: &str, key: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once('='))
        .filter(|(k, _)| k.trim() == key)
        .map(|(_, v)| unquote(v))
        .collect()
}

fn unquote(v: &str) -> String {
    let v = v.trim();
    match v.strip_prefix('"') {
        Some(rest) => rest.split('"').next().unwrap_or("").to_string(),
        None => v.split_whitespace().next().unwrap_or("").to_string(),
    }
}

/// What the fixture reads from the journey directory.
struct Journey {
    id: String,
    envelope: Envelope,
    roles: Vec<String>,
    target_index: u32,
    files: Vec<(&'static str, Vec<u8>)>,
}

fn load(case: &Case) -> Journey {
    let dir = journey_dir();
    let journey = read(&dir.join("journey.toml"));
    let ingredients = read(&dir.join("ingredients.toml"));
    let recipe = read(&dir.join("recipe.toml"));
    let id = scalar(&journey, "", "id");
    let wall = scalar(&journey, "budget", "per_run_wall_s").and_then(|v| v.parse::<u64>().ok());
    let rss = scalar(&journey, "budget", "per_run_rss_mib").and_then(|v| v.parse::<u64>().ok());
    let cores = scalar(&journey, "budget", "per_run_cores").and_then(|v| v.parse::<u16>().ok());
    let index = scalar(&recipe, "", "target_index").and_then(|v| v.parse::<u32>().ok());
    let parsed = format!("id {id:?}, wall {wall:?}, rss {rss:?}, cores {cores:?}, index {index:?}");
    let (Some(id), Some(wall), Some(rss), Some(cores), Some(target_index)) =
        (id, wall, rss, cores, index)
    else {
        case.check(
            false,
            "journey id, per-run budget and target index",
            parsed,
            None,
        );
        unreachable!()
    };
    Journey {
        id,
        envelope: Envelope {
            mem_bytes: rss << 20,
            cores,
            wall: Duration::from_secs(wall),
        },
        roles: all(&ingredients, "role"),
        target_index,
        files: vec![
            ("journey.toml", journey.into_bytes()),
            ("ingredients.toml", ingredients.into_bytes()),
            ("recipe.toml", recipe.into_bytes()),
        ],
    }
}

/// Toy one-step urethane rate law over normalised group amounts: OH0 = 1, NCO0 = target index / 100,
/// d[U]/dt = [OH][NCO] (unit rate constant), explicit Euler, one checkpoint per step. Returns (OH, NCO, U).
fn urethane(cp: &mut dyn fchem_runtime::Checkpoint, ratio: f64, steps: u32) -> Option<[f64; 3]> {
    let (mut oh, mut nco, mut u) = (1.0_f64, ratio, 0.0_f64);
    let dt = 1e-3;
    for _ in 0..steps {
        cp.checkpoint().ok()?;
        let r = dt * oh * nco;
        oh -= r;
        nco -= r;
        u += r;
    }
    Some([oh, nco, u])
}

#[test]
fn j_b_01_fixture_runs_under_rule_1_1_and_logs_its_grant() {
    common::bounded(
        "j_b_01_fixture_runs_under_rule_1_1_and_logs_its_grant",
        common::TEST_LIMIT,
        || {
            let profile = RuntimeProfile::m0("j-b-01-fixture", 1);
            let load_case = Case::new("BD-029.09", "fixture/load");
            let j = load(&load_case);
            let mut kernel_case = Case::new("BD-029.09", "fixture/run_bounded")
                .journey(j.id.clone())
                .grant(j.envelope.wall, j.envelope.cores);
            for (name, bytes) in &j.files {
                kernel_case = kernel_case.input_bytes(name, bytes);
            }
            let enter_case = Case::new("BD-029.09", "fixture/enter")
                .journey(j.id.clone())
                .input_bytes("profile", profile.canonical_text().as_bytes())
                .grant(RULE_1_1.wall, RULE_1_1.cores);
            let has = |r: &str| j.roles.iter().any(|x| x == r);
            kernel_case.check(
                has("isocyanate") && (has("polyol") || has("crosslinker")),
                "an isocyanate card and a hydroxyl-bearing card",
                format!("{:?}", j.roles),
                None,
            );
            let ratio = f64::from(j.target_index) / 100.0;
            let all_bytes = j
                .files
                .iter()
                .map(|(_, b)| b.as_slice())
                .collect::<Vec<_>>()
                .concat();
            let lineage = LineageId(fs_blake3::hash_bytes(&all_bytes));
            let env = j.envelope;
            let attested = enter_attested(RuntimeConfig::with_profile(profile), async |cx: &Cx| {
                run_bounded(cx, &lineage, env, Budget::INFINITE, |cp, kb| {
                    (urethane(cp, ratio, 10_000), kb)
                })
            });
            let att = attested.attestation.clone();
            enter_case.check(
                att.is_some(),
                "admitted with an attestation",
                format!("{:?}", attested.value),
                None,
            );
            let enter_line = enter_case.pass(None);
            let Outcome::Ok((Some([oh, nco, u]), kb)) = attested.value else {
                kernel_case.check(false, "Ok(Some(x))", format!("{:?}", attested.value), None);
                unreachable!()
            };
            kernel_case.check(
                (oh + u - 1.0).abs() < 1e-9 && (nco + u - ratio).abs() < 1e-9,
                "OH + U = 1 and NCO + U = index / 100",
                format!("oh {oh}, nco {nco}, u {u}"),
                None,
            );
            kernel_case.check(
                u > 0.0 && u < 1.0,
                "OH conversion in (0, 1): OH limits at index > 100",
                u,
                None,
            );
            let expected_env = env.meet(RULE_1_1);
            kernel_case.check(
                kb.bytes == expected_env.mem_bytes && kb.wall <= expected_env.wall,
                "kernel budget within the journey envelope met with RULE 1.1",
                format!("{kb:?} vs {expected_env:?}"),
                None,
            );
            let grant = att.map(|a| a.runnable_grant).unwrap_or(usize::MAX);
            kernel_case.check(
                grant <= usize::from(env.cores.min(RULE_1_1.cores)),
                "runnable grant <= the journey's per-run cores",
                grant,
                None,
            );
            println!(
                "fixture observable: OH conversion {u:.6} at index {} (toy rate law; not a claim)",
                j.target_index
            );
            let kernel_line = kernel_case.pass(None);

            // The digest of this journey's two lines, newline-terminated as in the .jsonl file.
            let log = format!("{enter_line}\n{kernel_line}\n");
            let digest = fs_blake3::hash_bytes(log.as_bytes()).to_hex();
            println!("e2e {} log: 2 lines, BLAKE3 b3:{digest}", j.id);
        },
    );
}

#[test]
fn a_closure_needing_more_than_its_envelope_is_stopped_by_the_budget() {
    common::bounded(
        "a_closure_needing_more_than_its_envelope_is_stopped_by_the_budget",
        common::TEST_LIMIT,
        || {
            // A gate-arm verdict (the planted overrun was stopped), so a non-journey line: PASS or FAIL.
            let mut case = Case::new("BD-029.09", "fixture/over_cap/planted");
            let j = load(&case);
            for (name, bytes) in &j.files {
                case = case.input_bytes(name, bytes);
            }
            let env = Envelope {
                wall: Duration::from_millis(200),
                ..j.envelope
            };
            case = case.grant(env.wall, env.cores);
            let attested = enter_attested(
                RuntimeConfig::with_profile(RuntimeProfile::m0("j-b-01-over-cap", 1)),
                async |cx: &Cx| {
                    let lineage = LineageId(fs_blake3::hash_bytes(b"over-cap"));
                    run_bounded(cx, &lineage, env, Budget::INFINITE, |cp, _kb| {
                        // Wants ~20 s of wall at 2 ms a step; the 200 ms envelope must stop it.
                        let mut done = 0u32;
                        while done < 10_000 && cp.checkpoint().is_ok() {
                            std::thread::sleep(Duration::from_millis(2));
                            done += 1;
                        }
                        done
                    })
                },
            );
            let stopped = matches!(&attested.value, Outcome::Cancelled(_));
            case.check(
                stopped,
                "Cancelled by the 200 ms envelope",
                format!("{:?}", attested.value),
                None,
            );
            case.pass(None);
        },
    );
}
