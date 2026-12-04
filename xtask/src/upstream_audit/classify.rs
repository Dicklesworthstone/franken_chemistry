//! Upstream candidate diff classifier: API, schema, numerical, licence, performance (BD-605.04).
//!
//! Assigns every matching class; ambiguous or unrecognized non-empty diffs fail closed to every
//! class that could apply (never empty: over-reporting is safe, under-reporting hides risk).

use std::collections::BTreeSet;

use super::diff::V0Diff;
use super::fetch::GitFileDiff;

/// The five upstream diff risk classes named by §41.6 rule 3 / BD-605.04.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DiffClass {
    Api,
    Schema,
    Numerical,
    Licence,
    Performance,
}

impl DiffClass {
    pub const ALL: [Self; 5] = [
        Self::Api,
        Self::Schema,
        Self::Numerical,
        Self::Licence,
        Self::Performance,
    ];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Api => "API",
            Self::Schema => "schema",
            Self::Numerical => "numerical",
            Self::Licence => "licence",
            Self::Performance => "performance",
        }
    }
}

/// Inputs inspected by [`classify_diff`].
#[derive(Debug, Clone, Default)]
pub struct ClassifyInput {
    pub v0_diff: V0Diff,
    pub file_diffs: Vec<GitFileDiff>,
    /// Whether the crate's `CONTRACT.md` `## Determinism class` declares numerical properties.
    pub declares_numerical_properties: bool,
}

fn is_licence_file(path: &str) -> bool {
    let fname = path.rsplit('/').next().unwrap_or(path);
    let upper = fname.to_ascii_uppercase();
    upper.starts_with("LICENSE") || upper.starts_with("LICENCE") || upper.starts_with("COPYING")
}

fn touches_manifest_licence(diff: &GitFileDiff) -> bool {
    let fname = diff.path.rsplit('/').next().unwrap_or(&diff.path);
    if fname != "Cargo.toml" {
        return false;
    }
    diff.patch.lines().any(|l| {
        (l.starts_with('+') || l.starts_with('-'))
            && !l.starts_with("+++")
            && !l.starts_with("---")
            && {
                let body = l[1..].trim_start().trim_start_matches(['"', '\'']);
                body.starts_with("license") || body.starts_with("licence")
            }
    })
}

fn v0_touches_schema(v0: &V0Diff) -> bool {
    let is_schema_kind = |k: &str| matches!(k, "struct" | "enum" | "struct_field" | "variant");
    v0.added
        .iter()
        .chain(v0.removed.iter())
        .any(|i| is_schema_kind(i.kind.as_str()))
        || v0.changed.iter().any(|c| {
            is_schema_kind(c.before_kind.as_str()) || is_schema_kind(c.after_kind.as_str())
        })
}

fn file_touches_serialized_schema(diff: &GitFileDiff) -> bool {
    diff.patch.lines().any(|l| {
        (l.starts_with('+') || l.starts_with('-'))
            && !l.starts_with("+++")
            && !l.starts_with("---")
            && (l.contains("serde")
                || l.contains("Serialize")
                || l.contains("Deserialize")
                || l.contains("schema_version")
                || (diff.path.ends_with(".rs")
                    && (l[1..].trim_start().starts_with("pub ")
                        && l.contains(':')
                        && !l.contains("fn "))))
    })
}

fn is_perf_only_patch(diff: &GitFileDiff) -> bool {
    if diff.path.contains("/benches/") || diff.path.starts_with("benches/") {
        return true;
    }
    let changed_lines: Vec<&str> = diff
        .patch
        .lines()
        .filter(|l| {
            (l.starts_with('+') || l.starts_with('-'))
                && !l.starts_with("+++")
                && !l.starts_with("---")
                && !l[1..].trim().is_empty()
        })
        .collect();
    !changed_lines.is_empty()
        && changed_lines.iter().all(|l| {
            let t = l[1..].trim();
            t.starts_with("#[inline")
                || t.starts_with("#[cold")
                || t.starts_with("#[target_feature")
        })
}

