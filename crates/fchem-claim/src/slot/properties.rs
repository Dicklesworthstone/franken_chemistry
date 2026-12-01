//! Seeded properties for the slot types (BD-048.01 to .04): at least 1,000 cases each, over at most 8 threads, each
//! with a planted arm that must be caught. One §56.0 summary line per arm (LOG_SCHEMA format), written to
//! `<temp>/fchem-claim/slot_properties_<arm>.jsonl` and printed (`-- --nocapture` shows it). A failing case prints its
//! seed; `FCHEM_TEST_SEED=<master>` replays the run.

use super::claim::fixtures::{PCM_FRACTION, WLF_T_REF, checkpoint, design, provider, spec};
use super::claim::{SlotCacheKey, SlotSubject};
use super::data::{quote, quote_list};
use super::registry::{REGISTRY_TEXT, SlotRegistry, StateClass};
use super::semantics::{
    AxisFrame, AxisId, Band, ConcentrationBasis, Contribution, DeformationMode, DiffusionKind,
    DiffusionSpec, FluxFrame, FractionInterval, FrameAxis, Label, MaterialSymmetry, Measure,
    MechanicalMeasure, Positive, Prestate, QUANTITY_KINDS, ResponseLimit, SlotId, SlotSemantics,
    SourceSpec, TensorOrder, TensorSpec, VolumeBasis, quantity_kind_name,
};
use super::verdict::{AdmissionVerdict, HistoryError, VerdictHistory};
use crate::refs::MobileSpeciesInventoryRef;
use crate::test_support::{CheckLine, Rng, b3, emit, master_seed, run_cases};
use fchem_elements::codec::{Decoder, Encoder, Field};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

const CASES: u64 = 1_000;
const THREADS: u64 = 4;

/// Log one arm and fail the test when the arm failed.
fn record(
    bead: &'static str,
    stage: &str,
    master: u64,
    started: Instant,
    failures: &[String],
    refusal: Option<&'static str>,
    extra: Vec<(&str, String)>,
) {
    let mut fields = vec![
        ("cases".to_owned(), CASES.to_string()),
        ("failures".to_owned(), failures.len().to_string()),
    ];
    fields.extend(extra.into_iter().map(|(k, v)| (k.to_owned(), v)));
    let line = CheckLine {
        bead,
        stage: stage.to_owned(),
        inputs: vec![
            ("seed".to_owned(), format!("seed:{master}")),
            ("registry".to_owned(), b3(REGISTRY_TEXT.as_bytes())),
        ],
        outcome: if failures.is_empty() { "PASS" } else { "FAIL" },
        refusal,
        extra: fields,
        started,
    }
    .render();
    let file = format!("slot_properties_{}.jsonl", stage.replace('/', "_"));
    emit(&file, &[line]);
    assert!(
        failures.is_empty(),
        "{stage}: {} of {CASES} cases failed (master seed {master}); first: {}",
        failures.len(),
        failures[0]
    );
}

fn positive(rng: &mut Rng) -> Positive {
    loop {
        let candidate = if rng.chance(30) {
            f64::from_bits(rng.next_u64())
        } else {
            (rng.below(10_000_000) + 1) as f64 / 1_000.0
        };
        if let Some(p) = Positive::new(candidate) {
            return p;
        }
    }
}

fn label(rng: &mut Rng, stem: &str) -> Label {
    Label::new(&format!("{stem}.{}", rng.below(1_000))).expect("label")
}

fn limit(rng: &mut Rng) -> ResponseLimit {
    match rng.below(5) {
        0 => ResponseLimit::Equilibrium,
        1 => ResponseLimit::Instantaneous,
        2 => {
            let (a, b) = (positive(rng).get(), positive(rng).get());
            ResponseLimit::Plateau {
                omega: Band::new(a.min(b), a.max(b)).expect("band"),
                temperature_k: positive(rng),
            }
        }
        3 => ResponseLimit::AtFrequency {
            omega: positive(rng),
        },
        _ => ResponseLimit::AtTime { t_s: positive(rng) },
    }
}

