//! G-SUB-04 and G-SUB-106 (static) gate arms (BD-019.02-.06; plan §42.2, §47.5, §50.1; CGR-06): every plant fails
//! with its rule named, through the library and through the CLI, and the honest fixture passes both subcommands. The
//! eleven arms of BD-019.06's table come first, then one plant per remaining refusal path. Each plant is the honest
//! fixture with one change. Each arm writes one §56.0 line (`bead` BD-019.06, `stage` `g-sub-04/<arm>/<planted|honest>`
//! [U], outcome the gate's verdict); each CLI run also keeps the subcommand's own `--log`.
//!
//! What green does NOT prove: that the real repository passes (that is the real run, reported separately), that a
//! binary links what its manifests say (G-SUB-106's dynamic arms are BD-081's and BD-168's), or that rustdoc JSON from
//! a real `cargo rustdoc` has the shape of these fixtures (the format-v61 shape is pinned by `cx.rs`'s unit test and by
//! the live probe recorded in the report).

mod substrate_support;

use std::time::Instant;

use substrate_support::*;
use xtask::check_runtime_identity as ident;
use xtask::check_substrate::{Rule, evaluate};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Check {
    Substrate,
    Identity,
}

type Mutate = fn(&mut Fx);

struct Plant {
    arm: &'static str,
    check: Check,
    all: bool,
    named: Rule,
    also: &'static [Rule],
    mutate: Mutate,
}

const fn p(
    arm: &'static str,
    check: Check,
    named: Rule,
    also: &'static [Rule],
    mutate: Mutate,
) -> Plant {
    Plant {
        arm,
        check,
        all: false,
        named,
        also,
        mutate,
    }
}

fn append(fx: &mut Fx, ws: &str, krate: &str, rel: &str, text: &str) {
    let w = fx.ws(ws);
    let old = w
        .src
        .get(krate)
        .and_then(|fs| fs.iter().find(|(r, _)| r == rel))
        .map(|(_, t)| t.clone())
        .unwrap_or_default();
    w.set(krate, rel, &format!("{old}{text}"));
}

fn edge(
    fx: &mut Fx,
    ws: &str,
    from: &str,
    to: (&str, &str, Option<&str>),
    kinds: &[(Option<&str>, Option<&str>)],
) {
    let b = &mut fx.ws(ws).b;
    let to_id = b.ext(to.0, to.1, to.2, None);
    let from_id = b.id_of(from);
    b.dep(&from_id, &to_id, kinds);
}