fn touches_rust_function_body(diff: &GitFileDiff) -> bool {
    if !diff.path.ends_with(".rs")
        || diff.path.contains("/benches/")
        || diff.path.starts_with("benches/")
    {
        return false;
    }
    if is_perf_only_patch(diff) {
        return false;
    }
    diff.patch.lines().any(|l| {
        (l.starts_with('+') || l.starts_with('-'))
            && !l.starts_with("+++")
            && !l.starts_with("---")
            && {
                let t = l[1..].trim();
                !t.is_empty() && !t.starts_with("//") && !t.starts_with("#[")
            }
    })
}

/// Classify an upstream diff into one or more [`DiffClass`] categories.
///
/// Returns an empty set ONLY when there is no diff at all (`v0_diff.is_empty()` and
/// `file_diffs.is_empty()`). Any non-empty diff matching no narrow rule fails closed to all
/// five classes so no risk is silently dropped.
#[must_use]
pub fn classify_diff(input: &ClassifyInput) -> BTreeSet<DiffClass> {
    let mut classes = BTreeSet::new();
    let has_any_change = !input.v0_diff.is_empty() || !input.file_diffs.is_empty();
    if !has_any_change {
        return classes;
    }

    if !input.v0_diff.is_empty() {
        classes.insert(DiffClass::Api);
    }
    if v0_touches_schema(&input.v0_diff) {
        classes.insert(DiffClass::Schema);
    }

    let mut any_unrecognized_file = false;
    for f in &input.file_diffs {
        let mut file_matched = false;
        if is_licence_file(&f.path) || touches_manifest_licence(f) {
            classes.insert(DiffClass::Licence);
            file_matched = true;
        }
        if file_touches_serialized_schema(f) {
            classes.insert(DiffClass::Schema);
            file_matched = true;
        }
        if input.declares_numerical_properties && touches_rust_function_body(f) {
            classes.insert(DiffClass::Numerical);
            file_matched = true;
        }
        if is_perf_only_patch(f) {
            classes.insert(DiffClass::Performance);
            file_matched = true;
        }
        if !file_matched && f.path.ends_with(".rs") && !input.v0_diff.is_empty() {
            file_matched = true;
        }
        if !file_matched {
            any_unrecognized_file = true;
        }
    }

    // Fail-closed default (BD-605.04): any non-empty diff with an unrecognized file or matching
    // no narrow rule takes every class that could apply, never silently dropping risk.
    if classes.is_empty() || any_unrecognized_file {
        for c in DiffClass::ALL {
            classes.insert(c);
        }
    }
    classes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::upstream_audit::diff::PublicItemDigest;

    fn set(items: &[DiffClass]) -> BTreeSet<DiffClass> {
        items.iter().copied().collect()
    }

    #[test]
    fn seven_classifier_cases_five_single_one_multi_and_fail_closed_no_rule() {
        // 1. API-only: new public function added.
        let mut api_v0 = V0Diff::default();
        api_v0.added.push(PublicItemDigest {
            crate_name: "fs-qty".into(),
            item_path: "fs_qty::new_fn".into(),
            kind: "function".into(),
            signature_digest: "b3:11".into(),
        });
        assert_eq!(
            classify_diff(&ClassifyInput {
                v0_diff: api_v0.clone(),
                file_diffs: Vec::new(),
                declares_numerical_properties: false,
            }),
            set(&[DiffClass::Api])
        );

        // 2. Schema-only: serialized struct field changed in file diff without V0 fn change.
        let schema_diff = GitFileDiff {
            path: "src/record.rs".into(),
            patch: "+    #[serde(rename = \"v2\")]\n+    pub field: u64,\n".into(),
        };
        assert_eq!(
            classify_diff(&ClassifyInput {
                v0_diff: V0Diff::default(),
                file_diffs: vec![schema_diff.clone()],
                declares_numerical_properties: false,
            }),
            set(&[DiffClass::Schema])
        );

        // 3. Numerical-only: function body changed in numerical crate.
        let num_diff = GitFileDiff {
            path: "src/kernel.rs".into(),
            patch: "-    let x = a + b;\n+    let x = a.mul_add(1.0, b);\n".into(),
        };
        assert_eq!(
            classify_diff(&ClassifyInput {
                v0_diff: V0Diff::default(),
                file_diffs: vec![num_diff.clone()],
                declares_numerical_properties: true,
            }),
            set(&[DiffClass::Numerical])
        );

        // 4. Licence-only: LICENSE file changed.
        let lic_diff = GitFileDiff {
            path: "LICENSE".into(),
            patch: "+Additional clause\n".into(),
        };
        assert_eq!(
            classify_diff(&ClassifyInput {
                v0_diff: V0Diff::default(),
                file_diffs: vec![lic_diff.clone()],
                declares_numerical_properties: false,
            }),
            set(&[DiffClass::Licence])
        );

        // 5. Performance-only: only `#[inline]` / bench changes.
        let perf_diff = GitFileDiff {
            path: "src/fast.rs".into(),
            patch: "+#[inline(always)]\n".into(),
        };
        assert_eq!(
            classify_diff(&ClassifyInput {
                v0_diff: V0Diff::default(),
                file_diffs: vec![perf_diff],
                declares_numerical_properties: true,
            }),
            set(&[DiffClass::Performance])
        );

        // 6. Multi-class diff: API + Schema + Numerical + Licence.
        assert_eq!(
            classify_diff(&ClassifyInput {
                v0_diff: api_v0,
                file_diffs: vec![schema_diff, num_diff, lic_diff],
                declares_numerical_properties: true,
            }),
            set(&[
                DiffClass::Api,
                DiffClass::Schema,
                DiffClass::Numerical,
                DiffClass::Licence,
            ])
        );

        // 7. Fail-closed no-rule diff: unrecognized file matches no narrow rule -> ALL classes.
        let unknown_diff = GitFileDiff {
            path: "assets/opaque.bin".into(),
            patch: "Binary files differ\n".into(),
        };
        let got = classify_diff(&ClassifyInput {
            v0_diff: V0Diff::default(),
            file_diffs: vec![unknown_diff.clone()],
            declares_numerical_properties: false,
        });
        assert_eq!(got, set(&DiffClass::ALL));

        // 8. Quoted `"license"` key in Cargo.toml + perf-only bench file -> {Licence, Performance}.
        let quoted_lic = GitFileDiff {
            path: "crates/fs-qty/Cargo.toml".into(),
            patch: "-\"license\" = \"MIT\"\n+\"license\" = \"Apache-2.0\"\n".into(),
        };
        let bench_diff = GitFileDiff {
            path: "benches/hot.rs".into(),
            patch: "+fn bench() {}\n".into(),
        };
        assert_eq!(
            classify_diff(&ClassifyInput {
                v0_diff: V0Diff::default(),
                file_diffs: vec![quoted_lic.clone(), bench_diff],
                declares_numerical_properties: true,
            }),
            set(&[DiffClass::Licence, DiffClass::Performance])
        );

        // 9. Mixed known (`LICENSE`) + unrecognized opaque file must still fail closed to ALL.
        assert_eq!(
            classify_diff(&ClassifyInput {
                v0_diff: V0Diff::default(),
                file_diffs: vec![quoted_lic, unknown_diff],
                declares_numerical_properties: false,
            }),
            set(&DiffClass::ALL)
        );

        // 10. Added `struct_field` in V0 diff triggers both Api and Schema.
        let mut field_v0 = V0Diff::default();
        field_v0.added.push(PublicItemDigest {
            crate_name: "fs-qty".into(),
            item_path: "fs_qty::Rec::extra".into(),
            kind: "struct_field".into(),
            signature_digest: "b3:33".into(),
        });
        assert_eq!(
            classify_diff(&ClassifyInput {
                v0_diff: field_v0,
                file_diffs: Vec::new(),
                declares_numerical_properties: false,
            }),
            set(&[DiffClass::Api, DiffClass::Schema])
        );
    }
}