fn mechanical(rng: &mut Rng) -> MechanicalMeasure {
    MechanicalMeasure {
        measure: rng.pick(Measure::ALL),
        mode: rng.pick(DeformationMode::ALL),
        volume_basis: rng.pick(VolumeBasis::ALL),
        prestate: rng.chance(50).then(|| Prestate {
            predeformation: label(rng, "F0"),
            prestress: label(rng, "sigma0"),
            constraint: label(rng, "undrained"),
        }),
        limit: limit(rng),
        contribution: rng.pick(Contribution::ALL),
    }
}

/// A random dependence holding T, c and state plus up to three more axes, in random order.
fn dependence(rng: &mut Rng) -> Vec<AxisId> {
    let mut axes = vec!["T", "c", "state"];
    for extra in ["RH", "omega", "cure_state"] {
        if rng.chance(30) {
            axes.push(extra);
        }
    }
    for i in (1..axes.len()).rev() {
        axes.swap(i, rng.index(i + 1));
    }
    axes.into_iter()
        .map(|a| AxisId::new(a).expect("axis"))
        .collect()
}

fn semantics(rng: &mut Rng, depth: usize) -> SlotSemantics {
    let variants = if depth == 0 { 5 } else { 4 };
    match rng.below(variants) {
        0 => SlotSemantics::Scalar,
        1 => SlotSemantics::Mechanical(mechanical(rng)),
        2 => SlotSemantics::Diffusion(
            DiffusionSpec::new(
                rng.pick(DiffusionKind::ALL),
                rng.pick(FluxFrame::ALL),
                rng.pick(ConcentrationBasis::ALL),
                dependence(rng),
            )
            .expect("diffusion"),
        ),
        3 => SlotSemantics::Source(SourceSpec {
            inventory: MobileSpeciesInventoryRef::from_full_bytes(rng.bytes32()),
            chemical_sol_total: rng.chance(50).then(|| {
                let (a, b) = (rng.below(1_001) as f64 / 1e3, rng.below(1_001) as f64 / 1e3);
                FractionInterval::new(a.min(b), a.max(b)).expect("interval")
            }),
        }),
        _ => {
            let symmetry = match rng.below(3) {
                0 => MaterialSymmetry::Isotropic,
                1 => MaterialSymmetry::Orthotropic,
                _ => MaterialSymmetry::TransverselyIsotropic {
                    axis: rng.pick(FrameAxis::ALL),
                },
            };
            SlotSemantics::Tensor(
                TensorSpec::new(
                    rng.pick(TensorOrder::ALL),
                    AxisFrame::new(&format!("layer-{}.orientation", rng.below(9))).expect("frame"),
                    symmetry,
                    semantics(rng, depth + 1),
                )
                .expect("tensor"),
            )
        }
    }
}

fn encode<F: Field>(value: &F) -> Vec<u8> {
    let mut e = Encoder::new();
    e.field(value);
    e.finish()
}

fn decode<F: Field>(bytes: &[u8]) -> Option<F> {
    let mut d = Decoder::new(bytes);
    let value = d.field::<F>().ok()?;
    d.finish().ok()?;
    Some(value)
}

/// A non-canonical spelling of `text` that still names the same record: a diffusion dependence in reverse order,
/// else a number with a trailing zero, else the text with a trailing space.
fn non_canonical(text: &str) -> String {
    if let Some(at) = text.find("dependence=") {
        let start = at + "dependence=".len();
        let end = start + text[start..].find(')').expect("closing paren");
        let mut axes: Vec<&str> = text[start..end].split('|').collect();
        axes.reverse();
        return format!("{}{}{}", &text[..start], axes.join("|"), &text[end..]);
    }
    if let Some(at) = text.find("temperature_k=") {
        let start = at + "temperature_k=".len();
        let end = start + text[start..].find(')').expect("closing paren");
        let number = &text[start..end];
        let padded = if number.contains('.') || number.contains('e') {
            format!("{number}0")
        } else {
            format!("{number}.0")
        };
        return format!("{}{padded}{}", &text[..start], &text[end..]);
    }
    format!("{text} ")
}

