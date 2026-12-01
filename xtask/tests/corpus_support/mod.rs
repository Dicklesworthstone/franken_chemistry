//! Shared fixtures for the `check-corpus-licenses` tests (BD-054): a std-only seeded PRNG, a synthesiser for packs in
//! the on-disk form `fchem-packs` writes (`CompositeManifest::encode`, `RightsExt::encode`, `sidecar_text`,
//! `material_tsv::write`), licence-map and register renderers, an honest baseline corpus, and scratch directories under
//! `CARGO_TARGET_TMPDIR` (the build-SSD target dir; never in git).
//!
//! Every "quarantined" or "listed" byte here is synthetic text written by the test: no NIST, NC/ND, GAFF2 or other
//! restricted material is read or written.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use xtask::check_corpus_licenses::Corpus;
use xtask::check_corpus_licenses::corpus::{DataManifest, Pack, Partition, TrackedFile};
use xtask::journey::b3;
use xtask::registry_toml::format_toml_string as q;

/// SplitMix64: std-only, deterministic, seeded.
#[derive(Debug, Clone)]
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % (n.max(1) as u64)).unwrap_or(0)
    }

    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i + 1);
            v.swap(i, j);
        }
    }

    pub fn word(&mut self, len: usize) -> String {
        const A: &[u8] = b"abdefhijklmnpqrstuvwxyz0123456789";
        (0..len).map(|_| A[self.below(A.len())] as char).collect()
    }
}

/// Property case count ([U] default: at least 256).
pub const CASES: u64 = 256;

pub const CC_BY: &str = "CC-BY-4.0";
pub const FACTS: &str = "Attributed-Numerical-Facts-Only-No-Source-Document-License";
pub const CC_BY_SA: &str = "CC-BY-SA-4.0";
pub const NC_ND: &str =
    "Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International (CC BY-NC-ND 4.0)";
pub const US_GOV: &str = "Work-of-the-US-Government-Public-Use-Permitted";
pub const ONE_KEY: &str = "US-Government-NBS-Publication-Attribution-Retained";
pub const NIST_PUBLIC: &str = "NIST-Public-Information-Attribution-Requested";
pub const POLYMETRIX_CITATION: &str = "PolyMetriX CuratedGlassTempDataset, https://doi.org/10.5281/zenodo.15210035, \
     md5 833ca70192089b0613b3292394b91c57";

/// One map row to render.
#[derive(Debug, Clone)]
pub struct Row {
    pub licence: String,
    pub tier: &'static str,
    pub curators: Vec<&'static str>,
    pub conditions: String,
}

pub fn row(licence: &str, tier: &'static str, curators: &[&'static str]) -> Row {
    Row {
        licence: licence.to_owned(),
        tier,
        curators: curators.to_vec(),
        conditions: String::new(),
    }
}

pub const TWO: [&str; 2] = ["curator-a (synthetic)", "curator-b (synthetic)"];

/// The honest baseline map rows.
pub fn map_rows() -> Vec<Row> {
    let mut us = row(US_GOV, "T-OPEN", &TWO);
    us.conditions =
        "US Government work: T-OPEN with jurisdiction US recorded per pack; else T-FACTS".into();
    vec![
        row(CC_BY, "T-OPEN", &TWO),
        row(FACTS, "T-FACTS", &TWO),
        row(CC_BY_SA, "T-SHAREALIKE", &TWO),
        row(NC_ND, "T-QUARANTINE", &TWO),
        row(NIST_PUBLIC, "T-OPEN", &TWO),
        us,
        row(ONE_KEY, "T-OPEN", &TWO[..1]),
    ]
}

