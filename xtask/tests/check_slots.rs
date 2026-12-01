//! G-RUNG-09 slot-registry lint (BD-048.05; plan §12.4, §12.7, §50.2): unit, planted, honest, control and metamorphic
//! arms, plus the parent's end-to-end run over this workspace, logged as §56.0 JSON lines (bead `BD-048.05`, crate
//! `fchem-claim`, journey null, stage `slot-registry`; printed, and written to `<CARGO_TARGET_TMPDIR>/check_slots.jsonl`).
//!
//! Green proves: the matching logic on hand-built lists; boundary discovery enumerates a type returned from a
//! module-level `pub fn` or a `register_slot*` entry point whether or not it is marked; the three planted arms (an
//! orphan output type, an unresolved consumer, an unmarked boundary type) each fail with their own rule on a
//! hand-built workspace on disk; the honest toy workspace and the empty-workspace control pass; adding a `SlotSpec`
//! for an orphan turns it green and removing it turns it red; this workspace's registry passes.
//! Green does NOT prove: that a catalogue law exists in the FrankenSim source (declared data, checked by crate and pin
//! only); anything about real rung crates (none exists at M0, so the workspace run exercises the consumer arm only);
//! that the check is wired into `xtask`'s dispatcher or a CI entrypoint (this file includes the module directly).

use xtask::registry_toml;

#[path = "../src/check_slots.rs"]
#[allow(dead_code)]
mod check_slots;

use check_slots::{
    Admission, Law, Registry, RungCrate, Slot, SlotRule, Workspace, evaluate, peel_return_type,
    scan_rung_sources,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const PIN: &str = "dca8bbb841e4f1303660983800cd6b8f6343fa16";
const LAW: &str = "fs-material::visco::TemperatureShift";

// ---------------------------------------------------------------------------------------------------------------
// §56.0 lines (docs/delivery/LOG_SCHEMA.md).

fn git_rev() -> String {
    match std::env::var("FCHEM_GIT_REV") {
        Ok(rev)
            if rev.len() == 40 && rev.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) =>
        {
            rev
        }
        _ => "unrecorded".to_owned(),
    }
}

fn rfc3339_now() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after 1970");
    let secs = now.as_secs();
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        rem / 3_600,
        rem / 60 % 60,
        rem % 60,
        now.subsec_millis()
    )
}

