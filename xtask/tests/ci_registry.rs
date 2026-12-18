//! BD-027.02 and .05: the registered checks of `cargo xtask ci` (plan §47.5, §48.10 CGR-06).
//!
//! Every check that exists today is registered in the merge lane with its owning bead; every §47.5 check that does not
//! exist yet is registered MISSING with its owner (a named failure on every run, never a skip); the registry passes its
//! self-check; and every registered arm is a live `#[test]` (not `#[ignore]`d) in this repository. Planted: a registry
//! without a listed check, a name registered twice and a check with no honest arm each fail the self-check; an arm
//! that names no test, or an ignored one, fails the source scan.
//!
//! Green does NOT prove that the registered arms are every arm a check needs.

mod ci_support;

use ci_support::{repo_root, scratch};
use xtask::ci::lanes::Lane;
use xtask::ci::registry::{
    self, Arm, Dirs, EXPECTED, Entry, Kind, REGISTRY, check_arm_sources, self_check,
};

#[test]
fn the_registry_passes_its_self_check_and_every_arm_is_a_live_test() {
    assert_eq!(self_check(REGISTRY, EXPECTED), Vec::<String>::new());
    assert_eq!(
        check_arm_sources(&repo_root(), REGISTRY),
        Vec::<String>::new()
    );
}

#[test]
fn every_check_that_exists_today_is_registered_with_its_invocation() {
    let merge = registry::lane_entries(REGISTRY, Lane::Merge);
    let args = |name: &str| match merge.iter().find(|e| e.name == name).map(|e| e.kind) {
        Some(Kind::Xtask(a)) => a.to_vec(),
        other => panic!("`{name}` is not an xtask check in the merge lane: {other:?}"),
    };
    for name in [
        "check-schedule",
        "check-scope",
        "check-layers",
        "check-contracts",
        "check-chem-claims",
        "check-slots",
        "check-corpus-licenses",
        "check-non-deletion",
        "check-oracles",
        "check-det-lints",
        "check-cargo-env",
        "check-color",
        "check-substrate",
        "check-stack-lock",
        "check-runtime-identity",
        "check-ratchet",
        "check-licenses",
        "check-journey-coverage",
        "check-maturity",
        "check-closures",
    ] {
        assert_eq!(args(name), [name], "`{name}` runs as `xtask {name}`");
    }
    assert_eq!(
        args("check-tolerances"),
        ["check-tolerances", "--base", "HEAD"]
    );
    assert_eq!(
        args("journey-schema-lint"),
        ["journey", "--check-schema", "--lint"]
    );
    assert_eq!(args("loc"), ["loc", "--no-git-churn", "--merge-base"]);
    assert_eq!(
        args("plan-check"),
        ["plan", "check", "--rendered", "--require-scope"]
    );
    assert_eq!(args("plan-schedule"), ["plan", "schedule"]);
    // Every registered xtask subcommand is a dispatch arm of `xtask::run_cli` (a typo would fail every run, exit 2).
    let dispatcher = include_str!("../src/lib.rs");
    for e in REGISTRY {
        if let Kind::Xtask(a) = e.kind {
            assert!(
                dispatcher.contains(&format!("\"{}\" =>", a[0])),
                "{}: `{}` is not dispatched",
                e.name,
                a[0]
            );
        }
    }
}

