//! The §30.6 oracle shared by the BD-055 re-key tests: the five `seed-v1` Tg rows typed from the plan (pack, claim id,
//! source and compiled spellings, `properties.tsv` line, value, method family, added axes, source label), the pinned
//! FrankenSim checkout, and an independent byte scan of a row. Nothing here is read from the records under test.
#![allow(dead_code)]

use fchem_packs::import::rekey::{SourcePack, UpstreamPackRef};
use fchem_packs::import::{self, SEED_TG_PACKS};
use fchem_registry::record::rekey::load_dir;
use fchem_registry::{AddedAxis, LEGACY_TG, MethodFamily, Rekey, RekeyFields};
use std::path::PathBuf;

/// One §30.6 row as the plan states it.
pub struct OracleRow {
    pub row: u8,
    pub pack_id: &'static str,
    pub claim_id: &'static str,
    pub source_key: &'static str,
    pub compiled_key: &'static str,
    /// 1-based line of the `scalar` line in `properties.tsv`.
    pub line: usize,
    pub value_k: f64,
    pub family: MethodFamily,
    /// `(name, lower, upper, caveat)` in canonical (name) order.
    pub axes: &'static [(&'static str, u8, u8, Option<&'static str>)],
    pub source_label: Option<&'static str>,
}

const DSC_UNKNOWN: [(&str, u8, u8, Option<&str>); 2] = [
    ("dsc_convention_known", 0, 0, None),
    ("heating_rate_known", 0, 0, None),
];

pub const ROWS: [OracleRow; 5] = [
    OracleRow {
        row: 1,
        pack_id: "glass-borosilicate-duran-ntrs-19860021558",
        claim_id: "glass-transition-temperature",
        source_key: "glass_transition_temperature",
        compiled_key: "glass-transition-temperature",
        line: 18,
        value_k: 803.15,
        family: MethodFamily::Unstated,
        axes: &[("test_method_known", 0, 0, None)],
        source_label: None,
    },
    OracleRow {
        row: 2,
        pack_id: "henkel-loctite-ea9466-seven-day-film-2025",
        claim_id: "glass-transition",
        source_key: "glass_transition_temperature",
        compiled_key: "glass-transition-temperature",
        line: 33,
        value_k: 335.15,
        family: MethodFamily::Dma,
        axes: &[("dma_convention_known", 0, 0, None)],
        source_label: None,
    },
    OracleRow {
        row: 3,
        pack_id: "rosin-glass-transition-woodhouse-euphonics-9-6",
        claim_id: "violin-rosin-glass-transition",
        source_key: "violin_rosin_glass_transition_temperature",
        compiled_key: "violin_rosin_glass_transition_temperature",
        line: 3,
        value_k: 322.15,
        family: MethodFamily::Dsc,
        axes: &DSC_UNKNOWN,
        source_label: Some("violin_rosin_glass_transition_temperature"),
    },
    OracleRow {
        row: 4,
        pack_id: "rosin-glass-transition-woodhouse-euphonics-9-6",
        claim_id: "bass-rosin-glass-transition",
        source_key: "double_bass_rosin_glass_transition_temperature",
        compiled_key: "double_bass_rosin_glass_transition_temperature",
        line: 6,
        value_k: 289.15,
        family: MethodFamily::Dsc,
        axes: &DSC_UNKNOWN,
        source_label: Some("double_bass_rosin_glass_transition_temperature"),
    },
    OracleRow {
        row: 5,
        pack_id: "rosin-violin-glass-transition-woodhouse-galluzzo-2025",
        claim_id: "glass-transition-temperature",
        source_key: "glass_transition_temperature_about",
        compiled_key: "glass_transition_temperature_about",
        line: 3,
        value_k: 323.15,
        family: MethodFamily::Calorimetry,
        axes: &[
            ("dsc_convention_known", 0, 0, None),
            ("heating_rate_known", 0, 0, None),
            ("value_qualifier_approximate", 1, 1, Some("source_rounded")),
        ],
        source_label: Some("glass_transition_temperature_about"),
    },
];

pub fn workspace() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The pinned checkout. Fails, never skips: it is a build input of this crate (fs-matdb comes from it).
pub fn frankensim() -> PathBuf {
    let home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cargo")));
    let explicit = std::env::var_os("FCHEM_FRANKENSIM_ROOT").map(PathBuf::from);
    import::locate_frankensim(&workspace(), explicit, home)
        .expect("pinned FrankenSim checkout with data/matdb/seed-v1")
}

/// The four seed-v1 Tg packs, read under OPEN-DATA-10.
pub fn seed_packs() -> Vec<SourcePack> {
    let fs = frankensim();
    SEED_TG_PACKS
        .iter()
        .map(|(id, ..)| SourcePack::read_seed(&fs, id).unwrap_or_else(|e| panic!("{id}: {e}")))
        .collect()
}

/// The pinned file bytes of one pack, read directly (not through the crate).
pub fn pack_file(pack_id: &str, file: &str) -> Vec<u8> {
    std::fs::read(frankensim().join(import::SEED_DIR).join(pack_id).join(file))
        .unwrap_or_else(|e| panic!("{pack_id}/{file}: {e}"))
}