fn jstr(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// One non-journey line for `arm`: `PASS` when the lint did what the arm expects (a planted arm's lint fails).
fn log_arm(
    arm: &str,
    started: Instant,
    inputs: &[(&str, &[u8])],
    lint_exit: i32,
    findings: &[String],
) {
    let inputs: Vec<String> = inputs
        .iter()
        .map(|(name, bytes)| {
            format!(
                "{}:{}",
                jstr(name),
                jstr(&xtask::journey::b3::digest(bytes))
            )
        })
        .collect();
    let run = std::env::var("FCHEM_RUN_ID")
        .unwrap_or_else(|_| format!("xtask-check-slots-{}", std::process::id()));
    let findings: Vec<String> = findings.iter().map(|f| jstr(f)).collect();
    let line = format!(
        "{{\"ts\":{},\"run\":{},\"bead\":\"BD-048.05\",\"journey\":null,\"stage\":\"slot-registry\",\
         \"crate\":\"fchem-claim\",\"git_rev\":{},\"inputs\":{{{}}},\"outcome\":\"PASS\",\"refusal\":null,\
         \"colour\":null,\"grants\":[],\"policy\":null,\"budget\":{{\"wall_s\":3600,\"rss_mib\":16384,\"cores\":8}},\
         \"elapsed_ms\":{},\"arm\":{},\"lint_exit\":{lint_exit},\"findings\":[{}]}}",
        jstr(&rfc3339_now()),
        jstr(&run),
        jstr(&git_rev()),
        inputs.join(","),
        started.elapsed().as_millis(),
        jstr(arm),
        findings.join(",")
    );
    println!("{line}");
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("check_slots.jsonl");
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .expect("open log");
    std::io::Write::write_all(&mut file, format!("{line}\n").as_bytes()).expect("write log");
}

// ---------------------------------------------------------------------------------------------------------------
// Hand-built workspaces on disk.

const CLAIM_MANIFEST: &str = "[package]\nname = \"fchem-claim\"\nversion = \"0.1.0\"\n";

fn root_manifest(members: &[&str]) -> String {
    let members: Vec<String> = members.iter().map(|m| format!("    \"{m}\",")).collect();
    format!(
        "[workspace]\nresolver = \"3\"\nmembers = [\n{}\n]\n\n[workspace.dependencies]\n\
         fs-qty = {{ git = \"https://github.com/Dicklesworthstone/frankensim\", rev = \"{PIN}\" }}\n",
        members.join("\n")
    )
}

fn law_block(id: &str) -> String {
    format!(
        "[[law]]\nid = \"{id}\"\nversion = \"frankensim@{PIN}\"\nunit_semantics = \"K\"\nsource = \"fixture\"\n"
    )
}

fn slot_block(parameter: &str, consumer: &str) -> String {
    format!(
        "[[slot]]\nslot = \"{consumer}::{parameter}\"\nconsumer = \"{consumer}\"\nconsumer_version = \"frankensim@{PIN}\"\n\
         consumer_unit_semantics = \"K\"\nkind = \"absolute-temperature\"\nsemantics = \"scalar\"\n\
         mandatory_axes = []\ncheaper_nulls = []\nmonotone_maps = []\n"
    )
}

fn admission_block(parameter: &str, output: &str) -> String {
    format!(
        "[[admission]]\nslot = \"{LAW}::{parameter}\"\nrung = \"fchem-rung-toy\"\noutput = \"{output}\"\n\
         method_card = \"mc-toy\"\nversion = \"1\"\nverdicts = [\"pending\"]\n"
    )
}

fn registry_text(blocks: &[String]) -> String {
    format!("schema = \"fchem.slots.v1\"\n\n{}", blocks.join("\n"))
}

/// A fresh workspace under `CARGO_TARGET_TMPDIR` named for `arm` and this process; `rung` is the toy rung crate's
/// `src/lib.rs` (no rung crate when `None`).
fn workspace(arm: &str, registry: &str, rung: Option<&str>) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("check-slots-{}", std::process::id()))
        .join(arm);
    let claim = root.join("crates/fchem-claim");
    std::fs::create_dir_all(claim.join("data")).expect("mkdir");
    std::fs::write(claim.join("Cargo.toml"), CLAIM_MANIFEST).expect("write");
    std::fs::write(claim.join("data/slots.toml"), registry).expect("write");
    let mut members = vec!["crates/fchem-claim"];
    if let Some(source) = rung {
        let dir = root.join("crates/fchem-rung-toy");
        std::fs::create_dir_all(dir.join("src")).expect("mkdir");
        std::fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"fchem-rung-toy\"\nversion = \"0.1.0\"\n",
        )
        .expect("write");
        std::fs::write(dir.join("src/lib.rs"), source).expect("write");
        members.push("crates/fchem-rung-toy");
    }
    std::fs::write(root.join("Cargo.toml"), root_manifest(&members)).expect("write");
    root
}

/// Run the lint through its CLI; returns the exit code and the finding lines (`<rule> <subject>`).
fn lint(root: &Path) -> (i32, Vec<String>) {
    let args = vec![
        "--workspace-root".to_owned(),
        root.display().to_string(),
        "--json".to_owned(),
    ];
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = check_slots::run_cli(&args, &mut out, &mut err).expect("lint runs");
    let (_, _, findings) = check_slots::check(root, None).expect("check");
    let lines = findings
        .iter()
        .map(|f| format!("{} {}", f.rule.code(), f.subject))
        .collect();
    let json = String::from_utf8(out).expect("utf-8");
    assert!(json.starts_with("{\"gate\":\"G-RUNG-09\""), "{json}");
    (code, lines)
}

const MARKED_SOURCE: &str = "\
//! A toy rung.

// fchem:rung-output
/// The toy output.
#[derive(Debug)]
pub struct ToyOutput {
    pub value: f64,
}

pub fn run(input: f64) -> Result<ToyOutput, String> {
    Ok(ToyOutput { value: input })
}
";

const UNMARKED_SOURCE: &str = "\
pub struct ToyRaw(pub f64);

pub fn register_slots() -> Vec<ToyRaw> {
    Vec::new()
}
";

// ---------------------------------------------------------------------------------------------------------------
// Unit arms.

