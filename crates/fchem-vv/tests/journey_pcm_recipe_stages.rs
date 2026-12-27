//! BD-067.03–.05: the identity, recipe and latent-budget stages (§38.8 stages 2–4) on the checked-in two-profile
//! journey `data/journeys/j-a-01-touch`, through the real fchem-formulation, fchem-admit, fchem-claim and fchem-packs
//! operations. One §56.0 line per case; the journey id is read from the journey's own spec.
//!
//! Green does NOT prove: any real PCM's latent heat (the known-answer cards are synthetic kernel tests), that the
//! real-anchor matrix pack resolves under the data/chemdb seal (it is unsealed until BD-056; the real-anchor budget
//! below is composed from the listed card with a labelled stand-in digest), or anything about stages 5–11 (M1).

mod support;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

use fchem_admit::enclosure::Definition;
use fchem_claim::origin::OriginClass;
use fchem_formulation::Rational;
use fchem_packs::emit::material_tsv::{self, MANIFEST_FILE, SOURCE_FILE, TsvFiles};
use fchem_packs::emit::{COMPILED_FILE, RIGHTS_FILE, SIDECAR_FILE, WIRE_VERSION};
use fchem_packs::licence::LicenseTier;
use fchem_packs::lint::nl05::{
    ChainRoot, ClaimSelector, ProvenanceChain, ProvenanceExt, ProvenanceStep, RootKind, StepKind,
};
use fchem_packs::pack::{
    COMPOSITE_FILE, CompositeManifest, PackId, PackKind, PackRole, Part, RightsExt, sidecar_text,
};
use fchem_packs::seal::{Partition, SEAL_FILE, SealedCorpus};
use fchem_vv::harness::log::{LogLine, b3};
use fchem_vv::journey::bundle::Bundle;
use fchem_vv::journey::cards::{self, Resolved, Source};
use fchem_vv::journey::identity::{self, NotIdentified};
use fchem_vv::journey::receipt::{JourneyReceipt, StageRecord};
use fchem_vv::journey::spec::JourneySpec;
use fchem_vv::journey::{StageOutcome, StageVerdict, latent, recipe};
use fs_evidence::NumericalKind;
use support::{Log, claims_rows, journey_files, run_profile};

const DIR: &str = "j-a-01-touch";
const FSRI_PACK: &str = "fchem-matrix-fsri-memory-foam-pad-2022";

type Files = BTreeMap<String, Vec<u8>>;

fn r(text: &str) -> Rational {
    text.parse().unwrap_or_else(|e| panic!("`{text}`: {e}"))
}

fn journey_id(files: &Files) -> String {
    JourneySpec::from_bundle(&Bundle::from_files(files.clone()).expect("bundle"))
        .expect("journey spec")
        .id
}

/// An empty sealed partition under the test target's scratch directory: no pack resolves under it.
fn empty_corpus() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("bd067-empty-chemdb");
    std::fs::create_dir_all(&dir).expect("scratch corpus dir");
    dir
}

fn stage<'a>(receipt: &'a JourneyReceipt, name: &str) -> &'a StageRecord {
    receipt
        .stages
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("receipt has no stage `{name}`"))
}

fn produced<'a>(
    record: &'a StageRecord,
    key: &str,
) -> Option<&'a fchem_vv::journey::receipt::Produced> {
    record.produced.iter().find(|p| p.key == key)
}

fn not_identified(e: &NotIdentified) -> String {
    match e {
        NotIdentified::Refused { by, code, decides } => {
            format!("Refused by {by}: {code}: {decides}")
        }
        NotIdentified::Failed(why) => format!("Failed: {why}"),
    }
}

fn line(
    bead: &str,
    stage: &str,
    krate: &str,
    journey: &str,
    outcome: &'static str,
    t: Instant,
) -> LogLine {
    LogLine::check(bead, stage, t)
        .journey(journey, krate)
        .outcome(outcome)
}

/// Digest of every regular file under `dir` (sorted relative paths, length-framed path and bytes), or `absent`.
fn tree_digest(dir: &Path) -> String {
    fn walk(dir: &Path, rel: &str, out: &mut Vec<(String, Vec<u8>)>) {
        let mut entries: Vec<std::fs::DirEntry> = std::fs::read_dir(dir)
            .unwrap_or_else(|e| panic!("list {}: {e}", dir.display()))
            .map(|e| e.expect("directory entry"))
            .collect();
        entries.sort_by_key(std::fs::DirEntry::file_name);
        for e in entries {
            let name = format!("{rel}{}", e.file_name().to_string_lossy());
            let kind = e.file_type().expect("file type");
            if kind.is_dir() {
                walk(&e.path(), &format!("{name}/"), out);
            } else if kind.is_file() {
                out.push((name, std::fs::read(e.path()).expect("read file")));
            }
        }
    }
    if !dir.exists() {
        return "absent".into();
    }
    let mut files = Vec::new();
    walk(dir, "", &mut files);
    let mut framed = Vec::new();
    for (path, bytes) in &files {
        framed.extend_from_slice(&(path.len() as u64).to_le_bytes());
        framed.extend_from_slice(path.as_bytes());
        framed.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
        framed.extend_from_slice(bytes);
    }
    format!("{} files {}", files.len(), b3(&framed))
}

