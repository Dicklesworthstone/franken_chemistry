//! Polymer graphs and distributions are separate inputs (§13.4, BD-038 and BD-039).
//! For GPC use the browser calculator's positional text format. Never fit a distribution to its moments.

pub(crate) mod inspect;
pub(crate) mod solution;
pub(crate) mod uptake;

use fchem_elements::{Rational, RationalInterval};
use fchem_polymer::{CalibrationBasis, FCHEM_IO_MWD_INVALID, GpcTrace, Mwd, MwdBasis, MwdForm};

use crate::envelope::{Outcome, Refused};
use crate::json;
use crate::sources::{Sources, unread};

pub(crate) const USAGE: &str = "fchem polymer mwd FILE|- [--below-g-mol MASS] [--against FILE|-]";
const LAYOUT: &str = "Start with lowercase number or weight and the slice unit (g/mol, kDa or kg/mol). Without a unit, masses are in g/mol. Name the calibration on line 2. Separate each mass and relative amount with a space or tab. Use increasing masses, with no logarithm.";
const LIMIT: usize = 256 * 1024;

fn invalid(what: impl Into<String>, fix: &str) -> Refused {
    Refused::typed(FCHEM_IO_MWD_INVALID, what, fix)
}

fn polymer_error(r: fchem_polymer::Refusal) -> Refused {
    Refused::typed(r.code.as_str(), r.reason, r.next_actions.join(" "))
}

fn arithmetic(r: fchem_elements::Refusal) -> Refused {
    Refused::typed(r.code.as_str(), r.reason, r.next_actions.join(" "))
}

/// Match the calculator's unsigned decimal syntax, including a final decimal point.
fn decimal(word: &str, field: &str) -> Result<Rational, Refused> {
    let (whole, frac) = word.split_once('.').unwrap_or((word, ""));
    if word.len() > 256
        || whole.is_empty()
        || frac.len() > 12
        || !whole.bytes().all(|b| b.is_ascii_digit())
        || !frac.bytes().all(|b| b.is_ascii_digit())
    {
        let fix = if word.starts_with('-') {
            "Check the sign and baseline in the source. A mass must be positive and an amount may be zero."
        } else {
            "Write plain decimals with a point and up to 12 places (500.5). Omit commas and exponents. Separate mass and amount with a space or tab. Put the unit on line 1 only."
        };
        return Err(invalid(format!("{field} needs a nonnegative decimal"), fix));
    }
    word.strip_suffix('.')
        .unwrap_or(word)
        .parse()
        .map_err(arithmetic)
}

/// Detect a row even when its magnitudes would overflow or its decimals use commas or exponents.
/// Keep names such as E100 and PS 123 valid. Match the terminal reader in web/src/calculate.ts.
fn numeric_token(word: &str) -> bool {
    word.bytes().enumerate().all(|(i, c)| {
        c.is_ascii_digit() || b"+.,/-".contains(&c) || (i > 0 && matches!(c, b'e' | b'E'))
    })
}

type Shares = [Rational; 2];
const NONE: Shares = [Rational::ZERO; 2];

/// Positive slices, with cumulative number and mass on the same sorted support.
/// The two normalizations differ. A weight amount w represents w/M chains.
struct Curve {
    rows: Vec<(Rational, Shares)>,
    totals: Shares,
}

impl Curve {
    fn new(trace: &GpcTrace, basis: MwdBasis) -> fchem_elements::Result<Self> {
        let mut sums = NONE;
        let mut rows = Vec::new();
        for (mass, amount) in trace.points().filter(|p| p.1 != Rational::ZERO) {
            let pair = match basis {
                MwdBasis::Number => [amount, mass.checked_mul(amount)?],
                MwdBasis::Weight => [amount.checked_div(mass)?, amount],
            };
            for (sum, add) in sums.iter_mut().zip(pair) {
                *sum = sum.checked_add(add)?;
            }
            rows.push((mass, sums));
        }
        Ok(Self { rows, totals: sums })
    }