/// Green proves the return-type peeling the boundary scan relies on.
#[test]
fn peel_return_type_strips_wrappers_references_and_tuples() {
    let cases: [(&str, &[&str]); 13] = [
        ("Result<NetworkOut, Refusal>", &["NetworkOut"]),
        ("Option<Box<crate::out::GelPoint>>", &["GelPoint"]),
        ("&'a Vec<Tg>", &["Tg"]),
        ("&mut ToyOutput", &["ToyOutput"]),
        ("(A, Vec<B>)", &["A", "B"]),
        ("impl Iterator<Item = Mc>", &["Mc"]),
        ("()", &[]),
        ("f64", &["f64"]),
        (
            "std::sync::Arc<fchem_claim::slot::SlotClaim>",
            &["SlotClaim"],
        ),
        // Regression: trailing bounds after the trait's generics are not part of the item type (an honest marked
        // `Mc` was reported as the unmarked type `Mc> + '_`), and a `dyn` iterator peels like an `impl` one.
        ("impl Iterator<Item = Mc> + '_", &["Mc"]),
        ("impl Iterator<Item = Vec<Mc>> + Send", &["Mc"]),
        ("Box<dyn Iterator<Item = Tg> + Send>", &["Tg"]),
        ("impl ExactSizeIterator<Item = (A, B)>", &["A", "B"]),
    ];
    for (text, expected) in cases {
        assert_eq!(peel_return_type(text), expected, "{text}");
    }
}

fn honest_lists() -> (Workspace, Registry) {
    let ws = Workspace {
        members: BTreeSet::from(["fchem-claim".to_owned(), "fchem-rung-toy".to_owned()]),
        frankensim_revs: BTreeSet::from([PIN.to_owned()]),
        rungs: vec![RungCrate {
            name: "fchem-rung-toy".into(),
            marked: BTreeMap::from([("ToyOutput".into(), "lib.rs:4".into())]),
            boundary: BTreeMap::from([("ToyOutput".into(), "run at lib.rs:9".into())]),
        }],
    };
    let law = Law {
        id: LAW.into(),
        version: format!("frankensim@{PIN}"),
        unit_semantics: "K".into(),
    };
    let registry = Registry {
        laws: vec![law.clone()],
        slots: vec![Slot {
            slot: format!("{LAW}::reference_temperature"),
            consumer: law,
        }],
        admissions: vec![Admission {
            slot: format!("{LAW}::reference_temperature"),
            rung: "fchem-rung-toy".into(),
            output: "ToyOutput".into(),
        }],
    };
    (ws, registry)
}

/// Green proves the matching logic on hand-built type and slot lists: the honest lists pass; each planted edit
/// produces exactly its rule.
#[test]
fn matching_logic_on_hand_built_lists() {
    let (ws, registry) = honest_lists();
    assert_eq!(evaluate(&ws, &registry), Vec::new());
    let rules = |ws: &Workspace, reg: &Registry| -> BTreeSet<SlotRule> {
        evaluate(ws, reg).into_iter().map(|f| f.rule).collect()
    };

    let mut orphan = registry.clone();
    orphan.admissions.clear();
    assert_eq!(
        rules(&ws, &orphan),
        BTreeSet::from([SlotRule::OrphanOutput])
    );

    let mut unmarked = ws.clone();
    unmarked.rungs[0]
        .boundary
        .insert("Raw".into(), "raw at lib.rs:20".into());
    assert_eq!(
        rules(&unmarked, &registry),
        BTreeSet::from([SlotRule::UnmarkedOutput, SlotRule::OrphanOutput])
    );
    let mut handoff = ws.clone();
    handoff.rungs[0]
        .boundary
        .insert("SlotClaim".into(), "emit at lib.rs:30".into());
    assert_eq!(
        evaluate(&handoff, &registry),
        Vec::new(),
        "SlotClaim is the handoff, not an output"
    );

    for (id, version) in [
        ("fchem-laws::Cellular", format!("frankensim@{PIN}")),
        (LAW, "frankensim@main".to_owned()),
        ("numpy::Interp", format!("frankensim@{PIN}")),
    ] {
        let mut unresolved = registry.clone();
        unresolved.laws[0].id = id.into();
        unresolved.laws[0].version = version.clone();
        unresolved.slots[0].consumer = unresolved.laws[0].clone();
        unresolved.slots[0].slot = format!("{id}::p");
        unresolved.admissions[0].slot = format!("{id}::p");
        assert_eq!(
            rules(&ws, &unresolved),
            BTreeSet::from([SlotRule::UnresolvedConsumer]),
            "{id} {version}"
        );
    }
    let mut uncatalogued = registry.clone();
    uncatalogued.laws.clear();
    assert_eq!(
        rules(&ws, &uncatalogued),
        BTreeSet::from([SlotRule::UnresolvedConsumer])
    );

    let mut two_pins = ws.clone();
    two_pins.frankensim_revs.insert("0".repeat(40));
    assert_eq!(
        rules(&two_pins, &registry),
        BTreeSet::from([SlotRule::UnresolvedConsumer])
    );

    let mut dangling = registry.clone();
    dangling.admissions[0].output = "Ghost".into();
    assert_eq!(
        rules(&ws, &dangling),
        BTreeSet::from([SlotRule::DanglingAdmission, SlotRule::OrphanOutput])
    );
}