#[test]
fn merge_runs_the_user_workflow_integration_targets() {
    use xtask::ci::run::cargo_test_args;

    let merge = registry::lane_entries(REGISTRY, Lane::Merge);
    let entry = |name: &str| *merge.iter().find(|e| e.name == name).unwrap();
    const CASES: &[(&str, &str, &[&str])] = &[
        ("formula-balance", "fchem-formula", &["formula_cli"]),
        (
            "weighed-recipe",
            "fchem-formulation",
            &["recipe_cli", "weighed_feed"],
        ),
        ("exposure-history", "fchem-specimen", &["exposure_history"]),
        (
            "alkane-census",
            "fchem-molgraph",
            &["alkane_census", "substituted_census"],
        ),
    ];
    for &(name, package, required) in CASES {
        let Kind::Battery {
            package: actual,
            tests,
        } = entry(name).kind
        else {
            panic!("{name} should run the integration tests");
        };
        let args = cargo_test_args(actual, &tests.iter().copied().collect());
        assert!(
            args.windows(2).any(|w| w[0] == "-p" && w[1] == package),
            "{args:?}"
        );
        for &target in required {
            assert!(
                args.windows(2).any(|w| w[0] == "--test" && w[1] == target),
                "{args:?}"
            );
        }
    }

    let journeys = entry("journeys");
    assert_eq!(journeys.kind, Kind::Journeys);
    for test in [
        "illustrative_quantities_and_withholding_survive_the_json_boundary",
        "coating_partial_and_revoked_receipts_do_not_publish_the_affected_quantities",
    ] {
        assert!(
            journeys
                .arms
                .iter()
                .any(|a| a.package == "xtask" && a.target == "journey_e2e" && a.test == test),
            "{test}"
        );
    }
}

#[test]
fn merge_runs_the_bridge_edge_tables_in_the_bridge_workspace() {
    use xtask::ci::run::bridge_test_args;

    let merge = registry::lane_entries(REGISTRY, Lane::Merge);
    let entry = *merge.iter().find(|e| e.name == "bridge-edges").unwrap();
    let Kind::Bridge {
        manifest,
        package,
        module,
    } = entry.kind
    else {
        panic!("bridge-edges should run the bridge's edge tables");
    };
    assert_eq!(
        (manifest, package, module),
        ("web/wasm/Cargo.toml", "fchem-web", "edges")
    );
    let args = bridge_test_args(manifest, module);
    assert!(
        args.windows(2)
            .any(|w| w[0] == "--manifest-path" && w[1] == "web/wasm/Cargo.toml"),
        "{args:?}"
    );
    assert!(
        args.windows(2)
            .any(|w| w[0] == "--lib" && w[1] == "edges::"),
        "{args:?}"
    );
    for test in [
        "composition_and_mass",
        "smiles_identity",
        "declared_sides",
        "shared_calibration",
    ] {
        let name = format!("edges::{test}");
        assert!(
            entry.arms.iter().any(|a| a.test == name && a.dirs.honest()),
            "{name}"
        );
    }

    // An arm outside the module, or in another package, cannot supply evidence.
    for (package, test) in [
        ("fchem-web", "composition_and_mass"),
        ("fchem-web", "more::composition_and_mass"),
        ("fchem-formula", "edges::composition_and_mass"),
    ] {
        let arms: &'static [Arm] = Box::leak(Box::new([Arm {
            package,
            target: "edges",
            test,
            dirs: Dirs::Planted,
        }]));
        let findings = self_check(&[Entry { arms, ..entry }], &[]);
        assert!(
            findings.iter().any(|f| f.contains("does not run")),
            "{package} {test}: {findings:?}"
        );
    }
}

#[test]
fn a_battery_cannot_claim_unscheduled_arms() {
    let mut entry = *REGISTRY
        .iter()
        .find(|e| e.name == "weighed-recipe")
        .unwrap();
    for kind in [
        Kind::Battery {
            package: "fchem-formulation",
            tests: &["recipe_cli"],
        },
        Kind::Battery {
            package: "fchem-formula",
            tests: &["recipe_cli", "weighed_feed"],
        },
    ] {
        entry.kind = kind;
        let findings = self_check(&[entry], &[]);
        assert!(
            findings
                .iter()
                .any(|f| f.contains("does not run fchem-formulation::weighed_feed")),
            "{findings:?}"
        );
    }
}