fn slot_id(rng: &mut Rng) -> String {
    let mut parts = vec![format!("fchem-rung-{}", rng.below(50))];
    for _ in 0..=rng.below(3) {
        parts.push(format!("Law{}_{}", rng.below(100), rng.below(10)));
    }
    parts.push(format!("p_{}", rng.below(1_000)));
    parts.join("::")
}

/// BD-048.01. Honest: every generated `SlotSemantics` (all five variants, nested tensors) and `SlotId` survives text
/// and canonical-encoding round trips, and encode is a function of the value. Planted: a non-canonical spelling of
/// the same record is refused by the canonical decode. Green does NOT prove the §12.3 conversions (BD-350).
#[test]
fn slot_semantics_and_ids_round_trip_canonically() {
    let started = Instant::now();
    let master = master_seed(0x5107_0001);
    let planted = AtomicU64::new(0);
    let failures = run_cases(master, CASES, THREADS, |i, seed| {
        let mut rng = Rng::new(seed);
        let value = semantics(&mut rng, 0);
        let text = value.to_text();
        if SlotSemantics::parse_text(&text).ok().as_ref() != Some(&value) {
            return Some(format!("case {i} seed {seed}: text round trip lost {text}"));
        }
        let bytes = encode(&value);
        if decode::<SlotSemantics>(&bytes).as_ref() != Some(&value)
            || encode(&value.clone()) != bytes
        {
            return Some(format!(
                "case {i} seed {seed}: encoding round trip lost {text}"
            ));
        }
        let mut e = Encoder::new();
        e.str_field(&non_canonical(&text));
        if decode::<SlotSemantics>(&e.finish()).is_some() {
            return Some(format!(
                "case {i} seed {seed}: a non-canonical spelling of {text} decoded"
            ));
        }
        planted.fetch_add(1, Ordering::Relaxed);
        let id = slot_id(&mut rng);
        match SlotId::parse(&id) {
            Ok(parsed) if decode::<SlotId>(&encode(&parsed)).as_ref() == Some(&parsed) => None,
            other => Some(format!("case {i} seed {seed}: slot id {id} gave {other:?}")),
        }
    });
    record(
        "BD-048.01",
        "slot/semantics-round-trip",
        master,
        started,
        &failures,
        None,
        vec![(
            "planted_caught",
            planted.load(Ordering::Relaxed).to_string(),
        )],
    );
}

/// BD-048.02. Honest: over random histories with removal attempts mixed in, every removal is refused (a tombstone
/// as `TombstoneRetained`), and the final history extends every earlier snapshot. Planted: the same history with one
/// tombstone deleted is caught by `missing_tombstones` and fails `extends`.
#[test]
fn verdict_histories_are_append_only_and_keep_tombstones() {
    let started = Instant::now();
    let master = master_seed(0x5107_0002);
    let planted = AtomicU64::new(0);
    let failures = run_cases(master, CASES, THREADS, |i, seed| {
        let mut rng = Rng::new(seed);
        let verdicts = [
            AdmissionVerdict::Pending,
            AdmissionVerdict::SeedPriorOnly,
            AdmissionVerdict::MeasuredMiss,
            AdmissionVerdict::UnmeasuredKilled,
        ];
        let mut history = VerdictHistory::new(rng.pick(&verdicts));
        let mut snapshots = vec![history.clone()];
        for _ in 0..rng.below(24) {
            if rng.chance(40) {
                let at = rng.index(history.entries().len() + 1);
                let entry = history.entries().get(at).cloned();
                let result = history.remove(at);
                let expected = match entry {
                    None => Err(HistoryError::NoSuchEntry { index: at }),
                    Some(v) if v.is_tombstone() => Err(HistoryError::TombstoneRetained {
                        index: at,
                        verdict: v,
                    }),
                    Some(_) => Err(HistoryError::AppendOnly { index: at }),
                };
                if result != expected {
                    return Some(format!(
                        "case {i} seed {seed}: remove({at}) gave {result:?}"
                    ));
                }
            } else {
                history.supersede(rng.pick(&verdicts));
            }
            snapshots.push(history.clone());
        }
        if let Some(lost) = snapshots
            .iter()
            .find(|s| !history.extends(s) || !history.missing_tombstones(s).is_empty())
        {
            return Some(format!(
                "case {i} seed {seed}: history {:?} lost tombstones {:?} of the step-n snapshot {:?}",
                history.entries(),
                history.missing_tombstones(lost),
                lost.entries()
            ));
        }
        let tombstones = history.tombstones();
        if let Some(&(at, _)) = tombstones.get(rng.index(tombstones.len().max(1))) {
            let mut entries = history.entries().to_vec();
            entries.remove(at);
            let caught = VerdictHistory::from_entries(entries).is_none_or(|lossy| {
                !lossy.extends(&history) && !lossy.missing_tombstones(&history).is_empty()
            });
            if !caught {
                return Some(format!(
                    "case {i} seed {seed}: a deleted tombstone went unseen"
                ));
            }
            planted.fetch_add(1, Ordering::Relaxed);
        }
        None
    });
    record(
        "BD-048.02",
        "slot/verdict-history-append-only",
        master,
        started,
        &failures,
        None,
        vec![(
            "planted_caught",
            planted.load(Ordering::Relaxed).to_string(),
        )],
    );
}