/// BD-067.02 failure row "a synthetic card written into data/chemdb", both ways (§32.4; NL-03). Honest: running both
/// profiles leaves the workspace `data/chemdb/` and the pinned FrankenSim checkout's `data/matdb/` byte-identical, and
/// the workspace partition still scans. Planted: the synthetic GF-02a card placed in a scratch `data/chemdb/`, loose, as
/// a pack-shaped directory, or under an `fchem-` pack id, fails the seal scan, each for its named rule: a partition holds
/// only fchem packs (written by `fchem-pack emit`) and its SEAL.
///
/// Green does NOT prove that no other writer touches either tree; without a pinned FrankenSim checkout the test fails
/// closed (set `FCHEM_FRANKENSIM_ROOT` or `cargo fetch`).
#[test]
fn synthetic_cards_never_enter_chemdb_or_matdb() {
    use fchem_packs::seal::{Partition, SealedCorpus};
    let files = journey_files(DIR);
    let id = journey_id(&files);
    let mut log = Log::new("bd067_02_chemdb.jsonl");
    let t = Instant::now();
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".cargo")));
    let frankensim = fchem_packs::import::locate_frankensim(
        &workspace,
        std::env::var_os("FCHEM_FRANKENSIM_ROOT").map(PathBuf::from),
        home,
    )
    .expect("the pinned FrankenSim checkout (set FCHEM_FRANKENSIM_ROOT, or cargo fetch)");
    let chemdb = fchem_vv::journey::entry::workspace_corpus();
    let matdb = frankensim.join("data/matdb");
    let before = (tree_digest(&chemdb), tree_digest(&matdb));
    assert_ne!(before.1, "absent", "the checkout has data/matdb");
    for profile in ["known-answer", "real-anchor"] {
        let _ = run_profile(
            files.clone(),
            profile,
            Some(chemdb.clone()),
            Some("BD-067.02"),
        );
    }
    let after = (tree_digest(&chemdb), tree_digest(&matdb));
    assert_eq!(
        after, before,
        "a journey run wrote into data/chemdb or FrankenSim's data/matdb"
    );
    assert!(
        SealedCorpus::scan(&chemdb, Partition::Root).is_ok(),
        "the workspace partition scans"
    );
    log.push(
        line(
            "BD-067.02",
            "chemdb/honest",
            "fchem-packs",
            &id,
            "Evaluated",
            t,
        )
        .input(
            "cards/synthetic-gf-02a-pcm.toml",
            b3(&files["cards/synthetic-gf-02a-pcm.toml"]),
        )
        .extra("chemdb", fchem_vv::harness::log::json_str(&after.0))
        .extra("matdb", fchem_vv::harness::log::json_str(&after.1)),
    );

    let card = &files["cards/synthetic-gf-02a-pcm.toml"];
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR")).join("bd067_02_planted");
    for (case, rel) in [
        ("loose", "data/chemdb/synthetic-gf-02a-pcm.toml"),
        ("pack-shaped", "data/chemdb/synthetic-gf-02a-pcm/card.toml"),
        (
            "pack-shaped-fchem-id",
            "data/chemdb/fchem-pcm-synthetic-gf-02a/card.toml",
        ),
    ] {
        let t = Instant::now();
        let root = scratch.join(case);
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("scratch dir");
        std::fs::write(&path, card).expect("planted card");
        let refusal = match SealedCorpus::scan(&root.join("data/chemdb"), Partition::Root) {
            Err(r) => r,
            Ok(_) => {
                panic!("{case}: a synthetic card under data/chemdb scanned as a sealed partition")
            }
        };
        // Each is refused for its own reason: a stray file, a directory that is not an fchem pack id (NL-02), and a
        // pack-id directory with no COMPOSITE (not written by `fchem-pack emit`).
        let (rule, needle) = match case {
            "loose" => (
                fchem_packs::Rule::CorpusLayout,
                "stray file synthetic-gf-02a-pcm.toml",
            ),
            "pack-shaped" => (fchem_packs::Rule::PackId, "does not start with fchem-"),
            _ => (fchem_packs::Rule::CorpusLayout, "has no COMPOSITE"),
        };
        assert!(
            refusal.rule == rule && refusal.reason.contains(needle),
            "{case}: {refusal:?}"
        );
        log.push(
            line(
                "BD-067.02",
                &format!("chemdb/planted/{case}"),
                "fchem-packs",
                &id,
                "Failed", // the seal scan refuses with an uncatalogued rule: no §29.6 code to log
                t,
            )
            .input("planted", b3(card))
            .extra(
                "rule",
                fchem_vv::harness::log::json_str(&format!("{:?}", refusal.rule)),
            )
            .extra("reason", fchem_vv::harness::log::json_str(&refusal.reason)),
        );
    }
    log.finish();
}

/// BD-067.03 unit: each profile compiles to a `FormulationId`; known-answer resolves both cards under `spec_hash`
/// with tier and status; the real-anchor matrix card, outside the seal, gives `Failed`.
#[test]
fn identity_resolves_each_profile_with_tier_and_status_and_fails_outside_the_seal() {
    let files = journey_files(DIR);
    let id = journey_id(&files);
    let get = |p: &str| files.get(p).map(Vec::as_slice);
    let corpus = empty_corpus();
    let mut log = Log::new("bd067_03_identity.jsonl");

    let t = Instant::now();
    let known = identity::identify(&get, "known-answer", Some(&corpus))
        .unwrap_or_else(|e| panic!("known-answer: {}", not_identified(&e)));
    let known_id = known.compiled.spec.id().display();
    assert!(known_id.starts_with("fchem:formulation:"), "{known_id}");
    assert_eq!(known.cards.len(), 2);
    for c in &known.cards {
        assert_eq!(c.under, "spec_hash", "card {}", c.card.id);
        assert_eq!(c.card.licence_tier, "T-OPEN", "card {}", c.card.id);
        assert_eq!(c.card.derived_status(), "stated", "card {}", c.card.id);
        assert!(c.card.synthetic, "card {}", c.card.id);
    }
    log.push(
        line(
            "BD-067.03",
            "identity",
            "fchem-formulation",
            &id,
            "Evaluated",
            t,
        )
        .input(
            "ingredients.toml",
            b3(get("ingredients.toml").expect("ingredients")),
        )
        .input(
            "recipes/known-answer.toml",
            b3(get("recipes/known-answer.toml").expect("recipe")),
        )
        .extra("profile", "\"known-answer\"".into())
        .extra("formulation_id", format!("\"{known_id}\"")),
    );

    let t = Instant::now();
    let (_, compiled) = identity::compile(&get, "real-anchor")
        .unwrap_or_else(|e| panic!("real-anchor compile: {}", not_identified(&e)));
    let anchor_id = compiled.spec.id().display();
    assert_ne!(
        anchor_id, known_id,
        "the profiles differ in their matrix ingredient"
    );
    let listed = cards::profile_cards(
        get("ingredients.toml").expect("ingredients"),
        "real-anchor",
        &get,
    )
    .expect("real-anchor cards");
    let fsri = listed
        .iter()
        .find(|(c, _)| matches!(&c.source, Source::Corpus(p) if p == FSRI_PACK))
        .expect("the real-anchor profile lists the FSRI matrix pack");
    assert_eq!(fsri.0.licence_tier, "T-FACTS");
    assert_eq!(fsri.0.derived_status(), "unstated");
    let err = match identity::identify(&get, "real-anchor", Some(&corpus)) {
        Err(NotIdentified::Failed(why)) => why,
        Err(other) => panic!(
            "real-anchor outside the seal: expected Failed, got {}",
            not_identified(&other)
        ),
        Ok(_) => panic!("real-anchor resolved under an empty seal"),
    };
    assert!(
        err.contains(FSRI_PACK) && err.contains("data/chemdb seal"),
        "{err}"
    );
    log.push(
        line(
            "BD-067.03",
            "identity",
            "fchem-formulation",
            &id,
            "Failed",
            t,
        )
        .input(
            "ingredients.toml",
            b3(get("ingredients.toml").expect("ingredients")),
        )
        .input(
            "recipes/real-anchor.toml",
            b3(get("recipes/real-anchor.toml").expect("recipe")),
        )
        .extra("profile", "\"real-anchor\"".into())
        .extra("formulation_id", format!("\"{anchor_id}\""))
        .extra("seal", "\"empty scratch partition\"".into()),
    );
    log.finish();
}

