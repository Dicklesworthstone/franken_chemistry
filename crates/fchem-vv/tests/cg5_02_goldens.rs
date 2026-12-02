//! BD-062.03: the CG5-02 golden suite and `registries/fchem-golden-couplings.json` (plan §45.4, §45.6, §48.8 CG5-02;
//! PD-40; FrankenSim GOLDEN_POLICY lines 13-25).
//!
//! Unit: a golden re-frozen without a coupling bump fails (PD-40) and a bumped re-freeze passes; deletion, history
//! rewrites, version decreases and a class promotion without re-freezing the owner's goldens fail; a debug/release
//! mismatch fails and names the DeterministicPerIsa downgrade; an ISA mismatch, a digest on an unrecorded lane and a
//! `cross-isa` golden on the single-ISA branch fail; the `FCHEM-NUM-OVERFLOW` golden is never frozen. Replay: the suite
//! reproduces every digest bitwise. Real registry: this ISA and build mode reproduce the frozen digests (one §56.0
//! line per golden, ISA and mode); on a platform with no frozen digest the run is an observation, never `PASS`.
//!
//! Run in both modes: `cargo test -p fchem-vv --features gauntlet --test cg5_02_goldens` and the same with
//! `--release`. What green does NOT prove: the cross-ISA arm (deferred, `docs/delivery/SINGLE_ISA_BRANCH.md`), or
//! that the committed registry changed only with bumps since its base (the change check runs over injected texts).

mod support;

use std::path::{Path, PathBuf};
use std::time::Instant;

use fchem_vv::gauntlet::det::cg5_02::{
    Couplings, RunOutcome, check_change, check_registry, check_run, compute, current_key, mode,
    split_key, suite,
};
use fchem_vv::gauntlet::det::isa_branch::{Isa, IsaMatrix};
use fchem_vv::harness::log::{LogLine, b3, json_str};
use support::Log;

const REGISTRY: &str = "registries/fchem-golden-couplings.json";
const RECORD: &str = "docs/delivery/SINGLE_ISA_BRANCH.md";

fn ws() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn ws_text(rel: &str) -> String {
    std::fs::read_to_string(ws().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn registry_text() -> String {
    ws_text(REGISTRY)
}

fn registry() -> Couplings {
    Couplings::parse(&registry_text()).unwrap_or_else(|e| panic!("{REGISTRY}: {e}"))
}

fn single() -> IsaMatrix {
    IsaMatrix::parse(&ws_text(RECORD)).expect("branch record matrix")
}

fn swap(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "`{from}` must occur once");
    text.replacen(from, to, 1)
}

/// The registry text with golden `name`'s object transformed by `f` (the object's text, from `"<name>": {` to its
/// closing brace).
fn edit_golden(text: &str, name: &str, f: impl Fn(&str) -> String) -> String {
    let key = format!("\"{name}\": {{");
    let start = text
        .find(&key)
        .unwrap_or_else(|| panic!("no golden {name}"));
    let mut depth = 0usize;
    let mut end = start;
    for (i, c) in text[start..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    end = start + i + 1;
                    break;
                }
            }
            _ => {}
        }
    }
    format!("{}{}{}", &text[..start], f(&text[start..end]), &text[end..])
}

/// A bump of golden `name` to version 2 with a history row, its digests replaced by `digest`.
fn bumped(text: &str, name: &str, digest: &str) -> String {
    edit_golden(text, name, |g| {
        let mut out = String::new();
        for line in g.lines() {
            if line.contains("-linux/") && line.contains("\"b3:") {
                let k = line.split('"').nth(1).expect("key");
                let comma = if line.trim_end().ends_with(',') {
                    ","
                } else {
                    ""
                };
                out.push_str(&format!("        \"{k}\": \"{digest}\"{comma}\n"));
            } else if line.contains("\"coupling_version\": 1") {
                out.push_str(&line.replace("\"coupling_version\": 1", "\"coupling_version\": 2"));
                out.push('\n');
            } else if line.contains("\"change\": \"initial freeze") {
                out.push_str(line);
                out.push('\n');
                out.push_str(
                    "        },\n        {\n          \"version\": 2,\n          \"bead\": \"BD-062.03\",\n          \
                     \"change\": \"test: recomputed after a fixture change\"\n",
                );
            } else {
                out.push_str(line);
                out.push('\n');
            }
        }
        out.trim_end_matches('\n').to_owned()
    })
}

