//! Bounded authored finite-support declarations. No distribution is fitted.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Read};

use fchem_elements::codec::{self, Canonical, Decoder, Encoder, Id, IdKind};
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode};
use fchem_formulation::{InputKind, QuantityInput};
use fchem_polymer::ambiguity::{MAX_AMBIGUITY_POPULATIONS, MAX_AMBIGUITY_RECORDS};
use fchem_polymer::{
    AmbiguityArchitecture, FiniteMwdSupport, MomentConstraint, MwdAmbiguitySet, MwdMoment,
    PopulationExclusion, PopulationPoint,
};

pub(super) const MAX_INPUT_BYTES: usize = 64 * 1024;
const MAX_LINES: usize = 512;
const MAX_LINE_BYTES: usize = 2048;
const MAX_FIELD_BYTES: usize = 512;
const MAX_MOMENTS: usize = MAX_AMBIGUITY_RECORDS;

/// Raw-document identity deliberately includes whitespace, comments, source
/// kinds and point labels that are outside the kernel's model-set identity.
struct AuthoredDocument(String);
struct AuthoredDocumentKind;

impl IdKind for AuthoredDocumentKind {
    const KIND: &'static str = "ambiguity-gel-document";
}

impl Canonical for AuthoredDocument {
    type Kind = AuthoredDocumentKind;
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.str_field(&self.0);
    }

    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let document: String = decoder.field()?;
        if document.len() > MAX_INPUT_BYTES {
            return Err(codec::malformed(
                "authored ambiguity document exceeds 64 KiB",
            ));
        }
        Ok(Self(document))
    }
}

pub(super) fn document_id(document: &str) -> Option<String> {
    (document.len() <= MAX_INPUT_BYTES)
        .then(|| Id::of(&AuthoredDocument(document.to_owned())).to_string())
}

/// Keep the original typed code when construction reaches the polymer kernel.
#[derive(Debug)]
pub(super) enum InputError {
    Input(Refusal),
    Polymer(fchem_polymer::Refusal),
}

impl From<Refusal> for InputError {
    fn from(value: Refusal) -> Self {
        Self::Input(value)
    }
}
impl From<fchem_polymer::Refusal> for InputError {
    fn from(value: fchem_polymer::Refusal) -> Self {
        Self::Polymer(value)
    }
}
impl InputError {
    fn at_line(mut self, line: usize) -> Self {
        let reason = match &mut self {
            Self::Input(error) => &mut error.reason,
            Self::Polymer(error) => &mut error.reason,
        };
        *reason = format!("input line {line}: {reason}");
        self
    }
}

type Result<T> = std::result::Result<T, InputError>;

fn invalid(reason: impl Into<String>) -> InputError {
    Refusal::new(
        RefusalCode::SourceUnresolved,
        reason,
        "Supply a bounded fchem.ambiguity-gel.input.v1 document with two explicitly finite joint supports, sourced moment intervals, an exact group ratio, and the independent Cartesian-family premise. Use --help for the row grammar; no distribution is inferred from moments alone.",
    )
    .into()
}