/// BD-067.02/.03: a listing marked `status = "licence-pending"` never runs (§38.8: the MVC-0 card is listed, and GF-02a
/// stands in until its licence clears). Planted: the synthetic matrix card marked pending (a fixture that otherwise
/// loads), and the real-anchor profile naming the pending MVC-0 card; both are refused at load naming the card, and the
/// identity stage fails. Honest: the checked-in known-answer listing loads.
#[test]
fn a_licence_pending_card_is_refused_at_load() {
    let files = journey_files(DIR);
    let id = journey_id(&files);
    let mut log = Log::new("bd067_02_licence_pending.jsonl");
    let get = |p: &str| files.get(p).map(Vec::as_slice);
    let t = Instant::now();
    let honest = cards::profile_cards(
        get("ingredients.toml").expect("ingredients"),
        "known-answer",
        &get,
    )
    .expect("the checked-in known-answer listing loads");
    assert_eq!(honest.len(), 2);
    log.push(
        line(
            "BD-067.02",
            "ingredients/licence-pending/honest",
            "fchem-formulation",
            &id,
            "Evaluated",
            t,
        )
        .input("ingredients.toml", b3(&files["ingredients.toml"])),
    );
    let text = String::from_utf8(files["ingredients.toml"].clone()).expect("utf-8");
    let marked = text.replacen(
        "id = \"synthetic-matrix-pad\"\n",
        "id = \"synthetic-matrix-pad\"\nstatus = \"licence-pending\"\n",
        1,
    );
    let named = text.replacen(
        "cards = [\"synthetic-gf-02a-pcm\", \"fsri-memory-foam-pad-unconditioned-2022\"]",
        "cards = [\"n-octadecane-mvc0\", \"fsri-memory-foam-pad-unconditioned-2022\"]",
        1,
    );
    for (case, planted, profile, card) in [
        (
            "pending fixture",
            marked,
            "known-answer",
            "synthetic-matrix-pad",
        ),
        (
            "pending MVC-0 named",
            named,
            "real-anchor",
            "n-octadecane-mvc0",
        ),
    ] {
        let t = Instant::now();
        assert_ne!(planted, text, "{case}: the plant changes the listing");
        let mut f = files.clone();
        f.insert("ingredients.toml".into(), planted.into_bytes());
        let get = |p: &str| f.get(p).map(Vec::as_slice);
        let err = match cards::profile_cards(
            get("ingredients.toml").expect("ingredients"),
            profile,
            &get,
        ) {
            Err(e) => e,
            Ok(_) => panic!("{case}: a licence-pending card loaded"),
        };
        assert!(
            err.contains(card) && err.contains("licence-pending"),
            "{case}: {err}"
        );
        match identity::identify(&get, profile, Some(&empty_corpus())) {
            Err(NotIdentified::Failed(why)) => {
                assert!(why.contains("licence-pending"), "{case}: {why}")
            }
            Err(other) => panic!("{case}: expected Failed, got {}", not_identified(&other)),
            Ok(_) => panic!("{case}: identity resolved a licence-pending card"),
        }
        log.push(
            line(
                "BD-067.02",
                "ingredients/licence-pending/planted",
                "fchem-formulation",
                &id,
                "Failed",
                t,
            )
            .input("ingredients.toml", b3(&f["ingredients.toml"]))
            .extra("case", fchem_vv::harness::log::json_str(case))
            .extra("error", fchem_vv::harness::log::json_str(&err)),
        );
    }
    log.finish();
}

/// BD-027.13: a card whose licence tier is flipped to another valid tier stops at the identity stage, and no later
/// stage reports a number. The listing, the card file and the recipe each state the tier, and the recipe also cites
/// the card file's hash, so a flip in any one, two or three of them is caught by the next that disagrees. A tier that
/// keeps its material in quarantine, and a name that is no tier, are refused in the listing alone.
///
/// Green does NOT prove a tier is right: a consistent edit of all three with a new hash is a different declaration.
#[test]
fn a_flipped_licence_tier_stops_at_identity_and_no_number_follows() {
    const LISTING: &str = "ingredients.toml";
    const CARD: &str = "cards/synthetic-matrix-pad.toml";
    const RECIPE: &str = "recipes/known-answer.toml";
    const FACTS: &str = "T-FACTS";
    let files = journey_files(DIR);
    let id = journey_id(&files);
    let mut log = Log::new("bd027_13_flipped_tier.jsonl");
    // Only the synthetic matrix card's own tier, the first after its name in each file.
    let flip = |files: &mut Files, path: &str, to: &str| {
        let text = std::str::from_utf8(&files[path]).expect("utf-8");
        let card = text
            .find("\"synthetic-matrix-pad\"")
            .expect("the matrix card");
        let tier = card + text[card..].find("\"T-OPEN\"").expect("its tier");
        let changed = format!("{}\"{to}\"{}", &text[..tier], &text[tier + 8..]);
        files.insert(path.into(), changed.into_bytes());
    };
    let run = |files: Files| {
        run_profile(
            files,
            "known-answer",
            Some(empty_corpus()),
            Some("BD-027.13"),
        )
        .receipt
    };
    let honest = run(files.clone());
    for (name, key, value) in [
        ("recipe", "w_pcm", "3/10"),
        ("latent_budget", "latent_heat_budget_j_kg", "60000"),
    ] {
        let shown = produced(stage(&honest, name), key).and_then(|p| p.value.as_deref());
        assert_eq!(shown, Some(value), "honest {name}");
    }
    let cases: [(&str, &[&str], &str, &str); 7] = [
        ("listing", &[LISTING], FACTS, "disagrees with the listing"),
        ("card", &[CARD], FACTS, "disagrees with the listing"),
        (
            "recipe",
            &[RECIPE],
            FACTS,
            "slot `matrix` states tier T-FACTS",
        ),
        (
            "listing and card",
            &[LISTING, CARD],
            FACTS,
            "slot `matrix` states tier T-OPEN",
        ),
        (
            "all three",
            &[LISTING, CARD, RECIPE],
            FACTS,
            "slot `matrix` cites spec",
        ),
        (
            "quarantined",
            &[LISTING],
            "T-QUARANTINE",
            "places the card in quarantine",
        ),
        (
            "no such tier",
            &[LISTING],
            "T-CLOSED",
            "is not a §33.2 tier",
        ),
    ];
    for (case, paths, tier, why) in cases {
        let t = Instant::now();
        let mut planted = files.clone();
        for path in paths {
            flip(&mut planted, path, tier);
        }
        let receipt = run(planted);
        let identity = stage(&receipt, "identity");
        let StageOutcome::Failed { error } = &identity.outcome else {
            panic!("{case}: {:?}", identity.outcome);
        };
        assert!(error.contains(why), "{case}: {error}");
        assert!(error.contains("synthetic-matrix-pad"), "{case}: {error}");
        assert!(matches!(identity.verdict, StageVerdict::Red(_)), "{case}");
        for record in &receipt.stages {
            assert!(record.produced.is_empty(), "{case}: {record:?}");
            assert_eq!(record.claim_colour, None, "{case}: {}", record.name);
        }
        log.push(
            line(
                "BD-027.13",
                "identity",
                "fchem-formulation",
                &id,
                "Failed",
                t,
            )
            .input("spec_hash", format!("b3:{}", receipt.spec_hash))
            .extra("case", fchem_vv::harness::log::json_str(case))
            .extra("error", fchem_vv::harness::log::json_str(error)),
        );
    }
    log.finish();
}