    fn fractions(&self, [number, mass]: Shares) -> fchem_elements::Result<Shares> {
        Ok([
            number.checked_div(self.totals[0])?,
            mass.checked_div(self.totals[1])?,
        ])
    }

    fn below(&self, cutoff: Rational) -> fchem_elements::Result<String> {
        let n = self.rows.partition_point(|p| p.0 < cutoff);
        let [number, mass] = self.fractions(self.rows[..n].last().map_or(NONE, |p| p.1))?;
        Ok(format!(
            r#"{{"cutoff_g_mol":"{cutoff}","number_fraction":"{number}","mass_fraction":"{mass}"}}"#
        ))
    }

    /// For each adjacent pair u < v of distinct positive support masses, both
    /// strict fractions are constant on (u,v]. Evaluate at v *before* adding
    /// either v slice. Outside these intervals the two traces agree (0 or 1).
    fn compare(&self, other: &Self) -> fchem_elements::Result<[Leads; 2]> {
        let mut first = self.rows.iter().copied().peekable();
        let mut second = other.rows.iter().copied().peekable();
        let (mut a, mut b) = (NONE, NONE);
        let mut leads = [Leads::default(); 2];
        while let Some(limit) = first
            .peek()
            .into_iter()
            .chain(second.peek())
            .map(|p| p.0)
            .min()
        {
            for (i, record) in leads.iter_mut().enumerate() {
                record.consider(limit, a[i], b[i])?;
            }
            if let Some((_, pair)) = first.next_if(|p| p.0 == limit) {
                a = self.fractions(pair)?;
            }
            if let Some((_, pair)) = second.next_if(|p| p.0 == limit) {
                b = other.fractions(pair)?;
            }
        }
        Ok(leads)
    }
}

#[derive(Clone, Copy)]
struct Witness {
    cutoff: Rational,
    first: Rational,
    second: Rational,
    gap: Rational,
}

#[derive(Clone, Copy, Default)]
struct Leads {
    first: Option<Witness>,
    second: Option<Witness>,
}

impl Leads {
    fn consider(
        &mut self,
        cutoff: Rational,
        first: Rational,
        second: Rational,
    ) -> fchem_elements::Result<()> {
        let (slot, gap) = match first.cmp(&second) {
            std::cmp::Ordering::Equal => return Ok(()),
            std::cmp::Ordering::Greater => (&mut self.first, first.checked_sub(second)?),
            std::cmp::Ordering::Less => (&mut self.second, second.checked_sub(first)?),
        };
        // Ties retain the earliest positive support cutoff.
        if slot.is_none_or(|old| gap > old.gap) {
            *slot = Some(Witness {
                cutoff,
                first,
                second,
                gap,
            });
        }
        Ok(())
    }

    fn json(self) -> String {
        let order = match (self.first.is_some(), self.second.is_some()) {
            (false, false) => "equal",
            (true, false) => "first_never_lower",
            (false, true) => "second_never_lower",
            (true, true) => "crosses",
        };
        let lead = |key: &str, witness: Option<Witness>| {
            witness.map_or_else(String::new, |w| format!(
                r#","{key}":{{"cutoff_g_mol":"{}","first_fraction":"{}","second_fraction":"{}","gap":"{}"}}"#,
                w.cutoff, w.first, w.second, w.gap
            ))
        };
        format!(
            r#"{{"order":"{order}"{}{}}}"#,
            lead("first_leads", self.first),
            lead("second_leads", self.second)
        )
    }
}

