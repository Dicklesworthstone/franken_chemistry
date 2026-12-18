//! G-SUB-02 arms (BD-006.01, BD-006.03-.05; BD-019.01): the one-asupersync rule as `check-substrate`'s singleton
//! family. BD-006's week-1 script is that rule (there is no second implementation), so BD-019.01's parity requirement
//! holds by construction. Every fixture is `cargo metadata`-shaped JSON parsed by the real parser; each arm writes one
//! §56.0 line (`bead` the child, `stage` `g-sub-02/<arm>/<planted|honest>` or `singleton/unit/<fixture>` [U], outcome
//! the gate's verdict) to `CARGO_TARGET_TMPDIR`.
//!
//! What green does NOT prove: anything about BD-005's harness, which does not exist here (the harness arms run on a
//! fixture shaped after §44.1, so .03-.05's honest arms on the real harness lock stay OPEN on BD-005), or about a
//! resolution cargo would actually produce (the planted graphs are written, not resolved).

mod substrate_support;

use std::time::Instant;

use substrate_support::*;
use xtask::check_runtime_identity::{self as ident, Mode};
use xtask::check_substrate::{Rule, Verdict, evaluate, lock_check, singleton};
use xtask::journey::b3::digest;

fn ids_fixture(n: usize) -> MetaBuilder {
    let mut b = MetaBuilder::new(ROOT);
    let m = b.member("fchem-runtime", "crates/fchem-runtime", &[]);
    if n >= 1 {
        let a = b.ext("asupersync", "0.7.0", Some(&asupersync_git()), None);
        b.dep(&m, &a, &[]);
    }
    if n >= 2 {
        let a = b.ext("asupersync", "0.6.3", Some(CRATES_IO), None);
        b.dep(&m, &a, &[]);
    }
    b
}

#[test]
fn singleton_predicate_zero_one_two_ids_under_both_modes() {
    let started = Instant::now();
    let mut lines = Vec::new();
    // (ids, passes at-most-one, passes exactly-one): zero passes only at-most-one; one passes both; two fail both.
    for (n, at_most, exactly) in [(0, true, false), (1, true, true), (2, false, false)] {
        let b = ids_fixture(n);
        let meta = b.meta();
        for (mode, want) in [(Mode::AtMostOne, at_most), (Mode::ExactlyOne, exactly)] {
            let f = singleton::count("main", &meta, mode);
            assert_eq!(
                f.is_empty(),
                want,
                "{n} id(s) under `{}`: {f:?}",
                mode.name()
            );
            if !want {
                assert_eq!(
                    rules(&f),
                    vec![Rule::SingletonCount],
                    "{n} under {}",
                    mode.name()
                );
                assert!(
                    f[0].detail
                        .contains(&format!("{n} asupersync package id(s)")),
                    "{}",
                    f[0]
                );
            }
            if n == 2 {
                // Two ids print both package ids and their sources.
                assert!(
                    f[0].detail.contains("asupersync@0.7.0")
                        && f[0].detail.contains("asupersync@0.6.3"),
                    "{}",
                    f[0]
                );
            }
            lines.push(arm_line(
                "BD-006.01",
                &format!("singleton/unit/{n}-ids-{}", mode.name()),
                &[("metadata".to_owned(), digest(b.json().as_bytes()))],
                f.is_empty(),
                &f,
                started,
            ));
        }
    }
    write_log("g_sub_02_singleton_unit.jsonl", &lines);
}

fn harness_only() -> Fx {
    let mut fx = Fx::all(ROOT);
    fx.only(&["harness"]);
    fx
}

fn verdict_of(fx: &Fx) -> Verdict {
    evaluate(&fx.input())
}