/// BD-067.03 through the runner: the identity stage is `Evaluated` (green) for known-answer and `Failed` (red) for a
/// real-anchor reference outside the seal; nothing downstream claims a value it could not compute.
#[test]
fn the_identity_stage_is_green_inside_the_seal_and_red_outside_it() {
    let files = journey_files(DIR);
    let id = journey_id(&files);
    let mut log = Log::new("bd067_03_identity_stage.jsonl");

    let t = Instant::now();
    let known = run_profile(
        files.clone(),
        "known-answer",
        Some(empty_corpus()),
        Some("BD-067.03"),
    )
    .receipt;
    let rec = stage(&known, "identity");
    assert_eq!(rec.outcome, StageOutcome::Evaluated, "{:?}", rec.verdict);
    assert_eq!(rec.verdict, StageVerdict::Green);
    let fid = produced(rec, "formulation_id")
        .and_then(|p| p.value.clone())
        .expect("formulation_id");
    log.push(
        line(
            "BD-067.03",
            "identity",
            "fchem-formulation",
            &id,
            "Evaluated",
            t,
        )
        .input("spec_hash", format!("b3:{}", known.spec_hash))
        .extra("formulation_id", format!("\"{fid}\"")),
    );

    let t = Instant::now();
    let anchor = run_profile(
        files,
        "real-anchor",
        Some(empty_corpus()),
        Some("BD-067.03"),
    )
    .receipt;
    let rec = stage(&anchor, "identity");
    let StageOutcome::Failed { error } = &rec.outcome else {
        panic!(
            "real-anchor identity outside the seal: expected Failed, got {:?}",
            rec.outcome
        );
    };
    assert!(error.contains(FSRI_PACK), "{error}");
    assert!(matches!(rec.verdict, StageVerdict::Red(_)));
    for later in ["recipe", "latent_budget"] {
        let rec = stage(&anchor, later);
        assert!(
            matches!(rec.outcome, StageOutcome::Failed { .. }) && rec.produced.is_empty(),
            "stage `{later}` after a failed identity: {:?}",
            rec.outcome
        );
    }
    log.push(
        line(
            "BD-067.03",
            "identity",
            "fchem-formulation",
            &id,
            "Failed",
            t,
        )
        .input("spec_hash", format!("b3:{}", anchor.spec_hash))
        .extra("error", fchem_vv::harness::log::json_str(error)),
    );
    log.finish();
}

/// The document the real-anchor recipe cites for its matrix (`recipes/real-anchor.toml`, `spec`).
const FSRI_DOCUMENT: &str = "34ded06eaf26148a37030d725ff1f6a4e6fe83f00fe2d383635c54618f66737a";
/// The five properties the listing names, then the three spreads the source tabulates as rows of their own.
const FSRI_ROWS: [(&str, &str); 8] = [
    ("thermal-conductivity", "W/m/K"),
    ("apparent-thermal-conductivity", "W/m/K"),
    ("specific-heat-capacity", "J/kg/K"),
    ("volumetric-heat-capacity", "J/m3/K"),
    ("reference-normalization-density", "kg/m3"),
    ("stand-in-specific-heat-spread", "J/kg/K"),
    ("stand-in-volumetric-heat-spread", "J/m3/K"),
    ("stand-in-conductivity-spread", "W/m/K"),
];

/// A provenance chain from a lab acquisition through one extraction from `document`.
fn chain_from(document: [u8; 32]) -> ProvenanceChain {
    ProvenanceChain {
        claims: ClaimSelector::Every,
        root: Some(ChainRoot {
            kind: RootKind::LabAcquisition,
            record: [0x1a; 32],
        }),
        root_label: "stand-in acquisition".into(),
        steps: vec![ProvenanceStep {
            kind: StepKind::ObservableExtraction,
            record: document,
            label: "stand-in extraction".into(),
        }],
    }
}

/// A stand-in for the FSRI matrix pack: its id and tier, the given rows and chains, and the number 1 everywhere.
struct StandIn {
    rows: Vec<(&'static str, &'static str)>,
    stated: Option<usize>,
    chains: Vec<ProvenanceChain>,
}

impl StandIn {
    fn of(document: [u8; 32]) -> Self {
        Self {
            rows: FSRI_ROWS.to_vec(),
            stated: None,
            chains: vec![chain_from(document)],
        }
    }

    /// Write the pack under a scratch partition named for the case, and seal it.
    fn seal(&self, case: &str) -> PathBuf {
        let mut source =
            String::from("frankensim.matdb-source.v1\nobservation\to0\tstand-in\tstand-in\tnone\n");
        for (i, (property, unit)) in self.rows.iter().enumerate() {
            source +=
                &format!("scalar\tc{i}\to0\t{property}\t1\t{unit}\tconstant\nuncertainty\tc{i}\t");
            source += &if self.stated == Some(i) {
                format!("absolute\t1\t{unit}\t0.95\t1\n")
            } else {
                "unstated\t-\t-\t-\t-\n".to_owned()
            };
        }
        let licence = "stand-in, no source value";
        let manifest = format!(
            "frankensim.matdb-manifest.v1\npack_id\t{FSRI_PACK}\nredistribution\tpermitted\tstand-in\n\
             citation\tstand-in for a test\nlicense\t{licence}\nsource\tprimary\t{SOURCE_FILE}\tmaterial-tsv-v1\n"
        );
        let tsv = TsvFiles {
            files: BTreeMap::from([
                (MANIFEST_FILE.to_owned(), manifest.into_bytes()),
                (SOURCE_FILE.to_owned(), source.into_bytes()),
            ]),
        };
        let compiled = material_tsv::read(&tsv)
            .unwrap_or_else(|e| panic!("{case}: {e}"))
            .pack;
        let consumer = "stand-in matrix card (J-A-01 stage 2)";
        let rights = RightsExt {
            tier: LicenseTier::AttributedFactsBounded,
            licence: licence.into(),
            licence_map: None,
            resolution: "stand-in".into(),
        };
        let mut parts = vec![
            (
                "compiled",
                COMPILED_FILE,
                "fs-matdb.normalized-pack",
                compiled.to_bytes(),
            ),
            (
                "manifest",
                MANIFEST_FILE,
                "material-tsv-v1",
                tsv.files[MANIFEST_FILE].clone(),
            ),
            (
                "source",
                SOURCE_FILE,
                "material-tsv-v1",
                tsv.files[SOURCE_FILE].clone(),
            ),
            (
                "sidecar",
                SIDECAR_FILE,
                "fchem.sidecar.v1",
                sidecar_text(
                    OriginClass::Measured,
                    PackRole::Observation,
                    WIRE_VERSION,
                    consumer,
                )
                .into_bytes(),
            ),
            (
                "rights_ext",
                RIGHTS_FILE,
                RightsExt::SCHEMA,
                rights.encode().into_bytes(),
            ),
        ];
        if !self.chains.is_empty() {
            let ext = ProvenanceExt {
                chains: self.chains.clone(),
            };
            parts.push((
                "provenance_ext",
                "provenance_ext.bin",
                ProvenanceExt::SCHEMA,
                ext.encode().into_bytes(),
            ));
        }
        parts.sort_by_key(|(name, ..)| *name);
        let composite = CompositeManifest {
            pack_id: PackId::parse(FSRI_PACK).expect("pack id"),
            kind: PackKind::MaterialTsvV1,
            origin: OriginClass::Measured,
            role: PackRole::Observation,
            wire_version: WIRE_VERSION,
            compiled_hash: *compiled.content_hash().as_bytes(),
            supersedes: None,
            consumer: consumer.into(),
            parts: parts
                .iter()
                .map(|(name, file, schema, bytes)| Part {
                    name: (*name).into(),
                    file: (*file).into(),
                    schema: (*schema).into(),
                    mandatory: true,
                    digest: fs_blake3::hash_bytes(bytes).0,
                })
                .collect(),
        };
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("bd027-12-{case}"));
        let pack = root.join(FSRI_PACK);
        std::fs::create_dir_all(&pack).expect("scratch pack directory");
        for (_, file, _, bytes) in &parts {
            std::fs::write(pack.join(file), bytes).expect("pack part");
        }
        std::fs::write(pack.join(COMPOSITE_FILE), composite.encode()).expect("composite");
        let sealed =
            SealedCorpus::scan(&root, Partition::Root).unwrap_or_else(|e| panic!("{case}: {e}"));
        std::fs::write(root.join(SEAL_FILE), sealed.seal_text()).expect("seal");
        root
    }
}

