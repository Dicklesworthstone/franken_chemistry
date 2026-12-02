//! The §45.5 per-operation determinism rows as a `CONTRACT.md` declares them (BD-062.01, BD-062.02).
//!
//! A row is one line of the `## Determinism class` table: its Operation, Replay scope and Portability cells. The
//! replay scope's leading token is the declared scope (`cross-isa` > `same-isa` > `one-host` > `none`, INV-SUB-12); a
//! cell whose leading token is none of the four is unreadable and reads as `none` (the worker-law precedent: an
//! unreadable replay scope is `none`), and the row is flagged so a reader sees the gap (BD-604.03 owns the typed
//! reader).
//!
//! A row's stance toward `cross-isa` ([`CrossClaim`]): `Claimed` when the cell names `cross-isa` outright; `WouldBe`
//! when it is a would-be `cross-isa` declared `same-isa` (`DeterministicPerIsa`) on the single-ISA branch, either in the
//! cell ("… fails closed to same-isa …") or by the section's branch marker (a paragraph starting `Single-ISA branch`
//! that names `cross-isa`, `fails closed`, `same-isa`, `DeterministicPerIsa` and `OPEN-SUB-102`); `None` otherwise.
//! Prose scoped to some rows never covers the table.

/// A §45.5 replay scope, weakest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Scope {
    /// `none`.
    None,
    /// `one-host`.
    OneHost,
    /// `same-isa` (`DeterministicPerIsa`).
    SameIsa,
    /// `cross-isa`.
    CrossIsa,
}

impl Scope {
    /// Every scope, weakest first.
    pub const ALL: [Scope; 4] = [Scope::None, Scope::OneHost, Scope::SameIsa, Scope::CrossIsa];

    /// The registry token.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Scope::None => "none",
            Scope::OneHost => "one-host",
            Scope::SameIsa => "same-isa",
            Scope::CrossIsa => "cross-isa",
        }
    }

    /// Parse an exact token.
    #[must_use]
    pub fn parse(token: &str) -> Option<Scope> {
        Scope::ALL.into_iter().find(|s| s.token() == token)
    }

    /// The leading token of a replay-scope cell (backticks ignored), if it is one of the four.
    #[must_use]
    pub fn leading(cell: &str) -> Option<Scope> {
        let t = cell.trim_start().trim_start_matches('`');
        let word: String = t
            .chars()
            .take_while(|c| c.is_ascii_lowercase() || *c == '-')
            .collect();
        Scope::parse(&word)
    }
}

/// How a row stands toward `cross-isa`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CrossClaim {
    /// Nothing at `cross-isa`.
    None,
    /// `cross-isa` claimed outright.
    Claimed,
    /// A would-be `cross-isa` declared `same-isa` (`DeterministicPerIsa`) on the single-ISA branch.
    WouldBe,
}

/// One determinism row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetRow {
    /// 1-based line in `CONTRACT.md`.
    pub line: usize,
    /// The Operation cell.
    pub operation: String,
    /// The Replay scope cell.
    pub replay: String,
    /// The Portability cell (empty when the table has none).
    pub portability: String,
    /// The whole row line (owners are read from it, BD-062.01).
    pub text: String,
    /// The leading scope token, if readable.
    pub declared: Option<Scope>,
    /// Its stance toward `cross-isa`.
    pub cross: CrossClaim,
}

impl DetRow {
    /// The scope the row is judged at: the declared token, or `none` when unreadable (fail-closed).
    #[must_use]
    pub fn scope(&self) -> Scope {
        self.declared.unwrap_or(Scope::None)
    }

    /// The first backticked span of the Operation cell (a stable short name for log stages), else the cell.
    #[must_use]
    pub fn short_op(&self) -> String {
        self.operation
            .split('`')
            .nth(1)
            .filter(|s| !s.is_empty())
            .unwrap_or(&self.operation)
            .to_owned()
    }
}