/// Green proves boundary discovery (cod_v2b #2) on a hand-built crate: a type returned from a module-level `pub fn`
/// or a `register_slot*` entry point is enumerated whether or not it is marked; an indented method or a
/// `pub(crate)` function is not a boundary; a multi-line signature is read to its return type.
#[test]
fn boundary_discovery_enumerates_marked_and_unmarked_types() {
    let source = "\
// fchem:rung-output
#[derive(Debug)]
pub struct NetworkOut;

pub struct GelPoint;

pub fn evaluate(
    recipe: &str,
    seed: u64,
) -> Result<NetworkOut, String> {
    todo!()
}

impl NetworkOut {
    pub fn helper(&self) -> f64 { 0.0 }
    pub fn register_slots_for(&self) -> Option<GelPoint> { None }
}

pub(crate) fn internal() -> Hidden { todo!() }
pub fn emit() -> Vec<SlotClaim> { Vec::new() }
pub fn nothing() {}
";
    let rung = scan_rung_sources(
        "fchem-rung-network",
        &[("src/lib.rs".into(), source.into())],
    );
    assert_eq!(rung.marked.keys().collect::<Vec<_>>(), ["NetworkOut"]);
    assert_eq!(
        rung.boundary.keys().collect::<Vec<_>>(),
        ["GelPoint", "NetworkOut", "SlotClaim"]
    );
    assert!(rung.boundary["GelPoint"].starts_with("register_slots_for at src/lib.rs:16"));
}

/// Regression: the iterator item is the `Item = X` binding, never the first `Item` substring. A trait or type whose
/// name holds `Item` was split inside its name: `impl ItemSource<Item = Out>` named the non-type `Source` (so `Out`
/// escaped), and `impl AsRef<LineItem>` peeled to nothing, so its type escaped the lint entirely.
#[test]
fn peel_return_type_reads_the_item_binding_not_an_item_substring() {
    let cases: [(&str, &[&str]); 5] = [
        ("impl ItemSource<Item = Out>", &["Out"]),
        ("impl Iterator<Item = LineItem> + '_", &["LineItem"]),
        ("impl Iterator<Item=ItemId>", &["ItemId"]),
        ("Box<dyn ItemStream<Item = Vec<Tg>> + Send>", &["Tg"]),
        // No binding: the trait text is the type named, as for `impl Display`, so it is never silently dropped.
        ("impl AsRef<LineItem>", &["AsRef<LineItem>"]),
    ];
    for (text, expected) in cases {
        assert_eq!(peel_return_type(text), expected, "{text}");
    }
}