/// BD-027.12: the FSRI pack's id under a valid seal is not enough. The anchor resolves only when the sealed pack holds
/// the rows the card lists, all unstated, and every value comes from the document the recipe cites; a byte changed
/// after sealing refuses again. Resolved, it stays a `NoClaim` budget: no number, no added grant, uncertainty still unstated.
/// The stand-in's numbers are all 1, so this shows nothing about the real pack, which the repository may not hold.
#[test]
fn a_sealed_pack_is_the_anchor_only_if_it_is_the_specimen_the_recipe_cites() {
    let files = journey_files(DIR);
    let id = journey_id(&files);
    let get = |p: &str| files.get(p).map(Vec::as_slice);
    let cited = fs_blake3::ContentHash::from_hex(FSRI_DOCUMENT)
        .expect("hex")
        .0;
    let other = fs_blake3::hash_bytes(b"another memory foam pad's data sheet").0;
    let mut log = Log::new("bd027_12_specimen.jsonl");

    let t = Instant::now();
    let honest = StandIn::of(cited).seal("cited");
    let found = identity::identify(&get, "real-anchor", Some(&honest))
        .unwrap_or_else(|e| panic!("the cited specimen: {}", not_identified(&e)));
    let matrix = role(&found.cards, "matrix");
    assert_eq!(matrix.under, "data/chemdb seal");
    assert_eq!(matrix.card.derived_status(), "unstated");
    let run = run_profile(
        files.clone(),
        "real-anchor",
        Some(honest.clone()),
        Some("BD-027.12"),
    );
    for name in ["identity", "recipe", "latent_budget"] {
        let rec = stage(&run.receipt, name);
        assert_eq!(
            rec.outcome,
            StageOutcome::Evaluated,
            "{name}: {:?}",
            rec.verdict
        );
    }
    // The pack adds no permission. Only the exact mass fraction is granted, by the policy that grants it with synthetic
    // cards and no pack at all; identity and the budget hold no grant, and the budget stays an estimate.
    let synthetic = run_profile(
        files.clone(),
        "known-answer",
        Some(empty_corpus()),
        Some("BD-027.12"),
    );
    for name in ["identity", "recipe", "latent_budget"] {
        let (with, without) = (stage(&run.receipt, name), stage(&synthetic.receipt, name));
        assert_eq!(
            (&with.admission_policy, &with.claim_colour),
            (&without.admission_policy, &without.claim_colour),
            "{name}"
        );
        assert_eq!(with.admission_policy.is_some(), name == "recipe", "{name}");
    }
    let budget = stage(&run.receipt, "latent_budget");
    assert_eq!(budget.claim_colour.as_deref(), Some("Estimated"));
    assert!(
        produced(budget, "latent_heat_budget_j_kg").is_none(),
        "an unstated row shows no number"
    );
    let passport = produced(budget, "claim_passport_fragment")
        .and_then(|p| p.value.clone())
        .expect("passport");
    assert!(
        passport.starts_with("budget NoClaim (weakest wins);")
            && passport.contains(&format!("pack {FSRI_PACK}"))
            && passport.contains("8 of 8 composed uncertainty rows unstated"),
        "{passport}"
    );
    log.push(
        line(
            "BD-027.12",
            "identity/specimen/cited",
            "fchem-vv",
            &id,
            "Evaluated",
            t,
        )
        .input(&matrix.card.id, matrix.digest.clone()),
    );

    let mut arms: Vec<(&str, PathBuf, &str)> = Vec::new();
    let mut plant = |case: &'static str, needle: &'static str, change: &dyn Fn(&mut StandIn)| {
        let mut pack = StandIn::of(cited);
        change(&mut pack);
        arms.push((case, pack.seal(case), needle));
    };
    plant("other-specimen", FSRI_DOCUMENT, &|p| {
        p.chains = vec![chain_from(other)]
    });
    plant("one-value-from-another", FSRI_DOCUMENT, &|p| {
        p.chains.push(chain_from(other))
    });
    plant("no-provenance", FSRI_DOCUMENT, &|p| p.chains.clear());
    plant(
        "listed-row-missing",
        "holds no `thermal-conductivity` row",
        &|p| {
            p.rows[0].0 = "stand-in-conductivity";
        },
    );
    plant("row-added", "holds 9 rows where the card lists 8", &|p| {
        p.rows.push(("stand-in-extra", "K"));
    });
    plant(
        "uncertainty-stated",
        "states an uncertainty for `specific-heat-capacity`",
        &|p| {
            p.stated = Some(2);
        },
    );
    let sidecar = StandIn::of(cited).seal("sidecar-altered");
    let path = sidecar.join(FSRI_PACK).join(SIDECAR_FILE);
    let text = std::fs::read_to_string(&path).expect("sidecar");
    std::fs::write(&path, text.replace("Measured", "Computed")).expect("sidecar");
    assert_ne!(
        std::fs::read_to_string(&path).expect("sidecar"),
        text,
        "the plant changes the sidecar"
    );
    arms.push((
        "sidecar-altered",
        sidecar,
        "part sidecar does not match its recorded digest",
    ));
    let stale = StandIn::of(cited).seal("seal-stale");
    std::fs::copy(arms[0].1.join(SEAL_FILE), stale.join(SEAL_FILE)).expect("another corpus's seal");
    arms.push(("seal-stale", stale, "disagrees with the packs on disk"));

    for (case, corpus, needle) in &arms {
        let t = Instant::now();
        let why = match identity::identify(&get, "real-anchor", Some(corpus)) {
            Err(NotIdentified::Failed(why)) => why,
            Err(refused) => panic!("{case}: {}", not_identified(&refused)),
            Ok(_) => panic!("{case}: a pack that is not the cited specimen resolved"),
        };
        assert!(why.contains(needle), "{case}: {why}");
        let run = run_profile(
            files.clone(),
            "real-anchor",
            Some(corpus.clone()),
            Some("BD-027.12"),
        );
        for name in ["identity", "recipe", "latent_budget"] {
            let rec = stage(&run.receipt, name);
            assert!(
                matches!(rec.verdict, StageVerdict::Red(_)) && rec.produced.is_empty(),
                "{case}: `{name}` after a refused pack: {:?}, {:?}",
                rec.outcome,
                rec.produced
            );
        }
        log.push(
            line(
                "BD-027.12",
                "identity/specimen/planted",
                "fchem-vv",
                &id,
                "Failed",
                t,
            )
            .input(
                SEAL_FILE,
                b3(&std::fs::read(corpus.join(SEAL_FILE)).expect("seal")),
            )
            .extra("case", fchem_vv::harness::log::json_str(case))
            .extra("error", fchem_vv::harness::log::json_str(&why)),
        );
    }
    log.finish();
}