/// True for the BD-062.02 branch marker paragraph (see the module docs).
#[must_use]
pub fn is_branch_marker(text: &str) -> bool {
    text.trim_start().starts_with("Single-ISA branch")
        && [
            "cross-isa",
            "fails closed",
            "same-isa",
            "DeterministicPerIsa",
            "OPEN-SUB-102",
        ]
        .iter()
        .all(|k| text.contains(k))
}

/// Split a Markdown table line into cells (a `|` inside backticks is not a separator).
#[must_use]
pub fn split_cells(line: &str) -> Vec<String> {
    let inner = line.trim().trim_start_matches('|');
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    let (mut cells, mut cur, mut tick) = (Vec::new(), String::new(), false);
    for c in inner.chars() {
        match c {
            '`' => {
                tick = !tick;
                cur.push(c);
            }
            '|' if !tick => cells.push(std::mem::take(&mut cur).trim().to_owned()),
            _ => cur.push(c),
        }
    }
    cells.push(cur.trim().to_owned());
    cells
}

/// The parsed section: rows plus whether the branch marker is present.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DetSection {
    /// True when the section has a `## Determinism class` heading.
    pub present: bool,
    /// True when the branch marker paragraph is present.
    pub branch_marker: bool,
    /// The rows in table order.
    pub rows: Vec<DetRow>,
}

