//! BD-026 (G-SUB-10, G-SUB-11): `xtask check-licenses` planted and honest arms.

use std::collections::BTreeMap;
use std::path::PathBuf;

use xtask::check_corpus_licenses::b3s;
use xtask::check_licenses::eval::{Rule, evaluate};
use xtask::check_licenses::{
    BOUNDARY_TOML, LICENCES_TOML, LicensesInput, Opts, PkgLicenseMeta, SourceFile, load_live,
    parse_licence_registry,
};
use xtask::journey::b3::hash;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn rider_digest() -> String {
    let bytes = std::fs::read(root().join("LICENSE")).expect("LICENSE readable");
    b3s(&hash(&bytes))
}

fn mk_pkg(
    id: &str,
    name: &str,
    source: Option<&str>,
    license: Option<&str>,
    license_file: Option<&str>,
    manifest_path: &str,
) -> PkgLicenseMeta {
    PkgLicenseMeta {
        id: id.to_owned(),
        name: name.to_owned(),
        version: "0.1.0".to_owned(),
        source: source.map(str::to_owned),
        license: license.map(str::to_owned),
        license_file: license_file.map(str::to_owned),
        manifest_path: manifest_path.to_owned(),
    }
}

#[test]
fn g_sub_10_honest_closure_fd19_rider_and_live_repo_pass() {
    let lic_toml = std::fs::read_to_string(root().join(LICENCES_TOML)).unwrap();
    let tb_toml = std::fs::read_to_string(root().join(BOUNDARY_TOML)).unwrap();
    let rider = rider_digest();

    // Synthetic honest graph including OR/AND SPDX, LicenseRef-MIT-OpenAI-Anthropic-Rider,
    // license: null + LICENSE hash (FrankenSim), pinned FD-19 frankenscipy override,
    // and allowed tools / tests/oracles exemption.
    let mut pkgs = BTreeMap::new();
    pkgs.insert(
        "m1".into(),
        mk_pkg(
            "m1",
            "fchem-process",
            None,
            None,
            Some("../../LICENSE"),
            "/repo/crates/fchem-process/Cargo.toml",
        ),
    );
    pkgs.insert(
        "spdx-mix".into(),
        mk_pkg(
            "spdx-mix",
            "icu_normalizer",
            Some("registry+https://github.com/rust-lang/crates.io-index"),
            Some("(MIT OR Apache-2.0) AND Unicode-3.0"),
            None,
            "/cargo/icu/Cargo.toml",
        ),
    );
    pkgs.insert(
        "or-alt".into(),
        mk_pkg(
            "or-alt",
            "r-efi",
            Some("registry+https://github.com/rust-lang/crates.io-index"),
            Some("MIT OR Apache-2.0 OR LGPL-2.1-or-later"),
            None,
            "/cargo/refi/Cargo.toml",
        ),
    );
    pkgs.insert(
        "asu".into(),
        mk_pkg(
            "asu",
            "asupersync",
            Some("git+https://github.com/Dicklesworthstone/asupersync?rev=9c64d5d#9c64d5d"),
            Some("LicenseRef-MIT-OpenAI-Anthropic-Rider"),
            None,
            "/cargo/asu/Cargo.toml",
        ),
    );
    pkgs.insert(
        "fs-qty".into(),
        mk_pkg(
            "fs-qty",
            "fs-qty",
            Some("git+https://github.com/Dicklesworthstone/frankensim?rev=dca8bbb#dca8bbb"),
            None,
            Some("../../LICENSE"),
            "/cargo/fsim/crates/fs-qty/Cargo.toml",
        ),
    );
    pkgs.insert(
        "fsci".into(),
        mk_pkg(
            "fsci",
            "fsci-integrate",
            Some("git+https://github.com/Dicklesworthstone/frankenscipy?rev=f16c708#f16c708"),
            Some("MIT"),
            None,
            "/cargo/fsci/crates/fsci-integrate/Cargo.toml",
        ),
    );
    let mut edges = BTreeMap::new();
    edges.insert(
        "m1".into(),
        vec![
            "spdx-mix".into(),
            "or-alt".into(),
            "asu".into(),
            "fs-qty".into(),
            "fsci".into(),
        ],
    );
    let mut file_hashes = BTreeMap::new();
    file_hashes.insert("/repo/LICENSE".into(), rider.clone());
    file_hashes.insert("/cargo/fsim/LICENSE".into(), rider.clone());
    file_hashes.insert("/cargo/fsci/LICENSE".into(), rider);

    let sources = vec![
        SourceFile {
            rel_path: "xtask/src/good.rs".into(),
            text: "fn f() { let _ = Command::new(\"cargo\"); let _ = Command::new(\"git\"); }"
                .into(),
        },
        SourceFile {
            rel_path: "crates/fchem-vv/tests/oracles/ok.rs".into(),
            text: "extern \"C\" { fn ok(); } fn o() { let _ = Command::new(\"obabel\"); }".into(),
        },
    ];

    let v = evaluate(&LicensesInput {
        licences_toml: Ok(lic_toml),
        boundary_toml: Ok(tb_toml),
        workspace_members: vec!["m1".into()],
        packages: pkgs,
        edges,
        file_hashes,
        sources,
    });
    assert!(v.is_ok(), "honest synthetic failed: {:?}", v.findings);

    // Live workspace tree check (runs offline with committed registries and live `cargo metadata --locked`).
    let live_input = load_live(&Opts {
        repo_root: root(),
        licences: None,
        boundary: None,
        metadata: None,
        no_source_scan: false,
        log: None,
        json: false,
    })
    .expect("load_live");
    let live_v = evaluate(&live_input);
    assert!(
        live_v.is_ok(),
        "live repo check-licenses failed: {:?}",
        live_v.findings
    );
}