fn plants() -> Vec<Plant> {
    use Check::{Identity, Substrate};
    let mut v = vec![
        // The eleven arms of BD-019.06's table.
        p(
            "cx-construction",
            Substrate,
            Rule::CxConstruction,
            &[],
            |fx| {
                fx.ws("main").set(
                "fchem-vv",
                "src/rt.rs",
                "pub fn spin() {\n    let rt = asupersync::runtime::RuntimeBuilder::new().build();\n    let _ = rt;\n}\n",
            );
            },
        ),
        p("rung-cx-import", Substrate, Rule::CxNaming, &[], |fx| {
            append(
                fx,
                "main",
                "fchem-rung-network",
                "src/lib.rs",
                "use asupersync::Cx;\n",
            );
        }),
        p("franken-kernel-cx", Substrate, Rule::CxForeign, &[], |fx| {
            append(
                fx,
                "main",
                "fchem-runtime",
                "src/lib.rs",
                "pub use franken_kernel::Cx as KernelCx;\n",
            );
        }),
        p("fs-exec-cx-in-main", Substrate, Rule::CxFsExec, &[], |fx| {
            append(
                fx,
                "main",
                "fchem-runtime",
                "src/enter.rs",
                "use fs_exec::{Budget, Cx as FsCx};\n",
            );
        }),
        p("tokio-edge", Substrate, Rule::Forbidden, &[], |fx| {
            let b = &mut fx.ws("main").b;
            let (a, t) = (b.id_of("asupersync"), b.id_of("tokio"));
            b.retarget(&a, &t, &[(None, None)]);
        }),
        p("unsafe-block", Substrate, Rule::Unsafe, &[], |fx| {
            append(
                fx,
                "main",
                "fchem-elements",
                "src/lib.rs",
                "pub fn first(p: *const u8) -> u8 {\n    unsafe { *p }\n}\n",
            );
        }),
        // A `[patch]` onto FrankenSim's shared checkout: a path package outside the repository and `.deps/`. The crate
        // that names it directly is also a non-Franken direct dependency, which the package rule names.
        p(
            "shared-tree-path",
            Substrate,
            Rule::SharedTree,
            &[Rule::DirectDep],
            |fx| {
                fx.ws("main").b.set_source(
                    "fs-ivl",
                    None,
                    Some("/shared/frankensim/crates/fs-ivl"),
                );
            },
        ),
        p(
            "non-franken-direct-dep",
            Substrate,
            Rule::DirectDep,
            &[],
            |fx| {
                edge(
                    fx,
                    "main",
                    "fchem-elements",
                    ("serde", "1.0.228", Some(CRATES_IO)),
                    &[],
                );
            },
        ),
        p(
            "second-asupersync",
            Substrate,
            Rule::SingletonCount,
            &[],
            |fx| {
                edge(
                    fx,
                    "main",
                    "fs-ivl",
                    ("asupersync", "0.6.3", Some(CRATES_IO)),
                    &[],
                );
            },
        ),
        // §42.7: the main lock on registry 0.7.0 (the root patch lost) is not the approved FD-16 git id.
        p("identity-differs", Identity, Rule::IdentityId, &[], |fx| {
            fx.ws("main")
                .b
                .set_source("asupersync", Some(CRATES_IO), None);
        }),
        Plant {
            all: true,
            ..p(
                "cx-interface",
                Identity,
                Rule::IdentityCxInterface,
                &[],
                |fx| {
                    fx.ws("worker")
                        .docs
                        .insert("fchem-wire".to_owned(), Some(cx_doc("asupersync")));
                },
            )
        },
        // One plant per remaining refusal path.
        p(
            "for-testing-outside-test-code",
            Substrate,
            Rule::CxForTesting,
            &[],
            |fx| {
                fx.ws("main").set(
                    "fchem-runtime",
                    "src/lab.rs",
                    "pub fn mint() {\n    let _ = asupersync::Cx::for_testing();\n}\n",
                );
            },
        ),
        p(
            "test-helper-construction",
            Substrate,
            Rule::CxConstruction,
            &[Rule::CxNaming],
            |fx| {
                fx.ws("main").set(
                    "fchem-vv",
                    "tests/helper.rs",
                    "pub fn mint() {\n    let _ = asupersync::Cx::for_testing();\n}\n",
                );
            },
        ),
        p(
            "rustdoc-cx-signature",
            Substrate,
            Rule::CxRustdoc,
            &[],
            |fx| {
                fx.ws("main")
                    .docs
                    .insert("fchem-elements".to_owned(), Some(cx_doc("asupersync")));
            },
        ),
        p(
            "rustdoc-unavailable",
            Substrate,
            Rule::CxRustdocUnavailable,
            &[],
            |fx| {
                fx.ws("main").docs.insert("fchem-elements".to_owned(), None);
            },
        ),
        p(
            "franken-kernel-dep",
            Substrate,
            Rule::CxForeign,
            &[Rule::DirectDep],
            |fx| {
                edge(
                    fx,
                    "main",
                    "fchem-runtime",
                    (
                        "franken-kernel",
                        "0.1.0",
                        Some(
                            "git+https://github.com/Dicklesworthstone/franken_kernel?rev=1111111111111111111111111111111111111111#1111111111111111111111111111111111111111",
                        ),
                    ),
                    &[],
                );
            },
        ),
        p(
            "tokio-compat-dep",
            Substrate,
            Rule::CxForeign,
            &[Rule::Forbidden, Rule::DirectDep],
            |fx| {
                edge(
                    fx,
                    "main",
                    "fchem-runtime",
                    ("asupersync-tokio-compat", "0.7.0", Some(CRATES_IO)),
                    &[],
                );
            },
        ),
        p(
            "fs-exec-package-in-main",
            Substrate,
            Rule::Forbidden,
            &[],
            |fx| {
                let g = frankensim_git();
                let b = &mut fx.ws("main").b;
                let to = b.ext("fs-exec", "0.0.1", Some(&g), None);
                let from = b.id_of("fchem-elements");
                b.dep(&from, &to, &[]);
            },
        ),
        p(
            "forbidden-through-a-build-edge",
            Substrate,
            Rule::Forbidden,
            &[],
            |fx| {
                let g = frankensim_git();
                let b = &mut fx.ws("main").b;
                let to = b.ext("fs-ledger", "0.0.1", Some(&g), None);
                let from = b.id_of("fs-ivl");
                b.dep(&from, &to, &[(Some("build"), None)]);
            },
        ),
        p(
            "stack-lock-missing",
            Substrate,
            Rule::StackLock,
            &[],
            |fx| fx.stack = None,
        ),
        p(
            "stack-lock-malformed",
            Substrate,
            Rule::StackLock,
            &[],
            |fx| {
                fx.stack = Some(
                    "schema_version = 1\n[production_gate]\nforbidden_packages = []\n".to_owned(),
                );
            },
        ),
        p(
            "forbid-missing-build-script",
            Substrate,
            Rule::ForbidMissing,
            &[],
            |fx| {
                fx.ws("main").set("fchem-vv", "build.rs", "fn main() {}\n");
            },
        ),
        p(
            "forbid-missing-bin",
            Substrate,
            Rule::ForbidMissing,
            &[],
            |fx| {
                fx.ws("main").set(
                    "fchem-vv",
                    "src/bin/fchem-liveness.rs",
                    "fn main() {\n    let _ = fchem_vv::gates();\n}\n",
                );
            },
        ),
        p(
            "deny-without-exception",
            Substrate,
            Rule::DenyWithoutException,
            &[],
            |fx| {
                fx.ws("main").set(
                    "fchem-elements",
                    "src/lib.rs",
                    "#![deny(unsafe_code)]\npub fn mass() -> f64 {\n    1.008\n}\n",
                );
            },
        ),
        p(
            "allow-unsafe-code",
            Substrate,
            Rule::AllowUnsafe,
            &[],
            |fx| {
                fx.ws("main").set(
                    "fchem-elements",
                    "src/ffi.rs",
                    "#![allow(unsafe_code)]\npub fn f() {}\n",
                );
            },
        ),
        p("unsafe-impl", Substrate, Rule::Unsafe, &[], |fx| {
            append(
                fx,
                "main",
                "fchem-elements",
                "src/lib.rs",
                "pub struct S;\nunsafe impl Send for S {}\n",
            );
        }),
        p("unsafe-extern", Substrate, Rule::Unsafe, &[], |fx| {
            append(
                fx,
                "main",
                "fchem-elements",
                "src/lib.rs",
                "unsafe extern \"C\" {\n    fn abs(x: i32) -> i32;\n}\n",
            );
        }),
        p(
            "unpinned-git-branch",
            Substrate,
            Rule::SharedTree,
            &[],
            |fx| {
                let src = format!(
                    "git+https://github.com/Dicklesworthstone/frankensim?branch=main#{FRANKENSIM_REV}"
                );
                fx.ws("main").b.set_source("fs-casebook", Some(&src), None);
            },
        ),
        p(
            "registry-missing",
            Identity,
            Rule::IdentityRegistry,
            &[Rule::IdentityMissingRow],
            |fx| fx.registry = None,
        ),
    ];
    // MCP on an unapproved version (BD-019.05's example) through the CLI as well.
    v.push(Plant {
        all: true,
        ..p(
            "mcp-unapproved-version",
            Identity,
            Rule::IdentityId,
            &[],
            |fx| {
                let b = &mut fx.ws("mcp").b;
                b.remove("asupersync");
                let to = b.ext("asupersync", "0.6.3", Some(CRATES_IO), None);
                let from = b.id_of("fchem-mcp");
                b.dep(&from, &to, &[]);
            },
        )
    });
    v
}