pub fn pack_ref<'p>(packs: &'p [SourcePack], pack_id: &str) -> &'p UpstreamPackRef {
    packs
        .iter()
        .find(|p| p.reference().pack_id() == pack_id)
        .unwrap_or_else(|| panic!("pack {pack_id} not read"))
        .reference()
}

pub fn oracle_axes(row: &OracleRow) -> Vec<AddedAxis> {
    row.axes
        .iter()
        .map(|(n, lo, hi, c)| AddedAxis::new(n, *lo, *hi, *c).expect("§30.6 axis"))
        .collect()
}

/// The record §30.6 prescribes for `row`, bound to the pack as read.
pub fn oracle_record(row: &OracleRow, packs: &[SourcePack]) -> Rekey {
    Rekey::new(RekeyFields {
        pack: pack_ref(packs, row.pack_id).to_record().expect("pack ref"),
        claim_id: row.claim_id.to_owned(),
        source_key: row.source_key.to_owned(),
        compiled_key: row.compiled_key.to_owned(),
        target_key: LEGACY_TG.to_owned(),
        method_family: row.family,
        added_axes: oracle_axes(row),
        source_label: row.source_label.map(str::to_owned),
        anchor_eligible: false,
    })
    .expect("§30.6 record")
}

pub fn records_dir() -> PathBuf {
    workspace().join("data/chemreg/rekey")
}

/// The committed records, checked one by one against the oracle. A missing file fails with its exact name and text.
pub fn committed_records(packs: &[SourcePack]) -> Vec<Rekey> {
    let dir = records_dir();
    let mut out = Vec::new();
    let mut missing = String::new();
    for row in &ROWS {
        let expected = oracle_record(row, packs);
        let path = dir.join(expected.file_name());
        match std::fs::read_to_string(&path) {
            Ok(text) => assert_eq!(text, expected.to_text(), "row {}: record text", row.row),
            Err(e) => missing.push_str(&format!(
                "row {}: {} ({e}); §30.6 prescribes this record:\n{}",
                row.row,
                expected.file_name(),
                expected.to_text()
            )),
        }
        out.push(expected);
    }
    assert!(missing.is_empty(), "missing records:\n{missing}");
    let loaded = load_dir(&dir).expect("data/chemreg/rekey loads");
    let mut want: Vec<String> = out.iter().map(|r| r.id().display()).collect();
    let mut got: Vec<String> = loaded.iter().map(|r| r.id().display()).collect();
    want.sort();
    got.sort();
    assert_eq!(
        got, want,
        "data/chemreg/rekey holds exactly the five records"
    );
    out
}

/// The row's lines in `properties.tsv`, by an independent scan: the `scalar` line, then the `uncertainty` and
/// `validity` lines for the claim id, in file order, with 1-based line numbers.
pub fn scan_row(source: &[u8], claim_id: &str) -> Vec<(usize, Vec<u8>)> {
    let text = std::str::from_utf8(source).expect("utf-8");
    let scalar = format!("scalar\t{claim_id}\t");
    let others = [
        format!("uncertainty\t{claim_id}\t"),
        format!("validity\t{claim_id}\t"),
    ];
    let numbered: Vec<(usize, &str)> = text
        .split('\n')
        .enumerate()
        .map(|(i, l)| (i + 1, l))
        .collect();
    let mut out: Vec<(usize, Vec<u8>)> = numbered
        .iter()
        .filter(|(_, l)| l.starts_with(&scalar))
        .map(|(n, l)| (*n, l.as_bytes().to_vec()))
        .collect();
    out.extend(
        numbered
            .iter()
            .filter(|(_, l)| others.iter().any(|p| l.starts_with(p.as_str())))
            .map(|(n, l)| (*n, l.as_bytes().to_vec())),
    );
    out
}

/// The §30.6 axis oracle: every disagreement between a re-keyed row's added axes and §30.6's for its row.
pub fn axis_disagreements(pack_id: &str, claim_id: &str, axes: &[AddedAxis]) -> Vec<String> {
    let Some(row) = ROWS
        .iter()
        .find(|r| r.pack_id == pack_id && r.claim_id == claim_id)
    else {
        return vec![format!("{pack_id}/{claim_id} is not a §30.6 row")];
    };
    let mut out = Vec::new();
    for want in oracle_axes(row) {
        match axes.iter().find(|a| a.name() == want.name()) {
            None => out.push(format!("row {}: {} dropped", row.row, want.name())),
            Some(got) if got != &want => out.push(format!(
                "row {}: {} is {:?}, §30.6 says {:?}",
                row.row,
                want.name(),
                (got.bounds(), got.caveat()),
                (want.bounds(), want.caveat())
            )),
            Some(_) => {}
        }
    }
    for extra in axes
        .iter()
        .filter(|a| !row.axes.iter().any(|w| w.0 == a.name()))
    {
        out.push(format!("row {}: {} is not §30.6's", row.row, extra.name()));
    }
    out
}