pub fn map_toml(rows: &[Row]) -> String {
    let mut t = String::from(
        "schema = \"fchem.licence-map.v1\"\nupstream = \"synthetic\"\nupstream_rev = \"0\"\nmanifests = 0\n\
         distinct_strings = 0\ndefault_tier = \"T-QUARANTINE\"\n",
    );
    for r in rows {
        t.push_str(&format!(
            "\n[[row]]\nlicence = {}\npacks = 1\nproposed_tier = {}\nconditions = {}\nattributions = [\n",
            q(&r.licence),
            q(r.tier),
            q(&r.conditions)
        ));
        for c in &r.curators {
            t.push_str(&format!(
                "  {{ curator = {}, date = \"2026-12-01\", rationale = \"synthetic test row\" }},\n",
                q(c)
            ));
        }
        t.push_str("]\n");
    }
    t
}

/// One register source to render.
#[derive(Debug, Clone)]
pub struct Src {
    pub id: &'static str,
    pub name: &'static str,
    pub locator: &'static str,
    pub licence: &'static str,
    pub tier: &'static str,
    pub evidence: bool,
}

pub fn sources() -> Vec<Src> {
    vec![
        Src {
            id: "polymetrix-cgtd",
            name: "PolyMetriX CuratedGlassTempDataset",
            locator: "https://doi.org/10.5281/zenodo.15210035",
            licence: "CC-BY-4.0",
            tier: "T-OPEN",
            evidence: true,
        },
        Src {
            id: "neurips-opp-2025",
            name: "NeurIPS Open Polymer Prediction 2025",
            locator: "https://www.kaggle.com/competitions/neurips-open-polymer-prediction-2025",
            licence: "not read",
            tier: "T-QUARANTINE",
            evidence: false,
        },
        Src {
            id: "chembl",
            name: "ChEMBL",
            locator: "https://www.ebi.ac.uk/chembl/",
            licence: "CC-BY-SA-3.0",
            tier: "T-SHAREALIKE",
            evidence: true,
        },
    ]
}

pub fn register_toml(srcs: &[Src], extra_rows: &str) -> String {
    let mut t = String::from(
        "schema = \"fchem.source-register.v1\"\nhash_algorithm = \"BLAKE3\"\ndefault_tier = \"T-QUARANTINE\"\n",
    );
    for s in srcs {
        t.push_str(&format!(
            "\n[[source]]\nid = {}\nname = {}\nlocator = {}\nobservables = [\"Tg\"]\nproposed_tier = {}\nlicence = {}\n\
             evidence_blake3 = {}\nopen_items = []\n",
            q(s.id),
            q(s.name),
            q(s.locator),
            q(s.tier),
            q(s.licence),
            q(if s.evidence { "5ce0b7ab9507ce7c0e709e5106fa0e80f627673dc734fcaf8ac296b41a096644" } else { "" })
        ));
    }
    for name in ["PoLyInfo", "MatWeb", "CAMPUS", "UL Prospector"] {
        t.push_str(&format!(
            "\n[[rejected]]\nname = {}\nreason = \"hard reject\"\ncite = \"B5\"\n",
            q(name)
        ));
    }
    t.push_str(extra_rows);
    t
}

/// A pack to synthesise.
#[derive(Debug, Clone)]
pub struct PackSpec {
    pub id: String,
    pub dir: String,
    pub partition: Option<Partition>,
    pub tier: String,
    pub licence: String,
    pub rights_licence: Option<String>,
    pub citation: String,
    pub terms: String,
    pub claims: usize,
    pub provenance: Option<String>,
    pub role: &'static str,
    /// Bytes of the compiled part (`pack.bin`), synthetic.
    pub compiled: Vec<u8>,
}

impl PackSpec {
    pub fn new(id: &str, partition: Partition, tier: &str, licence: &str, citation: &str) -> Self {
        Self {
            id: id.to_owned(),
            dir: format!("{}/{id}", partition.dir()),
            partition: Some(partition),
            tier: tier.to_owned(),
            licence: licence.to_owned(),
            rights_licence: None,
            citation: citation.to_owned(),
            terms: "permitted by upstream".to_owned(),
            claims: 3,
            provenance: None,
            role: if partition == Partition::Models {
                "calibrated-model"
            } else {
                "observation"
            },
            compiled: format!("synthetic compiled pack {id}").into_bytes(),
        }
    }

