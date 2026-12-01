//! `xtask check-layers`: enforce §44.2 layer direction (`L0`–`L6`, `UTIL`, `CI`) and
//! INV-WEDGE-01 (no core crate depends on `data/journeys/` or a gym crate)
//! (BD-022.04; plan §37.2, §44.1, §44.2, §44.3, §44.5, §47.5).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::path::Path;

use crate::check_schedule::WorkspaceMetadata;
use crate::json::format_json_string as jstr;
use crate::loc::count::collect_rs_files;
use crate::schedule::{Layer, Schedule};
use crate::{opt_jstr, read_text};

/// §44.2 row 26 allowed normal `fchem-*` dependencies of `UTIL` (`fchem-vv`).
pub const UTIL_ALLOWED_NORMAL_DEPS: &[&str] = &[
    "fchem-formulation",
    "fchem-specimen",
    "fchem-claim",
    "fchem-admit",
    "fchem-packs",
    "fchem-runtime",
];

/// The crate whose `[[test]]` journey target `xtask journey run` invokes (BD-064.03). Its normal `fchem-*`
/// dependencies must be exactly [`UTIL_ALLOWED_NORMAL_DEPS`]: a seventh fails `check-layers/util-undeclared-dep`, a
/// missing one fails `check-layers/journey-target-missing-dep` (§44.2 row 26; OPEN-OWN-09).
pub const JOURNEY_TARGET_CRATE: &str = "fchem-vv";

const LAYER_RULE_CODES: &[&str] = &[
    "check-layers/missing-layer",
    "check-layers/upward-edge",
    "check-layers/dependency-cycle",
    "check-layers/forbidden-util-or-ci-dep",
    "check-layers/util-undeclared-dep",
    "check-layers/ci-fchem-dep",
    "check-layers/journey-target-missing-dep",
    "INV-WEDGE-01/core-depends-on-gym",
    "INV-WEDGE-01/core-reads-journeys",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LayerRuleKind {
    MissingLayer,
    UpwardEdge,
    DependencyCycle,
    ForbiddenUtilOrCiDep,
    UtilUndeclaredDep,
    CiFchemDep,
    JourneyTargetMissingDep,
    CoreDependsOnGym,
    CoreReadsJourneys,
}

impl LayerRuleKind {
    #[must_use]
    pub const fn code(self) -> &'static str {
        LAYER_RULE_CODES[self as usize]
    }
}

impl fmt::Display for LayerRuleKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerFinding {
    pub rule: LayerRuleKind,
    pub from_crate: String,
    pub from_layer: Option<Layer>,
    pub to_target: Option<String>,
    pub to_layer: Option<Layer>,
    pub detail: String,
}

impl fmt::Display for LayerFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] crate `{}`", self.rule, self.from_crate)?;
        if let Some(fl) = self.from_layer {
            write!(f, " ({})", fl.as_str())?;
        }
        if let Some(to) = &self.to_target {
            write!(f, " -> `{to}`")?;
            if let Some(tl) = self.to_layer {
                write!(f, " ({})", tl.as_str())?;
            }
        }
        write!(f, ": {}", self.detail)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JourneyRefHit {
    pub crate_name: String,
    pub file: String,
    pub line: usize,
    pub snippet: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayersVerdict {
    pub checked_crates: usize,
    pub checked_edges: usize,
    pub findings: Vec<LayerFinding>,
    /// The journey target's normal `fchem-*` dependencies as read, or `None` when the target crate is not a
    /// workspace member of the metadata checked (BD-064.03).
    pub journey_target_deps: Option<Vec<String>>,
}

impl LayersVerdict {
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }

    #[must_use]
    pub fn has_rule(&self, rule: LayerRuleKind) -> bool {
        self.findings.iter().any(|f| f.rule == rule)
    }

    #[must_use]
    pub fn to_json_line(&self) -> String {
        let mut out = format!(
            "{{\"ok\":{},\"checked_crates\":{},\"checked_edges\":{},\"findings\":[",
            self.is_ok(),
            self.checked_crates,
            self.checked_edges
        );
        for (i, f) in self.findings.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let (r, fc, fl) = (
                jstr(f.rule.code()),
                jstr(&f.from_crate),
                opt_jstr(f.from_layer.map(Layer::as_str)),
            );
            let (tt, tl, d) = (
                opt_jstr(f.to_target.as_deref()),
                opt_jstr(f.to_layer.map(Layer::as_str)),
                jstr(&f.detail),
            );
            let _ = write!(
                out,
                "{{\"rule\":{r},\"from_crate\":{fc},\"from_layer\":{fl},\"to_target\":{tt},\"to_layer\":{tl},\"detail\":{d}}}"
            );
        }
        out.push_str("],\"journey_target\":");
        match &self.journey_target_deps {
            None => out.push_str("null"),
            Some(deps) => {
                let list: Vec<String> = deps.iter().map(|d| jstr(d)).collect();
                let _ = write!(
                    out,
                    "{{\"crate\":{},\"normal_fchem_deps\":[{}]}}",
                    jstr(JOURNEY_TARGET_CRATE),
                    list.join(",")
                );
            }
        }
        out.push('}');
        out
    }
}

