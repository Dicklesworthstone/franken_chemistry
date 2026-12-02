//! The M0 requirement value and its reader (BD-066.01, BD-066.03; §25.2, §39.11).
//!
//! §39.11's first refusal-journey stage parses the product question to a requirement in `fchem-arena`, or in
//! `fchem-claim` before the arena exists. At M0 there is no arena and no free-text parsing: the requirement is
//! written as structured data (a task file in the S-expression view of §25.2) that carries the product question
//! verbatim as its `source`, and this reader turns it into a [`Requirement`]. The reader never reads the source text
//! for meaning: what the requirement asks is its `horizon` clause.
//!
//! Grammar (one top-level form; `;` starts a comment that runs to the end of the line):
//!
//! ```text
//! (task <TaskId>
//!   (mode <word>)
//!   (source "<the product question, verbatim>")
//!   (horizon <Horizon>)
//!   [(use-temperature-k <rational>)]          ; the use temperature asked about, in K
//!   [(tested-temperatures-k <rational>+)]     ; the temperatures the offered evidence was taken at, in K
//!   (owner-input <name> unset <OPEN-id>)*     ; or (owner-input <name> set "<value>")
//!   (requirement <form>+)+                    ; §25.2 atoms; each names at least one (obs …)
//!   (counter-requirement <form>+)*)
//! Horizon ::= over-time | never | time-to-event | (years <rational>) | (months <rational>)
//!           | (after-exposure <RouteId>)
//! ```
//!
//! Every horizon but `after-exposure` is a field-time horizon. An unknown clause, a repeated singular clause, a
//! malformed value, or a requirement atom with no observable is refused with a [`RequirementError`] (fail-closed: a
//! clause this reader cannot place is never ignored). [`Requirement::render`] writes the canonical form, which reads
//! back to the same value.

use std::fmt;
use std::fmt::Write as _;

use fchem_elements::Rational;

use super::plan::{ProtocolId, quote};

/// A requirement file this reader refuses: what is wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequirementError(pub String);

impl fmt::Display for RequirementError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "requirement file: {}", self.0)
    }
}

impl std::error::Error for RequirementError {}

fn bad(msg: impl Into<String>) -> RequirementError {
    RequirementError(msg.into())
}

/// An S-expression: a bare word, a quoted string, or a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Form {
    Word(String),
    Text(String),
    List(Vec<Form>),
}

impl Form {
    fn word(&self) -> Option<&str> {
        match self {
            Self::Word(w) => Some(w),
            _ => None,
        }
    }

    /// The canonical text: single spaces, strings quoted.
    pub fn render(&self) -> String {
        match self {
            Self::Word(w) => w.clone(),
            Self::Text(t) => quote(t),
            Self::List(items) => {
                let inner: Vec<String> = items.iter().map(Self::render).collect();
                format!("({})", inner.join(" "))
            }
        }
    }
}

fn read_forms(text: &str) -> Result<Vec<Form>, RequirementError> {
    let chars: Vec<char> = text.chars().collect();
    let mut pos = 0;
    let mut stack: Vec<Vec<Form>> = vec![Vec::new()];
    while pos < chars.len() {
        let c = chars[pos];
        match c {
            ';' => {
                while pos < chars.len() && chars[pos] != '\n' {
                    pos += 1;
                }
            }
            c if c.is_whitespace() => pos += 1,
            '(' => {
                stack.push(Vec::new());
                pos += 1;
            }
            ')' => {
                if stack.len() < 2 {
                    return Err(bad("an unmatched `)`"));
                }
                let done = stack.pop().unwrap_or_default();
                if let Some(top) = stack.last_mut() {
                    top.push(Form::List(done));
                }
                pos += 1;
            }
            '"' => {
                pos += 1;
                let mut s = String::new();
                loop {
                    let Some(&c) = chars.get(pos) else {
                        return Err(bad("an unterminated string"));
                    };
                    pos += 1;
                    match c {
                        '"' => break,
                        '\\' => match chars.get(pos) {
                            Some(&e @ ('"' | '\\')) => {
                                s.push(e);
                                pos += 1;
                            }
                            _ => return Err(bad("a string escape other than \\\" or \\\\")),
                        },
                        // A line break or other control character: refused, so every accepted string renders
                        // back and reads to itself.
                        c if c.is_control() => {
                            return Err(bad(
                                "a string spanning lines or holding a control character",
                            ));
                        }
                        c => s.push(c),
                    }
                }
                if let Some(top) = stack.last_mut() {
                    top.push(Form::Text(s));
                }
            }
            _ => {
                let start = pos;
                while pos < chars.len()
                    && !chars[pos].is_whitespace()
                    && !matches!(chars[pos], '(' | ')' | '"' | ';')
                {
                    pos += 1;
                }
                let word: String = chars[start..pos].iter().collect();
                if !word.is_ascii() {
                    return Err(bad(format!(
                        "the bare word `{word}` is not ASCII (quote text)"
                    )));
                }
                if let Some(top) = stack.last_mut() {
                    top.push(Form::Word(word));
                }
            }
        }
    }
    if stack.len() != 1 {
        return Err(bad("an unclosed `(`"));
    }
    Ok(stack.pop().unwrap_or_default())
}