fn base(root: &str, all: bool) -> Fx {
    if all {
        Fx::all(root)
    } else {
        Fx::main_only(root)
    }
}

fn findings_of(check: Check, fx: &Fx) -> Vec<xtask::check_substrate::Finding> {
    match check {
        Check::Substrate => evaluate(&fx.input()).findings,
        Check::Identity => ident::evaluate(&fx.input()).findings,
    }
}

#[test]
fn honest_fixtures_pass_both_checks() {
    let started = Instant::now();
    let mut lines = Vec::new();
    for (name, fx) in [
        ("main-only", Fx::main_only(ROOT)),
        ("all-workspaces", Fx::all(ROOT)),
    ] {
        let v = evaluate(&fx.input());
        assert!(
            v.is_ok(),
            "{name}: honest fixture fails check-substrate: {:?}",
            hits(&v.findings)
        );
        // The real repository's tokio shape (wasm-only and dev edges) is reported, never passed silently.
        assert!(
            v.notes.iter().any(|n| n
                .contains("`tokio` is in the resolved graph but outside every production closure")),
            "{:?}",
            v.notes
        );
        let iv = ident::evaluate(&fx.input());
        assert!(
            iv.is_ok(),
            "{name}: honest fixture fails check-runtime-identity: {:?}",
            hits(&iv.findings)
        );
        lines.push(arm_line(
            "BD-019.06",
            &format!("g-sub-04/{name}/honest"),
            &fx.digests(),
            true,
            &[],
            started,
        ));
    }
    // Honest controls of single rules: a recorded §44.5 deny exception, a `.deps/` path, `fs-exec` in the worker.
    let mut deny = Fx::main_only(ROOT);
    deny.ws("main").set(
        "fchem-elements",
        "src/lib.rs",
        "#![deny(unsafe_code)]\npub fn mass() -> f64 {\n    1.008\n}\n",
    );
    deny.ws("main").contracts.insert(
        "fchem-elements".to_owned(),
        "# c\n\n## Unsafe boundary\n\n`#![deny(unsafe_code)]`: `pin_project!` from the pinned dependency expands to \
         `allow(unsafe_code)` (§44.5).\n"
            .to_owned(),
    );
    let mut deps = Fx::main_only(ROOT);
    edge(
        &mut deps,
        "main",
        "fchem-elements",
        ("fs-qd", "0.0.1", None),
        &[],
    );
    deps.ws("main").b.set_source(
        "fs-qd",
        None,
        Some(&format!("{ROOT}/.deps/frankensim/crates/fs-qd")),
    );
    for (name, fx) in [("deny-with-recorded-exception", deny), ("deps-path", deps)] {
        let v = evaluate(&fx.input());
        assert!(v.is_ok(), "{name}: {:?}", hits(&v.findings));
        lines.push(arm_line(
            "BD-019.06",
            &format!("g-sub-04/{name}/honest"),
            &fx.digests(),
            true,
            &[],
            started,
        ));
    }
    write_log("g_sub_04_honest.jsonl", &lines);
}