const SHIFT_LAW: &str = "fs-material::visco::TemperatureShift";
const PIN: &str = "frankensim@dca8bbb841e4f1303660983800cd6b8f6343fa16";
const SHIFT_UNITS: &str =
    "reference temperature of the WLF/Arrhenius shift: absolute temperature, K";

/// A random registry file as blocks, and which generated slots left `state_sensitive` out.
fn registry_blocks(rng: &mut Rng) -> (Vec<String>, Vec<String>) {
    let mut blocks = vec![format!(
        "[[law]]\nid = {}\nversion = {}\nunit_semantics = {}\nsource = \"generated\"\n",
        quote(SHIFT_LAW),
        quote(PIN),
        quote(SHIFT_UNITS)
    )];
    let mut defaulted = Vec::new();
    let count = 1 + rng.below(6);
    for n in 0..count {
        let slot = format!("{SHIFT_LAW}::p_{n}");
        let mut block = format!(
            "[[slot]]\nslot = {}\nconsumer = {}\nconsumer_version = {}\nconsumer_unit_semantics = {}\nkind = {}\n\
             semantics = {}\n",
            quote(&slot),
            quote(SHIFT_LAW),
            quote(PIN),
            quote(SHIFT_UNITS),
            quote(quantity_kind_name(rng.pick(&QUANTITY_KINDS))),
            quote(&semantics(rng, 0).to_text())
        );
        match rng.below(3) {
            0 => defaulted.push(slot.clone()),
            1 => block.push_str("state_sensitive = true\nstate_class = \"aged-tg\"\n"),
            _ => block.push_str("state_sensitive = false\nstate_independence = \"generated\"\n"),
        }
        let mut axes: Vec<&str> = ["T", "RH", "cure_state", "water", "method"]
            .into_iter()
            .filter(|_| rng.chance(50))
            .collect();
        axes.reverse();
        let nulls: Vec<&str> = ["R∅", "NULL-0", "NULL-2", "provider:cheap.v1"]
            .into_iter()
            .filter(|_| rng.chance(50))
            .collect();
        block.push_str(&format!(
            "mandatory_axes = {}\ncheaper_nulls = {}\nmonotone_maps = []\n",
            quote_list(axes),
            quote_list(nulls)
        ));
        blocks.push(block);
        if rng.chance(30) {
            blocks.push(format!(
                "[[admission]]\nslot = {}\nrung = \"fchem-rung-fixture\"\noutput = \"Out{n}\"\n\
                 method_card = \"mc-{n}\"\nversion = \"1\"\nverdicts = [\"pending\", \"measured-miss\"]\n",
                quote(&slot)
            ));
        }
    }
    (blocks, defaulted)
}

/// The first two lines of each block: its table and its identity, for a failing case's message.
fn heads(blocks: &[String]) -> Vec<String> {
    blocks
        .iter()
        .map(|b| b.lines().take(2).collect::<Vec<_>>().join(" "))
        .collect()
}