impl fmt::Display for LayersVerdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let tag = if self.is_ok() { "PASS" } else { "FAIL" };
        writeln!(
            f,
            "{tag} check-layers (INV-WEDGE-01): checked_crates={}, checked_edges={}, findings={}",
            self.checked_crates,
            self.checked_edges,
            self.findings.len()
        )?;
        if let Some(deps) = &self.journey_target_deps {
            writeln!(
                f,
                "  journey target `{JOURNEY_TARGET_CRATE}` normal fchem-* deps ({}): {}",
                deps.len(),
                deps.join(", ")
            )?;
        }
        for fnd in &self.findings {
            writeln!(f, "  - {fnd}")?;
        }
        Ok(())
    }
}

#[must_use]
pub fn is_core_crate(name: &str) -> bool {
    !matches!(name, "fchem-gym" | "fchem-cli" | "fchem-vv" | "xtask")
}

#[must_use]
pub fn is_gym_crate(name: &str) -> bool {
    name == "fchem-gym" || name.starts_with("fchem-gym-") || name == "fchem-gymnasium"
}

#[must_use]
pub fn layer_map_from_schedule(schedule: &Schedule) -> BTreeMap<String, Layer> {
    let mut map = BTreeMap::from([(schedule.meta.xtask_crate.clone(), Layer::Ci)]);
    for c in schedule.rows.iter().flat_map(|r| &r.crates) {
        map.insert(c.name.clone(), c.layer);
    }
    for ext in &schedule.extractions {
        map.insert(ext.extracted_crate.clone(), ext.layer);
    }
    map
}

