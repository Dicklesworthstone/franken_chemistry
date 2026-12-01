//! Static presence check of a registered arm's test function in its source file (BD-058.04 step 2; RISK-18): the
//! function exists, carries `#[test]`, and no attribute in front of it mentions `ignore` (a plain `#[ignore]` or a
//! `#[cfg_attr(…, ignore)]` both count, fail-closed). Comments, strings and char literals are blanked first, so a
//! commented-out test is missing.
//!
//! Green proves the arm can run; whether it caught its defect is read from a run capture ([`super::libtest`]).

use crate::gauntlet::lint::blank_non_code;

/// What the source says about one test function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceState {
    /// `#[test]`, not ignored.
    Present,
    /// `#[test]` with an `ignore` attribute.
    Ignored,
    /// A function of that name without `#[test]`.
    NotATest,
    /// No function of that name.
    Missing,
}

/// Scan `src` for `fn <name>` and classify it.
#[must_use]
pub fn scan_test_fn(src: &str, name: &str) -> SourceState {
    let code = blank_non_code(src);
    let lines: Vec<&str> = code.lines().collect();
    let mut best = SourceState::Missing;
    for (idx, line) in lines.iter().enumerate() {
        if !declares_fn(line, name) {
            continue;
        }
        // Collect the attributes directly above (and any on the same line before `fn`).
        let mut attrs = String::new();
        if let Some(pos) = line.find("fn ") {
            attrs.push_str(&line[..pos]);
        }
        // Blank lines (including blanked comments) are transparent; the walk stops at the previous line of code that
        // is not an attribute (or the tail of a multi-line attribute).
        let mut j = idx;
        while j > 0 {
            let prev = lines[j - 1].trim();
            if prev.is_empty() {
                j -= 1;
            } else if prev.starts_with('#') || prev.ends_with(")]") {
                attrs.push('\n');
                attrs.push_str(prev);
                j -= 1;
            } else {
                break;
            }
        }
        let is_test =
            attrs.contains("#[test]") || attrs.contains("::test]") || attrs.contains("test)]");
        let state = if !is_test {
            SourceState::NotATest
        } else if attrs.contains("ignore") {
            SourceState::Ignored
        } else {
            SourceState::Present
        };
        // Prefer the most "alive" declaration if a name repeats (e.g. a helper and a test in another module).
        best = match (best, state) {
            (SourceState::Present, _) | (_, SourceState::Present) => SourceState::Present,
            (SourceState::Ignored, _) | (_, SourceState::Ignored) => SourceState::Ignored,
            _ => SourceState::NotATest,
        };
    }
    best
}

fn declares_fn(line: &str, name: &str) -> bool {
    let mut rest = line;
    while let Some(pos) = rest.find("fn ") {
        let before_ok = pos == 0
            || !rest.as_bytes()[pos - 1].is_ascii_alphanumeric()
                && rest.as_bytes()[pos - 1] != b'_';
        let after = rest[pos + 3..].trim_start();
        if before_ok
            && let Some(tail) = after.strip_prefix(name)
            && tail.trim_start().starts_with(['(', '<'])
        {
            return true;
        }
        rest = &rest[pos + 3..];
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_present_ignored_not_a_test_and_missing() {
        let src = "#[test]\nfn live() {}\n\n#[test]\n#[ignore]\nfn parked() {}\n\n#[test]\n#[cfg_attr(miri, ignore)]\n\
                   fn maybe() {}\n\nfn helper() {}\n\n// #[test]\n// fn commented() {}\n\n#[test]\nfn mentions() { \
                   let _ = \"fn missing_one()\"; }\n";
        assert_eq!(scan_test_fn(src, "live"), SourceState::Present);
        assert_eq!(scan_test_fn(src, "parked"), SourceState::Ignored);
        assert_eq!(scan_test_fn(src, "maybe"), SourceState::Ignored);
        assert_eq!(scan_test_fn(src, "helper"), SourceState::NotATest);
        assert_eq!(scan_test_fn(src, "commented"), SourceState::Missing);
        assert_eq!(scan_test_fn(src, "missing_one"), SourceState::Missing);
        assert_eq!(scan_test_fn(src, "liv"), SourceState::Missing);
    }

    #[test]
    fn doc_comments_and_other_attributes_between_test_and_fn_are_tolerated() {
        let src =
            "/// Green proves …\n#[test]\n#[allow(clippy::too_many_lines)]\nfn documented() {}\n";
        assert_eq!(scan_test_fn(src, "documented"), SourceState::Present);
    }
}