/// Read at most the allowed payload plus one byte, including from stdin.
pub(super) fn read_document(reader: impl Read) -> Result<String> {
    let mut bytes = Vec::new();
    reader
        .take((MAX_INPUT_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| invalid(format!("cannot read input: {error}")))?;
    if bytes.len() > MAX_INPUT_BYTES {
        return Err(invalid("input document exceeds 64 KiB"));
    }
    String::from_utf8(bytes).map_err(|_| invalid("input document must be UTF-8"))
}

pub(super) fn read(path: &str) -> Result<String> {
    if path.is_empty() || path.len() > 4096 {
        return Err(invalid("input path must contain 1..=4096 bytes"));
    }
    if path == "-" {
        read_document(io::stdin().lock())
    } else {
        let file = std::fs::File::open(path)
            .map_err(|error| invalid(format!("cannot open input: {error}")))?;
        read_document(file)
    }
}

struct PopulationRow {
    mass: Rational,
    functionality: u32,
    point: PopulationPoint,
    source: String,
}

struct MomentRow {
    moment: MwdMoment,
    kind: String,
    value: QuantityInput,
}

struct ArchitectureRow {
    architecture: AmbiguityArchitecture,
    kind: String,
    arms: Option<u32>,
    source: String,
}

#[derive(Default)]
struct FamilyRows {
    declaration: Option<(String, String)>,
    architecture: Option<ArchitectureRow>,
    support: Option<(String, String)>,
    populations: BTreeMap<String, PopulationRow>,
    coordinates: BTreeSet<(Rational, u32)>,
    moments: BTreeMap<String, MomentRow>,
    exclusions: BTreeMap<String, String>,
}

pub(super) struct AuthoredInput {
    pub(super) run: String,
    pub(super) a: MwdAmbiguitySet,
    pub(super) b: MwdAmbiguitySet,
    pub(super) group_ratio: QuantityInput,
    pub(super) cartesian_premise: String,
    pub(super) conversion: Option<QuantityInput>,
    metadata: String,
}

impl AuthoredInput {
    /// Original document and every authored row, including excluded states.
    pub(super) fn metadata_json(&self) -> &str {
        &self.metadata
    }
}

fn once<T>(slot: &mut Option<T>, value: T, name: &str) -> Result<()> {
    if slot.replace(value).is_some() {
        return Err(invalid(format!("duplicate {name} declaration")));
    }
    Ok(())
}
fn insert<T>(map: &mut BTreeMap<String, T>, key: &str, value: T, name: &str) -> Result<()> {
    if map.insert(key.into(), value).is_some() {
        return Err(invalid(format!("duplicate {name} identifier {key:?}")));
    }
    Ok(())
}
fn needed<T>(value: Option<T>, name: &str) -> Result<T> {
    value.ok_or_else(|| invalid(format!("missing {name} declaration")))
}
fn fields(row: &[&str], expected: usize) -> Result<()> {
    if row.len() != expected {
        return Err(invalid(format!(
            "{} requires {expected} nonempty fields",
            row.first().unwrap_or(&"row")
        )));
    }
    Ok(())
}
fn side(value: &str) -> Result<usize> {
    match value {
        "a" => Ok(0),
        "b" => Ok(1),
        _ => Err(invalid("family must be a or b")),
    }
}
fn q(value: &str) -> Result<Rational> {
    Ok(value.parse()?)
}
fn whole(value: &str) -> Result<u32> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(invalid(
            "functionality and star arms require unsigned integers",
        ));
    }
    value
        .parse()
        .map_err(|_| invalid("functionality or arm count exceeds the unsigned integer domain"))
}
fn sourced(lo: &str, hi: &str, kind: &str, source: &str) -> Result<QuantityInput> {
    let bounds = RationalInterval::new(q(lo)?, q(hi)?)?;
    Ok(match kind {
        "specification" => QuantityInput::specified(bounds, source)?,
        "measurement" => QuantityInput::measured(bounds, source)?,
        "illustrative" => QuantityInput::illustrative(bounds, source)?,
        "derived" => QuantityInput::derived(bounds, source)?,
        _ => {
            return Err(invalid(
                "quantity kind must be specification, measurement, illustrative or derived",
            ));
        }
    })
}
fn moment(value: &str) -> Result<MwdMoment> {
    match value {
        "mn" => Ok(MwdMoment::Mn),
        "mw" => Ok(MwdMoment::Mw),
        "mz" => Ok(MwdMoment::Mz),
        "number-functionality" => Ok(MwdMoment::NumberFunctionality),
        "group-functionality" => Ok(MwdMoment::GroupFunctionality),
        _ => Err(invalid(
            "moment must be mn, mw, mz, number-functionality or group-functionality",
        )),
    }
}