fn reverse_card_lists(text: &str) -> String {
    text.lines()
        .map(|l| {
            match l
                .strip_prefix("cards = [")
                .and_then(|x| x.strip_suffix(']'))
            {
                Some(items) => {
                    let mut v: Vec<&str> = items.split(", ").collect();
                    v.reverse();
                    format!("cards = [{}]", v.join(", "))
                }
                None => l.to_owned(),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

/// `ingredients.toml` with its `[[ingredient]]` blocks and every profile's card list reversed.
fn reorder_ingredients(text: &str) -> String {
    let split = text
        .find("\n[[profile]]\n")
        .expect("ingredients.toml has [[profile]] blocks");
    let (body, tail) = text.split_at(split);
    let mut parts: Vec<&str> = body.split("\n[[ingredient]]\n").collect();
    let head = parts.remove(0);
    parts.reverse();
    let mut out = head.to_owned();
    for p in parts {
        out.push_str("\n[[ingredient]]\n");
        out.push_str(p.trim_end_matches('\n'));
        out.push('\n');
    }
    out.push_str(&reverse_card_lists(tail));
    out
}

/// A recipe file with its two slot lines swapped.
fn swap_slots(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let slots: Vec<usize> = (0..lines.len())
        .filter(|&i| lines[i].starts_with("  { name = "))
        .collect();
    let [a, b] = slots.as_slice() else {
        panic!("expected two slot lines, found {}", slots.len())
    };
    let mut out: Vec<&str> = lines.clone();
    out.swap(*a, *b);
    out.join("\n") + "\n"
}

/// BD-067.03 property: reordering the cards (the `[[ingredient]]` blocks, each profile's card list and the recipe
/// slots) leaves each profile's `FormulationId` unchanged, by the library and through the runner.
#[test]
fn reordering_the_cards_leaves_the_formulation_id_unchanged() {
    let files = journey_files(DIR);
    let id = journey_id(&files);
    let mut permuted = files.clone();
    let text = String::from_utf8(files["ingredients.toml"].clone()).expect("utf-8");
    let reordered = reorder_ingredients(&text);
    assert_ne!(reordered, text, "the reorder changes the file");
    permuted.insert("ingredients.toml".into(), reordered.into_bytes());
    for path in ["recipes/known-answer.toml", "recipes/real-anchor.toml"] {
        let text = String::from_utf8(files[path].clone()).expect("utf-8");
        let swapped = swap_slots(&text);
        assert_ne!(swapped, text);
        permuted.insert(path.into(), swapped.into_bytes());
    }
    let mut log = Log::new("bd067_03_reorder.jsonl");
    for profile in ["known-answer", "real-anchor"] {
        let t = Instant::now();
        let get = |p: &str| files.get(p).map(Vec::as_slice);
        let get2 = |p: &str| permuted.get(p).map(Vec::as_slice);
        let a = identity::compile(&get, profile)
            .map_err(|e| not_identified(&e))
            .expect("original");
        let b = identity::compile(&get2, profile)
            .map_err(|e| not_identified(&e))
            .expect("reordered");
        assert_eq!(a.1.spec.id(), b.1.spec.id(), "profile {profile}");
        log.push(
            line(
                "BD-067.03",
                "identity",
                "fchem-formulation",
                &id,
                "Evaluated",
                t,
            )
            .input("ingredients.toml", b3(&files["ingredients.toml"]))
            .input(
                "ingredients.toml.reordered",
                b3(&permuted["ingredients.toml"]),
            )
            .extra("profile", format!("\"{profile}\""))
            .extra("formulation_id", format!("\"{}\"", a.1.spec.id().display())),
        );
    }
    let ran = |f: &Files| {
        let receipt = run_profile(
            f.clone(),
            "known-answer",
            Some(empty_corpus()),
            Some("BD-067.03"),
        )
        .receipt;
        produced(stage(&receipt, "identity"), "formulation_id")
            .and_then(|p| p.value.clone())
            .expect("formulation_id")
    };
    assert_eq!(ran(&files), ran(&permuted));
    log.finish();
}

/// BD-067.04 unit: `w_pcm` = 3/10 exactly on the declared mass basis, `Verified` through a K-VER admission with a
/// stored receipt, for both profiles (the arithmetic does not depend on the seal); and through the runner the
/// recipe stage reports it green with the admission policy.
#[test]
fn w_pcm_is_three_tenths_exact_and_verified_only_through_kver() {
    let files = journey_files(DIR);
    let id = journey_id(&files);
    let get = |p: &str| files.get(p).map(Vec::as_slice);
    let mut log = Log::new("bd067_04_recipe.jsonl");
    let mut policies = Vec::new();
    for profile in ["known-answer", "real-anchor"] {
        let t = Instant::now();
        let (index, compiled) = identity::compile(&get, profile)
            .map_err(|e| not_identified(&e))
            .expect("compile");
        assert_eq!(index.w_pcm, Some(r("3/10")));
        let f = recipe::fraction(&compiled, index.w_pcm.expect("w_pcm"))
            .map_err(|e| not_identified(&e))
            .expect("fraction");
        assert_eq!(f.w, r("3/10"), "profile {profile}");
        assert_eq!(f.basis, "mass_fraction");
        let definition = Definition::SimplexFraction {
            masses: compiled.spec.amounts().clone(),
            slot: f.slot.clone(),
        };
        let claim = recipe::claim(
            &definition,
            f.w,
            compiled.spec.id().content_hash().0,
            [7; 32],
        )
        .map_err(|e| not_identified(&e))
        .expect("claim");
        let admitted = recipe::admit(&claim, &definition)
            .map_err(|e| not_identified(&e))
            .expect("K-VER");
        assert_eq!(admitted.colour(), "Verified");
        assert!(
            admitted.lo() <= 0.3 && 0.3 <= admitted.hi(),
            "[{}, {}]",
            admitted.lo(),
            admitted.hi()
        );
        assert!(!admitted.receipt().is_empty());
        log.push(
            line(
                "BD-067.04",
                "recipe",
                "fchem-formulation",
                &id,
                "Evaluated",
                t,
            )
            .input(&index.recipe, b3(get(&index.recipe).expect("recipe")))
            .colour(Some("Verified"))
            .and_then(|l| l.policy(Some(admitted.policy())))
            .expect("log line")
            .extra("profile", format!("\"{profile}\""))
            .extra("w_pcm", format!("\"{}\"", f.w))
            .extra("kver_receipt", format!("\"{}\"", admitted.receipt())),
        );
        policies.push(admitted.policy().to_owned());
    }
    let t = Instant::now();
    let receipt = run_profile(
        files.clone(),
        "known-answer",
        Some(empty_corpus()),
        Some("BD-067.04"),
    )
    .receipt;
    let rec = stage(&receipt, "recipe");
    assert_eq!(rec.outcome, StageOutcome::Evaluated);
    assert_eq!(
        rec.verdict,
        StageVerdict::Green,
        "w_pcm cites a claims row and K-VER admitted it"
    );
    let w = produced(rec, "w_pcm").expect("w_pcm");
    assert_eq!(w.value.as_deref(), Some("3/10"));
    assert!(claims_rows().contains(w.claims_row.as_deref().expect("row")));
    assert_eq!(rec.claim_colour.as_deref(), Some("Verified"));
    assert_eq!(rec.admission_policy.as_deref(), Some(policies[0].as_str()));
    assert!(
        produced(rec, "kver_receipt")
            .and_then(|p| p.value.clone())
            .is_some()
    );
    log.push(
        line(
            "BD-067.04",
            "recipe",
            "fchem-formulation",
            &id,
            "Evaluated",
            t,
        )
        .input("spec_hash", format!("b3:{}", receipt.spec_hash))
        .colour(rec.claim_colour.as_deref())
        .and_then(|l| l.policy(rec.admission_policy.as_deref()))
        .expect("log line"),
    );
    log.finish();
}

/// BD-067.04 unit: amounts whose exact sum overflows `i128` refuse `FCHEM-NUM-OVERFLOW` with no rounding fallback:
/// no stage produces a `w_pcm`.
#[test]
fn an_i128_overflowing_recipe_refuses_num_overflow_with_no_rounding() {
    let mut files = journey_files(DIR);
    let id = journey_id(&files);
    let path = "recipes/known-answer.toml";
    let text = String::from_utf8(files[path].clone()).expect("utf-8");
    // 2^127 - 1 (prime) and 2^126 + 1: their exact sum's denominator is their product, beyond i128.
    let planted = text
        .replace(
            "amount = \"3/10\"",
            "amount = \"1/170141183460469231731687303715884105727\"",
        )
        .replace(
            "amount = \"7/10\"",
            "amount = \"1/85070591730234615865843651857942052865\"",
        );
    assert_ne!(planted, text);
    files.insert(path.into(), planted.into_bytes());
    let get = |p: &str| files.get(p).map(Vec::as_slice);
    let mut log = Log::new("bd067_04_overflow.jsonl");
    let t = Instant::now();
    match identity::compile(&get, "known-answer") {
        Err(NotIdentified::Refused { by, code, .. }) => {
            assert_eq!(by, "fchem-formulation");
            assert_eq!(code, "FCHEM-NUM-OVERFLOW");
        }
        Err(other) => panic!(
            "expected FCHEM-NUM-OVERFLOW, got {}",
            not_identified(&other)
        ),
        Ok(_) => panic!("an i128-overflowing recipe compiled"),
    }
    let receipt = run_profile(
        files.clone(),
        "known-answer",
        Some(empty_corpus()),
        Some("BD-067.04"),
    )
    .receipt;
    let first = stage(&receipt, "identity");
    assert_eq!(
        first.outcome.refusal(),
        Some("FCHEM-NUM-OVERFLOW"),
        "{:?}",
        first.outcome
    );
    assert!(
        receipt
            .stages
            .iter()
            .all(|s| produced(s, "w_pcm").is_none()),
        "no stage may produce a rounded w_pcm"
    );
    assert!(!matches!(
        stage(&receipt, "recipe").outcome,
        StageOutcome::Evaluated
    ));
    log.push(
        line(
            "BD-067.04",
            "recipe",
            "fchem-formulation",
            &id,
            "Refused",
            t,
        )
        .input(path, b3(&files[path]))
        .refusal(Some("FCHEM-NUM-OVERFLOW")),
    );
    log.finish();
}

fn role<'a>(cards: &'a [Resolved], role: &str) -> &'a Resolved {
    cards
        .iter()
        .find(|c| c.card.role == role)
        .unwrap_or_else(|| panic!("no `{role}` card"))
}

/// BD-067.05 unit (known-answer): 3/10 × 200 kJ/kg = 60 kJ/kg as a `Prior` with an `EstimatedDeclaration`, colour
/// `Estimated`, weakest-wins consistent, no per-area value; through the runner the stage is `Evaluated` `Estimated`,
/// and its number is shown only under the full-transition budget row.
#[test]
fn the_known_answer_budget_is_sixty_kj_per_kg_prior_estimated() {
    let files = journey_files(DIR);
    let id = journey_id(&files);
    let get = |p: &str| files.get(p).map(Vec::as_slice);
    let mut log = Log::new("bd067_05_latent.jsonl");
    let t = Instant::now();
    let known = identity::identify(&get, "known-answer", None)
        .map_err(|e| not_identified(&e))
        .expect("identify");
    let (pcm, matrix) = (
        role(&known.cards, "pcm_capsule"),
        role(&known.cards, "matrix"),
    );
    let b = latent::budget(
        r("3/10"),
        pcm,
        matrix,
        known.compiled.spec.id().content_hash().0,
    )
    .expect("budget");
    assert_eq!(b.j_per_kg, r("60000"), "60 kJ/kg in J/kg");
    let subject = known.compiled.spec.id().content_hash().0;
    for (w, expected) in [("0", "0"), ("1", "200000")] {
        let endpoint = latent::budget(r(w), pcm, matrix, subject).expect("mixing limit");
        assert_eq!(endpoint.j_per_kg, r(expected));
        assert_eq!(endpoint.colour(), "Estimated");
    }
    let mut si = pcm.clone();
    let row = si
        .card
        .rows
        .iter_mut()
        .find(|x| x.property == "latent_heat")
        .unwrap();
    row.value = Some(r("200000"));
    row.unit = "J/kg".into();
    assert_eq!(
        latent::budget(r("3/10"), &si, matrix, subject)
            .unwrap()
            .j_per_kg,
        b.j_per_kg
    );
    si.card
        .rows
        .iter_mut()
        .find(|x| x.property == "latent_heat")
        .unwrap()
        .unit = "J/mol".into();
    assert!(
        latent::budget(r("3/10"), &si, matrix, subject)
            .unwrap_err()
            .contains("J/mol")
    );
    assert_eq!(b.claim.form().name(), "Prior");
    assert!(b.claim.declared().is_some(), "an EstimatedDeclaration");
    assert_eq!(b.colour(), "Estimated");
    assert_eq!(b.claim.evidence().numerical.kind, NumericalKind::Estimate);
    assert!(!b.is_no_claim() && b.flipping.is_empty());
    latent::weakest_wins(pcm, matrix, &b).expect("weakest wins");
    let passport = latent::passport(&b);
    assert!(passport.starts_with("budget Prior;"), "{passport}");
    assert!(
        passport.contains("per-area value not reported"),
        "{passport}"
    );
    log.push(
        line(
            "BD-067.05",
            "latent-budget",
            "fchem-claim",
            &id,
            "Evaluated",
            t,
        )
        .input(&pcm.card.id, pcm.digest.clone())
        .input(&matrix.card.id, matrix.digest.clone())
        .colour(Some("Estimated"))
        .expect("log line")
        .extra("profile", "\"known-answer\"".into())
        .extra("budget_j_per_kg", format!("\"{}\"", b.j_per_kg)),
    );

    let t = Instant::now();
    let receipt = run_profile(
        files.clone(),
        "known-answer",
        Some(empty_corpus()),
        Some("BD-067.05"),
    )
    .receipt;
    let rec = stage(&receipt, "latent_budget");
    assert_eq!(rec.outcome, StageOutcome::Evaluated);
    assert_eq!(rec.claim_colour.as_deref(), Some("Estimated"));
    assert_eq!(rec.admission_policy, None);
    let keys: Vec<&str> = rec.produced.iter().map(|p| p.key.as_str()).collect();
    assert_eq!(
        keys,
        ["latent_heat_budget_j_kg", "claim_passport_fragment"],
        "no per-area value"
    );
    let number = produced(rec, "latent_heat_budget_j_kg").expect("budget number");
    match &number.claims_row {
        Some(row) if claims_rows().contains(row) => {
            assert_eq!(number.value.as_deref(), Some("60000"));
            assert_eq!(rec.verdict, StageVerdict::Green);
        }
        _ => {
            assert_eq!(
                number.value, None,
                "a number with no claims row is withheld (§37.3)"
            );
            assert!(
                matches!(&rec.verdict, StageVerdict::Red(why) if why.contains("withheld")),
                "{:?}",
                rec.verdict
            );
        }
    }
    log.push(
        line(
            "BD-067.05",
            "latent-budget",
            "fchem-claim",
            &id,
            "Evaluated",
            t,
        )
        .input("spec_hash", format!("b3:{}", receipt.spec_hash))
        .colour(rec.claim_colour.as_deref())
        .expect("log line")
        .extra("withheld", (number.value.is_none()).to_string()),
    );
    log.finish();
}

/// BD-067.05 unit (real-anchor): the FSRI matrix card's eight `unstated` rows make the composed budget `NoClaim` by
/// weakest wins, still colour `Estimated`, rung ER-N, and the passport names the pack as the flipping unknown.
#[test]
fn the_real_anchor_budget_is_no_claim_naming_the_fsri_pack() {
    let files = journey_files(DIR);
    let id = journey_id(&files);
    let get = |p: &str| files.get(p).map(Vec::as_slice);
    let mut log = Log::new("bd067_05_latent_anchor.jsonl");
    let t = Instant::now();
    let listed = cards::profile_cards(
        get("ingredients.toml").expect("ingredients"),
        "real-anchor",
        &get,
    )
    .expect("real-anchor cards");
    let resolved: Vec<Resolved> = listed
        .iter()
        .map(|(card, bytes)| match &card.source {
            Source::Fixture(_) => cards::resolve(card, *bytes, None).expect("fixture card"),
            // Stand-in: the pack is unsealed until BD-056, so its digest here is a labelled placeholder.
            Source::Corpus(pack) => Resolved {
                card: card.clone(),
                digest: b3(format!("stand-in for unsealed pack {pack}").as_bytes()),
                under: "data/chemdb seal",
                documents: Vec::new(),
            },
        })
        .collect();
    let (pcm, matrix) = (role(&resolved, "pcm_capsule"), role(&resolved, "matrix"));
    let b = latent::budget(r("3/10"), pcm, matrix, [1; 32]).expect("budget");
    assert!(b.is_no_claim(), "an unstated row absorbs");
    assert_eq!(b.claim.evidence().numerical.kind, NumericalKind::NoClaim);
    assert_eq!(b.colour(), "Estimated");
    assert_eq!(b.claim.rung().map(|g| g.level().as_str()), Some("ER-N"));
    latent::weakest_wins(pcm, matrix, &b).expect("weakest wins");
    let passport = latent::passport(&b);
    assert!(
        passport.starts_with("budget NoClaim (weakest wins);"),
        "{passport}"
    );
    assert!(!passport.contains("budget Prior"), "{passport}");
    assert!(
        passport.contains(&format!("pack {FSRI_PACK}"))
            && passport.contains("8 of 8 composed uncertainty rows unstated"),
        "{passport}"
    );
    log.push(
        line(
            "BD-067.05",
            "latent-budget",
            "fchem-claim",
            &id,
            "Evaluated",
            t,
        )
        .input(&pcm.card.id, pcm.digest.clone())
        .input(&matrix.card.id, matrix.digest.clone())
        .colour(Some("Estimated"))
        .expect("log line")
        .extra("profile", "\"real-anchor\"".into())
        .extra("numerical", "\"NoClaim\"".into())
        .extra(
            "flipping",
            fchem_vv::harness::log::json_str(&b.flipping.join("; ")),
        ),
    );
    log.finish();
}

#[test]
fn latent_budget_refuses_out_of_range_w_and_malformed_pcm_cards() {
    fn latent_row(p: &mut Resolved) -> &mut cards::Row {
        p.card
            .rows
            .iter_mut()
            .find(|x| x.property == "latent_heat")
            .expect("latent_heat")
    }
    let files = journey_files(DIR);
    let get = |p: &str| files.get(p).map(Vec::as_slice);
    let known = identity::identify(&get, "known-answer", None)
        .map_err(|e| not_identified(&e))
        .expect("identify");
    let (pcm, matrix) = (
        role(&known.cards, "pcm_capsule"),
        role(&known.cards, "matrix"),
    );
    let subject = known.compiled.spec.id().content_hash().0;
    for (w, expected) in [("3/10", "60000"), ("0", "0"), ("1", "200000")] {
        let b = latent::budget(r(w), pcm, matrix, subject)
            .unwrap_or_else(|e| panic!("control w={w} refused: {e}"));
        assert_eq!(b.j_per_kg, r(expected), "w={w}");
        assert_eq!(b.colour(), "Estimated", "w={w}");
    }
    for (label, w) in [("w < 0", "-1/10"), ("w > 1", "11/10")] {
        assert!(
            latent::budget(r(w), pcm, matrix, subject).is_err(),
            "{label}"
        );
    }
    type Edit = fn(&mut Resolved);
    let cases: [(&str, Edit); 4] = [
        ("duplicate latent_heat row", |p| {
            let mut dup = p.card.row("latent_heat").expect("latent_heat").clone();
            dup.value = Some(r("150"));
            p.card.rows.push(dup);
        }),
        ("negative rel_half_width", |p| {
            latent_row(p).uncertainty = cards::Uncertainty::Stated(r("-1/20"));
        }),
        ("inverted window_c", |p| {
            p.card.window_c = Some((r("40"), r("20")))
        }),
        ("negative latent_heat value", |p| {
            latent_row(p).value = Some(r("-200"))
        }),
    ];
    for (label, edit) in cases {
        let mut bad = pcm.clone();
        edit(&mut bad);
        assert!(
            latent::budget(r("3/10"), &bad, matrix, subject).is_err(),
            "{label}"
        );
    }
}