#[must_use]
pub fn evaluate_layers(
    schedule: &Schedule,
    metadata: &WorkspaceMetadata,
    journey_hits: &[JourneyRefHit],
) -> LayersVerdict {
    let lmap = layer_map_from_schedule(schedule);
    let mids: BTreeSet<&str> = metadata
        .workspace_members
        .iter()
        .map(String::as_str)
        .collect();
    let mut pkgs: Vec<&_> = metadata
        .packages
        .iter()
        .filter(|p| mids.contains(p.id.as_str()))
        .collect();
    pkgs.sort_by(|a, b| a.name.cmp(&b.name));
    let mnames: BTreeSet<&str> = pkgs.iter().map(|p| p.name.as_str()).collect();

    let (mut findings, mut checked_edges) = (Vec::new(), 0usize);
    let mut graph: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut push = |r, from: &str, fl, to: Option<&str>, tl, d| {
        findings.push(LayerFinding {
            rule: r,
            from_crate: from.into(),
            from_layer: fl,
            to_target: to.map(Into::into),
            to_layer: tl,
            detail: d,
        });
    };

    for pkg in &pkgs {
        let fl_opt = lmap.get(&pkg.name).copied();
        if fl_opt.is_none() {
            let msg = format!("crate `{}` has no layer in schedule.toml", pkg.name);
            push(
                LayerRuleKind::MissingLayer,
                &pkg.name,
                None,
                None,
                None,
                msg,
            );
        }
        for dep in &pkg.dependencies {
            if dep.name == pkg.name {
                continue;
            }
            let is_ws = dep.name.starts_with("fchem-")
                || dep.name == schedule.meta.xtask_crate
                || mnames.contains(dep.name.as_str());
            let tl_opt = lmap.get(&dep.name).copied();
            if is_core_crate(&pkg.name) && is_gym_crate(&dep.name) {
                checked_edges += 1;
                let k = dep.kind.as_deref().unwrap_or("normal");
                let msg = format!(
                    "core `{}` -> gym `{}` (INV-WEDGE-01; kind={k})",
                    pkg.name, dep.name
                );
                push(
                    LayerRuleKind::CoreDependsOnGym,
                    &pkg.name,
                    fl_opt,
                    Some(&dep.name),
                    tl_opt,
                    msg,
                );
            }
            if fl_opt == Some(Layer::Ci) && dep.name.starts_with("fchem-") {
                checked_edges += 1;
                let msg = format!(
                    "CI `{}` must take zero `fchem-*` deps (`{}`)",
                    pkg.name, dep.name
                );
                push(
                    LayerRuleKind::CiFchemDep,
                    &pkg.name,
                    fl_opt,
                    Some(&dep.name),
                    tl_opt,
                    msg,
                );
                continue;
            }
            if dep.kind.is_some() || !is_ws {
                continue;
            }
            checked_edges += 1;
            graph
                .entry(pkg.name.clone())
                .or_default()
                .insert(dep.name.clone());
            let Some(fl) = fl_opt else { continue };
            let Some(tl) = tl_opt else {
                let msg = format!("dep target `{}` has no layer in schedule.toml", dep.name);
                push(
                    LayerRuleKind::MissingLayer,
                    &pkg.name,
                    Some(fl),
                    Some(&dep.name),
                    None,
                    msg,
                );
                continue;
            };
            let bad = check_edge_rule(&pkg.name, fl, &dep.name, tl);
            if let Some((rule, msg)) = bad {
                push(rule, &pkg.name, Some(fl), Some(&dep.name), Some(tl), msg);
            }
        }
    }
    for cyc in find_cycles(&graph) {
        let (from, to) = (
            cyc.first().map(String::as_str).unwrap_or(""),
            cyc.get(1).map(String::as_str),
        );
        let msg = format!("cyclic normal dependency: {}", cyc.join(" -> "));
        push(
            LayerRuleKind::DependencyCycle,
            from,
            lmap.get(from).copied(),
            to,
            to.and_then(|t| lmap.get(t).copied()),
            msg,
        );
    }
    let journey_target_deps = pkgs
        .iter()
        .find(|p| p.name == JOURNEY_TARGET_CRATE)
        .map(|p| {
            let deps: BTreeSet<&str> = p
                .dependencies
                .iter()
                .filter(|d| d.kind.is_none() && d.name.starts_with("fchem-") && d.name != p.name)
                .map(|d| d.name.as_str())
                .collect();
            for want in UTIL_ALLOWED_NORMAL_DEPS.iter().filter(|w| !deps.contains(*w)) {
                let msg = format!(
                    "journey target `{JOURNEY_TARGET_CRATE}` lacks normal dependency `{want}`: §44.2 row 26 requires \
                     exactly {}",
                    UTIL_ALLOWED_NORMAL_DEPS.join(", ")
                );
                push(
                    LayerRuleKind::JourneyTargetMissingDep,
                    JOURNEY_TARGET_CRATE,
                    lmap.get(JOURNEY_TARGET_CRATE).copied(),
                    Some(want),
                    lmap.get(*want).copied(),
                    msg,
                );
            }
            deps.into_iter().map(String::from).collect::<Vec<_>>()
        });
    for h in journey_hits.iter().filter(|h| is_core_crate(&h.crate_name)) {
        let msg = format!(
            "core `{}` reads `data/journeys/` at {}:{} ({}) (INV-WEDGE-01)",
            h.crate_name, h.file, h.line, h.snippet
        );
        push(
            LayerRuleKind::CoreReadsJourneys,
            &h.crate_name,
            lmap.get(&h.crate_name).copied(),
            Some("data/journeys/"),
            None,
            msg,
        );
    }
    LayersVerdict {
        checked_crates: pkgs.len(),
        checked_edges,
        findings,
        journey_target_deps,
    }
}