/// What the requirement asks about time (§39.8, §39.10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Horizon {
    /// "over time".
    OverTime,
    /// "never".
    Never,
    /// The time until an event (tack onset) at the use conditions.
    TimeToEvent,
    /// A span of years.
    Years(Rational),
    /// A span of months.
    Months(Rational),
    /// At the end of a declared exposure route: a checkpoint, not a field time.
    AfterExposure(String),
}

impl Horizon {
    /// Whether the horizon asks a field-time (service-life) statement: every horizon but `AfterExposure`.
    pub fn is_field_time(&self) -> bool {
        !matches!(self, Self::AfterExposure(_))
    }

    /// The canonical clause body.
    pub fn render(&self) -> String {
        match self {
            Self::OverTime => "over-time".into(),
            Self::Never => "never".into(),
            Self::TimeToEvent => "time-to-event".into(),
            Self::Years(q) => format!("(years {q})"),
            Self::Months(q) => format!("(months {q})"),
            Self::AfterExposure(route) => format!("(after-exposure {route})"),
        }
    }

    fn parse(form: &Form) -> Result<Self, RequirementError> {
        let span = |items: &[Form], what: &str| -> Result<Rational, RequirementError> {
            match items {
                [Form::Word(_), Form::Word(q)] => positive(q, what),
                _ => Err(bad(format!("`({what} <rational>)` takes one value"))),
            }
        };
        match form {
            Form::Word(w) => match w.as_str() {
                "over-time" => Ok(Self::OverTime),
                "never" => Ok(Self::Never),
                "time-to-event" => Ok(Self::TimeToEvent),
                other => Err(bad(format!("unknown horizon `{other}`"))),
            },
            Form::List(items) => match items.first().and_then(Form::word) {
                Some("years") => span(items, "years").map(Self::Years),
                Some("months") => span(items, "months").map(Self::Months),
                Some("after-exposure") => match items.as_slice() {
                    [_, Form::Word(route)] => Ok(Self::AfterExposure(route.clone())),
                    _ => Err(bad("`(after-exposure <RouteId>)` takes one route")),
                },
                _ => Err(bad(format!("unknown horizon `{}`", form.render()))),
            },
            Form::Text(_) => Err(bad("a horizon is not a string")),
        }
    }
}

fn positive(text: &str, what: &str) -> Result<Rational, RequirementError> {
    let q: Rational = text
        .parse()
        .map_err(|_| bad(format!("{what}: `{text}` is not an exact rational")))?;
    if q > Rational::ZERO {
        Ok(q)
    } else {
        Err(bad(format!("{what}: `{text}` is not positive")))
    }
}

/// An owner input the requirement depends on: set, or unset with the OPEN item that tracks it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OwnerInputStatus {
    Unset { open: String },
    Set(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnerInput {
    pub name: String,
    pub status: OwnerInputStatus,
}

/// An observable a requirement atom reads: `(obs [ProtocolId] <key> [:after <RouteId>])` (§25.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observable {
    pub protocol: Option<ProtocolId>,
    pub key: String,
    pub after: Option<String>,
}

/// A parsed requirement (M0).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Requirement {
    task: String,
    mode: String,
    source: String,
    horizon: Horizon,
    use_temperature_k: Option<Rational>,
    tested_temperatures_k: Vec<Rational>,
    owner_inputs: Vec<OwnerInput>,
    requirements: Vec<Vec<Form>>,
    counters: Vec<Vec<Form>>,
    observables: Vec<Observable>,
}