pub(super) fn parse(document: &str) -> Result<AuthoredInput> {
    if document.len() > MAX_INPUT_BYTES {
        return Err(invalid("input document exceeds 64 KiB"));
    }
    let (mut schema, mut run, mut group_ratio, mut product, mut conversion) =
        (None, None, None, None, None);
    let mut families = [FamilyRows::default(), FamilyRows::default()];
    for (index, line) in document.lines().enumerate() {
        if index >= MAX_LINES || line.len() > MAX_LINE_BYTES {
            return Err(invalid("input exceeds 512 lines or 2048 bytes per line"));
        }
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let row: Vec<_> = line.split('|').map(str::trim).collect();
        let result = (|| -> Result<()> {
            if row
                .iter()
                .any(|field| field.is_empty() || field.len() > MAX_FIELD_BYTES)
            {
                return Err(invalid(
                    "every field must contain 1..=512 bytes and be nonblank",
                ));
            }
            match row[0] {
                "schema" => {
                    fields(&row, 2)?;
                    if row[1] != "fchem.ambiguity-gel.input.v1" {
                        return Err(invalid("unsupported authored ambiguity schema"));
                    }
                    once(&mut schema, (), "schema")?;
                }
                "run" => {
                    fields(&row, 2)?;
                    once(&mut run, row[1].to_owned(), "run")?;
                }
                "family" => {
                    fields(&row, 4)?;
                    once(
                        &mut families[side(row[1])?].declaration,
                        (row[2].to_owned(), row[3].to_owned()),
                        "family",
                    )?;
                }
                "architecture" => {
                    let family = side(row.get(1).copied().unwrap_or(""))?;
                    let kind = row.get(2).copied().unwrap_or("");
                    let (architecture, arms, source) = if kind == "star" {
                        fields(&row, 5)?;
                        let arms = whole(row[3])?;
                        (AmbiguityArchitecture::Star { arms }, Some(arms), row[4])
                    } else {
                        fields(&row, 4)?;
                        let architecture = match kind {
                            "linear" => AmbiguityArchitecture::Linear,
                            "branched" => AmbiguityArchitecture::Branched,
                            "network-precursor" => AmbiguityArchitecture::NetworkPrecursor,
                            _ => return Err(invalid("unsupported ambiguity architecture")),
                        };
                        (architecture, None, row[3])
                    };
                    once(
                        &mut families[family].architecture,
                        ArchitectureRow {
                            architecture,
                            kind: kind.into(),
                            arms,
                            source: source.into(),
                        },
                        "architecture",
                    )?;
                }
                "support" => {
                    fields(&row, 4)?;
                    once(
                        &mut families[side(row[1])?].support,
                        (row[2].to_owned(), row[3].to_owned()),
                        "finite joint support premise",
                    )?;
                }
                "population" => {
                    fields(&row, 6)?;
                    let family = &mut families[side(row[1])?];
                    if family.populations.len() >= MAX_AMBIGUITY_POPULATIONS {
                        return Err(invalid(
                            "each family permits at most eight authored populations",
                        ));
                    }
                    let mass = q(row[3])?;
                    let functionality = whole(row[4])?;
                    let point = PopulationPoint::new(mass, functionality)?;
                    if !family.coordinates.insert((mass, functionality)) {
                        return Err(invalid(
                            "duplicate joint molar-mass/functionality population",
                        ));
                    }
                    insert(
                        &mut family.populations,
                        row[2],
                        PopulationRow {
                            mass,
                            functionality,
                            point,
                            source: row[5].into(),
                        },
                        "population",
                    )?;
                }
                "moment" => {
                    fields(&row, 8)?;
                    let family = &mut families[side(row[1])?];
                    if family.moments.len() >= MAX_MOMENTS {
                        return Err(invalid(
                            "each family permits at most twelve moment declarations",
                        ));
                    }
                    insert(
                        &mut family.moments,
                        row[2],
                        MomentRow {
                            moment: moment(row[3])?,
                            kind: row[3].into(),
                            value: sourced(row[4], row[5], row[6], row[7])?,
                        },
                        "moment",
                    )?;
                }
                "exclude" => {
                    fields(&row, 4)?;
                    let family = &mut families[side(row[1])?];
                    if family.exclusions.len() >= MAX_AMBIGUITY_POPULATIONS {
                        return Err(invalid("each family permits at most eight exclusions"));
                    }
                    insert(
                        &mut family.exclusions,
                        row[2],
                        row[3].to_owned(),
                        "exclusion",
                    )?;
                }
                "group-ratio" => {
                    fields(&row, 4)?;
                    let value = sourced(row[1], row[1], row[2], row[3])?;
                    if value.bounds().lo() <= Rational::ZERO {
                        return Err(invalid("the exact A/B group ratio must be positive"));
                    }
                    if !(Rational::new(1, 50)?..=Rational::integer(50))
                        .contains(&value.bounds().lo())
                    {
                        return Err(invalid(format!(
                            "a group ratio of {} is outside 1/50 to 50; write an index of 105 as 1.05, or as 100/105 if family b holds the isocyanate",
                            row[1]
                        )));
                    }
                    once(&mut group_ratio, value, "group ratio")?;
                }
                "family-product" => {
                    fields(&row, 4)?;
                    if row[1] != "independent-cartesian" {
                        return Err(invalid(
                            "family-product must explicitly be independent-cartesian",
                        ));
                    }
                    once(
                        &mut product,
                        (row[2].to_owned(), row[3].to_owned()),
                        "Cartesian-family premise",
                    )?;
                }
                "conversion" => {
                    fields(&row, 4)?;
                    let value = sourced(row[1], row[1], row[2], row[3])?;
                    if value.bounds().lo() < Rational::ZERO || value.bounds().hi() > Rational::ONE {
                        return Err(invalid("the exact A-group conversion must lie in [0,1]"));
                    }
                    once(&mut conversion, value, "conversion")?;
                }
                name => return Err(invalid(format!("unknown authored ambiguity row {name:?}"))),
            }
            Ok(())
        })();
        result.map_err(|error| error.at_line(index + 1))?;
    }
    needed(schema, "schema")?;
    let run = needed(run, "run")?;
    let group_ratio = needed(group_ratio, "group ratio")?;
    let (product_source, cartesian_premise) = needed(product, "Cartesian-family premise")?;
    // Check the complete row schema before either polytope is solved.
    for (index, family) in families.iter().enumerate() {
        let label = if index == 0 { "a" } else { "b" };
        if family.declaration.is_none()
            || family.architecture.is_none()
            || family.support.is_none()
            || family.populations.is_empty()
        {
            return Err(invalid(format!(
                "family {label} needs its family declaration, architecture, finite joint support premise and populations"
            )));
        }
        if family.moments.len().saturating_add(family.exclusions.len()) > MAX_AMBIGUITY_RECORDS {
            return Err(invalid(format!(
                "family {label} exceeds twelve combined moment and exclusion records"
            )));
        }
        for id in family.exclusions.keys() {
            if !family.populations.contains_key(id) {
                return Err(invalid(format!(
                    "exclusion names unknown population {id:?} in family {label}"
                )));
            }
        }
    }
    let [a_rows, b_rows] = families;
    let document_id = document_id(document).expect("document byte bound checked before parsing");
    let metadata = format!(
        "{{\"schema\":\"fchem.ambiguity-gel.input.v1\",\"run\":{},\"document_id\":{},\"document_identity_scope\":\"all-original-utf8-bytes\",\"family_set_identity_scope\":\"canonical-core-declarations\",\"document\":{},\"families\":[{},{}],\"group_ratio\":{},\"family_product\":{{\"kind\":\"independent-cartesian\",\"source\":{},\"premise\":{}}},\"conversion\":{}}}",
        string(&run),
        string(&document_id),
        string(document),
        family_json("a", &a_rows),
        family_json("b", &b_rows),
        sourced_json(&group_ratio),
        string(&product_source),
        string(&cartesian_premise),
        conversion
            .as_ref()
            .map_or_else(|| "null".into(), sourced_json),
    );
    Ok(AuthoredInput {
        run,
        a: compile_family(a_rows)?,
        b: compile_family(b_rows)?,
        group_ratio,
        cartesian_premise,
        conversion,
        metadata,
    })
}