#[test]
fn every_plant_fails_with_its_rule_named() {
    let started = Instant::now();
    let mut lines = Vec::new();
    let ps = plants();
    assert!(
        ps.len() >= 11,
        "the eleven arms of BD-019.06 plus the refusal paths"
    );
    for pl in &ps {
        let mut fx = base(ROOT, pl.all);
        (pl.mutate)(&mut fx);
        let f = findings_of(pl.check, &fx);
        let rs = rules(&f);
        assert!(
            rs.contains(&pl.named),
            "{}: plant not detected (want {}): {:?}",
            pl.arm,
            pl.named.name(),
            hits(&f)
        );
        assert!(
            rs.iter().all(|r| *r == pl.named || pl.also.contains(r)),
            "{}: unexpected rules: {:?}",
            pl.arm,
            hits(&f)
        );
        lines.push(arm_line(
            "BD-019.06",
            &format!("g-sub-04/{}/planted", pl.arm),
            &fx.digests(),
            false,
            &f,
            started,
        ));
    }
    write_log("g_sub_04_planted.jsonl", &lines);
}

#[test]
fn every_forbidden_package_is_found_transitively_and_fs_exec_only_in_main() {
    let started = Instant::now();
    let mut lines = Vec::new();
    let stack = xtask::check_substrate::packages::StackLock::parse(STACK_LOCK).expect("stack lock");
    for fb in &stack.forbidden {
        let src = if fb.name.starts_with("fs-") {
            frankensim_git()
        } else {
            CRATES_IO.to_owned()
        };
        for ws in ["main", "worker"] {
            let mut fx = Fx::all(ROOT);
            fx.only(&[ws]);
            let via = if ws == "main" { "fs-ivl" } else { "fs-exec" };
            if fb.name == "fs-exec" && ws == "worker" {
                // The honest worker already holds fs-exec directly.
            } else {
                let b = &mut fx.ws(ws).b;
                let to = b.ext(&fb.name, "9.9.9", Some(&src), None);
                let from = b.id_of(via);
                b.dep(&from, &to, &[]);
            }
            let v = evaluate(&fx.input());
            let want = fb.applies(ws);
            let found = v.of(Rule::Forbidden);
            assert_eq!(
                !found.is_empty(),
                want,
                "{} in {ws}: {:?}",
                fb.name,
                hits(&v.findings)
            );
            assert_eq!(
                v.is_ok(),
                !want,
                "{} in {ws}: {:?}",
                fb.name,
                hits(&v.findings)
            );
            if want {
                assert!(
                    found[0].detail.contains(&format!("-> {} 9.9.9", fb.name)),
                    "{}",
                    found[0]
                );
            }
            lines.push(arm_line(
                "BD-019.03",
                &format!(
                    "g-sub-04/forbidden-{}-{ws}/{}",
                    fb.name,
                    if want { "planted" } else { "honest" }
                ),
                &fx.digests(),
                v.is_ok(),
                &v.findings,
                started,
            ));
        }
    }
    write_log("g_sub_04_forbidden.jsonl", &lines);
}