fn observables_in(form: &Form, out: &mut Vec<Observable>) -> Result<(), RequirementError> {
    let Form::List(items) = form else {
        return Ok(());
    };
    if items.first().and_then(Form::word) == Some("obs") {
        let mut rest: Vec<&str> = Vec::new();
        for item in &items[1..] {
            rest.push(
                item.word()
                    .ok_or_else(|| bad(format!("`{}` is not an observable", form.render())))?,
            );
        }
        let (protocol, rest) = match rest.split_first() {
            Some((first, tail)) if first.starts_with("PROT-") => (
                Some(
                    ProtocolId::parse(first)
                        .ok_or_else(|| bad(format!("`{first}` is not a protocol id")))?,
                ),
                tail,
            ),
            _ => (None, rest.as_slice()),
        };
        let (key, after) = match rest {
            [key] => (*key, None),
            [key, ":after", route] => (*key, Some((*route).to_owned())),
            _ => {
                return Err(bad(format!(
                    "`{}` is not `(obs [ProtocolId] <key> [:after <RouteId>])`",
                    form.render()
                )));
            }
        };
        out.push(Observable {
            protocol,
            key: key.to_owned(),
            after,
        });
        return Ok(());
    }
    for item in items {
        observables_in(item, out)?;
    }
    Ok(())
}

fn one<'a>(
    slot: &mut Option<&'a [Form]>,
    items: &'a [Form],
    name: &str,
) -> Result<(), RequirementError> {
    if slot.replace(items).is_some() {
        Err(bad(format!("`({name} …)` appears twice")))
    } else {
        Ok(())
    }
}

impl Requirement {
    /// Read a requirement file.
    ///
    /// # Errors
    /// Anything outside the grammar above.
    pub fn parse(text: &str) -> Result<Self, RequirementError> {
        let forms = read_forms(text)?;
        let [Form::List(task)] = forms.as_slice() else {
            return Err(bad("the file must hold exactly one `(task …)` form"));
        };
        let (Some("task"), Some(Form::Word(id))) = (task.first().and_then(Form::word), task.get(1))
        else {
            return Err(bad("the form is not `(task <TaskId> …)`"));
        };
        let (mut mode, mut source, mut horizon, mut use_t, mut tested) =
            (None, None, None, None, None);
        let mut owner_inputs: Vec<OwnerInput> = Vec::new();
        let mut requirements = Vec::new();
        let mut counters = Vec::new();
        for clause in &task[2..] {
            let Form::List(items) = clause else {
                return Err(bad(format!("`{}` is not a clause", clause.render())));
            };
            let name = items
                .first()
                .and_then(Form::word)
                .ok_or_else(|| bad(format!("`{}` has no clause name", clause.render())))?;
            let args = &items[1..];
            match name {
                "mode" => one(&mut mode, args, name)?,
                "source" => one(&mut source, args, name)?,
                "horizon" => one(&mut horizon, args, name)?,
                "use-temperature-k" => one(&mut use_t, args, name)?,
                "tested-temperatures-k" => one(&mut tested, args, name)?,
                "owner-input" => {
                    let input = match args {
                        [Form::Word(n), Form::Word(s), Form::Word(open)]
                            if s == "unset" && open.starts_with("OPEN-") =>
                        {
                            OwnerInput {
                                name: n.clone(),
                                status: OwnerInputStatus::Unset { open: open.clone() },
                            }
                        }
                        [Form::Word(n), Form::Word(s), Form::Text(v)]
                            if s == "set" && !v.trim().is_empty() =>
                        {
                            OwnerInput {
                                name: n.clone(),
                                status: OwnerInputStatus::Set(v.clone()),
                            }
                        }
                        _ => {
                            return Err(bad(format!(
                                "`{}` is not `(owner-input <name> unset <OPEN-id>)` or `(owner-input <name> set \
                                 \"<value>\")`",
                                clause.render()
                            )));
                        }
                    };
                    if owner_inputs.iter().any(|o| o.name == input.name) {
                        return Err(bad(format!("owner input `{}` appears twice", input.name)));
                    }
                    owner_inputs.push(input);
                }
                "requirement" | "counter-requirement" => {
                    if args.is_empty() {
                        return Err(bad(format!("`({name})` is empty")));
                    }
                    if name == "requirement" {
                        requirements.push(args.to_vec());
                    } else {
                        counters.push(args.to_vec());
                    }
                }
                other => return Err(bad(format!("unknown clause `({other} …)`"))),
            }
        }
        let mode = match mode {
            Some([Form::Word(m)]) => m.clone(),
            Some(_) => return Err(bad("`(mode <word>)` takes one word")),
            None => return Err(bad("no `(mode …)` clause")),
        };
        let source = match source {
            Some([Form::Text(s)]) if !s.trim().is_empty() => s.clone(),
            Some(_) => return Err(bad("`(source \"…\")` takes one non-empty string")),
            None => return Err(bad("no `(source \"…\")` clause")),
        };
        let horizon = match horizon {
            Some([h]) => Horizon::parse(h)?,
            Some(_) => return Err(bad("`(horizon …)` takes one horizon")),
            None => return Err(bad("no `(horizon …)` clause")),
        };
        let use_temperature_k = match use_t {
            Some([Form::Word(q)]) => Some(positive(q, "use-temperature-k")?),
            Some(_) => return Err(bad("`(use-temperature-k <rational>)` takes one value")),
            None => None,
        };
        let tested_temperatures_k = match tested {
            Some([]) => return Err(bad("`(tested-temperatures-k)` is empty")),
            Some(values) => values
                .iter()
                .map(|v| match v {
                    Form::Word(q) => positive(q, "tested-temperatures-k"),
                    _ => Err(bad("tested temperatures are rationals")),
                })
                .collect::<Result<Vec<_>, _>>()?,
            None => Vec::new(),
        };
        if requirements.is_empty() {
            return Err(bad("no `(requirement …)` clause"));
        }
        let mut observables = Vec::new();
        for atoms in &requirements {
            let before = observables.len();
            for atom in atoms {
                observables_in(atom, &mut observables)?;
            }
            if observables.len() == before {
                return Err(bad(
                    "a `(requirement …)` clause observes nothing (no `(obs …)`)",
                ));
            }
        }
        Ok(Self {
            task: id.clone(),
            mode,
            source,
            horizon,
            use_temperature_k,
            tested_temperatures_k,
            owner_inputs,
            requirements,
            counters,
            observables,
        })
    }