#[test]
fn planted_caret_0_6_requirement_holds_a_second_id_and_fails_the_singleton_and_the_identity() {
    // BD-006.03 planted arm: a member requires `^0.6`, which the root patch (0.7.0) cannot satisfy, so crates.io
    // resolves a second asupersync next to the FD-16 one.
    let started = Instant::now();
    let honest = harness_only();
    let hv = verdict_of(&honest);
    assert!(
        hv.is_ok(),
        "honest harness fixture: {:?}",
        hits(&hv.findings)
    );
    let iv = ident::evaluate(&honest.input());
    assert!(
        iv.is_ok(),
        "honest harness identity: {:?}",
        hits(&iv.findings)
    );

    let mut fx = harness_only();
    let b = &mut fx.ws("harness").b;
    let old = b.ext("asupersync", "0.6.3", Some(CRATES_IO), None);
    let rs = b.id_of("runtime-smoke");
    b.dep(&rs, &old, &[]);
    let v = verdict_of(&fx);
    let count = v.of(Rule::SingletonCount);
    assert_eq!(
        count.len(),
        1,
        "plant not detected: {:?}",
        hits(&v.findings)
    );
    assert!(
        count[0].detail.contains("asupersync@0.6.3")
            && count[0].detail.contains("asupersync@0.7.0"),
        "{}",
        count[0]
    );
    // The `^0.6` requirement is also a direct crates.io dependency, which the package rule names; nothing else fires.
    assert!(
        rules(&v.findings)
            .iter()
            .all(|r| [Rule::SingletonCount, Rule::DirectDep].contains(r)),
        "{:?}",
        hits(&v.findings)
    );
    let iv2 = ident::evaluate(&fx.input());
    assert_eq!(
        rules(&iv2.findings),
        vec![Rule::IdentityCount, Rule::IdentityId],
        "{:?}",
        hits(&iv2.findings)
    );
    write_log(
        "g_sub_02_caret_0_6.jsonl",
        &[
            arm_line(
                "BD-006.03",
                "g-sub-02/caret-0-6/honest",
                &honest.digests(),
                hv.is_ok(),
                &hv.findings,
                started,
            ),
            arm_line(
                "BD-006.03",
                "g-sub-02/caret-0-6/planted",
                &fx.digests(),
                v.is_ok(),
                &v.findings,
                started,
            ),
        ],
    );
}

#[test]
fn planted_asupersync_in_the_tier_a_smoke_closure_fails_and_names_the_fd20_fallback() {
    // BD-006.04 / BD-019.01: the closure query over the row's `asupersync_free` members.
    let started = Instant::now();
    let honest = harness_only();
    let meta = honest.wss[0].b.meta();
    assert!(singleton::closure("harness", &meta, &["tier-a-smoke".to_owned()]).is_empty());

    let mut lines = vec![arm_line(
        "BD-006.04",
        "g-sub-02/tier-a-closure/honest",
        &honest.digests(),
        true,
        &[],
        started,
    )];
    // Transitive (the FD-20 dependency's `asupersync-integration` feature), direct, and dev-only (the strictest reading:
    // every edge kind and platform counts).
    for (arm, from, kinds) in [
        ("transitive", "fs-ivl", &[][..]),
        ("direct", "tier-a-smoke", &[][..]),
        ("dev-only", "tier-a-smoke", &[(Some("dev"), None)][..]),
    ] {
        let mut fx = harness_only();
        let b = &mut fx.ws("harness").b;
        let (f_id, a_id) = (b.id_of(from), b.id_of("asupersync"));
        b.dep(&f_id, &a_id, kinds);
        let v = verdict_of(&fx);
        assert_eq!(
            rules(&v.findings),
            vec![Rule::SingletonClosure],
            "{arm}: plant not detected: {:?}",
            hits(&v.findings)
        );
        let d = &v.findings[0].detail;
        assert!(
            d.contains("tier-a-smoke 0.1.0") && d.contains("-> asupersync 0.7.0"),
            "{arm}: {d}"
        );
        assert!(d.contains("§41.3 fallback"), "{arm}: {d}");
        if arm == "transitive" {
            assert!(d.contains("-> fs-ivl 0.0.1"), "{d}");
        }
        lines.push(arm_line(
            "BD-006.04",
            &format!("g-sub-02/tier-a-closure/planted-{arm}"),
            &fx.digests(),
            v.is_ok(),
            &v.findings,
            started,
        ));
    }
    // A named member the graph lacks cannot be queried, so it cannot pass.
    let f = singleton::closure("harness", &meta, &["tier-b-smoke".to_owned()]);
    assert_eq!(rules(&f), vec![Rule::SingletonClosure]);
    assert!(f[0].detail.contains("cannot run"), "{}", f[0]);
    write_log("g_sub_02_tier_a_closure.jsonl", &lines);
}