#[test]
fn every_plant_and_the_honest_fixture_through_the_cli() {
    let started = Instant::now();
    let mut lines = Vec::new();
    let run = |root: &str, fx: &Fx, check: Check| -> (i32, String, String, String) {
        let cmd = match check {
            Check::Substrate => "check-substrate",
            Check::Identity => "check-runtime-identity",
        };
        let log = format!("{root}/{cmd}.jsonl");
        let mut args = vec![cmd.to_owned()];
        args.extend(fx.write());
        args.extend(["--log".to_owned(), log.clone()]);
        let (code, out, err) = cli(&args);
        assert_log_valid(std::path::Path::new(&log), cmd);
        (code, out, err, std::fs::read_to_string(&log).expect("log"))
    };
    let root = scratch("g04-honest");
    let honest = Fx::all(&root);
    for check in [Check::Substrate, Check::Identity] {
        let (code, out, err, log) = run(&root, &honest, check);
        assert_eq!(code, 0, "honest fixture\n{out}\n{err}");
        assert!(!log.contains("\"outcome\":\"FAIL\""), "{log}");
    }
    lines.push(arm_line(
        "BD-019.06",
        "g-sub-04/cli-all-workspaces/honest",
        &honest.digests(),
        true,
        &[],
        started,
    ));
    for (i, pl) in plants().iter().enumerate() {
        let root = scratch(&format!("g04-{i}-{}", pl.arm));
        let mut fx = base(&root, pl.all);
        (pl.mutate)(&mut fx);
        let (code, out, err, log) = run(&root, &fx, pl.check);
        assert_eq!(
            code, 1,
            "{}: plant not detected through the CLI\n{out}\n{err}",
            pl.arm
        );
        assert!(
            err.contains(&format!("[{}]", pl.named.name())),
            "{}: rule not named\n{err}",
            pl.arm
        );
        assert!(
            log.contains("\"outcome\":\"FAIL\"") && log.contains(pl.named.name()),
            "{}: {log}",
            pl.arm
        );
        lines.push(arm_line(
            "BD-019.06",
            &format!("g-sub-04/cli-{}/planted", pl.arm),
            &fx.digests(),
            false,
            &[],
            started,
        ));
    }
    // Unreadable metadata is refused under the workspace's name.
    let root = scratch("g04-unreadable-metadata");
    let fx = Fx::main_only(&root);
    let mut args = vec!["check-substrate".to_owned()];
    args.extend(fx.write());
    std::fs::write(
        format!("{root}/target/fixture-main.json"),
        "{\"packages\":[]}",
    )
    .expect("overwrite fixture metadata");
    let (code, _, err) = cli(&args);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("[input/unreadable] main"), "{err}");
    let (code, _, err) = cli(&["check-runtime-identity".to_owned()]
        .into_iter()
        .chain(args[1..].iter().cloned())
        .collect::<Vec<_>>());
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("[input/unreadable] main"), "{err}");
    write_log("g_sub_04_cli.jsonl", &lines);
}