/// Regression: a public entry point is a boundary whatever its qualifiers, and its return type is read after generic
/// parameters whose bounds hold `Fn(..)`. Before the fix a `pub const fn`, `pub async fn` or `pub unsafe extern "C"
/// fn` was never scanned, `run<F: Fn(f64)>(f: F) -> T` lost its return type (the bound's `(` was taken for the
/// parameter list), and `<F: Fn(f64) -> f64>` yielded the garbage type `f64>(f: F) -> T`: each type below escaped
/// the lint or was misnamed. `pub(crate)` stays outside the boundary.
#[test]
fn qualified_and_generic_entry_points_are_boundaries() {
    let source = "\
pub struct ToyParams;
pub const fn defaults() -> ToyParams { ToyParams }
pub async fn fetch() -> ToyAsync { todo!() }
pub unsafe extern \"C\" fn raw_entry() -> ToyFfi { todo!() }
pub fn evaluate_with<F: Fn(f64) -> f64>(f: F) -> ToyGeneric { todo!() }
pub fn map_with<F: Fn(f64)>(
    f: F,
) -> Result<ToyBounded, String>
where
    F: Copy,
{
    todo!()
}
impl ToyParams {
    pub const fn register_slot_defaults() -> Option<ToyRegistered> { None }
    pub const fn helper(&self) -> f64 { 0.0 }
}
pub(crate) const fn hidden() -> Hidden { Hidden }
";
    let rung = scan_rung_sources("fchem-rung-toy", &[("src/lib.rs".into(), source.into())]);
    assert_eq!(
        rung.boundary.keys().collect::<Vec<_>>(),
        [
            "ToyAsync",
            "ToyBounded",
            "ToyFfi",
            "ToyGeneric",
            "ToyParams",
            "ToyRegistered"
        ]
    );
    assert!(rung.boundary["ToyParams"].starts_with("defaults at src/lib.rs:2"));
    assert!(rung.boundary["ToyBounded"].starts_with("map_with at src/lib.rs:6"));
    // Unmarked and unadmitted, each fails the lint by its own rule.
    let ws = Workspace {
        members: BTreeSet::from(["fchem-rung-toy".to_owned()]),
        frankensim_revs: BTreeSet::from([PIN.to_owned()]),
        rungs: vec![rung],
    };
    let unmarked: Vec<String> = evaluate(&ws, &Registry::default())
        .into_iter()
        .filter(|f| f.rule == SlotRule::UnmarkedOutput)
        .map(|f| f.subject)
        .collect();
    assert_eq!(unmarked.len(), 6, "{unmarked:?}");
}

// ---------------------------------------------------------------------------------------------------------------
// Planted, honest, control and metamorphic arms on disk.

/// Planted: a marked rung output type that no `[[admission]]` maps to a registered `SlotSpec` fails
/// `G-RUNG-09/orphan-output`.
#[test]
fn planted_orphan_output_type_fails() {
    let started = Instant::now();
    let registry = registry_text(&[law_block(LAW), slot_block("reference_temperature", LAW)]);
    let root = workspace("orphan", &registry, Some(MARKED_SOURCE));
    let (code, findings) = lint(&root);
    assert_eq!(code, 1);
    assert_eq!(
        findings,
        ["G-RUNG-09/orphan-output fchem-rung-toy::ToyOutput"]
    );
    log_arm(
        "planted-orphan-output",
        started,
        &[
            ("registry", registry.as_bytes()),
            ("rung_src", MARKED_SOURCE.as_bytes()),
        ],
        code,
        &findings,
    );
}

/// Planted: a slot whose consumer law names a crate that is not a workspace member (`fchem-laws`, absent at M0)
/// fails `G-RUNG-09/unresolved-consumer`, as does a consumer missing from the catalogue.
#[test]
fn planted_unresolved_consumer_fails() {
    let started = Instant::now();
    let cellular = "fchem-laws::Cellular";
    let registry = registry_text(&[
        law_block(cellular),
        slot_block("relative_density", cellular),
    ]);
    let root = workspace("unresolved", &registry, None);
    let (code, findings) = lint(&root);
    assert_eq!(code, 1);
    assert_eq!(
        findings,
        ["G-RUNG-09/unresolved-consumer fchem-laws::Cellular::relative_density"]
    );
    let uncatalogued = registry_text(&[slot_block("reference_temperature", LAW)]);
    let (code2, findings2) = lint(&workspace("uncatalogued", &uncatalogued, None));
    assert_eq!(code2, 1);
    assert_eq!(
        findings2,
        [format!(
            "G-RUNG-09/unresolved-consumer {LAW}::reference_temperature"
        )]
    );
    log_arm(
        "planted-unresolved-consumer",
        started,
        &[
            ("registry", registry.as_bytes()),
            ("registry_uncatalogued", uncatalogued.as_bytes()),
        ],
        code,
        &findings,
    );
}

/// Planted: a type returned from a rung's `register_slots` entry point without the rung-output marker fails
/// `G-RUNG-09/unmarked-output` (a marker-only scan would miss it), and is an orphan too.
#[test]
fn planted_unmarked_boundary_type_fails() {
    let started = Instant::now();
    let registry = registry_text(&[law_block(LAW), slot_block("reference_temperature", LAW)]);
    let root = workspace("unmarked", &registry, Some(UNMARKED_SOURCE));
    let (code, findings) = lint(&root);
    assert_eq!(code, 1);
    assert_eq!(
        findings,
        [
            "G-RUNG-09/orphan-output fchem-rung-toy::ToyRaw",
            "G-RUNG-09/unmarked-output fchem-rung-toy::ToyRaw",
        ]
    );
    log_arm(
        "planted-unmarked-boundary-type",
        started,
        &[
            ("registry", registry.as_bytes()),
            ("rung_src", UNMARKED_SOURCE.as_bytes()),
        ],
        code,
        &findings,
    );
}