#[test]
fn planted_git_vs_path_fs_split_fails_and_one_source_per_name_passes() {
    // BD-006.05 / BD-019.01: no fs-* name twice.
    let started = Instant::now();
    let honest = harness_only();
    assert!(singleton::fs_duplicates("harness", &honest.wss[0].b.meta()).is_empty());
    let mut lines = vec![arm_line(
        "BD-006.05",
        "g-sub-02/fs-split/honest",
        &honest.digests(),
        true,
        &[],
        started,
    )];

    let mut fx = harness_only();
    let b = &mut fx.ws("harness").b;
    let path = b.ext(
        "fs-blake3",
        "0.0.1",
        None,
        Some(&format!("{ROOT}/.deps/frankensim/crates/fs-blake3")),
    );
    let ta = b.id_of("tier-a-smoke");
    b.dep(&ta, &path, &[]);
    let v = verdict_of(&fx);
    assert_eq!(
        rules(&v.findings),
        vec![Rule::FsDuplicate],
        "plant not detected: {:?}",
        hits(&v.findings)
    );
    let d = &v.findings[0].detail;
    assert!(
        d.contains("2 packages") && d.contains("(git+https://") && d.contains("(path)"),
        "{d}"
    );
    lines.push(arm_line(
        "BD-006.05",
        "g-sub-02/fs-split/planted",
        &fx.digests(),
        false,
        &v.findings,
        started,
    ));

    // Two versions from one source split the name as well.
    let mut fx2 = harness_only();
    let b2 = &mut fx2.ws("harness").b;
    let v2_id = b2.ext("fs-ivl", "0.0.2", Some(&frankensim_git()), None);
    let ta2 = b2.id_of("tier-a-smoke");
    b2.dep(&ta2, &v2_id, &[]);
    let v2 = verdict_of(&fx2);
    assert_eq!(
        rules(&v2.findings),
        vec![Rule::FsDuplicate],
        "{:?}",
        hits(&v2.findings)
    );
    lines.push(arm_line(
        "BD-006.05",
        "g-sub-02/fs-split/planted-two-versions",
        &fx2.digests(),
        false,
        &v2.findings,
        started,
    ));
    write_log("g_sub_02_fs_split.jsonl", &lines);
}

#[test]
fn a_present_workspace_without_a_row_is_counted_strictly_and_named() {
    let mut fx = harness_only();
    let g = approved_git();
    fx.registry = Some(registry_text(&[("main", "exactly-one", "0.7.0", &g, &[])]));
    let v = verdict_of(&fx);
    assert_eq!(
        rules(&v.findings),
        vec![Rule::NoIdentityRow],
        "{:?}",
        hits(&v.findings)
    );
    // Without a row, zero ids fail (counted under `exactly-one`).
    fx.ws("harness").b.remove("asupersync");
    let v0 = verdict_of(&fx);
    assert_eq!(
        rules(&v0.findings),
        vec![Rule::SingletonCount, Rule::NoIdentityRow],
        "{:?}",
        hits(&v0.findings)
    );
    // An unreadable registry is the same refusal, with its reason.
    fx.registry = Some("schema = \"wrong\"\n".to_owned());
    let vr = verdict_of(&fx);
    assert!(
        vr.of(Rule::NoIdentityRow)[0]
            .detail
            .contains("`schema` must be"),
        "{:?}",
        hits(&vr.findings)
    );
}

#[test]
fn the_committed_lock_is_read_only_and_must_exist() {
    let lock = b"version = 4\n".as_slice();
    assert!(lock_check("main", Some(lock), Some(lock)).is_empty());
    for (before, after, want) in [
        (
            Some(lock),
            Some(b"version = 3\n".as_slice()),
            "changed the committed lock",
        ),
        (Some(lock), None, "removed the committed lock"),
        (None, None, "no committed `Cargo.lock`"),
    ] {
        let f = lock_check("main", before, after);
        assert_eq!(rules(&f), vec![Rule::LockChanged]);
        assert!(f[0].detail.contains(want), "{}", f[0]);
    }
}