    pub fn provenance(mut self, text: &str) -> Self {
        self.provenance = Some(text.to_owned());
        self
    }

    pub fn claims(mut self, n: usize) -> Self {
        self.claims = n;
        self
    }

    /// The pack's files, byte-for-byte as `fchem-packs` lays them out.
    pub fn files(&self) -> BTreeMap<String, Vec<u8>> {
        let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        files.insert(
            "manifest.tsv".into(),
            format!(
                "frankensim.matdb-manifest.v1\npack_id\t{}\nredistribution\tpermitted\t{}\ncitation\t{}\nlicense\t{}\n\
                 source\tprimary\tproperties.tsv\tmaterial-tsv-v1\n",
                self.id, self.terms, self.citation, self.licence
            )
            .into_bytes(),
        );
        let mut props = String::from(
            "frankensim.matdb-source.v1\nobservation\tobs-1\tspecimen-1\tDSC midpoint\tnone\n",
        );
        for i in 1..=self.claims {
            props.push_str(&format!(
                "scalar\tclaim-{i}\tobs-1\ttg\t{}\tK\tconstant\n",
                300 + i
            ));
        }
        files.insert("properties.tsv".into(), props.into_bytes());
        files.insert("pack.bin".into(), self.compiled.clone());
        files.insert(
            "sidecar.tsv".into(),
            format!(
                "fchem.sidecar.v1\norigin\tMeasured\nrole\t{}\nwire_version\t1\nconsumer\tfs-material::tg\ninput_selection\t-\n",
                self.role
            )
            .into_bytes(),
        );
        files.insert(
            "rights_ext.tsv".into(),
            format!(
                "fchem.rights-ext.v1\ntier\t{}\nlicence\t{}\nlicence_map\t-\nresolution\tapplied\n",
                self.tier,
                self.rights_licence.as_deref().unwrap_or(&self.licence)
            )
            .into_bytes(),
        );
        let mut parts = vec![
            ("compiled", "pack.bin", "fs-matdb.normalized-pack"),
            ("manifest", "manifest.tsv", "material-tsv-v1"),
            ("rights_ext", "rights_ext.tsv", "fchem.rights-ext.v1"),
            ("sidecar", "sidecar.tsv", "fchem.sidecar.v1"),
            ("source", "properties.tsv", "material-tsv-v1"),
        ];
        if let Some(p) = &self.provenance {
            files.insert("provenance_ext.bin".into(), p.clone().into_bytes());
            parts.push((
                "provenance_ext",
                "provenance_ext.bin",
                "fchem.provenance-ext.v1",
            ));
        }
        parts.sort();
        let mut composite = format!(
            "fchem.composite-manifest.v1\npack_id\t{}\nkind\tmaterial-tsv-v1\norigin\tMeasured\nrole\t{}\nwire_version\t1\n\
             compiled_hash\t{}\nsupersedes\t-\nconsumer\tfs-material::tg\n",
            self.id,
            self.role,
            b3::hex(&b3::hash(&self.compiled))
        );
        for (name, file, schema) in parts {
            composite.push_str(&format!(
                "part\t{name}\t{file}\t{schema}\tmandatory\tb3:{}\n",
                b3::hex(&b3::hash(&files[file]))
            ));
        }
        files.insert("COMPOSITE".into(), composite.into_bytes());
        files
    }

    pub fn pack(&self) -> Pack {
        Pack::from_files(&self.dir, self.partition, &self.files())
    }
}

/// Synthetic quarantined payload bytes for pack `id` (test-written text, never real restricted material).
pub fn quarantined_bytes(id: &str) -> Vec<u8> {
    format!("SYNTHETIC quarantined payload for {id}: stands in for NC-ND bytes; not real data\n")
        .into_bytes()
}