fn check_edge_rule(from: &str, fl: Layer, to: &str, tl: Layer) -> Option<(LayerRuleKind, String)> {
    match fl {
        Layer::Ci => Some((
            LayerRuleKind::CiFchemDep,
            format!("CI `{from}` -> `{to}` ({})", tl.as_str()),
        )),
        Layer::Util if !UTIL_ALLOWED_NORMAL_DEPS.contains(&to) => Some((
            LayerRuleKind::UtilUndeclaredDep,
            format!(
                "UTIL `{from}` -> `{to}` ({}) not in §44.2 row-26",
                tl.as_str()
            ),
        )),
        Layer::Util => None,
        _ => match tl {
            Layer::Util | Layer::Ci => Some((
                LayerRuleKind::ForbiddenUtilOrCiDep,
                format!(
                    "{} `{from}` must not depend on {} `{to}`",
                    fl.as_str(),
                    tl.as_str()
                ),
            )),
            _ if fl
                .numeric_rank()
                .zip(tl.numeric_rank())
                .is_some_and(|(a, b)| a < b) =>
            {
                Some((
                    LayerRuleKind::UpwardEdge,
                    format!(
                        "upward `{from}` ({}) -> `{to}` ({})",
                        fl.as_str(),
                        tl.as_str()
                    ),
                ))
            }
            _ => None,
        },
    }
}

pub fn scan_workspace_journey_refs(
    metadata: &WorkspaceMetadata,
) -> Result<Vec<JourneyRefHit>, String> {
    let mids: BTreeSet<&str> = metadata
        .workspace_members
        .iter()
        .map(String::as_str)
        .collect();
    let mut hits = Vec::new();
    for p in metadata
        .packages
        .iter()
        .filter(|p| mids.contains(p.id.as_str()) && is_core_crate(&p.name))
    {
        if let Some(dir) = Path::new(&p.manifest_path).parent() {
            hits.extend(scan_crate_for_journey_refs(&p.name, dir)?);
        }
    }
    hits.sort_by(|a, b| (&a.crate_name, &a.file, a.line).cmp(&(&b.crate_name, &b.file, b.line)));
    Ok(hits)
}

pub fn scan_crate_for_journey_refs(krate: &str, dir: &Path) -> Result<Vec<JourneyRefHit>, String> {
    let mut hits = Vec::new();
    for (rel, is_rs) in [("Cargo.toml", false), ("build.rs", true)] {
        let p = dir.join(rel);
        if p.is_file() {
            scan_text_lines(krate, rel, &read_text(&p)?, is_rs, &mut hits);
        }
    }
    let src_dir = dir.join("src");
    if src_dir.is_dir() {
        let mut rs = Vec::new();
        collect_rs_files(&src_dir, &mut rs)?;
        for p in rs {
            let rel = p
                .strip_prefix(dir)
                .unwrap_or(&p)
                .to_string_lossy()
                .replace('\\', "/");
            scan_text_lines(krate, &rel, &read_text(&p)?, true, &mut hits);
        }
    }
    Ok(hits)
}

fn scan_text_lines(krate: &str, file: &str, raw: &str, is_rs: bool, out: &mut Vec<JourneyRefHit>) {
    let (mut in_test, mut pend, mut td, mut d) = (false, false, 0usize, 0usize);
    for (idx, line) in raw.lines().enumerate() {
        let t = line.trim();
        let code = if is_rs {
            if t.starts_with("//") {
                continue;
            }
            if t.chars()
                .filter(|c| !c.is_ascii_whitespace())
                .eq("#[cfg(test)]".chars())
            {
                pend = true;
                continue;
            }
            for ch in t.chars() {
                match ch {
                    '{' => {
                        if pend {
                            (in_test, td, pend) = (true, d, false);
                        }
                        d += 1;
                    }
                    '}' => {
                        d = d.saturating_sub(1);
                        if in_test && d <= td {
                            in_test = false;
                        }
                    }
                    ';' if pend => pend = false,
                    _ => {}
                }
            }
            if in_test {
                continue;
            }
            strip_line_comment(line)
        } else {
            line.split('#').next().unwrap_or("")
        };
        if code
            .to_ascii_lowercase()
            .replace('\\', "/")
            .contains("data/journeys")
        {
            out.push(JourneyRefHit {
                crate_name: krate.into(),
                file: file.into(),
                line: idx + 1,
                snippet: t.chars().take(120).collect(),
            });
        }
    }
}