#[test]
fn the_suite_replays_bitwise_and_prints_each_digest() {
    let (a, b) = (suite(), suite());
    assert_eq!(
        a, b,
        "a second run at one ISA and mode reproduces every output bitwise (§45.5 replay)"
    );
    for c in &a {
        match (&c.output, c.digest()) {
            (Ok(_), Some(d)) => println!("golden {} {} {d}", c.name, current_key()),
            (Err(code), _) => println!("golden {} {} refused {code}", c.name, current_key()),
            (Ok(_), None) => unreachable!("an output has a digest"),
        }
    }
}

#[test]
fn the_overflow_golden_refuses_and_is_never_frozen() {
    let c = compute("pcm-overflow-spec").expect("in the suite");
    assert_eq!(c.output, Err("FCHEM-NUM-OVERFLOW".to_owned()));
    let reg = registry();
    assert_eq!(
        reg.never_frozen
            .get("pcm-overflow-spec")
            .map(String::as_str),
        Some("FCHEM-NUM-OVERFLOW")
    );
    assert!(!reg.goldens.contains_key("pcm-overflow-spec"));
    assert_eq!(
        check_run(&reg, &c, &current_key()),
        RunOutcome::RefusedAsListed("FCHEM-NUM-OVERFLOW".to_owned())
    );
    // Freezing it is refused both at run time and as a change.
    let frozen = swap(
        &registry_text(),
        "\"goldens\": {",
        "\"goldens\": {\n    \"pcm-overflow-spec\": {\"owner\": \"fchem-formulation\", \"replay_scope\": \"same-isa\", \
         \"coupling_version\": 1, \"digests\": {}, \"history\": [{\"version\": 1, \"bead\": \"x\", \"change\": \"y\"}]},",
    );
    let bad = Couplings::parse(&frozen).expect("parses");
    assert!(matches!(
        check_run(&bad, &c, &current_key()),
        RunOutcome::Failed(_)
    ));
    let rules: Vec<&str> = check_change(&reg, &bad).iter().map(|f| f.rule).collect();
    assert!(rules.contains(&"cg5-02/frozen-refusal"), "{rules:?}");
    assert!(
        check_registry(&bad, &single())
            .iter()
            .any(|f| f.rule == "cg5-02/frozen-refusal")
    );
}

#[test]
fn registry_checks_name_mode_and_isa_splits_and_refuse_unshown_cross_isa() {
    let m = single();
    let text = registry_text();
    let reg = registry();
    let found = check_registry(&reg, &m);
    assert!(found.is_empty(), "{found:#?}");
    let name = "pu-network-spec";
    let d = &reg.goldens[name].digests["x86_64-linux/release"];
    let other = b3(b"another output");
    // A debug/release mismatch on one ISA.
    let split = swap(
        &text,
        &format!("\"x86_64-linux/release\": \"{d}\""),
        &format!("\"x86_64-linux/release\": \"{other}\""),
    );
    let f = check_registry(&Couplings::parse(&split).expect("parses"), &m);
    let mm: Vec<_> = f
        .iter()
        .filter(|f| f.rule == "cg5-02/debug-release-mismatch")
        .collect();
    assert_eq!(mm.len(), 1, "{f:#?}");
    assert!(mm[0].detail.contains("DeterministicPerIsa"), "{}", mm[0]);
    // A digest frozen on an aarch64 platform: no recorded lane, and (differing) an ISA split.
    let arm = edit_golden(&text, name, |g| {
        g.replacen(
            "\"digests\": {",
            &format!("\"digests\": {{\n        \"aarch64-macos/debug\": \"{other}\","),
            1,
        )
    });
    let rules: Vec<&str> = check_registry(&Couplings::parse(&arm).expect("parses"), &m)
        .iter()
        .map(|f| f.rule)
        .collect();
    assert!(
        rules.contains(&"cg5-02/unrecorded-lane") && rules.contains(&"cg5-02/isa-mismatch"),
        "{rules:?}"
    );
    // A cross-isa golden on the single-ISA branch; on a dual-ISA matrix that finding goes (the missing arms remain).
    let promoted = edit_golden(&text, name, |g| {
        g.replacen(
            "\"replay_scope\": \"same-isa\"",
            "\"replay_scope\": \"cross-isa\"",
            1,
        )
    });
    let p = Couplings::parse(&promoted).expect("parses");
    assert!(
        check_registry(&p, &m)
            .iter()
            .any(|f| f.rule == "cg5-02/cross-isa-unshown")
    );
    let dual = IsaMatrix::new(&[(Isa::X86_64, 16), (Isa::Aarch64, 1)]);
    let fd = check_registry(&p, &dual);
    assert!(
        !fd.iter().any(|f| f.rule == "cg5-02/cross-isa-unshown"),
        "{fd:#?}"
    );
    assert!(
        fd.iter().any(|f| f.rule == "cg5-02/arm-not-frozen"),
        "{fd:#?}"
    );
}