fn compile_family(rows: FamilyRows) -> Result<MwdAmbiguitySet> {
    let architecture = needed(rows.architecture, "architecture")?;
    let (source, premise) = needed(rows.support, "finite joint support premise")?;
    let support = FiniteMwdSupport::new(
        rows.populations.values().map(|row| row.point).collect(),
        architecture.architecture,
        source,
        premise,
    )?;
    let constraints = rows
        .moments
        .values()
        .map(|row| {
            MomentConstraint::new(
                row.moment,
                row.value.bounds(),
                row.value.source().to_owned(),
            )
        })
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let exclusions = rows
        .exclusions
        .into_iter()
        .map(|(id, source)| PopulationExclusion::new(rows.populations[&id].point, source))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(MwdAmbiguitySet::from_declarations(
        support,
        constraints,
        exclusions,
    )?)
}

fn family_json(side: &str, rows: &FamilyRows) -> String {
    let (name, source) = rows.declaration.as_ref().expect("required family checked");
    let architecture = rows
        .architecture
        .as_ref()
        .expect("required architecture checked");
    let (support_source, premise) = rows.support.as_ref().expect("required support checked");
    let populations = rows
        .populations
        .iter()
        .map(|(id, row)| {
            format!(
                "{{\"id\":{},\"molar_mass_g_mol\":{},\"functionality\":{},\"source\":{}}}",
                string(id),
                string(&row.mass.to_string()),
                row.functionality,
                string(&row.source),
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let moments = rows
        .moments
        .iter()
        .map(|(id, row)| {
            format!(
                "{{\"id\":{},\"moment\":{},\"value\":{}}}",
                string(id),
                string(&row.kind),
                sourced_json(&row.value),
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let exclusions = rows
        .exclusions
        .iter()
        .map(|(id, source)| {
            format!(
                "{{\"population_id\":{},\"source\":{}}}",
                string(id),
                string(source),
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"side\":{},\"name\":{},\"source\":{},\"architecture\":{{\"kind\":{},\"arms\":{},\"source\":{}}},\"finite_joint_support\":{{\"source\":{},\"premise\":{},\"populations\":[{}]}},\"moments\":[{}],\"exclusions\":[{}]}}",
        string(side),
        string(name),
        string(source),
        string(&architecture.kind),
        architecture
            .arms
            .map_or_else(|| "null".into(), |value| value.to_string()),
        string(&architecture.source),
        string(support_source),
        string(premise),
        populations,
        moments,
        exclusions,
    )
}

fn sourced_json(value: &QuantityInput) -> String {
    let kind = match value.kind() {
        InputKind::Command => "command",
        InputKind::Specification => "specification",
        InputKind::Measurement => "measurement",
        InputKind::Illustrative => "illustrative",
        InputKind::Derived => "derived",
    };
    format!(
        "{{\"lo\":{},\"hi\":{},\"kind\":{},\"source\":{}}}",
        string(&value.bounds().lo().to_string()),
        string(&value.bounds().hi().to_string()),
        string(kind),
        string(value.source()),
    )
}

fn string(value: &str) -> String {
    let mut out = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            character if character <= '\u{1f}' => {
                use std::fmt::Write;
                let _ = write!(out, "\\u{:04x}", u32::from(character));
            }
            character => out.push(character),
        }
    }
    out.push('"');
    out
}

pub(super) const HELP: &str = r#"--input PATH|- reads a user-authored UTF-8 document from a file or stdin. Blank lines and whole-line # comments are ignored; fields are separated by | and cannot contain |. At most 64 KiB, 512 lines, 2048 bytes/line and 512 bytes/field; each family has at most 8 populations and 12 combined moment/exclusion records. Scientific kernel work limits also apply. All numbers are exact finite decimals, integers or ratios; no exponents, nonfinite values or midpoint choices.
schema | fchem.ambiguity-gel.input.v1
run | RUN_LABEL
family | a/b | FAMILY_LABEL | SOURCE
architecture | a/b | linear/branched/network-precursor | SOURCE
architecture | a/b | star | ARM_COUNT | SOURCE
support | a/b | SOURCE | EXHAUSTIVE_FINITE_JOINT_SUPPORT_PREMISE
population | a/b | POPULATION_ID | MOLAR_MASS_G_MOL | FUNCTIONALITY | SOURCE
moment | a/b | CONSTRAINT_ID | mn/mw/mz/number-functionality/group-functionality | LOW | HIGH | KIND | SOURCE
exclude | a/b | POPULATION_ID | SOURCE
group-ratio | EXACT_N_A_OVER_N_B | KIND | SOURCE
family-product | independent-cartesian | SOURCE | CARTESIAN_FAMILY_PREMISE
conversion | EXACT_P_A | KIND | SOURCE
Declare each family, architecture and support once. Supply at least one distinct joint population per family; its unknown nonnegative number fractions sum to one. Moments and exclusions are optional; several independently sourced constraints on the same moment may have different IDs. Every exclusion must name a declared population. Every source and premise is mandatory for its row. KIND is specification, measurement, illustrative or derived; labels alone confer no admission authority. Conversion is optional and must be an exact point; its attainable range also respects p_B=(N_A/N_B)p_A. Mn, Mw and Mz are in g/mol; functionality moments are dimensionless, with group-functionality=E[f²]/E[f]. Architecture and finite support are declared assumptions, never inferred from the moment values. A zero possible reactive-group denominator refuses rather than inventing a functionality. Success and refusal are one JSON record. Successfully read bounded documents retain their original text and full document identity even on refusal; unreadable, non-UTF-8 or oversized payloads are omitted. The document identity covers all original UTF-8 bytes, including source kinds, point labels, comments and spacing; family set identities cover only canonical kernel declarations. Authored input is marked input_mode=authored and synthetic=null: its empirical or synthetic status is not inferred. Results remain Estimated and unadmitted; no parametric distribution, physical model error or cure-time law is fitted."#;
