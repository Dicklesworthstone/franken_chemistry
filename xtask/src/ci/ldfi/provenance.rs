//! Provenance-Semiring derivation DAG and exact minimal cut-set enumeration (FW-72.01;
//! Alien Graveyard §8.9 & §13.13 LDFI).

use std::collections::BTreeSet;

/// Atomic provenance leaf category mapped to a deterministic fault injector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AtomKind {
    SealDigest,
    JourneyTimestamp,
    RegistryEntry,
    GrantBit,
    GateEvidence,
    CloseReason,
    UndeclaredReadProbe,
}

impl AtomKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SealDigest => "SealDigest",
            Self::JourneyTimestamp => "JourneyTimestamp",
            Self::RegistryEntry => "RegistryEntry",
            Self::GrantBit => "GrantBit",
            Self::GateEvidence => "GateEvidence",
            Self::CloseReason => "CloseReason",
            Self::UndeclaredReadProbe => "UndeclaredReadProbe",
        }
    }
}

/// One atomic support leaf in a gate/claim provenance derivation.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ProvAtom {
    id: String,
    kind: AtomKind,
    target: String,
}

impl ProvAtom {
    #[must_use]
    pub fn new(id: impl Into<String>, kind: AtomKind, target: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            kind,
            target: target.into(),
        }
    }

    #[must_use] pub fn id(&self) -> &str { &self.id }
    #[must_use] pub const fn kind(&self) -> AtomKind { self.kind }
    #[must_use] pub fn target(&self) -> &str { &self.target }
}

/// Monotone positive boolean (PosBool provenance semiring) support formula.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProvExpr {
    Atom(usize),
    And(Vec<ProvExpr>),
    Or(Vec<ProvExpr>),
}

/// Bounded minimal cut-set enumeration result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CutEnumeration {
    cuts: Vec<BTreeSet<usize>>,
    truncated: bool,
}

impl CutEnumeration {
    #[must_use] pub fn cuts(&self) -> &[BTreeSet<usize>] { &self.cuts }
    #[must_use] pub const fn truncated(&self) -> bool { self.truncated }
}

fn minimize_family(mut sets: Vec<BTreeSet<usize>>, max_k: usize) -> Vec<BTreeSet<usize>> {
    sets.retain(|s| !s.is_empty() && s.len() <= max_k);
    sets.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
    sets.dedup();
    let mut minimal: Vec<BTreeSet<usize>> = Vec::new();
    for s in sets {
        if !minimal.iter().any(|m| m.is_subset(&s)) {
            minimal.push(s);
        }
    }
    minimal
}

fn eval_cuts(expr: &ProvExpr, max_k: usize, limit: usize, truncated: &mut bool) -> Vec<BTreeSet<usize>> {
    match expr {
        ProvExpr::Atom(a) => {
            if max_k == 0 {
                return Vec::new();
            }
            let mut s = BTreeSet::new();
            s.insert(*a);
            vec![s]
        }
        ProvExpr::And(children) => {
            // Breaking ANY required child breaks the AND.
            let mut all = Vec::new();
            for ch in children {
                all.extend(eval_cuts(ch, max_k, limit, truncated));
            }
            let mut m = minimize_family(all, max_k);
            if m.len() > limit {
                *truncated = true;
                m.truncate(limit);
            }
            m
        }
        ProvExpr::Or(children) => {
            // Must break EVERY redundant branch to break an OR.
            if children.is_empty() {
                return Vec::new();
            }
            let mut acc: Vec<BTreeSet<usize>> = vec![BTreeSet::new()];
            for ch in children {
                let c_cuts = eval_cuts(ch, max_k, limit, truncated);
                let mut next = Vec::new();
                'outer: for cur in &acc {
                    for add in &c_cuts {
                        let mut merged = cur.clone();
                        merged.extend(add.iter().copied());
                        if merged.len() <= max_k {
                            next.push(merged);
                            if next.len() > limit.saturating_mul(4).max(64) {
                                *truncated = true;
                                break 'outer;
                            }
                        }
                    }
                }
                acc = minimize_family(next, max_k);
                if acc.len() > limit {
                    *truncated = true;
                    acc.truncate(limit);
                }
            }
            acc
        }
    }
}

/// Enumerate all minimal cut sets of `expr` up to cardinality `max_k`, capping output at
/// `max_cuts` and setting `truncated = true` if the budget was hit (never silently dropping).
#[must_use]
pub fn enumerate_minimal_cuts(expr: &ProvExpr, max_k: usize, max_cuts: usize) -> CutEnumeration {
    let mut truncated = false;
    let cuts = eval_cuts(expr, max_k, max_cuts, &mut truncated);
    CutEnumeration { cuts, truncated }
}