#[test]
fn g_sub_10_planted_gpl_dev_dep_null_file_override_and_clean_room_fail() {
    let lic_toml = std::fs::read_to_string(root().join(LICENCES_TOML)).unwrap();
    let tb_toml = std::fs::read_to_string(root().join(BOUNDARY_TOML)).unwrap();
    let bad_lic_toml = lic_toml.replace(
        "title = \"MIT License (with OpenAI/Anthropic Rider)\"",
        "title = \"MIT\"",
    );

    // Confirm a frankenscipy override pointing to plain MIT fails.
    let mut fsci_pkgs = BTreeMap::new();
    fsci_pkgs.insert(
        "m1".into(),
        mk_pkg(
            "m1",
            "fsci-integrate",
            Some("git+https://github.com/Dicklesworthstone/frankenscipy?rev=f16c708#f16c708"),
            Some("MIT"),
            None,
            "/cargo/fsci/crates/fsci-integrate/Cargo.toml",
        ),
    );
    let mut hashes = BTreeMap::new();
    hashes.insert("/cargo/fsci/LICENSE".into(), rider_digest());
    let override_v = evaluate(&LicensesInput {
        licences_toml: Ok(bad_lic_toml),
        boundary_toml: Ok(tb_toml.clone()),
        workspace_members: vec!["m1".into()],
        packages: fsci_pkgs,
        edges: BTreeMap::new(),
        file_hashes: hashes,
        sources: Vec::new(),
    });
    assert!(
        override_v
            .findings
            .iter()
            .any(|f| f.rule == Rule::OverrideMismatch),
        "{:?}",
        override_v.findings
    );

    // Planted GPL dev-dep, null without license_file, unmapped LicenseRef, edited LICENSE hash, FFI & undeclared tools.
    let mut pkgs = BTreeMap::new();
    pkgs.insert(
        "m1".into(),
        mk_pkg(
            "m1",
            "fchem-vv",
            None,
            Some("MIT"),
            None,
            "/repo/crates/fchem-vv/Cargo.toml",
        ),
    );
    pkgs.insert(
        "gpl".into(),
        mk_pkg(
            "gpl",
            "bad-gpl",
            Some("registry+https://github.com/rust-lang/crates.io-index"),
            Some("GPL-3.0-only"),
            None,
            "/cargo/bad-gpl/Cargo.toml",
        ),
    );
    pkgs.insert(
        "nul".into(),
        mk_pkg(
            "nul",
            "bad-null",
            Some("registry+https://github.com/rust-lang/crates.io-index"),
            None,
            None,
            "/cargo/bad-null/Cargo.toml",
        ),
    );
    pkgs.insert(
        "uref".into(),
        mk_pkg(
            "uref",
            "bad-ref",
            Some("registry+https://github.com/rust-lang/crates.io-index"),
            Some("LicenseRef-Unknown"),
            None,
            "/cargo/bad-ref/Cargo.toml",
        ),
    );
    pkgs.insert(
        "edit".into(),
        mk_pkg(
            "edit",
            "bad-edited",
            Some("git+https://github.com/Dicklesworthstone/frankensim?rev=dca8bbb#dca8bbb"),
            None,
            Some("../LICENSE"),
            "/cargo/bad-edited/Cargo.toml",
        ),
    );
    let mut edges = BTreeMap::new();
    edges.insert(
        "m1".into(),
        vec!["gpl".into(), "nul".into(), "uref".into(), "edit".into()],
    );
    let mut bad_hashes = BTreeMap::new();
    bad_hashes.insert("/cargo/LICENSE".into(), "b3:00000000".into());

    let sources = vec![
        SourceFile {
            rel_path: "crates/fchem-molgraph/src/bad.rs".into(),
            text: "extern \"C\" { fn bad(); }\nfn esc() { let _ = \"ok\\\\\"; }\nfn f() { let _ = Command::new(\n    \"obabel\"\n); let _ = Command::new(\"perl\"); let _ = Command::new(r#\"rdkit-cli\"#); }\n#[ link(name = \"foo\") ] extern \"C-unwind\" { fn g(); }\nextern\"C\" fn tight() {}\nextern { fn bare_c_block(); }\nextern \"system-unwind\" fn sys() {}".into(),
        },
        SourceFile {
            rel_path: "crates/fchem-molgraph/src/clean_literals.rs".into(),
            text: "extern crate core;\nextern \"Rust\" fn rust_abi() {}\nfn ok() {\n    let quote = '\"';\n    let raw_multi = r#\"\nextern \"C\" { fn inside_raw_string(); }\nCommand::new(\"obabel\")\n\"#;\n    let c_raw = cr#\"extern \"C\" { fn c_str(); } Command::new(\"python3\")\"#;\n    let ident_prefix = FooCommand::new(\"python3\");\n    // Command::new(\"obabel\") after a '\"' char literal!\n    let _µ = (quote, raw_multi, c_raw, ident_prefix);\n}\n".into(),
        },
    ];

    // Confirm `(MIT OR )` syntax error in OR expression is never masked when LHS is allowed.
    let mut bad_syn_pkgs = BTreeMap::new();
    bad_syn_pkgs.insert(
        "m1".into(),
        mk_pkg(
            "m1",
            "bad-syn",
            Some("registry+https://github.com/rust-lang/crates.io-index"),
            Some("MIT OR )"),
            None,
            "/cargo/bad-syn/Cargo.toml",
        ),
    );
    let syn_v = evaluate(&LicensesInput {
        licences_toml: Ok(lic_toml.clone()),
        boundary_toml: Ok(tb_toml.clone()),
        workspace_members: vec!["m1".into()],
        packages: bad_syn_pkgs,
        edges: BTreeMap::new(),
        file_hashes: BTreeMap::new(),
        sources: Vec::new(),
    });
    assert!(
        syn_v
            .findings
            .iter()
            .any(|f| f.rule == Rule::DisallowedSpdx),
        "malformed `(MIT OR )` must fail: {:?}",
        syn_v.findings
    );

    let v = evaluate(&LicensesInput {
        licences_toml: Ok(lic_toml),
        boundary_toml: Ok(tb_toml),
        workspace_members: vec!["m1".into()],
        packages: pkgs,
        edges,
        file_hashes: bad_hashes,
        sources,
    });
    for r in [
        Rule::DisallowedSpdx,
        Rule::MissingLicenseFile,
        Rule::UnmappedLicenseRef,
        Rule::EditedLicenseFile,
        Rule::FfiOutsideOracle,
        Rule::ForbiddenOracleTool,
        Rule::UndeclaredExternalTool,
    ] {
        assert!(
            v.findings.iter().any(|f| f.rule == r),
            "missing planted rule {r:?} in {:?}",
            v.findings
        );
    }
    let ffi_lines: Vec<&str> = v
        .findings
        .iter()
        .filter(|f| f.rule == Rule::FfiOutsideOracle)
        .map(|f| f.subject.as_str())
        .collect();
    assert_eq!(
        ffi_lines,
        vec![
            "crates/fchem-molgraph/src/bad.rs:1",
            "crates/fchem-molgraph/src/bad.rs:6",
            "crates/fchem-molgraph/src/bad.rs:7",
            "crates/fchem-molgraph/src/bad.rs:8",
            "crates/fchem-molgraph/src/bad.rs:9",
        ],
        "every FFI syntax form (extern \"C\", #[ link(...) ] extern \"C-unwind\", extern\"C\", bare extern {{}}, extern \"system-unwind\") must be caught: {:?}",
        v.findings
    );
    assert!(
        v.findings
            .iter()
            .any(|f| { f.rule == Rule::UndeclaredExternalTool && f.detail.contains("rdkit-cli") }),
        "raw-string Command::new(r#\"rdkit-cli\"#) must be detected: {:?}",
        v.findings
    );
    assert!(
        v.findings
            .iter()
            .any(|f| { f.rule == Rule::UndeclaredExternalTool && f.detail.contains("`perl`") }),
        "plain-string Command::new(\"perl\") must be detected: {:?}",
        v.findings
    );
    assert!(
        !v.findings.iter().any(|f| f
            .subject
            .starts_with("crates/fchem-molgraph/src/clean_literals.rs")),
        "char literal '\"', multiline raw strings, and ident prefixes must not false-positive: {:?}",
        v.findings
    );
    let _ = parse_licence_registry;
}

