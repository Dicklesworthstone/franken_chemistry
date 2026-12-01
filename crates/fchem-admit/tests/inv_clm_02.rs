//! BD-050.04: INV-CLM-02, one `AdmissionVerifier`. Over every workspace member's non-test production source
//! (`src/`, minus `#[cfg(test)]` items and `#![cfg(test)]` files), exactly one `impl AdmissionVerifier` exists, in
//! `fchem-admit`, and only `fchem-admit` calls `AdmittedColor::from_receipt` or constructs a `ClaimAdmissionHandle`.
//! Names are resolved through `use … as …` aliases and `pub use` re-exports across the whole workspace, so a renamed
//! or re-exported trait is still counted (a bare grep would miss it).
//!
//! Green proves: the real workspace passes, and every planted fixture (a second impl directly, through a re-export,
//! through an alias, in a test-named crate compiled as production, an outside `from_receipt` call and an outside handle
//! literal) fails with the offending path and line. Green does NOT prove what a rustc-level resolved-path and type
//! check would (macros that emit an impl, glob re-exports of the trait under its own name are caught, but a
//! `macro_rules!` expansion is not); the bead's xtask placement is unmet because xtask is frozen at its LOC ceiling.
//! `check-color` (BD-023, G-VV-CGR-03, PD-54) does not exist, so its arm is logged `Unavailable`.

mod support;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Instant;
use support::*;

const BEAD: &str = "BD-050.04";
const ADMIT: &str = "crates/fchem-admit/";

/// `(path, source)` pairs, as the scan reads them.
type Sources = Vec<(String, String)>;

/// Blank comments and string/char literal contents (newlines kept), so braces and names inside them never count.
fn blank(src: &str) -> String {
    let b = src.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    let keep = |c: u8| if c == b'\n' { b'\n' } else { b' ' };
    while i < b.len() {
        let c = b[i];
        if c == b'/' && b.get(i + 1) == Some(&b'/') {
            while i < b.len() && b[i] != b'\n' {
                out.push(b' ');
                i += 1;
            }
        } else if c == b'/' && b.get(i + 1) == Some(&b'*') {
            let mut depth = 0;
            loop {
                if i >= b.len() {
                    break;
                }
                if b[i] == b'/' && b.get(i + 1) == Some(&b'*') {
                    depth += 1;
                    out.extend(b"  ");
                    i += 2;
                } else if b[i] == b'*' && b.get(i + 1) == Some(&b'/') {
                    depth -= 1;
                    out.extend(b"  ");
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    out.push(keep(b[i]));
                    i += 1;
                }
            }
        } else if c == b'r'
            && matches!(b.get(i + 1), Some(b'"' | b'#'))
            && (i == 0 || !b[i - 1].is_ascii_alphanumeric())
        {
            let mut j = i + 1;
            let mut hashes = 0;
            while b.get(j) == Some(&b'#') {
                hashes += 1;
                j += 1;
            }
            if b.get(j) != Some(&b'"') {
                out.push(c);
                i += 1;
                continue;
            }
            out.extend(std::iter::repeat_n(b' ', j - i + 1));
            i = j + 1;
            while i < b.len() {
                if b[i] == b'"'
                    && b[i + 1..]
                        .iter()
                        .take(hashes)
                        .filter(|h| **h == b'#')
                        .count()
                        == hashes
                {
                    out.extend(std::iter::repeat_n(b' ', hashes + 1));
                    i += hashes + 1;
                    break;
                }
                out.push(keep(b[i]));
                i += 1;
            }
        } else if c == b'"' {
            out.push(b' ');
            i += 1;
            while i < b.len() && b[i] != b'"' {
                if b[i] == b'\\' {
                    out.push(b' ');
                    i += 1;
                }
                if i < b.len() {
                    out.push(keep(b[i]));
                    i += 1;
                }
            }
            out.push(b' ');
            i += 1;
        } else if c == b'\'' && b.get(i + 2) == Some(&b'\'') {
            out.extend(b"   ");
            i += 3;
        } else if c == b'\'' && b.get(i + 1) == Some(&b'\\') {
            out.push(b' ');
            i += 1;
            while i < b.len() && b[i] != b'\'' {
                out.push(b' ');
                i += 1;
            }
            out.push(b' ');
            i += 1;
        } else {
            out.push(c);
            i += 1;
        }
    }
    out.truncate(src.len());
    String::from_utf8_lossy(&out).into_owned()
}