#[test]
fn cargo_tree_parity_disagreement_and_failure_are_findings() {
    use xtask::check_substrate::packages::tree_parity_with;
    let fx = Fx::main_only(ROOT);
    let input = fx.input();
    let ws = &input.workspaces[0];
    // tokio is in the honest graph but reached on no production platform: an empty `cargo tree -i` agrees.
    let agree = |_: &str, _: &str| -> Result<String, String> { Ok(String::new()) };
    assert!(tree_parity_with(ws, &input.stack_lock, &agree).is_empty());
    let reached = |spec: &str, _: &str| -> Result<String, String> {
        Ok(format!(
            "{} v{}\nasupersync v0.7.0\n",
            spec.split('@').next().unwrap_or(""),
            spec.split('@').nth(1).unwrap_or("")
        ))
    };
    let f = tree_parity_with(ws, &input.stack_lock, &reached);
    assert_eq!(
        f.len(),
        3,
        "one disagreement per production platform: {:?}",
        hits(&f)
    );
    assert!(f.iter().all(|x| {
        x.rule == Rule::TreeParity
            && x.detail
                .contains("says reached but the metadata walk says not reached")
    }));
    let broken =
        |_: &str, _: &str| -> Result<String, String> { Err("cargo tree exited 101".to_owned()) };
    let f = tree_parity_with(ws, &input.stack_lock, &broken);
    assert_eq!(
        rules(&f),
        vec![Rule::TreeParity],
        "a cross-check that cannot run cannot pass"
    );
    // The walk side: the tokio edge planted, a tool that says "not reached" disagrees.
    let mut planted = Fx::main_only(ROOT);
    let b = &mut planted.ws("main").b;
    let (a, t) = (b.id_of("asupersync"), b.id_of("tokio"));
    b.retarget(&a, &t, &[(None, None)]);
    let pi = planted.input();
    let f = tree_parity_with(&pi.workspaces[0], &pi.stack_lock, &agree);
    assert_eq!(f.len(), 3, "{:?}", hits(&f));
    assert!(tree_parity_with(&pi.workspaces[0], &pi.stack_lock, &reached).is_empty());
}

#[test]
fn usage_errors_and_help() {
    let (code, out, _) = cli(&["check-substrate", "--help"]);
    assert_eq!(code, 0);
    assert!(
        out.starts_with("Usage: cargo xtask check-substrate"),
        "{out}"
    );
    let (code, out, _) = cli(&["check-runtime-identity", "-h"]);
    assert_eq!(code, 0);
    assert!(
        out.starts_with("Usage: cargo xtask check-runtime-identity"),
        "{out}"
    );
    let (code, _, err) = cli(&["check-substrate", "--metadata", "elsewhere=/x.json"]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("unknown workspace `elsewhere`"), "{err}");
    let (code, _, err) = cli(&["check-runtime-identity", "--bogus"]);
    assert_eq!(code, 2, "{err}");
    let (_, out, _) = cli(&["help"]);
    assert!(
        out.contains("check-substrate") && out.contains("check-runtime-identity"),
        "{out}"
    );
}

mod null_support;

#[test]
fn fw60_null_g_sub_04() {
    use xtask::check_substrate::meta::SubMeta;

    let fx = Fx::all(ROOT);
    let b = &fx.wss.iter().find(|w| w.name == "main").expect("fixture").b;
    let original = b.json();
    let mut other = b.clone();
    other.pkgs.reverse();
    other.members.reverse();
    let reordered = other.json();
    let mut input = fx.input();
    null_support::check(
        "G-SUB-04",
        include_bytes!("g_sub_04.rs"),
        &original,
        |i| null_support::json(if i % 2 == 0 { &original } else { &reordered }, i),
        |text| {
            let Ok(meta) = SubMeta::parse(text) else {
                return false;
            };
            let ws = input
                .workspaces
                .iter_mut()
                .find(|w| w.name == "main")
                .expect("fixture");
            ws.meta = meta;
            // Reverse the file traversal too. Paths, contents and workspace membership stay fixed.
            for krate in &mut ws.crates {
                krate.input.files.reverse();
            }
            evaluate(&input).is_ok() && ident::evaluate(&input).is_ok()
        },
    );
}