#[test]
fn change_checks_refuse_unbumped_refreezes_deletions_and_partial_promotions() {
    let text = registry_text();
    let base = registry();
    let name = "pcm-known-answer-spec";
    let new = b3(b"a changed computation");
    // PD-40: digests changed, coupling_version unchanged.
    let unbumped = edit_golden(&text, name, |g| {
        let mut s = g.to_owned();
        for d in base.goldens[name].digests.values() {
            s = s.replace(d.as_str(), &new);
        }
        s
    });
    let rules: Vec<&str> = check_change(&base, &Couplings::parse(&unbumped).expect("parses"))
        .iter()
        .map(|f| f.rule)
        .collect();
    assert_eq!(rules, vec!["cg5-02/refrozen-without-bump"]);
    // Bumped, with a history row: passes.
    let ok = bumped(&text, name, &new);
    let f = check_change(&base, &Couplings::parse(&ok).expect("bumped parses"));
    assert!(f.is_empty(), "{f:#?}");
    // A bump without a history row does not parse; a rewritten history row is refused.
    let no_row = edit_golden(&text, name, |g| {
        g.replacen("\"coupling_version\": 1", "\"coupling_version\": 2", 1)
    });
    assert!(
        Couplings::parse(&no_row).is_err(),
        "coupling_version 2 with one history row"
    );
    let rewritten = edit_golden(&ok, name, |g| {
        g.replacen("initial freeze", "first freeze", 1)
    });
    let rules: Vec<&str> = check_change(&base, &Couplings::parse(&rewritten).expect("parses"))
        .iter()
        .map(|f| f.rule)
        .collect();
    assert_eq!(rules, vec!["cg5-02/history-rewritten"]);
    // A deletion.
    let mut deleted = base.clone();
    deleted.goldens.remove(name);
    assert_eq!(
        check_change(&base, &deleted)
            .iter()
            .map(|f| f.rule)
            .collect::<Vec<_>>(),
        vec!["cg5-02/deleted"]
    );
    // A version decrease (base bumped, candidate the original).
    let b2 = Couplings::parse(&ok).expect("parses");
    let rules: Vec<&str> = check_change(&b2, &base).iter().map(|f| f.rule).collect();
    assert!(
        rules.contains(&"cg5-02/version-decreased") && rules.contains(&"cg5-02/history-rewritten"),
        "{rules:?}"
    );
    // A class promotion re-freezes every golden of the owner in the same change.
    let other = "pu-network-spec";
    assert_eq!(base.goldens[other].owner, base.goldens[name].owner);
    let promote = |t: &str| {
        edit_golden(t, name, |g| {
            g.replacen(
                "\"replay_scope\": \"same-isa\"",
                "\"replay_scope\": \"cross-isa\"",
                1,
            )
        })
    };
    let partial = promote(&bumped(&text, name, &new));
    let f = check_change(&base, &Couplings::parse(&partial).expect("parses"));
    assert!(
        f.iter()
            .any(|f| f.rule == "cg5-02/promotion-without-refreeze" && f.golden == other),
        "{f:#?}"
    );
    let other_d = base.goldens[other].digests["x86_64-linux/debug"].clone();
    let full = promote(&bumped(&bumped(&text, name, &new), other, &other_d));
    let f = check_change(&base, &Couplings::parse(&full).expect("parses"));
    assert!(
        !f.iter()
            .any(|f| f.rule == "cg5-02/promotion-without-refreeze"),
        "{f:#?}"
    );
}