/// Drop `#[cfg(test)]` items (a `mod x;` declaration or a braced item), keeping line numbers; a `#![cfg(test)]` file is
/// test-only as a whole.
fn production(src: &str) -> String {
    let code = blank(src);
    if code.trim_start().starts_with("#![cfg(test)]") {
        return code
            .chars()
            .map(|c| if c == '\n' { '\n' } else { ' ' })
            .collect();
    }
    let mut code = code.into_bytes();
    let marker = b"#[cfg(test)]";
    let mut from = 0;
    while let Some(at) = code[from..]
        .windows(marker.len())
        .position(|w| w == marker)
        .map(|p| p + from)
    {
        let rest = &code[at..];
        let semi = rest.iter().position(|c| *c == b';');
        let brace = rest.iter().position(|c| *c == b'{');
        let end = match (semi, brace) {
            (Some(s), Some(b)) if s < b => at + s + 1,
            (_, Some(b)) => {
                let mut depth = 0usize;
                let mut j = at + b;
                loop {
                    if j >= code.len() {
                        break code.len();
                    }
                    match code[j] {
                        b'{' => depth += 1,
                        b'}' => {
                            depth -= 1;
                            if depth == 0 {
                                break j + 1;
                            }
                        }
                        _ => {}
                    }
                    j += 1;
                }
            }
            (Some(s), None) => at + s + 1,
            (None, None) => code.len(),
        };
        for c in &mut code[at..end] {
            if *c != b'\n' {
                *c = b' ';
            }
        }
        from = end;
    }
    String::from_utf8_lossy(&code).into_owned()
}

fn is_ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Every whole-word occurrence of `word` in `code`.
fn words<'a>(code: &'a str, word: &'a str) -> impl Iterator<Item = usize> + 'a {
    code.match_indices(word).map(|(i, _)| i).filter(move |&i| {
        let before = code[..i].chars().next_back().is_none_or(|c| !is_ident(c));
        let after = code[i + word.len()..]
            .chars()
            .next()
            .is_none_or(|c| !is_ident(c));
        before && after
    })
}

fn line_of(code: &str, at: usize) -> usize {
    code[..at].matches('\n').count() + 1
}