/// Honest: a marked output type admitted to a registered slot whose consumer resolves passes.
#[test]
fn honest_toy_workspace_passes() {
    let started = Instant::now();
    let registry = registry_text(&[
        law_block(LAW),
        slot_block("reference_temperature", LAW),
        admission_block("reference_temperature", "ToyOutput"),
    ]);
    let root = workspace("honest", &registry, Some(MARKED_SOURCE));
    let (code, findings) = lint(&root);
    assert_eq!((code, findings.clone()), (0, Vec::<String>::new()));
    log_arm(
        "honest-toy-workspace",
        started,
        &[
            ("registry", registry.as_bytes()),
            ("rung_src", MARKED_SOURCE.as_bytes()),
        ],
        code,
        &findings,
    );
}

/// Control: a workspace with no rung crate and an empty registry passes (the lint does not fail by default).
#[test]
fn empty_workspace_control_passes() {
    let started = Instant::now();
    let registry = registry_text(&[]);
    let root = workspace("empty", &registry, None);
    let (code, findings) = lint(&root);
    assert_eq!((code, findings.clone()), (0, Vec::<String>::new()));
    log_arm(
        "empty-workspace-control",
        started,
        &[("registry", registry.as_bytes())],
        code,
        &findings,
    );
}

/// Metamorphic: from the orphan arm, adding a `SlotSpec` and its admission for the orphan turns it green; removing
/// the `SlotSpec` again (admission kept) turns it red, now with the admission dangling (findings sort by rule).
#[test]
fn adding_a_slot_spec_greens_the_orphan_and_removing_it_reds_it() {
    let law = law_block(LAW);
    let slot = slot_block("glass_transition", LAW);
    let admission = admission_block("glass_transition", "ToyOutput");
    let red = registry_text(std::slice::from_ref(&law));
    let (code, _) = lint(&workspace("meta-red", &red, Some(MARKED_SOURCE)));
    assert_eq!(code, 1);
    let green = registry_text(&[law.clone(), slot, admission.clone()]);
    let (code, findings) = lint(&workspace("meta-green", &green, Some(MARKED_SOURCE)));
    assert_eq!((code, findings), (0, Vec::new()));
    let removed = registry_text(&[law, admission]);
    let (code, findings) = lint(&workspace("meta-removed", &removed, Some(MARKED_SOURCE)));
    assert_eq!(code, 1);
    assert_eq!(
        findings,
        [
            "G-RUNG-09/orphan-output fchem-rung-toy::ToyOutput",
            "G-RUNG-09/dangling-admission fchem-rung-toy::ToyOutput",
        ]
    );
}

/// The parent's end-to-end run: load this workspace's registry and run the lint over the workspace. Honest: it
/// passes (no rung crate exists at M0; both catalogue laws resolve to the pinned FrankenSim rev).
#[test]
fn e2e_workspace_registry_passes_the_lint() {
    let started = Instant::now();
    let root = check_slots::default_root();
    let text = std::fs::read_to_string(root.join(check_slots::REGISTRY_PATH)).expect("registry");
    let (ws, registry, findings) = check_slots::check(&root, None).expect("lint runs");
    let lines: Vec<String> = findings
        .iter()
        .map(|f| format!("{} {}: {}", f.rule.code(), f.subject, f.detail))
        .collect();
    assert!(lines.is_empty(), "{lines:#?}");
    assert!(registry.slots.len() >= 2 && registry.laws.len() >= 2);
    assert_eq!(ws.frankensim_revs, BTreeSet::from([PIN.to_owned()]));
    assert!(ws.members.contains("fchem-claim"));
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).expect("manifest");
    log_arm(
        "e2e-workspace",
        started,
        &[
            ("registry", text.as_bytes()),
            ("root_manifest", manifest.as_bytes()),
        ],
        0,
        &lines,
    );
    let _ = registry_toml::parse_toml(&text).expect("the registry is TOML the xtask parser reads");
}