#[test]
fn registry_parse_refuses_malformed_entries() {
    let text = registry_text();
    let d = registry().goldens["pu-network-spec"].digests["x86_64-linux/debug"].clone();
    for bad in [
        swap(&text, "fchem-golden-couplings-v1", "v0"),
        text.replacen(&d, "b3:XYZ", 1),
        text.replacen("\"x86_64-linux/debug\"", "\"x86_64-linux/fast\"", 1),
        text.replacen(
            "\"replay_scope\": \"same-isa\"",
            "\"replay_scope\": \"cross_isa\"",
            1,
        ),
        text.replacen("\"version\": 1", "\"version\": 3", 1),
    ] {
        assert!(Couplings::parse(&bad).is_err(), "parsed:\n{bad}");
    }
}

#[test]
fn real_registry_reproduces_at_this_isa_and_mode() {
    let reg = registry();
    let rtext = registry_text();
    let matrix_text = ws_text(RECORD);
    let key = current_key();
    let (platform, md, isa) = split_key(&key).expect("a well-formed key");
    assert_eq!(md, mode());
    let frozen_here = reg.goldens.values().any(|g| g.digests.contains_key(&key));
    println!(
        "CG5-02 at {key} ({}): {}",
        platform,
        if frozen_here {
            "frozen lane"
        } else {
            "observation only"
        }
    );
    let mut log = Log::new("bd062_03_goldens.jsonl");
    let mut failures = Vec::new();
    let names: Vec<&str> = suite().iter().map(|c| c.name).collect();
    for name in reg.goldens.keys() {
        if !names.contains(&name.as_str()) {
            failures.push(format!("{name}: frozen but not in the suite"));
        }
    }
    for c in suite() {
        let t = Instant::now();
        let out = check_run(&reg, &c, &key);
        let mut line = LogLine::check(
            "BD-062.03",
            format!(
                "cg5-02/{}/{}/{md}",
                c.name,
                isa.map_or(platform, |i| i.token())
            ),
            t,
        )
        .input("golden_input", c.input.clone())
        .input("matrix", b3(matrix_text.as_bytes()))
        .input(REGISTRY, b3(rtext.as_bytes()))
        .outcome(out.outcome())
        .extra("platform", json_str(platform));
        if let Some(d) = c.digest() {
            line = line.input("golden_output", d);
        }
        if let RunOutcome::RefusedAsListed(code) = &out {
            line = line.refusal(Some(code.as_str()));
        }
        if let RunOutcome::Observation(eq) = &out {
            line = line.extra("disposition", json_str("NotApplicable")).extra(
                "matches_frozen_lane",
                eq.map_or_else(|| "null".to_owned(), |b| b.to_string()),
            );
        }
        log.push(line);
        match (&out, frozen_here) {
            (RunOutcome::Failed(e), _) => failures.push(format!("{}: {e}", c.name)),
            (RunOutcome::Observation(_), true) => {
                failures.push(format!("{}: not frozen at {key}", c.name))
            }
            // On a platform with no frozen digest the run is an observation: a same-isa golden may differ across ISAs
            // (§45.4), so a mismatch is logged (`matches_frozen_lane`), not failed, and nothing is PASS.
            _ => {}
        }
    }
    log.finish();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