/// Grow each alias set to a fixpoint over `X as Y` in every `use` statement of every file.
fn resolve_aliases(files: &[(String, String)], sets: &mut [BTreeSet<String>]) {
    loop {
        let mut grew = false;
        for (_, code) in files {
            for start in words(code, "use") {
                let stmt =
                    &code[start..start + code[start..].find(';').unwrap_or(code.len() - start)];
                for set in sets.iter_mut() {
                    for name in set.clone() {
                        for at in words(stmt, &name) {
                            let tail = stmt[at + name.len()..].trim_start();
                            if let Some(alias) = tail.strip_prefix("as ") {
                                let alias: String = alias
                                    .trim_start()
                                    .chars()
                                    .take_while(|c| is_ident(*c))
                                    .collect();
                                if !alias.is_empty() && alias != "_" && set.insert(alias) {
                                    grew = true;
                                }
                            }
                        }
                    }
                }
            }
        }
        if !grew {
            return;
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Finding {
    what: &'static str,
    path: String,
    line: usize,
}

/// Scan `(path, source)` pairs: the impls of the verifier trait, and outside-`fchem-admit` constructions.
fn scan(sources: &[(String, String)]) -> Vec<Finding> {
    let files: Vec<(String, String)> = sources
        .iter()
        .map(|(p, s)| (p.clone(), production(s)))
        .collect();
    let mut sets = [
        BTreeSet::from(["AdmissionVerifier".to_owned()]),
        BTreeSet::from(["AdmittedColor".to_owned()]),
        BTreeSet::from(["ClaimAdmissionHandle".to_owned()]),
    ];
    resolve_aliases(&files, &mut sets);
    let [verifier, admitted, handle] = &sets;
    let mut findings = Vec::new();
    for (path, code) in &files {
        for at in words(code, "impl") {
            let head = &code[at + 4..at + 4 + code[at + 4..].find(['{', ';']).unwrap_or(0)];
            let Some(for_at) = words(head, "for").next() else {
                continue;
            };
            let mut trait_part = head[..for_at].trim().to_owned();
            if trait_part.starts_with('<') {
                let mut depth = 0;
                let close = trait_part
                    .char_indices()
                    .find(|(_, c)| {
                        depth += match c {
                            '<' => 1,
                            '>' => -1,
                            _ => 0,
                        };
                        depth == 0
                    })
                    .map_or(0, |(i, _)| i + 1);
                trait_part = trait_part[close..].trim().to_owned();
            }
            let bare = trait_part
                .split('<')
                .next()
                .unwrap_or("")
                .trim()
                .trim_start_matches("dyn ");
            let last = bare.rsplit("::").next().unwrap_or("").trim();
            if verifier.contains(last) {
                findings.push(Finding {
                    what: "impl AdmissionVerifier",
                    path: path.clone(),
                    line: line_of(code, at),
                });
            }
        }
        if path.starts_with(ADMIT) {
            continue;
        }
        for name in admitted {
            for at in words(code, name) {
                let after = code[at + name.len()..].trim_start();
                if let Some(rest) = after.strip_prefix("::")
                    && rest.trim_start().starts_with("from_receipt")
                {
                    findings.push(Finding {
                        what: "AdmittedColor::from_receipt",
                        path: path.clone(),
                        line: line_of(code, at),
                    });
                }
            }
        }
        for name in handle {
            for at in words(code, name) {
                let before = code[..at].trim_end();
                let after = code[at + name.len()..].trim_start();
                let declares = [
                    "struct", "impl", "enum", "for", "->", "&", ":", "<", "use", "as", ",",
                ]
                .iter()
                .any(|k| before.ends_with(k));
                if (after.starts_with('{') && !declares) || after.starts_with("::issue") {
                    findings.push(Finding {
                        what: "ClaimAdmissionHandle construction",
                        path: path.clone(),
                        line: line_of(code, at),
                    });
                }
            }
        }
    }
    findings
}

/// The check's verdict: `Ok` with the one impl, or every offending finding.
fn check(sources: &[(String, String)]) -> Result<Finding, Vec<Finding>> {
    let findings = scan(sources);
    let impls: Vec<&Finding> = findings
        .iter()
        .filter(|f| f.what == "impl AdmissionVerifier")
        .collect();
    let outside: Vec<Finding> = findings
        .iter()
        .filter(|f| !f.path.starts_with(ADMIT))
        .cloned()
        .collect();
    if impls.len() == 1 && outside.is_empty() {
        Ok(impls[0].clone())
    } else {
        Err(findings)
    }
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

fn collect(dir: &Path, root: &Path, out: &mut Vec<(String, String)>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect(&path, root, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let rel = path
                .strip_prefix(root)
                .expect("under root")
                .to_string_lossy()
                .replace('\\', "/");
            out.push((rel, std::fs::read_to_string(&path).expect("read source")));
        }
    }
}

/// Every workspace member's `src/` tree (tests/, benches/ and examples/ are not production).
fn workspace_sources() -> (Vec<String>, Vec<(String, String)>) {
    let root = workspace_root();
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).expect("root manifest");
    let members_block = manifest
        .split("members = [")
        .nth(1)
        .and_then(|r| r.split(']').next())
        .expect("members");
    let members: Vec<String> = members_block
        .split(',')
        .map(|m| m.trim().trim_matches('"').to_owned())
        .filter(|m| !m.is_empty())
        .collect();
    let mut sources = Vec::new();
    for member in &members {
        collect(&root.join(member).join("src"), &root, &mut sources);
    }
    (members, sources)
}

fn src(path: &str, text: &str) -> (String, String) {
    (path.to_owned(), text.to_owned())
}

#[test]
fn exactly_one_verifier_in_the_workspace_and_planted_ones_fail() {
    let started = Instant::now();
    let (members, real) = workspace_sources();
    assert!(
        members.iter().any(|m| m == "crates/fchem-admit"),
        "fchem-admit is a member"
    );
    assert!(
        real.len() > 20,
        "the scan read the workspace: {} files",
        real.len()
    );
    let digest = b3(real
        .iter()
        .map(|(p, s)| format!("{p}\n{s}"))
        .collect::<String>()
        .as_bytes());
    let mut lines = Vec::new();
    let the_one =
        check(&real).unwrap_or_else(|f| panic!("INV-CLM-02 fails on the workspace: {f:#?}"));
    assert_eq!(
        the_one.path, "crates/fchem-admit/src/verifier/mod.rs",
        "{the_one:?}"
    );
    lines.push(
        Line::check(BEAD, "inv-clm-02", started)
            .input("workspace_src", digest.clone())
            .extra(
                "impl",
                json_str(&format!("{}:{}", the_one.path, the_one.line)),
            )
            .extra("files", real.len().to_string())
            .render(),
    );

    let with = |extra: Vec<(String, String)>| {
        let mut all = real.clone();
        all.extend(extra);
        all
    };
    let planted: Vec<(&str, Sources, &str)> = vec![
        (
            "planted/direct-second-impl",
            with(vec![src(
                "crates/fchem-rogue/src/lib.rs",
                "pub struct Rogue;\nimpl fs_evidence::AdmissionVerifier for Rogue {\n    fn verify(&self, c: &Color, r: &AdmissionReceipt) -> AdmissionDecision { todo() }\n}\n",
            )]),
            "impl AdmissionVerifier",
        ),
        (
            "planted/re-export",
            with(vec![
                src(
                    "crates/fchem-gate/src/lib.rs",
                    "pub use fs_evidence::AdmissionVerifier as Gatekeeper;\n",
                ),
                src(
                    "crates/fchem-rogue/src/lib.rs",
                    "use fchem_gate::Gatekeeper;\npub struct Rogue;\nimpl<'a> Gatekeeper for Rogue { }\n",
                ),
            ]),
            "impl AdmissionVerifier",
        ),
        (
            "planted/alias",
            with(vec![src(
                "crates/fchem-rogue/src/lib.rs",
                "use fs_evidence::{AdmissionVerifier as Trust, Color};\nstruct R;\nimpl Trust for R {}\n",
            )]),
            "impl AdmissionVerifier",
        ),
        (
            "planted/test-named-crate-compiled-as-production",
            with(vec![src(
                "crates/fchem-testkit/src/lib.rs",
                "pub struct AcceptAll;\nimpl AdmissionVerifier for AcceptAll {}\n",
            )]),
            "impl AdmissionVerifier",
        ),
        (
            "planted/outside-from-receipt",
            with(vec![src(
                "crates/fchem-rogue/src/lib.rs",
                "use fs_evidence::AdmittedColor as Ok2;\npub fn mint(c: Color, r: AdmissionReceipt, v: &dyn V) { let _ = Ok2::from_receipt(c, r, v); }\n",
            )]),
            "AdmittedColor::from_receipt",
        ),
        (
            "planted/outside-handle-literal",
            with(vec![src(
                "crates/fchem-rogue/src/lib.rs",
                "pub fn forge(h: H) -> H { let x = ClaimAdmissionHandle { receipt: h.r, claim: h.c, scope: h.s }; x }\n",
            )]),
            "ClaimAdmissionHandle construction",
        ),
    ];
    let controls: Vec<(&str, Sources)> = vec![
        (
            "control/cfg-test-impl-ignored",
            with(vec![src(
                "crates/fchem-rogue/src/lib.rs",
                "#[cfg(test)]\nmod tests {\n    struct T;\n    impl fs_evidence::AdmissionVerifier for T {}\n}\n",
            )]),
        ),
        (
            "control/comment-and-string-ignored",
            with(vec![src(
                "crates/fchem-rogue/src/lib.rs",
                "// impl AdmissionVerifier for X {}\npub const S: &str = \"impl AdmissionVerifier for Y {}\";\n",
            )]),
        ),
    ];
    let mut failures = Vec::new();
    for (stage, sources, what) in &planted {
        match check(sources) {
            Ok(one) => failures.push(format!("{stage}: not caught (one impl at {one:?})")),
            Err(findings) => {
                let offending: Vec<&Finding> = findings
                    .iter()
                    .filter(|f| !f.path.starts_with(ADMIT))
                    .collect();
                if !offending.iter().any(|f| f.what == *what) {
                    failures.push(format!("{stage}: expected {what}, found {findings:?}"));
                }
                let found: Vec<String> = offending
                    .iter()
                    .map(|f| format!("{} {}:{}", f.what, f.path, f.line))
                    .collect();
                lines.push(
                    Line::check(BEAD, format!("inv-clm-02/{stage}"), started)
                        .input("workspace_src", digest.clone())
                        .extra(
                            "found",
                            format!(
                                "[{}]",
                                found
                                    .iter()
                                    .map(|f| json_str(f))
                                    .collect::<Vec<_>>()
                                    .join(",")
                            ),
                        )
                        .render(),
                );
            }
        }
    }
    for (stage, sources) in &controls {
        match check(sources) {
            Ok(_) => lines.push(
                Line::check(BEAD, format!("inv-clm-02/{stage}"), started)
                    .input("workspace_src", digest.clone())
                    .render(),
            ),
            Err(findings) => failures.push(format!("{stage}: honest control failed: {findings:?}")),
        }
    }
    assert!(
        failures.is_empty(),
        "INV-CLM-02 arms:\n{}",
        failures.join("\n")
    );

    // check-color (BD-023's xtask check-color, G-VV-CGR-03, PD-54) does not exist: its arm is unmet, logged as such.
    let mut unavailable = Line::check(BEAD, "check-color", started).input(
        "root_manifest",
        b3(std::fs::read(workspace_root().join("Cargo.toml"))
            .expect("manifest")
            .as_slice()),
    );
    unavailable.outcome = "Unavailable";
    lines.push(
        unavailable
            .extra(
                "reason",
                json_str("BD-023 xtask check-color does not exist; PD-54 arm unmet"),
            )
            .render(),
    );
    emit("bd050_04_inv_clm_02.jsonl", &lines);
}