/// A quarantine receipt listing `payload` (as `fchem-packs`' `QuarantineReceipt::encode`).
pub fn receipt(id: &str, payload: &[u8]) -> String {
    format!(
        "fchem.quarantine-receipt.v1\npack_id\t{id}\nlocator\tquarantine/{id}\ncomposite\tb3:{}\nfile\tpack.bin\tb3:{}\n",
        b3::hex(&b3::hash(format!("composite of {id}").as_bytes())),
        b3::hex(&b3::hash(payload))
    )
}

/// A receipt for a whole quarantined pack, as `fchem-packs`' `QuarantineStore::admit` writes it: the `COMPOSITE`
/// digest, then every pack file (the `COMPOSITE` included) by name and digest.
pub fn full_receipt(id: &str, files: &BTreeMap<String, Vec<u8>>) -> String {
    let mut t = format!(
        "fchem.quarantine-receipt.v1\npack_id\t{id}\nlocator\tquarantine/{id}\ncomposite\tb3:{}\n",
        b3::hex(&b3::hash(&files["COMPOSITE"]))
    );
    for (name, bytes) in files {
        t.push_str(&format!("file\t{name}\tb3:{}\n", b3::hex(&b3::hash(bytes))));
    }
    t
}

/// A whole synthetic workspace: files on disk (relative path → bytes) and which of them git tracks.
#[derive(Debug, Clone, Default)]
pub struct World {
    pub files: BTreeMap<String, Vec<u8>>,
    pub untracked: Vec<String>,
}

impl World {
    pub fn add(&mut self, path: &str, bytes: impl Into<Vec<u8>>) {
        self.files.insert(path.to_owned(), bytes.into());
    }

    pub fn add_untracked(&mut self, path: &str, bytes: impl Into<Vec<u8>>) {
        self.add(path, bytes);
        self.untracked.push(path.to_owned());
    }

    pub fn add_pack(&mut self, spec: &PackSpec) {
        for (name, bytes) in spec.files() {
            self.add(&format!("{}/{name}", spec.dir), bytes);
        }
    }

    /// Admit `files` (a whole pack, synthetic) to the untracked quarantine store with its receipt.
    pub fn add_quarantined(&mut self, id: &str, files: &BTreeMap<String, Vec<u8>>) {
        for (name, bytes) in files {
            self.add_untracked(&format!("quarantine/{id}/{name}"), bytes.clone());
        }
        self.add_untracked(&format!("quarantine/{id}/RECEIPT"), full_receipt(id, files));
    }

    pub fn remove(&mut self, path: &str) {
        self.files.remove(path);
        self.untracked.retain(|p| p != path);
    }

    /// The `git ls-files -z` listing of the tracked files.
    pub fn listing(&self) -> String {
        self.files
            .keys()
            .filter(|p| !self.untracked.contains(p))
            .map(|p| format!("{p}\0"))
            .collect()
    }

    /// Write into a fresh scratch directory; returns (root, listing file).
    pub fn write(&self, name: &str) -> (PathBuf, PathBuf) {
        let root = scratch(name);
        for (p, b) in &self.files {
            let path = root.join(p);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
            std::fs::write(&path, b).expect("write fixture");
        }
        let listing = root.with_extension("tracked");
        std::fs::write(&listing, self.listing()).expect("write listing");
        (root, listing)
    }

    /// The corpus as the loader sees it on disk (`deny_digests` forces hashing).
    pub fn load(&self, name: &str, deny_digests: bool) -> Corpus {
        let (root, _) = self.write(name);
        xtask::check_corpus_licenses::corpus::load(
            &root,
            &xtask::check_corpus_licenses::corpus::TrackedSource::Listing(self.listing()),
            deny_digests,
        )
        .expect("load corpus")
    }
}