fn strip_line_comment(line: &str) -> &str {
    let (b, mut in_s, mut i) = (line.as_bytes(), false, 0);
    while i < b.len() {
        if in_s {
            if b[i] == b'\\' && i + 1 < b.len() {
                i += 2;
                continue;
            }
            if b[i] == b'"' {
                in_s = false;
            }
        } else if b[i] == b'"' {
            in_s = true;
        } else if b[i] == b'/' && b.get(i + 1) == Some(&b'/') {
            return &line[..i];
        }
        i += 1;
    }
    line
}

fn find_cycles(graph: &BTreeMap<String, BTreeSet<String>>) -> Vec<Vec<String>> {
    let (mut st, mut stk, mut cycs, mut seen) =
        (BTreeMap::new(), Vec::new(), Vec::new(), BTreeSet::new());
    fn dfs<'a>(
        u: &'a str,
        g: &'a BTreeMap<String, BTreeSet<String>>,
        st: &mut BTreeMap<&'a str, u8>,
        stk: &mut Vec<&'a str>,
        cycs: &mut Vec<Vec<String>>,
        seen: &mut BTreeSet<String>,
    ) {
        st.insert(u, 1);
        stk.push(u);
        for v in g.get(u).into_iter().flatten() {
            let n = v.as_str();
            match st.get(n).copied().unwrap_or(0) {
                0 => dfs(n, g, st, stk, cycs, seen),
                1 => {
                    if let Some(p) = stk.iter().position(|&x| x == n) {
                        let mut c: Vec<String> = stk[p..].iter().map(|s| (*s).into()).collect();
                        c.push(n.into());
                        if seen.insert(c.join("->")) {
                            cycs.push(c);
                        }
                    }
                }
                _ => {}
            }
        }
        stk.pop();
        st.insert(u, 2);
    }
    for u in graph.keys() {
        if st.get(u.as_str()).copied().unwrap_or(0) == 0 {
            dfs(u.as_str(), graph, &mut st, &mut stk, &mut cycs, &mut seen);
        }
    }
    cycs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check_schedule::{MetadataDep, MetadataPackage};

    fn committed_schedule() -> Schedule {
        Schedule::parse(include_str!("../../registries/schedule.toml")).unwrap()
    }

    type TestDepSpec<'a> = (&'a str, Option<&'a str>);

    /// The six §44.2 row-26 normal dependencies, as metadata edges.
    const SIX: &[TestDepSpec<'static>] = &[
        ("fchem-formulation", None),
        ("fchem-specimen", None),
        ("fchem-claim", None),
        ("fchem-admit", None),
        ("fchem-packs", None),
        ("fchem-runtime", None),
    ];
    type TestCrateEdges<'a> = (&'a str, &'a [TestDepSpec<'a>]);

    fn meta_from_edges(edges: &[TestCrateEdges<'_>]) -> WorkspaceMetadata {
        let mut members = Vec::new();
        let mut packages = Vec::new();
        for &(name, deps) in edges {
            let id = format!("{name} 0.1.0 (path+file:///ws/crates/{name})");
            members.push(id.clone());
            packages.push(MetadataPackage {
                id,
                name: name.to_string(),
                manifest_path: format!("/ws/crates/{name}/Cargo.toml"),
                dependencies: deps
                    .iter()
                    .map(|&(d, kind)| MetadataDep {
                        name: d.to_string(),
                        rename: None,
                        kind: kind.map(ToString::to_string),
                        path: None,
                    })
                    .collect(),
            });
        }
        WorkspaceMetadata {
            workspace_root: "/ws".to_string(),
            workspace_members: members,
            packages,
            resolve_nodes: vec![],
        }
    }

    #[test]
    fn downward_and_same_layer_acyclic_pass_while_upward_fails() {
        let sched = committed_schedule();
        let honest = meta_from_edges(&[
            ("fchem-elements", &[]),
            ("fchem-formula", &[("fchem-elements", None)]),
            ("fchem-molgraph", &[("fchem-formula", None)]),
            ("fchem-rung-gc", &[("fchem-molgraph", None)]),
            ("fchem-protocol", &[]),
            ("fchem-arena", &[("fchem-protocol", None)]),
            ("xtask", &[]),
        ]);
        assert!(evaluate_layers(&sched, &honest, &[]).is_ok());

        let upward = meta_from_edges(&[
            ("fchem-elements", &[("fchem-formula", None)]),
            ("fchem-formula", &[]),
        ]);
        let v_up = evaluate_layers(&sched, &upward, &[]);
        assert!(!v_up.is_ok() && v_up.has_rule(LayerRuleKind::UpwardEdge));
        let txt = v_up.to_string();
        assert!(
            txt.contains("fchem-elements")
                && txt.contains("L0")
                && txt.contains("fchem-formula")
                && txt.contains("L1")
        );
    }

    #[test]
    fn util_ci_rules_and_missing_layer_fail_closed() {
        let sched = committed_schedule();
        assert!(
            evaluate_layers(
                &sched,
                &meta_from_edges(&[("fchem-formula", &[("fchem-vv", None)]), ("fchem-vv", &[])]),
                &[]
            )
            .has_rule(LayerRuleKind::ForbiddenUtilOrCiDep)
        );
        assert!(
            evaluate_layers(
                &sched,
                &meta_from_edges(&[("fchem-formula", &[("xtask", None)]), ("xtask", &[])]),
                &[]
            )
            .has_rule(LayerRuleKind::ForbiddenUtilOrCiDep)
        );
        let util_ok = meta_from_edges(&[
            ("fchem-runtime", &[]),
            ("fchem-formulation", &[]),
            ("fchem-vv", SIX),
        ]);
        assert!(evaluate_layers(&sched, &util_ok, &[]).is_ok());
        assert!(
            evaluate_layers(
                &sched,
                &meta_from_edges(&[
                    ("fchem-molgraph", &[]),
                    ("fchem-vv", &[("fchem-molgraph", None)])
                ]),
                &[]
            )
            .has_rule(LayerRuleKind::UtilUndeclaredDep)
        );
        assert!(
            evaluate_layers(
                &sched,
                &meta_from_edges(&[
                    ("fchem-elements", &[]),
                    ("xtask", &[("fchem-elements", None)])
                ]),
                &[]
            )
            .has_rule(LayerRuleKind::CiFchemDep)
        );
        assert!(
            evaluate_layers(
                &sched,
                &meta_from_edges(&[("fchem-mystery-unlayered", &[])]),
                &[]
            )
            .has_rule(LayerRuleKind::MissingLayer)
        );
    }

    #[test]
    fn inv_wedge_01_core_on_gym_or_data_journeys_fails_while_cli_on_gym_passes() {
        let sched = committed_schedule();
        assert!(
            evaluate_layers(
                &sched,
                &meta_from_edges(&[
                    ("fchem-gym", &[]),
                    ("fchem-formula", &[("fchem-gym", Some("dev"))])
                ]),
                &[]
            )
            .has_rule(LayerRuleKind::CoreDependsOnGym)
        );
        assert!(
            evaluate_layers(
                &sched,
                &meta_from_edges(&[("fchem-gym", &[]), ("fchem-cli", &[("fchem-gym", None)])]),
                &[]
            )
            .is_ok()
        );
        let hit = JourneyRefHit {
            crate_name: "fchem-formula".to_string(),
            file: "src/lib.rs".to_string(),
            line: 12,
            snippet: r#"include_str!("../../data/journeys/j-b-01-network/recipe.toml")"#
                .to_string(),
        };
        assert!(
            evaluate_layers(&sched, &meta_from_edges(&[("fchem-formula", &[])]), &[hit])
                .has_rule(LayerRuleKind::CoreReadsJourneys)
        );
    }
}