#[test]
fn g_sub_10_spdx_and_precedence_and_raw_abi_ffi() {
    let lic_toml = std::fs::read_to_string(root().join(LICENCES_TOML)).unwrap();
    let tb_toml = std::fs::read_to_string(root().join(BOUNDARY_TOML)).unwrap();

    // Valid dual-licensed SPDX expressions where a disallowed LHS inside an AND arm
    // must still consume the full AND arm so a valid OR alternative succeeds.
    for expr in [
        "(GPL-3.0-only AND MIT) OR Apache-2.0",
        "GPL-3.0-only AND Apache-2.0 OR MIT",
        "MIT OR (GPL-3.0-only) AND GPL-2.0-only",
    ] {
        let mut pkgs = BTreeMap::new();
        pkgs.insert(
            "m1".into(),
            mk_pkg(
                "m1",
                "dual-ok",
                Some("registry+https://github.com/rust-lang/crates.io-index"),
                Some(expr),
                None,
                "/cargo/dual-ok/Cargo.toml",
            ),
        );
        let v = evaluate(&LicensesInput {
            licences_toml: Ok(lic_toml.clone()),
            boundary_toml: Ok(tb_toml.clone()),
            workspace_members: vec!["m1".into()],
            packages: pkgs,
            edges: BTreeMap::new(),
            file_hashes: BTreeMap::new(),
            sources: Vec::new(),
        });
        assert!(
            v.is_ok(),
            "valid SPDX expression `{expr}` must pass: {:?}",
            v.findings
        );
    }

    // Malformed AND right-hand side inside OR must still fail closed with syntax error,
    // and disallowed AND without a valid OR alternative must still refuse.
    for expr in ["MIT OR (GPL-3.0-only AND )", "GPL-3.0-only AND MIT"] {
        let mut pkgs = BTreeMap::new();
        pkgs.insert(
            "m1".into(),
            mk_pkg(
                "m1",
                "bad-spdx",
                Some("registry+https://github.com/rust-lang/crates.io-index"),
                Some(expr),
                None,
                "/cargo/bad-spdx/Cargo.toml",
            ),
        );
        let v = evaluate(&LicensesInput {
            licences_toml: Ok(lic_toml.clone()),
            boundary_toml: Ok(tb_toml.clone()),
            workspace_members: vec!["m1".into()],
            packages: pkgs,
            edges: BTreeMap::new(),
            file_hashes: BTreeMap::new(),
            sources: Vec::new(),
        });
        assert!(
            v.findings.iter().any(|f| f.rule == Rule::DisallowedSpdx),
            "invalid/disallowed SPDX expression `{expr}` must fail: {:?}",
            v.findings
        );
    }

    // Raw ABI strings (`extern r"C"`, `extern r#"C-unwind"#`) must be caught as FFI outside oracles,
    // while `extern r"Rust"` stays allowed.
    let v = evaluate(&LicensesInput {
        licences_toml: Ok(lic_toml),
        boundary_toml: Ok(tb_toml),
        workspace_members: Vec::new(),
        packages: BTreeMap::new(),
        edges: BTreeMap::new(),
        file_hashes: BTreeMap::new(),
        sources: vec![SourceFile {
            rel_path: "crates/fchem-molgraph/src/raw_ffi.rs".into(),
            text: "extern r\"C\" fn a() {}\nextern r#\"C-unwind\"# { fn b(); }\nextern r\"Rust\" fn ok_rust() {}\n".into(),
        }],
    });
    let ffi_lines: Vec<&str> = v
        .findings
        .iter()
        .filter(|f| f.rule == Rule::FfiOutsideOracle)
        .map(|f| f.subject.as_str())
        .collect();
    assert_eq!(
        ffi_lines,
        vec![
            "crates/fchem-molgraph/src/raw_ffi.rs:1",
            "crates/fchem-molgraph/src/raw_ffi.rs:2",
        ],
        "raw-string FFI ABIs must be caught and extern r\"Rust\" allowed: {:?}",
        v.findings
    );
}