/// Parse a contract's `## Determinism class` section.
#[must_use]
pub fn parse(contract: &str) -> DetSection {
    let lines: Vec<&str> = contract.lines().collect();
    let Some(start) = lines
        .iter()
        .position(|l| l.trim_end() == "## Determinism class")
    else {
        return DetSection::default();
    };
    let body: Vec<&str> = lines[start + 1..]
        .iter()
        .take_while(|l| !l.starts_with("## "))
        .copied()
        .collect();
    let mut paragraphs = Vec::new();
    let mut cur = String::new();
    for l in &body {
        if l.trim().is_empty() || l.starts_with('|') {
            if !cur.is_empty() {
                paragraphs.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push_str(l);
            cur.push('\n');
        }
    }
    paragraphs.push(cur);
    let branch = paragraphs.iter().any(|p| is_branch_marker(p));
    let mut rows = Vec::new();
    let mut cols: Option<(usize, Option<usize>)> = None;
    for (i, l) in body.iter().enumerate() {
        if !l.starts_with('|') {
            cols = None;
            continue;
        }
        let cells = split_cells(l);
        if cells.first().is_some_and(|c| c == "Operation") {
            cols = cells
                .iter()
                .position(|c| c == "Replay scope")
                .map(|r| (r, cells.iter().position(|c| c == "Portability")));
            continue;
        }
        let Some((rp, pt)) = cols else { continue };
        if cells
            .iter()
            .all(|c| c.chars().all(|ch| ch == '-' || ch == ':'))
        {
            continue;
        }
        let replay = cells.get(rp).cloned().unwrap_or_default();
        let declared = Scope::leading(&replay);
        let fails_closed = replay.contains("fails closed to") && replay.contains("same-isa");
        let mentions = replay.contains("cross-isa");
        let cross = match declared {
            Some(Scope::CrossIsa) if fails_closed || branch => CrossClaim::WouldBe,
            Some(Scope::CrossIsa) => CrossClaim::Claimed,
            Some(Scope::SameIsa) if fails_closed => CrossClaim::WouldBe,
            Some(Scope::SameIsa) => CrossClaim::None,
            _ if mentions && (fails_closed || branch) => CrossClaim::WouldBe,
            _ if mentions => CrossClaim::Claimed,
            _ => CrossClaim::None,
        };
        rows.push(DetRow {
            line: start + 2 + i,
            operation: cells.first().cloned().unwrap_or_default(),
            replay,
            portability: pt.and_then(|p| cells.get(p).cloned()).unwrap_or_default(),
            text: (*l).to_owned(),
            declared,
            cross,
        });
    }
    DetSection {
        present: true,
        branch_marker: branch,
        rows,
    }
}

/// The FrankenSim owners a row names: `fs-<name>` / `fs_<name>` tokens at a word start, normalised to `fs-<name>`
/// (`fs_math::det` names `fs-math`). BD-062.01's [U] default reads owners from an evidence-reference column; no table
/// has one yet (BD-604.01), so the whole row is read.
#[must_use]
pub fn owners(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 3 <= b.len() {
        let start_ok =
            i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_' || b[i - 1] == b'-');
        if start_ok && b[i] == b'f' && b[i + 1] == b's' && (b[i + 2] == b'-' || b[i + 2] == b'_') {
            let mut j = i + 3;
            while j < b.len()
                && (b[j].is_ascii_lowercase()
                    || b[j].is_ascii_digit()
                    || b[j] == b'_'
                    || b[j] == b'-')
            {
                j += 1;
            }
            let name = text[i + 3..j]
                .trim_end_matches(['-', '_'])
                .replace('_', "-");
            if !name.is_empty() {
                let owner = format!("fs-{name}");
                if !out.contains(&owner) {
                    out.push(owner);
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(prose: &str, rows: &[(&str, &str)]) -> String {
        let mut s = format!(
            "# c\n\n## Determinism class\n\n{prose}\n\n| Operation | Numerical semantics | Bound provenance | Replay scope | \
             Stochastic estimand | Portability |\n|---|---|---|---|---|---|\n"
        );
        for (op, r) in rows {
            s.push_str(&format!(
                "| {op} | ExactValue | Proof | {r} | none | shown: rch x86_64 |\n"
            ));
        }
        s.push_str("\n## Next\n");
        s
    }

    /// The same cases as `xtask`'s `rows_classify_claimed_would_be_and_honest` (the two copies stay in step).
    #[test]
    fn classification_cases() {
        let rows = [
            ("`a`", "`cross-isa`"),
            (
                "`b`",
                "cross-isa (fails closed to same-isa until OPEN-SUB-102)",
            ),
            (
                "`c`",
                "same-isa (cross-isa declared; fails closed to same-isa until OPEN-SUB-102)",
            ),
            ("`d`", "none; `cross-isa` for the derivation"),
            ("`e`", "as fs-evidence declares"),
            ("`f`", "one-host"),
        ];
        let got: Vec<(Option<Scope>, CrossClaim)> = parse(&table("Per operation.", &rows))
            .rows
            .iter()
            .map(|r| (r.declared, r.cross))
            .collect();
        assert_eq!(
            got,
            vec![
                (Some(Scope::CrossIsa), CrossClaim::Claimed),
                (Some(Scope::CrossIsa), CrossClaim::WouldBe),
                (Some(Scope::SameIsa), CrossClaim::WouldBe),
                (Some(Scope::None), CrossClaim::Claimed),
                (None, CrossClaim::None),
                (Some(Scope::OneHost), CrossClaim::None),
            ]
        );
        let marker = "Single-ISA branch (BD-062.02; OPEN-SUB-102): each `cross-isa` here fails closed to `same-isa` \
                      (`DeterministicPerIsa`).";
        let s = parse(&table(marker, &rows));
        assert!(s.branch_marker);
        assert_eq!(s.rows[0].cross, CrossClaim::WouldBe);
        assert_eq!(s.rows[3].cross, CrossClaim::WouldBe);
        // Prose scoped to some rows (fchem-registry's BD-055 note) does not cover the table.
        let scoped = "The two BD-055 rows' \"cross-isa\" fails closed to `same-isa` / `DeterministicPerIsa` on the \
                      OPEN-SUB-102 single-ISA branch.";
        let s = parse(&table(scoped, &rows));
        assert!(!s.branch_marker);
        assert_eq!(s.rows[0].cross, CrossClaim::Claimed);
        assert_eq!(s.rows[4].scope(), Scope::None, "unreadable reads as none");
    }

    #[test]
    fn owners_are_word_start_fs_tokens() {
        assert_eq!(
            owners("| `x` | uses fs_math::det, fs-ivl and `fs-thermochem` | offs-x | fs_matdb |"),
            vec!["fs-ivl", "fs-matdb", "fs-math", "fs-thermochem"]
        );
        assert!(owners("no owners; refs-x; fchem-fs-y").is_empty());
    }
}