#[test]
fn singleton_exit_codes_and_log_through_the_cli() {
    let started = Instant::now();
    let mut lines = Vec::new();
    // (arm, mutate, mode of the main row, expected exit, rule named)
    type Mutate = fn(&mut Fx);
    let cases: [(&str, Mutate, &str, i32, Option<&str>); 5] = [
        ("one-id", |_| {}, "exactly-one", 0, None),
        (
            "two-ids",
            |fx| {
                let b = &mut fx.ws("main").b;
                let old = b.ext("asupersync", "0.6.3", Some(CRATES_IO), None);
                let ivl = b.id_of("fs-ivl");
                b.dep(&ivl, &old, &[]);
            },
            "exactly-one",
            1,
            Some("singleton/asupersync-count"),
        ),
        (
            "zero-ids-exactly-one",
            |fx| fx.ws("main").b.remove("asupersync"),
            "exactly-one",
            1,
            Some("singleton/asupersync-count"),
        ),
        (
            "zero-ids-at-most-one",
            |fx| fx.ws("main").b.remove("asupersync"),
            "at-most-one",
            0,
            None,
        ),
        (
            "no-lock",
            |fx| fx.lockless.push("main".to_owned()),
            "exactly-one",
            1,
            Some("singleton/lock-changed"),
        ),
    ];
    for (arm, mutate, mode, want, rule) in cases {
        let root = scratch(&format!("g02-{arm}"));
        let mut fx = Fx::main_only(&root);
        mutate(&mut fx);
        let g = approved_git();
        fx.registry = Some(registry_text(&[("main", mode, "0.7.0", &g, &[])]));
        let mut args = vec!["check-substrate".to_owned()];
        args.extend(fx.write());
        let lock_before = std::fs::read(format!("{root}/Cargo.lock")).ok();
        let log = format!("{root}/check-substrate.jsonl");
        args.extend(["--log".to_owned(), log.clone()]);
        let (code, out, err) = cli(&args);
        assert_eq!(code, want, "{arm}: exit\n{out}\n{err}");
        if let Some(r) = rule {
            assert!(
                err.contains(&format!("[{r}] main")),
                "{arm}: rule not named\n{err}"
            );
        } else {
            assert!(out.starts_with("PASS main:"), "{arm}: {out}");
        }
        assert_eq!(
            std::fs::read(format!("{root}/Cargo.lock")).ok(),
            lock_before,
            "{arm}: the run changed the lock"
        );
        assert_log_valid(std::path::Path::new(&log), arm);
        let text = std::fs::read_to_string(&log).expect("log");
        let single = text
            .lines()
            .find(|l| l.contains("\"stage\":\"check-substrate/singleton/main\""))
            .expect("singleton line");
        assert!(
            single.contains("\"bead\":\"BD-019.01\"") && single.contains("\"asupersync_count\""),
            "{single}"
        );
        assert!(
            text.contains("\"stage\":\"check-substrate/singleton/harness\"")
                && text.contains("\"outcome\":\"PENDING\""),
            "{text}"
        );
        lines.push(arm_line(
            "BD-006.01",
            &format!("singleton/cli/{arm}"),
            &fx.digests(),
            code == 0,
            &[],
            started,
        ));
    }
    write_log("g_sub_02_cli.jsonl", &lines);
}

mod null_support;

#[test]
fn fw60_null_g_sub_02() {
    use xtask::check_substrate::meta::SubMeta;

    let fx = harness_only();
    let b = &fx
        .wss
        .iter()
        .find(|w| w.name == "harness")
        .expect("fixture")
        .b;
    let original = b.json();
    let mut other = b.clone();
    other.pkgs.reverse();
    other.members.reverse();
    let reordered = other.json();
    let mut input = fx.input();
    null_support::check(
        "G-SUB-02",
        include_bytes!("g_sub_02.rs"),
        &original,
        |i| null_support::json(if i % 2 == 0 { &original } else { &reordered }, i),
        |text| {
            let Ok(meta) = SubMeta::parse(text) else {
                return false;
            };
            let ws = input
                .workspaces
                .iter_mut()
                .find(|w| w.name == "harness")
                .expect("fixture");
            ws.meta = meta;
            evaluate(&input).is_ok() && ident::evaluate(&input).is_ok()
        },
    );
}