fn pair(v: RationalInterval) -> String {
    format!(r#"{{"lo":"{}","hi":"{}"}}"#, v.lo(), v.hi())
}

pub(crate) fn mwd_options(flags: &[String]) -> Result<(Option<Rational>, Option<&str>), Refused> {
    let usage = |why| Refused::usage(why, format!("Usage: {USAGE}"));
    let (mut cutoff, mut against) = (None, None);
    for option in flags.chunks(2) {
        match option {
            [flag, raw] if flag == "--below-g-mol" && cutoff.is_none() => {
                // Unreadable options are CLI errors. A number outside the domain
                // and a malformed trace retain their typed chemistry refusals.
                if raw.len() > 256 {
                    return Err(usage("--below-g-mol exceeds 256 bytes"));
                }
                let mass = decimal(raw.strip_prefix('-').unwrap_or(raw), flag).map_err(|e| {
                    if e.code == FCHEM_IO_MWD_INVALID {
                        Refused::usage(
                            format!("cannot read this as a number: {raw:?} after {flag}"),
                            "Pass one nonnegative decimal in g/mol (for example 2000). Omit commas, exponents and unit suffixes.",
                        )
                    } else {
                        e
                    }
                })?;
                if raw.starts_with('-') || mass < Rational::integer(10) {
                    return Err(invalid(
                        "--below-g-mol needs a cutoff of at least 10 g/mol",
                        "Enter cutoffs in g/mol even for a trace in kDa. For 2 kDa use 2000.",
                    ));
                }
                cutoff = Some(mass);
            }
            [flag, file] if flag == "--against" && against.is_none() => {
                if file.starts_with("--") {
                    return Err(usage("--against needs a second trace"));
                }
                against = Some(file.as_str());
            }
            _ => {
                return Err(usage(
                    "expected one trace and at most one of each option with its value",
                ));
            }
        }
    }
    Ok((cutoff, against))
}

pub(crate) fn mwd(args: &[String], sources: &Sources) -> Outcome {
    let usage = |why| Refused::usage(why, format!("Usage: {USAGE}"));
    let Some((path, flags)) = args.split_first() else {
        return Err(usage("expected a GPC trace"));
    };
    if path == "--help" && flags.is_empty() {
        return Ok(format!(
            r#"{{"usage":"{USAGE}","input":{},"options":["--below-g-mol MASS counts chains and mass strictly below MASS in g/mol. A slice at MASS is excluded.","--against FILE|- compares all cutoffs on the same calibration. first is the original trace, second is the one after --against. Each lead shows the largest excess and a cutoff where it occurs. Use standard input once."]}}"#,
            json::string(LAYOUT)
        ));
    }
    let (cutoff, against) = mwd_options(flags)?;
    let first = read_trace(path, sources, cutoff)?;
    let comparison = if let Some(file) = against {
        let second = read_trace(file, sources, cutoff).map_err(|mut error| {
            error.what = format!("second trace (--against): {}", error.what);
            error
        })?;
        if first.standard != second.standard {
            return Err(invalid(
                "the two traces name different calibration standards",
                "Compare traces calibrated against the same standard. Check the spelling and units in the source records.",
            ));
        }
        let [number, mass] = first.curve.compare(&second.curve).map_err(arithmetic)?;
        format!(
            r#","comparison":{{"second":{{{}}},"number":{},"mass":{}}}"#,
            second.fields,
            number.json(),
            mass.json()
        )
    } else {
        String::new()
    };
    Ok(format!(
        r#"{{"schema":"fchem.mwd.v1","ok":true,{}{comparison}}}"#,
        first.fields
    ))
}

struct TraceReport {
    standard: String,
    fields: String,
    curve: Curve,
}

/// Both the exact distribution report and the solvent model read these same slices.
fn read_mwd<'a>(path: &str, sources: &'a Sources, usage: &str) -> Result<(Mwd, &'a str), Refused> {
    if path.starts_with("--") {
        return Err(Refused::usage(
            format!("unknown option {path}"),
            format!("Usage: {usage}"),
        ));
    }
    let text = sources.text(path).map_err(|e| unread(path, &e, LAYOUT))?;
    if text.len() > LIMIT {
        return Err(Refused::resource(
            "FCHEM-WK-BUDGET",
            "the GPC trace is larger than 256 KiB",
            "Use one complete trace up to 256 KiB.",
        ));
    }
    let mut lines = text.lines().map(str::trim);
    let mut header = lines.next().unwrap_or_default().split_whitespace();
    let basis = match header.next() {
        Some("number") => MwdBasis::Number,
        Some("weight") => MwdBasis::Weight,
        Some(word) => {
            let found: String = word.chars().take(32).collect();
            return Err(invalid(
                format!("expected number or weight on line 1, found {found:?}"),
                LAYOUT,
            ));
        }
        None => return Err(invalid("line 1 is missing the amount basis", LAYOUT)),
    };
    // A mass without a unit has always meant g/mol.
    let factor = match (header.next(), header.next()) {
        (None | Some("g/mol"), None) => Rational::ONE,
        (Some("kg/mol" | "kDa"), None) => Rational::integer(1000),
        _ => {
            return Err(invalid(
                "expected one slice unit after the basis on line 1",
                LAYOUT,
            ));
        }
    };
    let calibration = lines.next().unwrap_or_default();
    // A missing header would otherwise silently consume the first slice as the standard.
    if calibration.split_whitespace().all(numeric_token) {
        return Err(invalid(
            "line 2 needs a calibration standard before the first slice",
            "Name the standard (for example, polystyrene) on its own line after number or weight.",
        ));
    }
    if calibration.chars().any(char::is_control) {
        return Err(invalid(
            "control character in the calibration standard",
            LAYOUT,
        ));
    }
    let mut points = Vec::new();
    for (i, line) in lines.enumerate() {
        if line.is_empty() {
            continue;
        }
        let mut words = line.split_whitespace();
        let line_no = i + 3;
        let (Some(mass), Some(amount), None) = (words.next(), words.next(), words.next()) else {
            return Err(invalid(
                format!("expected a mass and an amount on line {line_no}"),
                "Separate the two numbers with a space or tab. Export a whitespace-delimited table without commas or semicolons.",
            ));
        };
        let mass = decimal(mass, &format!("molar mass on line {line_no}"))?;
        let grams = mass.checked_mul(factor).map_err(arithmetic)?;
        let amount = decimal(amount, &format!("amount on line {line_no}"))?;
        points.push((grams, amount, line_no));
    }
    // GpcTrace decides validity on g/mol. Add source locations only on refusal.
    let trace = GpcTrace::new(points.iter().map(|&(mass, amount, _)| (mass, amount)))
        .map_err(|r| {
            for ((mass, _, line), (next, _, next_line)) in points.iter().zip(points.iter().skip(1)) {
                if next <= mass {
                    return invalid(
                        format!("mass on line {next_line} must exceed the mass on line {line}"),
                        "Check duplicate slices. Sort rows by increasing mass, keeping each amount with its mass.",
                    );
                }
            }
            // Remove only the unit guess if that conversion has already happened.
            if factor != Rational::ONE
                && let Some(why) = r.reason.strip_suffix(" (likely kDa entered for g/mol)")
            {
                return invalid(why, "Check the source trace. The declared slice unit has already been converted to g/mol.");
            }
            polymer_error(r)
        })?;
    let mwd = Mwd::new(
        basis,
        MwdForm::Tabulated {
            trace,
            calibration: CalibrationBasis::Conventional(calibration.to_owned()),
        },
    )
    .map_err(polymer_error)?;
    Ok((mwd, calibration))
}

fn read_trace(
    path: &str,
    sources: &Sources,
    cutoff: Option<Rational>,
) -> Result<TraceReport, Refused> {
    let (mwd, calibration) = read_mwd(path, sources, USAGE)?;
    let basis = mwd.basis();
    let MwdForm::Tabulated { trace, .. } = mwd.form() else {
        return Err(Refused::internal("tabulated GPC input changed form"));
    };
    let curve = Curve::new(trace, basis).map_err(arithmetic)?;
    let below = match cutoff {
        Some(limit) => format!(r#","below":{}"#, curve.below(limit).map_err(arithmetic)?),
        None => String::new(),
    };
    let fields = format!(
        r#""basis":"{}","calibration":{},"slices":{},"mn":{},"mw":{},"dispersity":{},"unit":"g/mol"{below}"#,
        basis.name(),
        json::string(calibration),
        trace.points().count(),
        pair(mwd.mn()),
        pair(mwd.mw()),
        pair(mwd.dispersity())
    );
    Ok(TraceReport {
        standard: calibration.to_string(),
        fields,
        curve,
    })
}