/// The honest baseline: map, register, a PolyMetriX T-OPEN pack, a 32-claim T-FACTS pack, a sealed share-alike
/// pack, a locator-and-receipt quarantine entry for an NC-ND upstream pack (no derived pack), and ordinary files.
pub fn honest_world() -> World {
    let mut w = World::default();
    w.add("data/chemreg/licence-map.toml", map_toml(&map_rows()));
    w.add(
        "data/chemreg/source-register.toml",
        register_toml(&sources(), ""),
    );
    w.add("README.md", "# synthetic workspace\n");
    w.add("crates/demo/src/lib.rs", "//! demo crate\npub fn f() {}\n");
    w.add_pack(&polymetrix());
    w.add_pack(
        &PackSpec::new(
            "fchem-facts-handbook",
            Partition::Root,
            "T-FACTS",
            FACTS,
            "Handbook of polymer data, table 4",
        )
        .claims(32),
    );
    let sa = PackSpec::new(
        "fchem-sa-chembl",
        Partition::ShareAlike,
        "T-SHAREALIKE",
        CC_BY_SA,
        "ChEMBL 33, https://www.ebi.ac.uk/chembl/",
    )
    .provenance("source\tchembl\n");
    w.add_pack(&sa);
    w.add("data/chemdb/sharealike/SEAL", "fchem.corpus-seal.v1\npartition\tdata/chemdb/sharealike\npacks\t1\npack\tfchem-sa-chembl\n");
    w.add("data/chemdb/SEAL", "fchem.corpus-seal.v1\npartition\tdata/chemdb\npacks\t2\npack\tfchem-facts-handbook\npack\tfchem-tg-polymetrix\n");
    let payload = quarantined_bytes("fchem-ndpack-a");
    w.add_untracked("quarantine/fchem-ndpack-a/pack.bin", payload.clone());
    w.add_untracked(
        "quarantine/fchem-ndpack-a/RECEIPT",
        receipt("fchem-ndpack-a", &payload),
    );
    // Receipt text may be cited anywhere (§32.4: locators, digests and derived receipts only).
    w.add(
        "docs/quarantine-receipts/fchem-ndpack-a.RECEIPT",
        receipt("fchem-ndpack-a", &payload),
    );
    w
}

pub fn polymetrix() -> PackSpec {
    PackSpec::new(
        "fchem-tg-polymetrix",
        Partition::Root,
        "T-OPEN",
        CC_BY,
        POLYMETRIX_CITATION,
    )
    .provenance("source\tpolymetrix-cgtd\n")
    .claims(5)
}

/// The honest corpus in memory (no disk).
pub fn honest_corpus() -> Corpus {
    corpus_of(&honest_world())
}