fn assemble(blocks: &[String]) -> String {
    format!("schema = \"fchem.slots.v1\"\n\n{}", blocks.join("\n"))
}

/// `block` with the items of its one-line `mandatory_axes` and `cheaper_nulls` arrays reversed (no generated item
/// holds a comma). `verdicts` keeps its order: a verdict history is ordered.
fn reverse_set_lists(block: &str) -> String {
    let mut out = String::new();
    for line in block.lines() {
        match line.split_once(" = [") {
            Some((key, items)) if matches!(key, "mandatory_axes" | "cheaper_nulls") => {
                let inner = items.strip_suffix(']').expect("a one-line array");
                let mut parts: Vec<&str> = inner.split(", ").filter(|p| !p.is_empty()).collect();
                parts.reverse();
                out.push_str(&format!("{key} = [{}]", parts.join(", ")));
            }
            _ => out.push_str(line),
        }
        out.push('\n');
    }
    out
}

/// BD-048.03. Honest: a registry's canonical text and digest do not depend on the order of its blocks or of the
/// items of its set-valued lists (`mandatory_axes`, `cheaper_nulls`; the second file reverses both and shuffles the
/// blocks); the canonical text reloads to the same registry; a slot without `state_sensitive` loads as
/// state-sensitive (§8.6 default). Planted: a digest over the file as written changes under the same reorders and is
/// caught. Green does NOT prove the registry's content is physically right.
#[test]
fn registry_digest_is_order_independent_and_state_sensitivity_defaults_true() {
    let started = Instant::now();
    let master = master_seed(0x5107_0003);
    let planted = AtomicU64::new(0);
    let failures = run_cases(master, CASES, THREADS, |i, seed| {
        let mut rng = Rng::new(seed);
        let (blocks, defaulted) = registry_blocks(&mut rng);
        let mut shuffled: Vec<String> = blocks.iter().map(|b| reverse_set_lists(b)).collect();
        for k in (1..shuffled.len()).rev() {
            shuffled.swap(k, rng.index(k + 1));
        }
        let (a, b) = (assemble(&blocks), assemble(&shuffled));
        let (ra, rb) = match (SlotRegistry::load_str(&a), SlotRegistry::load_str(&b)) {
            (Ok(ra), Ok(rb)) => (ra, rb),
            other => return Some(format!("case {i} seed {seed}: load failed {other:?}")),
        };
        if ra.digest() != rb.digest() || ra.to_text() != rb.to_text() {
            return Some(format!(
                "case {i} seed {seed}: block or list order changed the digest; orders {:?} and {:?}",
                heads(&blocks),
                heads(&shuffled)
            ));
        }
        match SlotRegistry::load_str(ra.to_text()) {
            Ok(again) if again == ra => {}
            other => {
                return Some(format!(
                    "case {i} seed {seed}: canonical reload gave {other:?}"
                ));
            }
        }
        for slot in &defaulted {
            let id = SlotId::parse(slot).expect("generated id");
            if !ra.get(&id).is_some_and(|s| s.state_sensitive()) {
                return Some(format!(
                    "case {i} seed {seed}: {slot} did not default to state-sensitive"
                ));
            }
        }
        if a != b {
            if b3(a.as_bytes()) == b3(b.as_bytes()) {
                return Some(format!(
                    "case {i} seed {seed}: the planted file-order digest missed a reorder"
                ));
            }
            planted.fetch_add(1, Ordering::Relaxed);
        }
        None
    });
    record(
        "BD-048.03",
        "slot/registry-digest-order",
        master,
        started,
        &failures,
        None,
        vec![(
            "planted_caught",
            planted.load(Ordering::Relaxed).to_string(),
        )],
    );
}