#[test]
fn checks_that_do_not_exist_yet_are_missing_with_their_owners() {
    let owner = |name: &str| match REGISTRY
        .iter()
        .find(|e| e.name == name)
        .map(|e| (e.lane, e.kind))
    {
        Some((lane, Kind::Missing { owner })) => (lane, owner),
        other => panic!("`{name}` is not MISSING: {other:?}"),
    };
    assert_eq!(
        owner("cancel-storm-and-worker-batteries"),
        (Lane::Nightly, "BD-183")
    );
    assert_eq!(owner("boundary-battery"), (Lane::Nightly, "BD-606"));
    assert_eq!(owner("durability-battery"), (Lane::Nightly, "BD-084"));

    // Weekly BD-605 checks are now live xtask commands with G-SUB-105 arms.
    let weekly = registry::lane_entries(REGISTRY, Lane::Weekly);
    let w_args = |name: &str| match weekly.iter().find(|e| e.name == name).map(|e| e.kind) {
        Some(Kind::Xtask(a)) => a.to_vec(),
        other => panic!("`{name}` is not a live weekly xtask check: {other:?}"),
    };
    assert_eq!(w_args("upstream-audit"), ["upstream-audit"]);
    assert_eq!(
        w_args("check-stack-lock-integrity"),
        ["check-stack-lock", "--integrity"]
    );
}

#[test]
fn a_planted_registry_fails_its_self_check() {
    // Test each omission independently, including the named missing checks.
    for (index, entry) in REGISTRY.iter().enumerate() {
        let mut without = REGISTRY.to_vec();
        without.remove(index);
        assert_eq!(
            self_check(&without, EXPECTED),
            [format!(
                "registry: `{}` is not registered in the {} lane (§47.5; BD-027.02)",
                entry.name, entry.lane
            )]
        );
        if !matches!(entry.kind, Kind::Missing { .. }) {
            let mut empty = REGISTRY.to_vec();
            empty[index].arms = &[];
            assert_eq!(
                self_check(&empty, EXPECTED),
                [
                    format!("registry: `{}` has no planted arm (CGR-06)", entry.name),
                    format!("registry: `{}` has no honest arm (CGR-06)", entry.name)
                ]
            );
        }
    }
    let mut twice = REGISTRY.to_vec();
    twice.push(REGISTRY[0]);
    assert!(
        self_check(&twice, EXPECTED)
            .iter()
            .any(|f| f.contains("registered twice"))
    );
    let planted_only: &'static [Arm] = &[Arm {
        package: "xtask",
        target: "ci_registry",
        test: "a_planted_registry_fails_its_self_check",
        dirs: Dirs::Planted,
    }];
    let mut no_honest = REGISTRY.to_vec();
    no_honest[0].arms = planted_only;
    let f = self_check(&no_honest, EXPECTED);
    assert_eq!(
        f,
        [format!(
            "registry: `{}` has no honest arm (CGR-06)",
            REGISTRY[0].name
        )]
    );
}

#[test]
fn an_arm_that_names_no_test_or_an_ignored_one_fails_the_source_scan() {
    let root = scratch("registry-arms");
    std::fs::create_dir_all(root.join("xtask/tests")).unwrap();
    std::fs::write(
        root.join("xtask/tests/arms.rs"),
        "#[test]\n#[ignore = \"slow\"]\nfn ignored_arm() {}\n\nfn helper_not_a_test() {}\n",
    )
    .unwrap();
    let arms: &'static [Arm] = &[
        Arm {
            package: "xtask",
            target: "arms",
            test: "ignored_arm",
            dirs: Dirs::Planted,
        },
        Arm {
            package: "xtask",
            target: "arms",
            test: "helper_not_a_test",
            dirs: Dirs::Honest,
        },
        Arm {
            package: "xtask",
            target: "absent",
            test: "x",
            dirs: Dirs::Both,
        },
    ];
    let mut entry = REGISTRY[0];
    entry.arms = arms;
    let f = check_arm_sources(&root, &[entry]);
    assert_eq!(f.len(), 3, "{f:?}");
    assert!(
        f[0].contains("is #[ignore]d")
            && f[1].contains("is not a #[test]")
            && f[2].contains("unreadable"),
        "{f:?}"
    );
}