/// Build a corpus in memory from a world, reading packs, quarantine, manifests and tracked files as the loader does.
pub fn corpus_of(w: &World) -> Corpus {
    let mut c = Corpus::empty();
    if let Some(b) = w.files.get("data/chemreg/licence-map.toml") {
        c.set_map_text(&String::from_utf8_lossy(b));
    }
    if let Some(b) = w.files.get("data/chemreg/source-register.toml") {
        c.set_register_text(&String::from_utf8_lossy(b));
    }
    let mut packs: BTreeMap<(String, Option<Partition>), BTreeMap<String, Vec<u8>>> =
        BTreeMap::new();
    // Quarantine directory → its files, added a directory at a time as the loader does (`Quarantine::add_dir`).
    let mut quarantine: BTreeMap<String, Vec<(String, Vec<u8>)>> = BTreeMap::new();
    for (p, b) in &w.files {
        let parts: Vec<&str> = p.split('/').collect();
        let partition = if p.starts_with("data/chemdb/sharealike/") {
            Some(Partition::ShareAlike)
        } else if p.starts_with("data/chemdb/models/") {
            Some(Partition::Models)
        } else if p.starts_with("data/chemdb/") {
            Some(Partition::Root)
        } else {
            None
        };
        if let Some(part) = partition {
            let depth = part.dir().split('/').count();
            if parts.len() == depth + 1 && parts[depth] == "SEAL" {
                c.seals
                    .insert(part, String::from_utf8_lossy(b).into_owned());
            } else if parts.len() == depth + 2 {
                let dir = parts[..=depth].join("/");
                packs
                    .entry((dir, Some(part)))
                    .or_default()
                    .insert(parts[depth + 1].to_owned(), b.clone());
            }
        } else if p.starts_with("quarantine/") {
            quarantine
                .entry(parts[..parts.len() - 1].join("/"))
                .or_default()
                .push((p.clone(), b.clone()));
        } else if p.ends_with("/COMPOSITE")
            || parts.len() >= 2
                && w.files
                    .contains_key(&format!("{}/COMPOSITE", parts[..parts.len() - 1].join("/")))
        {
            let dir = parts[..parts.len() - 1].join("/");
            packs
                .entry((dir, None))
                .or_default()
                .insert(parts[parts.len() - 1].to_owned(), b.clone());
        }
        if p.starts_with("data/")
            && p.ends_with(".toml")
            && let Some(m) = DataManifest::from_text(p, &String::from_utf8_lossy(b))
        {
            c.data_manifests.push(m);
        }
    }
    for ((dir, part), files) in packs {
        c.packs.push(Pack::from_files(&dir, part, &files));
    }
    for files in quarantine.values() {
        c.quarantine.add_dir(files);
    }
    c.ci_record = w
        .files
        .get("docs/delivery/CI.md")
        .map(|b| String::from_utf8_lossy(b).into_owned());
    c.tracked = Some(
        w.files
            .iter()
            .filter(|(p, _)| !w.untracked.contains(p))
            .map(|(p, b)| TrackedFile::from_bytes(p, b))
            .collect(),
    );
    c.hashed = true;
    let files = w.files.clone();
    c.derive_vendored(&|p| {
        files
            .get(p)
            .map(|b| String::from_utf8_lossy(b).into_owned())
    });
    c.digest = xtask::check_corpus_licenses::corpus::digest_of(&c);
    c
}

static SCRATCH: AtomicUsize = AtomicUsize::new(0);