/// A random state-sensitive slot spec, loaded through the registry: a random parameter of the shift law, a random
/// kind and semantics, and either a random §8.6 class or the default (no `state_sensitive` key).
fn random_state_sensitive_spec(rng: &mut Rng) -> super::registry::SlotSpec {
    let state = if rng.chance(50) {
        format!(
            "state_class = {}\n",
            quote(rng.pick(StateClass::ALL).as_str())
        )
    } else {
        String::new()
    };
    let block = format!(
        "[[slot]]\nslot = {}\nconsumer = {}\nconsumer_version = {}\nconsumer_unit_semantics = {}\nkind = {}\n\
         semantics = {}\n{state}mandatory_axes = []\ncheaper_nulls = []\nmonotone_maps = []\n",
        quote(&format!("{SHIFT_LAW}::p_{}", rng.below(1_000_000))),
        quote(SHIFT_LAW),
        quote(PIN),
        quote(SHIFT_UNITS),
        quote(quantity_kind_name(rng.pick(&QUANTITY_KINDS))),
        quote(&semantics(rng, 0).to_text())
    );
    let law = format!(
        "[[law]]\nid = {}\nversion = {}\nunit_semantics = {}\nsource = \"generated\"\n",
        quote(SHIFT_LAW),
        quote(PIN),
        quote(SHIFT_UNITS)
    );
    let registry = SlotRegistry::load_str(&assemble(&[law, block])).expect("generated registry");
    let spec = registry.slots().next().expect("one slot").clone();
    assert!(spec.state_sensitive());
    spec
}

/// BD-048.04. Honest: over random state-sensitive slots, two subjects with one `CandidateDesign` and two distinct
/// `StateCheckpointRef`s never share a cache key (INV-RUNG-02); for the state-independent slot they do (DR-X3-06).
/// Planted: a formulation-level key that ignores the checkpoint collides on every such pair and is caught. A failing
/// case prints its seed, slot, subjects and key.
#[test]
fn state_sensitive_cache_keys_never_collide_across_checkpoints() {
    let started = Instant::now();
    let master = master_seed(0x5107_0004);
    let planted = AtomicU64::new(0);
    let (pcm, p) = (spec(PCM_FRACTION), provider());
    let failures = run_cases(master, CASES, THREADS, |i, seed| {
        let mut rng = Rng::new(seed);
        let slot = if rng.chance(20) {
            spec(WLF_T_REF)
        } else {
            random_state_sensitive_spec(&mut rng)
        };
        let design = design(rng.bytes32());
        let (lot_a, lot_b) = (rng.below(1 << 40), rng.below(1 << 40));
        if lot_a == lot_b {
            return None;
        }
        let specimen = rng.bytes32();
        let a: SlotSubject = (design, Some(checkpoint(specimen, lot_a)));
        let b: SlotSubject = (design, Some(checkpoint(specimen, lot_b)));
        let shown = |s: &SlotSubject| {
            format!(
                "({}, {})",
                s.0.id().display(),
                s.1.as_ref().map_or_else(String::new, |c| c.display())
            )
        };
        let (ka, kb) = match (
            SlotCacheKey::new(&slot, &p, &a),
            SlotCacheKey::new(&slot, &p, &b),
        ) {
            (Ok(ka), Ok(kb)) => (ka, kb),
            other => {
                return Some(format!(
                    "case {i} seed {seed}: slot {} refused a keyed subject {other:?}",
                    slot.slot()
                ));
            }
        };
        if ka == kb {
            return Some(format!(
                "case {i} seed {seed}: slot {} subjects {} and {} shared key {}",
                slot.slot(),
                shown(&a),
                shown(&b),
                ka.to_b3()
            ));
        }
        if SlotCacheKey::new(&pcm, &p, &a).ok() != SlotCacheKey::new(&pcm, &p, &b).ok() {
            return Some(format!(
                "case {i} seed {seed}: a state-independent key moved with the checkpoint"
            ));
        }
        let formulation_only = |s: &SlotSubject| b3(s.0.id().as_bytes());
        if formulation_only(&a) != formulation_only(&b) {
            return Some(format!(
                "case {i} seed {seed}: the planted key was not formulation-level"
            ));
        }
        planted.fetch_add(1, Ordering::Relaxed);
        None
    });
    record(
        "BD-048.04",
        "slot/cache-key-checkpoint",
        master,
        started,
        &failures,
        None,
        vec![(
            "planted_collisions_caught",
            planted.load(Ordering::Relaxed).to_string(),
        )],
    );
}