    pub fn task(&self) -> &str {
        &self.task
    }

    pub fn mode(&self) -> &str {
        &self.mode
    }

    /// The product question, verbatim; never read for meaning.
    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn horizon(&self) -> &Horizon {
        &self.horizon
    }

    pub fn use_temperature_k(&self) -> Option<Rational> {
        self.use_temperature_k
    }

    pub fn tested_temperatures_k(&self) -> &[Rational] {
        &self.tested_temperatures_k
    }

    /// The lowest tested temperature, if any was stated.
    pub fn lowest_tested_k(&self) -> Option<Rational> {
        self.tested_temperatures_k.iter().copied().min()
    }

    pub fn owner_inputs(&self) -> &[OwnerInput] {
        &self.owner_inputs
    }

    /// The observables the requirement atoms read, in order.
    pub fn observables(&self) -> &[Observable] {
        &self.observables
    }

    /// The canonical text; [`Requirement::parse`] reads it back to an equal value.
    pub fn render(&self) -> String {
        let mut out = format!(
            "(task {}\n  (mode {})\n  (source {})\n  (horizon {})",
            self.task,
            self.mode,
            quote(&self.source),
            self.horizon.render()
        );
        if let Some(t) = self.use_temperature_k {
            let _ = write!(out, "\n  (use-temperature-k {t})");
        }
        if !self.tested_temperatures_k.is_empty() {
            let temps: Vec<String> = self
                .tested_temperatures_k
                .iter()
                .map(ToString::to_string)
                .collect();
            let _ = write!(out, "\n  (tested-temperatures-k {})", temps.join(" "));
        }
        for o in &self.owner_inputs {
            let _ = match &o.status {
                OwnerInputStatus::Unset { open } => {
                    write!(out, "\n  (owner-input {} unset {open})", o.name)
                }
                OwnerInputStatus::Set(v) => {
                    write!(out, "\n  (owner-input {} set {})", o.name, quote(v))
                }
            };
        }
        for (name, clauses) in [
            ("requirement", &self.requirements),
            ("counter-requirement", &self.counters),
        ] {
            for atoms in clauses {
                let inner: Vec<String> = atoms.iter().map(Form::render).collect();
                let _ = write!(out, "\n  ({name} {})", inner.join(" "));
            }
        }
        out.push_str(")\n");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "; a comment\n(task TASK-X-01\n  (mode bounds-only)\n  (source \"Won't \\\"get\\\" sticky\")\n  \
                        (horizon over-time)\n  (owner-input thresholds unset OPEN-OWN-11)\n  (requirement (atom a (<= \
                        (obs probe_tack_work :after E) W_max)))\n  (counter-requirement soft-feel-window))\n";

    fn with(from: &str, to: &str) -> String {
        assert!(BASE.contains(from), "{from}");
        BASE.replace(from, to)
    }

    #[test]
    fn the_base_file_reads_and_renders_canonically() {
        let r = Requirement::parse(BASE).unwrap();
        assert_eq!(r.task(), "TASK-X-01");
        assert_eq!(r.source(), "Won't \"get\" sticky");
        assert_eq!(r.horizon(), &Horizon::OverTime);
        assert!(r.horizon().is_field_time());
        assert_eq!(
            r.observables(),
            [Observable {
                protocol: None,
                key: "probe_tack_work".into(),
                after: Some("E".into())
            }]
        );
        assert_eq!(r.owner_inputs().len(), 1);
        let text = r.render();
        assert_eq!(Requirement::parse(&text).unwrap(), r);
        assert_eq!(Requirement::parse(&text).unwrap().render(), text);
    }

    #[test]
    fn every_horizon_reads_and_only_after_exposure_is_not_field_time() {
        for (h, want, field) in [
            ("never", Horizon::Never, true),
            ("time-to-event", Horizon::TimeToEvent, true),
            ("(years 5)", Horizon::Years(Rational::integer(5)), true),
            (
                "(months 3/2)",
                Horizon::Months("3/2".parse().unwrap()),
                true,
            ),
            (
                "(after-exposure E)",
                Horizon::AfterExposure("E".into()),
                false,
            ),
        ] {
            let r = Requirement::parse(&with("(horizon over-time)", &format!("(horizon {h})")))
                .unwrap();
            assert_eq!(
                (r.horizon(), r.horizon().is_field_time()),
                (&want, field),
                "{h}"
            );
            assert_eq!(Requirement::parse(&r.render()).unwrap(), r);
        }
    }

    #[test]
    fn temperatures_and_protocol_observables_read_exactly() {
        let text = with(
            "(horizon over-time)",
            "(horizon time-to-event)\n (use-temperature-k 298.15) (tested-temperatures-k 383.15 358.15)",
        )
        .replace("(obs probe_tack_work", "(obs PROT-TACK-01 probe_tack_work");
        let r = Requirement::parse(&text).unwrap();
        assert_eq!(r.use_temperature_k(), Some("5963/20".parse().unwrap()));
        assert_eq!(r.lowest_tested_k(), Some("7163/20".parse().unwrap()));
        assert_eq!(
            r.observables()[0].protocol.as_ref().map(ProtocolId::as_str),
            Some("PROT-TACK-01")
        );
        assert_eq!(Requirement::parse(&r.render()).unwrap(), r);
    }

    #[test]
    fn malformed_files_are_refused_never_ignored() {
        for (from, to) in [
            ("(horizon over-time)", ""),
            ("(horizon over-time)", "(horizon soon)"),
            ("(horizon over-time)", "(horizon (years 0))"),
            ("(horizon over-time)", "(horizon (years -1))"),
            ("(horizon over-time)", "(horizon over-time) (horizon never)"),
            ("(horizon over-time)", "(horizon over-time) (purpose \"x\")"),
            (
                "(horizon over-time)",
                "(horizon over-time) (use-temperature-k hot)",
            ),
            (
                "(horizon over-time)",
                "(horizon over-time) (tested-temperatures-k)",
            ),
            ("(mode bounds-only)", ""),
            ("(source \"Won't \\\"get\\\" sticky\")", "(source \"  \")"),
            ("(source \"Won't \\\"get\\\" sticky\")", "(source unquoted)"),
            ("unset OPEN-OWN-11", "unset OWN-11"),
            (
                "unset OPEN-OWN-11",
                "unset OPEN-OWN-11) (owner-input thresholds unset OPEN-OWN-10",
            ),
            ("(obs probe_tack_work :after E)", "W_min"),
            (
                "(obs probe_tack_work :after E)",
                "(obs probe_tack_work :before E)",
            ),
            (
                "(obs probe_tack_work :after E)",
                "(obs PROT-tack-1 probe_tack_work)",
            ),
            ("(task TASK-X-01", "(job TASK-X-01"),
            (
                "(counter-requirement soft-feel-window))",
                "(counter-requirement soft-feel-window)",
            ),
            (
                "(counter-requirement soft-feel-window))",
                "(counter-requirement soft-feel-window)))",
            ),
            ("Won't", "Won't\n"),
            ("Won't", "Won't\t"),
        ] {
            assert!(
                Requirement::parse(&with(from, to)).is_err(),
                "{from} -> {to}"
            );
        }
        assert!(Requirement::parse(&format!("{BASE}{BASE}")).is_err());
        assert!(Requirement::parse("").is_err());
    }
}