/// A fresh directory under `CARGO_TARGET_TMPDIR` (scratch on the build SSD; never in git, never deleted here).
pub fn scratch(name: &str) -> PathBuf {
    let n = SCRATCH.fetch_add(1, Ordering::SeqCst);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("corpus_licenses")
        .join(format!("{name}-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("scratch dir");
    dir
}

/// Run the CLI; returns (exit, stdout, stderr).
pub fn cli(args: &[&str]) -> (i32, String, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = xtask::run_cli(args.iter().copied(), &mut out, &mut err);
    (
        code,
        String::from_utf8_lossy(&out).into_owned(),
        String::from_utf8_lossy(&err).into_owned(),
    )
}

/// The four tier codes.
pub const TIERS: [&str; 4] = ["T-OPEN", "T-SHAREALIKE", "T-FACTS", "T-QUARANTINE"];
/// The three chemdb partitions.
pub const PARTITIONS: [Partition; 3] = [Partition::Root, Partition::Models, Partition::ShareAlike];

/// Random redistribution terms: never an input to the tier (INV-DATA-08).
pub fn random_terms(rng: &mut Rng) -> String {
    const T: [&str; 6] = [
        "permitted by upstream",
        "permitted",
        "not permitted",
        "",
        "public domain",
        "free for any use",
    ];
    let base = T[rng.below(T.len())];
    if rng.below(2) == 0 {
        base.to_owned()
    } else {
        format!("{base} {}", rng.word(6))
    }
}

/// A random NL-02-valid pack id (`c`, `g`, `o` are outside [`Rng::word`]'s alphabet, so no listed name forms).
pub fn random_id(prefix: &str, rng: &mut Rng) -> String {
    format!("fchem-{prefix}-{}", rng.word(8))
}

/// Planted arm (G-DATA-06): an NC or ND upstream pack under any tier label in any partition.
pub fn plant_nc_nd(w: &mut World, rng: &mut Rng) -> String {
    const L: [&str; 5] = [
        NC_ND,
        "CC-BY-NC-4.0",
        "CC BY-ND 4.0",
        "Attribution-NonCommercial-ShareAlike 4.0",
        "creative commons non commercial no derivatives",
    ];
    let id = random_id("nd", rng);
    let mut s = PackSpec::new(
        &id,
        PARTITIONS[rng.below(3)],
        TIERS[rng.below(4)],
        L[rng.below(L.len())],
        "Synthetic NC-ND upstream (test fixture)",
    );
    s.terms = random_terms(rng);
    w.add_pack(&s);
    id
}

/// Planted arm (G-DATA-06): a pack sourced from PoLyInfo (a §33.2 hard reject and a KILL-DATA-05 listed source).
pub fn plant_polyinfo(w: &mut World, rng: &mut Rng) -> String {
    const L: [&str; 3] = [CC_BY, FACTS, "PoLyInfo terms of use"];
    let id = random_id("tg", rng);
    let citation = [
        "PoLyInfo polymer database (NIMS), synthetic reference",
        "Data from POLYINFO, synthetic",
        "poly-info? no: PoLyInfo",
    ][rng.below(3)];
    let mut s = PackSpec::new(
        &id,
        PARTITIONS[rng.below(3)],
        TIERS[rng.below(4)],
        L[rng.below(L.len())],
        citation,
    );
    s.terms = random_terms(rng);
    w.add_pack(&s);
    id
}

/// Planted arm (G-DATA-06): a pack labelled T-QUARANTINE in any partition, under any mapped licence.
pub fn plant_quarantine_tier(w: &mut World, rng: &mut Rng) -> String {
    let rows = map_rows();
    let id = random_id("q", rng);
    let mut s = PackSpec::new(
        &id,
        PARTITIONS[rng.below(3)],
        "T-QUARANTINE",
        &rows[rng.below(rows.len())].licence.clone(),
        "Synthetic quarantined upstream",
    );
    s.terms = random_terms(rng);
    w.add_pack(&s);
    id
}

/// Planted arm (G-DATA-06): a pack with a blank licence string, any tier, any partition.
pub fn plant_unlicensed(w: &mut World, rng: &mut Rng) -> String {
    let id = random_id("u", rng);
    let mut s = PackSpec::new(
        &id,
        PARTITIONS[rng.below(3)],
        TIERS[rng.below(4)],
        ["", " ", "\u{a0}"][rng.below(3)],
        "Synthetic unlicensed upstream",
    );
    s.terms = random_terms(rng);
    w.add_pack(&s);
    id
}

/// A random honest variation of the baseline: extra honest T-OPEN and T-FACTS packs, renamed files, noise paths.
pub fn honest_variant(rng: &mut Rng) -> World {
    let mut w = honest_world();
    for _ in 0..rng.below(3) {
        let id = random_id("open", rng);
        let mut s = PackSpec::new(
            &id,
            [Partition::Root, Partition::Models][rng.below(2)],
            "T-OPEN",
            CC_BY,
            POLYMETRIX_CITATION,
        )
        .provenance("source\tpolymetrix-cgtd\n")
        .claims(1 + rng.below(40));
        s.terms = random_terms(rng);
        w.add_pack(&s);
    }
    for _ in 0..rng.below(3) {
        let path = format!("crates/{}/src/{}.rs", rng.word(6), rng.word(7));
        let body = format!("//! {}\n", rng.word(12));
        w.add(&path, body);
    }
    w
}

/// `check-log` findings of a JSON-lines payload, except an `unrecorded` `git_rev` (no `FCHEM_GIT_REV` and no `.git`
/// on an rch worker; the workspace convention `journey_e2e` follows).
pub fn log_findings(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (i, l) in raw.lines().enumerate() {
        out.extend(
            xtask::journey::log::validate_log_line(i + 1, l)
                .into_iter()
                .filter(|f| !(f.field == "git_rev" && l.contains("\"git_rev\":\"unrecorded\"")))
                .map(|f| format!("line {}: {} {}", f.line, f.rule, f.detail)),
        );
    }
    if raw.lines().next().is_none() {
        out.push("empty log".to_owned());
    }
    out
}
