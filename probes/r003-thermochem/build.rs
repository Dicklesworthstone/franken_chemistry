use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=FCHEM_GIT_REV");
    for path in [
        "src",
        "examples",
        "tests",
        "build.rs",
        "../../docs/delivery/FW-51/fchem_envelope_v1.schema.json",
        "../../plan/rendered/sec29_6_refusal_catalogue.md",
        "../../.git/HEAD",
        "../../.git/refs/heads/main",
        "../../.git/packed-refs",
        "../../.git/logs/HEAD",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    let revision = std::env::var("FCHEM_GIT_REV").ok().or_else(|| {
        let rev = Command::new("git")
            .args(["rev-parse", "--verify", "HEAD"])
            .output()
            .ok()?;
        if !rev.status.success() {
            return None;
        }
        let mut rev = String::from_utf8(rev.stdout).ok()?.trim().to_owned();
        let status = Command::new("git")
            .args([
                "status",
                "--porcelain",
                "--untracked-files=normal",
                "--",
                "src",
                "examples",
                "tests",
                "Cargo.toml",
                "Cargo.lock",
                "build.rs",
                ".cargo/config.toml",
                "../../docs/delivery/FW-51/fchem_envelope_v1.schema.json",
                "../../plan/rendered/sec29_6_refusal_catalogue.md",
            ])
            .output()
            .ok()?;
        if !status.status.success() {
            return None;
        }
        if !status.stdout.is_empty() {
            rev.push_str("-dirty");
        }
        Some(rev)
    });
    let revision = revision.unwrap_or_else(|| "unavailable".into());
    if revision != "unavailable" {
        let base = revision.strip_suffix("-dirty").unwrap_or(&revision);
        assert!(
            base.len() == 40
                && base
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
            "FCHEM_GIT_REV must be a full lowercase commit SHA, optionally followed by -dirty"
        );
    }
    println!("cargo:rustc-env=FCHEM_BUILD_GIT_REV={revision}");
}
