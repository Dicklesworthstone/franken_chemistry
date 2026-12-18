//! FW-58.04. Fingerprint the actual sources, including uncommitted changes. A browser or a
//! consumer of a compiled library need not have a checkout at run time.
#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use std::{env, fs, io, process::Command};

fn sources(dir: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            sources(&entry.path(), files)?;
        } else if entry.path().extension().is_some_and(|ext| ext == "rs") {
            files.push(entry.path());
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    for name in ["admit", "elements", "formula", "formulation", "xcheck"] {
        let root = PathBuf::from(format!("../fchem-{name}"));
        let src = root.join("src");
        println!("cargo::rerun-if-changed={}", src.display());
        let mut files = Vec::new();
        sources(&src, &mut files)?;
        if name == "admit" {
            files.push(root.join("build.rs"));
        }
        // Sorted, crate-relative paths and fixed-width file hashes. Crate name and
        // tables are separate so a renamed copy of the same tree is still detected.
        files.sort();
        let mut tree = Vec::new();
        for file in files {
            let relative = file.strip_prefix(&root).unwrap().to_str().unwrap();
            tree.extend(relative.replace('\\', "/").as_bytes());
            tree.push(0);
            tree.extend(fs_blake3::hash_bytes(&fs::read(file)?).as_bytes());
        }
        println!(
            "cargo::rustc-env=CODE_{name}=b3:{}",
            fs_blake3::hash_bytes(&tree).to_hex()
        );
    }
    for (key, path) in [
        ("WEIGHTS", "../fchem-elements/data/ciaaw-2024.tsv"),
        (
            "NUCLIDES",
            "../fchem-elements/data/nuclide-masses-ame2020.tsv",
        ),
        ("SECOND", "../fchem-xcheck/data/ciaaw-2024-second.tsv"),
        ("MU", "../fchem-xcheck/data/codata-2022-mu.tsv"),
    ] {
        println!("cargo::rerun-if-changed={path}");
        println!(
            "cargo::rustc-env=DATA_{key}=b3:{}",
            fs_blake3::hash_bytes(&fs::read(path)?).to_hex()
        );
    }
    let compiler = Command::new(env::var_os("RUSTC").unwrap())
        .arg("-V")
        .output()?;
    assert!(compiler.status.success(), "cannot identify the compiler");
    let version = String::from_utf8(compiler.stdout).expect("rustc version");
    println!(
        "cargo::rustc-env=CHECK_TOOLCHAIN={} {}",
        version.trim(),
        env::var("TARGET").unwrap()
    );
    Ok(())
}
