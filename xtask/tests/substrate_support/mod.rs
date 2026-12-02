//! Shared helpers for the substrate tests (BD-006, BD-019): `cargo metadata`-shaped JSON built in memory and parsed by
//! the real parser, in-memory first-party crates (no checked-in `.rs` fixture, so the real-tree source scan never sees a
//! planted snippet: [U] the fixtures live in this code, not under `xtask/tests/fixtures/substrate/`), the honest
//! four-workspace fixture every plant is one change away from, an on-disk copy of a fixture under
//! `CARGO_TARGET_TMPDIR` for the CLI, and the §56.0 log helpers. Tests never call git or cargo.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

use xtask::check_runtime_identity::{KNOWN_WORKSPACES, Registry, known_path};
use xtask::check_substrate::cx::NAMING_ALLOWED;
use xtask::check_substrate::meta::SubMeta;
use xtask::check_substrate::{CrateSrc, Finding, Rule, Rustdoc, SubstrateInput, WorkspaceInput};
use xtask::det_lints::{CrateInput, SourceFile};
use xtask::journey::b3::digest;
use xtask::journey::run_log::{RunLine, emit};
use xtask::json::format_json_string as jstr;

/// The repository root of in-memory fixtures.
pub const ROOT: &str = "/repo";
pub const ASUPERSYNC_REV: &str = "9c64d5d890577de8d5ae414adf8250c14bc196bd";
pub const FRANKENSIM_REV: &str = "dca8bbb841e4f1303660983800cd6b8f6343fa16";
pub const CRATES_IO: &str = "registry+https://github.com/rust-lang/crates.io-index";

pub fn asupersync_git() -> String {
    format!(
        "git+https://github.com/Dicklesworthstone/asupersync?rev={ASUPERSYNC_REV}#{ASUPERSYNC_REV}"
    )
}

pub fn frankensim_git() -> String {
    format!(
        "git+https://github.com/Dicklesworthstone/frankensim?rev={FRANKENSIM_REV}#{FRANKENSIM_REV}"
    )
}

/// One package of a metadata fixture.
#[derive(Debug, Clone)]
pub struct Pkg {
    pub name: String,
    pub version: String,
    pub source: Option<String>,
    pub dir: String,
    pub targets: Vec<(String, Vec<String>, String)>,
}

impl Pkg {
    pub fn id(&self) -> String {
        match &self.source {
            None => format!("path+file://{}#{}@{}", self.dir, self.name, self.version),
            Some(s) => format!(
                "{}#{}@{}",
                s.split('#').next().unwrap_or(s),
                self.name,
                self.version
            ),
        }
    }
}

type EdgeSpec = (
    String,
    String,
    String,
    Vec<(Option<String>, Option<String>)>,
);

/// A `cargo metadata --format-version 1` document under construction.
#[derive(Debug, Clone)]
pub struct MetaBuilder {
    pub root: String,
    pub members: Vec<String>,
    pub pkgs: Vec<Pkg>,
    pub edges: Vec<EdgeSpec>,
}

impl MetaBuilder {
    pub fn new(root: &str) -> MetaBuilder {
        MetaBuilder {
            root: root.to_owned(),
            members: Vec::new(),
            pkgs: Vec::new(),
            edges: Vec::new(),
        }
    }

    fn add(&mut self, p: Pkg) -> String {
        let id = p.id();
        assert!(
            !self.pkgs.iter().any(|q| q.id() == id),
            "duplicate fixture package {id}"
        );
        self.pkgs.push(p);
        id
    }

    /// A member at `<root>/<rel>` with a `lib` target (`src/lib.rs`) plus `extra` targets `(name, kind, src rel)`.
    pub fn member(&mut self, name: &str, rel: &str, extra: &[(&str, &str, &str)]) -> String {
        let dir = format!("{}/{rel}", self.root);
        let mut targets = vec![(
            name.replace('-', "_"),
            vec!["lib".to_owned()],
            format!("{dir}/src/lib.rs"),
        )];
        for (n, k, src) in extra {
            targets.push((
                (*n).to_owned(),
                vec![(*k).to_owned()],
                format!("{dir}/{src}"),
            ));
        }
        let id = self.add(Pkg {
            name: name.to_owned(),
            version: "0.1.0".to_owned(),
            source: None,
            dir,
            targets,
        });
        self.members.push(id.clone());
        id
    }

    /// A non-member package from `source`; `None` is a path package at `dir`.
    pub fn ext(
        &mut self,
        name: &str,
        version: &str,
        source: Option<&str>,
        dir: Option<&str>,
    ) -> String {
        let dir = dir.map_or_else(
            || format!("/cargo/registry/{name}-{version}"),
            str::to_owned,
        );
        self.add(Pkg {
            name: name.to_owned(),
            version: version.to_owned(),
            source: source.map(str::to_owned),
            dir: dir.clone(),
            targets: vec![(
                name.replace('-', "_"),
                vec!["lib".to_owned()],
                format!("{dir}/src/lib.rs"),
            )],
        })
    }

    /// An edge `from -> to` with `dep_kinds` `(kind, target)`; `&[]` is one normal edge for every platform.
    pub fn dep(&mut self, from: &str, to: &str, kinds: &[(Option<&str>, Option<&str>)]) {
        let name = self
            .pkgs
            .iter()
            .find(|p| p.id() == to)
            .unwrap_or_else(|| panic!("no package {to}"))
            .name
            .replace('-', "_");
        let ks = if kinds.is_empty() {
            vec![(None, None)]
        } else {
            kinds
                .iter()
                .map(|(k, t)| (k.map(str::to_owned), t.map(str::to_owned)))
                .collect()
        };
        self.edges.push((from.to_owned(), name, to.to_owned(), ks));
    }

    /// Replace the `dep_kinds` of every edge `from -> to`.
    pub fn retarget(&mut self, from: &str, to: &str, kinds: &[(Option<&str>, Option<&str>)]) {
        let mut hit = false;
        for e in &mut self.edges {
            if e.0 == from && e.2 == to {
                e.3 = kinds
                    .iter()
                    .map(|(k, t)| (k.map(str::to_owned), t.map(str::to_owned)))
                    .collect();
                hit = true;
            }
        }
        assert!(hit, "no edge {from} -> {to}");
    }

    /// Remove every package named `name` and every edge touching it.
    pub fn remove(&mut self, name: &str) {
        let ids: Vec<String> = self
            .pkgs
            .iter()
            .filter(|p| p.name == name)
            .map(Pkg::id)
            .collect();
        assert!(!ids.is_empty(), "no package {name}");
        self.pkgs.retain(|p| p.name != name);
        self.edges
            .retain(|e| !ids.contains(&e.0) && !ids.contains(&e.2));
        self.members.retain(|m| !ids.contains(m));
    }

    /// Set a package's source (its id changes; edges follow).
    pub fn set_source(&mut self, name: &str, source: Option<&str>, dir: Option<&str>) {
        let old = self.id_of(name);
        let p = self
            .pkgs
            .iter_mut()
            .find(|p| p.name == name)
            .expect("package");
        p.source = source.map(str::to_owned);
        if let Some(d) = dir {
            p.dir = d.to_owned();
            p.targets = vec![(
                name.replace('-', "_"),
                vec!["lib".to_owned()],
                format!("{d}/src/lib.rs"),
            )];
        }
        let new = p.id();
        for e in &mut self.edges {
            if e.0 == old {
                e.0.clone_from(&new);
            }
            if e.2 == old {
                e.2.clone_from(&new);
            }
        }
        for m in &mut self.members {
            if *m == old {
                m.clone_from(&new);
            }
        }
    }

    /// The JSON text.
    pub fn json(&self) -> String {
        let opt = |s: &Option<String>| s.as_deref().map_or_else(|| "null".to_owned(), jstr);
        let pkgs: Vec<String> = self
            .pkgs
            .iter()
            .map(|p| {
                let targets: Vec<String> = p
                    .targets
                    .iter()
                    .map(|(n, k, src)| {
                        format!(
                            "{{\"name\":{},\"kind\":[{}],\"src_path\":{}}}",
                            jstr(n),
                            k.iter().map(|x| jstr(x)).collect::<Vec<_>>().join(","),
                            jstr(src)
                        )
                    })
                    .collect();
                format!(
                    "{{\"id\":{},\"name\":{},\"version\":{},\"source\":{},\"manifest_path\":{},\"dependencies\":[],\
                     \"targets\":[{}]}}",
                    jstr(&p.id()),
                    jstr(&p.name),
                    jstr(&p.version),
                    opt(&p.source),
                    jstr(&format!("{}/Cargo.toml", p.dir)),
                    targets.join(",")
                )
            })
            .collect();
        let mut by_from: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for p in &self.pkgs {
            by_from.insert(p.id(), Vec::new());
        }
        for (from, name, to, ks) in &self.edges {
            let kinds: Vec<String> = ks
                .iter()
                .map(|(k, t)| format!("{{\"kind\":{},\"target\":{}}}", opt(k), opt(t)))
                .collect();
            by_from.entry(from.clone()).or_default().push(format!(
                "{{\"name\":{},\"pkg\":{},\"dep_kinds\":[{}]}}",
                jstr(name),
                jstr(to),
                kinds.join(",")
            ));
        }
        let nodes: Vec<String> = by_from
            .iter()
            .map(|(id, deps)| format!("{{\"id\":{},\"deps\":[{}]}}", jstr(id), deps.join(",")))
            .collect();
        format!(
            "{{\"packages\":[{}],\"workspace_members\":[{}],\"resolve\":{{\"nodes\":[{}],\"root\":null}},\
             \"workspace_root\":{},\"target_directory\":{},\"version\":1}}",
            pkgs.join(","),
            self.members
                .iter()
                .map(|m| jstr(m))
                .collect::<Vec<_>>()
                .join(","),
            nodes.join(","),
            jstr(&self.root),
            jstr(&format!("{}/target", self.root))
        )
    }

    pub fn meta(&self) -> SubMeta {
        SubMeta::parse(&self.json()).unwrap_or_else(|e| panic!("fixture metadata: {e}"))
    }

    pub fn id_of(&self, name: &str) -> String {
        self.pkgs
            .iter()
            .find(|p| p.name == name)
            .unwrap_or_else(|| panic!("no package {name}"))
            .id()
    }
}

/// The §41.5 `[production_gate]` (the plan's text) in a `franken-stack.lock`.
pub const STACK_LOCK: &str = "schema_version = 1\ntaken_on = \"2026-12-02\"\ntoolchain = \"nightly-2026-08-31\"\n\n\
[production_gate]\nrequired_singletons = [\"asupersync\"]\nat_most_one_per_name = [\"fs-*\"]\n\
forbidden_packages = [\"tokio\", \"asupersync-tokio-compat\", \"async-std\", \"smol\", \"rusqlite\", \"sqlx\",\n\
                      \"fs-matdb-store\", \"fs-ledger\", \"fs-ir\", \"fs-session\", \"fs-exec@main\"]\n\
feature_ceilings = { \"fnx-runtime\" = [\"default\"] }\n";

pub fn approved_git() -> String {
    format!("git+https://github.com/Dicklesworthstone/asupersync?rev={ASUPERSYNC_REV}")
}

/// A registry with `(name, mode, version, source, asupersync_free)` rows at each workspace's fixed path.
pub fn registry_text(rows: &[(&str, &str, &str, &str, &[&str])]) -> String {
    let mut s = String::from("schema = \"franken-chemistry-runtime-identity-v1\"\n");
    for (name, mode, version, source, free) in rows {
        s.push_str(&format!(
            "\n[[workspace]]\nname = \"{name}\"\npath = \"{}\"\nmode = \"{mode}\"\nversion = \"{version}\"\n\
             source = \"{source}\"\nasupersync_free = [{}]\nbasis = \"fixture\"\n",
            known_path(name).unwrap_or("?"),
            free.iter().map(|f| format!("\"{f}\"")).collect::<Vec<_>>().join(", ")
        ));
    }
    s
}

/// The honest registry: one row per workspace at the FD-16 pin, `tier-a-smoke` asupersync-free.
pub fn honest_registry() -> String {
    let g = approved_git();
    registry_text(&[
        ("harness", "exactly-one", "0.7.0", &g, &["tier-a-smoke"]),
        ("main", "exactly-one", "0.7.0", &g, &[]),
        ("worker", "exactly-one", "0.7.0", &g, &[]),
        ("mcp", "exactly-one", "0.7.0", &g, &[]),
    ])
}

pub type Sources = BTreeMap<String, Vec<(String, String)>>;

fn sources(items: &[(&str, &[(&str, &str)])]) -> Sources {
    items
        .iter()
        .map(|(k, fs)| {
            (
                (*k).to_owned(),
                fs.iter()
                    .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
                    .collect(),
            )
        })
        .collect()
}

/// The honest main workspace: the runtime (sole constructor, names `Cx`), an L1 crate, a Cx-free rung kernel, a crate
/// with a bin and a build script, and xtask; asupersync from the FD-16 rev with tokio only behind a wasm-only edge and a
/// dev edge (the real repository's shape), FrankenSim from its rev, and dev-only registry oracles.
pub fn honest_main(root: &str) -> (MetaBuilder, Sources) {
    let mut b = MetaBuilder::new(root);
    let rt = b.member("fchem-runtime", "crates/fchem-runtime", &[]);
    let el = b.member("fchem-elements", "crates/fchem-elements", &[]);
    let rung = b.member("fchem-rung-network", "crates/fchem-rung-network", &[]);
    let vv = b.member(
        "fchem-vv",
        "crates/fchem-vv",
        &[
            ("fchem-liveness", "bin", "src/bin/fchem-liveness.rs"),
            ("build-script-build", "custom-build", "build.rs"),
        ],
    );
    b.member("xtask", "xtask", &[("xtask", "bin", "src/main.rs")]);
    let asu = b.ext("asupersync", "0.7.0", Some(&asupersync_git()), None);
    let wbf = b.ext("wasm-bindgen-futures", "0.4.80", Some(CRATES_IO), None);
    let tokio = b.ext("tokio", "1.54.1", Some(CRATES_IO), None);
    let blake = b.ext("fs-blake3", "0.0.1", Some(&frankensim_git()), None);
    let ivl = b.ext("fs-ivl", "0.0.1", Some(&frankensim_git()), None);
    let casebook = b.ext("fs-casebook", "0.0.1", Some(&frankensim_git()), None);
    let proptest = b.ext("proptest", "1.5.0", Some(CRATES_IO), None);
    b.dep(&rt, &asu, &[]);
    b.dep(&rt, &blake, &[]);
    b.dep(&asu, &wbf, &[(None, Some("cfg(target_arch = \"wasm32\")"))]);
    b.dep(
        &wbf,
        &tokio,
        &[(
            None,
            Some("cfg(all(target_os = \"emscripten\", wasm_bindgen_unstable_tokio))"),
        )],
    );
    b.dep(&asu, &tokio, &[(Some("dev"), None)]);
    b.dep(&el, &blake, &[]);
    b.dep(&el, &ivl, &[]);
    b.dep(&rung, &rt, &[]);
    b.dep(&rung, &el, &[]);
    b.dep(&vv, &rt, &[]);
    b.dep(&vv, &el, &[]);
    b.dep(&vv, &casebook, &[(Some("dev"), None)]);
    b.dep(&vv, &proptest, &[(Some("dev"), None)]);
    b.dep(&ivl, &blake, &[]);
    let src = sources(&[
        (
            "fchem-runtime",
            &[
                (
                    "src/lib.rs",
                    "#![forbid(unsafe_code)]\n//! The sole Cx constructor.\npub mod enter;\npub use asupersync::Cx;\n\
                     pub trait Checkpoint {\n    fn checkpoint(&mut self) -> Result<(), ()>;\n}\n\
                     pub struct KernelBudget {\n    pub steps: u64,\n}\n",
                ),
                (
                    "src/enter.rs",
                    "use asupersync::runtime::RuntimeBuilder;\npub fn enter() {\n    let rt = RuntimeBuilder::new().build();\n    \
                     rt.block_on(async { let _ = asupersync::Cx::current(); });\n}\n#[cfg(test)]\nmod tests {\n    \
                     #[test]\n    fn mint() {\n        let _ = asupersync::Cx::for_testing();\n    }\n}\n",
                ),
                (
                    "tests/lab.rs",
                    "#[test]\nfn lab() {\n    let _ = asupersync::Cx::for_testing();\n}\n",
                ),
            ],
        ),
        (
            "fchem-elements",
            &[(
                "src/lib.rs",
                "#![forbid(unsafe_code)]\n//! Elements.\npub fn mass() -> f64 {\n    1.008\n}\n",
            )],
        ),
        (
            "fchem-rung-network",
            &[(
                "src/lib.rs",
                "#![forbid(unsafe_code)]\n//! A Cx-free rung kernel.\nuse fchem_runtime::{Checkpoint, KernelBudget};\n\
                 pub fn relax(cp: &mut dyn Checkpoint, budget: KernelBudget) -> u64 {\n    let _ = cp.checkpoint();\n    \
                 budget.steps\n}\n",
            )],
        ),
        (
            "fchem-vv",
            &[
                (
                    "src/lib.rs",
                    "#![forbid(unsafe_code)]\n//! V&V.\npub fn gates() -> usize {\n    3\n}\n",
                ),
                (
                    "src/bin/fchem-liveness.rs",
                    "#![forbid(unsafe_code)]\nfn main() {\n    let _ = fchem_vv::gates();\n}\n",
                ),
                ("build.rs", "#![forbid(unsafe_code)]\nfn main() {}\n"),
                (
                    "tests/arms.rs",
                    "// The comment names unsafe, RuntimeBuilder and franken_kernel; the string quotes a planted import.\n\
                     const PLANT: &str = \"use asupersync::Cx; unsafe { }\";\n#[test]\nfn arm() {\n    assert!(!PLANT.is_empty());\n}\n",
                ),
            ],
        ),
        (
            "xtask",
            &[
                (
                    "src/lib.rs",
                    "#![forbid(unsafe_code)]\n//! Checks.\npub fn run() -> i32 {\n    0\n}\n",
                ),
                (
                    "src/main.rs",
                    "#![forbid(unsafe_code)]\nfn main() {\n    std::process::exit(xtask::run());\n}\n",
                ),
            ],
        ),
    ]);
    (b, src)
}

/// The honest harness (BD-005's layout per §44.1 [U]: `runtime-smoke` on the FD-16 asupersync, `tier-a-smoke` on
/// FrankenSim crates with no asupersync in its closure).
pub fn honest_harness(root: &str) -> (MetaBuilder, Sources) {
    let mut b = MetaBuilder::new(&format!("{root}/tests/admission-smoke"));
    let rs = b.member("runtime-smoke", "crates/runtime-smoke", &[]);
    let ta = b.member("tier-a-smoke", "crates/tier-a-smoke", &[]);
    let asu = b.ext("asupersync", "0.7.0", Some(&asupersync_git()), None);
    let ivl = b.ext("fs-ivl", "0.0.1", Some(&frankensim_git()), None);
    let blake = b.ext("fs-blake3", "0.0.1", Some(&frankensim_git()), None);
    b.dep(&rs, &asu, &[]);
    b.dep(&ta, &ivl, &[]);
    b.dep(&ivl, &blake, &[]);
    let src = sources(&[
        (
            "runtime-smoke",
            &[(
                "src/lib.rs",
                "#![forbid(unsafe_code)]\n//! Runtime smoke.\npub fn smoke() -> bool {\n    true\n}\n",
            )],
        ),
        (
            "tier-a-smoke",
            &[(
                "src/lib.rs",
                "#![forbid(unsafe_code)]\n//! Tier-A smoke.\npub fn tier_a() -> u8 {\n    1\n}\n",
            )],
        ),
    ]);
    (b, src)
}

/// The honest worker: `fs_exec::Cx` is its context (INV-WK-01); `fchem-wire`, a main-workspace path crate, is its
/// cross-workspace interface.
pub fn honest_worker(root: &str) -> (MetaBuilder, Sources) {
    let mut b = MetaBuilder::new(&format!("{root}/workers/fsim-worker"));
    let w = b.member("fchem-fsim-worker", "crates/fchem-fsim-worker", &[]);
    let asu = b.ext("asupersync", "0.7.0", Some(&asupersync_git()), None);
    let fse = b.ext("fs-exec", "0.0.1", Some(&frankensim_git()), None);
    let wire = b.ext(
        "fchem-wire",
        "0.1.0",
        None,
        Some(&format!("{root}/crates/fchem-wire")),
    );
    b.dep(&w, &asu, &[]);
    b.dep(&w, &fse, &[]);
    b.dep(&w, &wire, &[]);
    let src = sources(&[(
        "fchem-fsim-worker",
        &[(
            "src/lib.rs",
            "#![forbid(unsafe_code)]\n//! The FrankenSim worker.\nuse fs_exec::Cx;\npub fn serve(cx: &Cx) -> bool {\n    \
             let _ = cx;\n    true\n}\n",
        )],
    )]);
    (b, src)
}

/// The honest MCP adapter.
pub fn honest_mcp(root: &str) -> (MetaBuilder, Sources) {
    let mut b = MetaBuilder::new(&format!("{root}/adapters/mcp"));
    let m = b.member("fchem-mcp", "crates/fchem-mcp", &[]);
    let asu = b.ext("asupersync", "0.7.0", Some(&asupersync_git()), None);
    b.dep(&m, &asu, &[]);
    let src = sources(&[(
        "fchem-mcp",
        &[(
            "src/lib.rs",
            "#![forbid(unsafe_code)]\n//! MCP.\npub fn tools() -> usize {\n    4\n}\n",
        )],
    )]);
    (b, src)
}

pub fn contract(name: &str) -> String {
    format!("# {name} contract\n\n## Unsafe boundary\n\nNone: `#![forbid(unsafe_code)]`.\n")
}

/// A clean rustdoc JSON document (no `Cx` anywhere).
pub const CLEAN_DOC: &str = "{\"root\":0,\"format_version\":61,\"index\":{\"0\":{\"id\":0,\"crate_id\":0,\"name\":\"k\",\"inner\":{\"module\":{}}}},\"paths\":{}}";

/// A rustdoc JSON document whose public `run` takes `&<krate>::cx::Cx`.
pub fn cx_doc(krate: &str) -> String {
    format!(
        "{{\"root\":0,\"format_version\":61,\"index\":{{\"1\":{{\"id\":1,\"crate_id\":0,\"name\":\"run\",\
         \"span\":{{\"filename\":\"src/lib.rs\",\"begin\":[3,1]}},\"inner\":{{\"function\":{{\"sig\":{{\"inputs\":[[\"cx\",\
         {{\"borrowed_ref\":{{\"type\":{{\"resolved_path\":{{\"path\":\"Cx\",\"id\":7,\"args\":null}}}}}}}}]]}}}}}}}}}},\
         \"paths\":{{\"7\":{{\"crate_id\":4,\"path\":[\"{krate}\",\"cx\",\"Cx\"],\"kind\":\"struct\"}}}}}}"
    )
}

/// One workspace of a fixture.
#[derive(Debug, Clone)]
pub struct Ws {
    pub name: String,
    pub b: MetaBuilder,
    pub src: Sources,
    /// Rustdoc JSON by crate; `None` is "could not be produced".
    pub docs: BTreeMap<String, Option<String>>,
    pub contracts: BTreeMap<String, String>,
}

impl Ws {
    pub fn new(name: &str, (b, src): (MetaBuilder, Sources)) -> Ws {
        let mut docs = BTreeMap::new();
        for p in &b.pkgs {
            if b.members.contains(&p.id()) && !NAMING_ALLOWED.contains(&p.name.as_str()) {
                docs.insert(p.name.clone(), Some(CLEAN_DOC.to_owned()));
            }
        }
        let contracts = b
            .pkgs
            .iter()
            .filter(|p| b.members.contains(&p.id()))
            .map(|p| (p.name.clone(), contract(&p.name)))
            .collect();
        Ws {
            name: name.to_owned(),
            b,
            src,
            docs,
            contracts,
        }
    }

    /// Replace (or add) one file of a crate.
    pub fn set(&mut self, krate: &str, rel: &str, text: &str) {
        let files = self.src.entry(krate.to_owned()).or_default();
        files.retain(|(r, _)| r != rel);
        files.push((rel.to_owned(), text.to_owned()));
    }

    /// The in-memory input.
    pub fn input(&self) -> WorkspaceInput {
        let meta = self.b.meta();
        let crates = meta
            .members()
            .iter()
            .map(|m| CrateSrc {
                dir: m.dir().to_owned(),
                input: CrateInput {
                    name: m.name.clone(),
                    contract: self.contracts.get(&m.name).cloned(),
                    files: self
                        .src
                        .get(&m.name)
                        .cloned()
                        .unwrap_or_default()
                        .into_iter()
                        .map(|(rel, text)| SourceFile { rel, text })
                        .collect(),
                },
            })
            .collect();
        let rustdoc = self
            .docs
            .iter()
            .map(|(k, d)| {
                (
                    k.clone(),
                    d.clone().map_or_else(
                        || Rustdoc::Unavailable("fixture: not produced".to_owned()),
                        Rustdoc::Json,
                    ),
                )
            })
            .collect();
        WorkspaceInput {
            name: self.name.clone(),
            meta,
            crates,
            rustdoc,
            live_findings: Vec::new(),
            inputs: vec![(
                "cargo-metadata".to_owned(),
                digest(self.b.json().as_bytes()),
            )],
        }
    }
}

/// A whole fixture: the present workspaces, the registry and the stack lock (`None`: the file is absent).
#[derive(Debug, Clone)]
pub struct Fx {
    pub root: String,
    pub wss: Vec<Ws>,
    pub registry: Option<String>,
    pub stack: Option<String>,
    /// Workspaces written without a `Cargo.lock`.
    pub lockless: Vec<String>,
}

impl Fx {
    /// Main only (the repository's present shape).
    pub fn main_only(root: &str) -> Fx {
        Fx {
            root: root.to_owned(),
            wss: vec![Ws::new("main", honest_main(root))],
            registry: Some(honest_registry()),
            stack: Some(STACK_LOCK.to_owned()),
            lockless: Vec::new(),
        }
    }

    /// All four workspaces; the worker's interface crate's rustdoc is clean and its own crate names `fs_exec::Cx`.
    pub fn all(root: &str) -> Fx {
        let mut worker = Ws::new("worker", honest_worker(root));
        worker
            .docs
            .insert("fchem-wire".to_owned(), Some(CLEAN_DOC.to_owned()));
        worker
            .docs
            .insert("fchem-fsim-worker".to_owned(), Some(cx_doc("fs_exec")));
        Fx {
            root: root.to_owned(),
            wss: vec![
                Ws::new("harness", honest_harness(root)),
                Ws::new("main", honest_main(root)),
                worker,
                Ws::new("mcp", honest_mcp(root)),
            ],
            registry: Some(honest_registry()),
            stack: Some(STACK_LOCK.to_owned()),
            lockless: Vec::new(),
        }
    }

    pub fn ws(&mut self, name: &str) -> &mut Ws {
        self.wss
            .iter_mut()
            .find(|w| w.name == name)
            .unwrap_or_else(|| panic!("no workspace {name}"))
    }

    /// Keep only the named workspaces.
    pub fn only(&mut self, names: &[&str]) {
        self.wss.retain(|w| names.contains(&w.name.as_str()));
    }

    /// The in-memory input; the known workspaces not in the fixture are absent.
    pub fn input(&self) -> SubstrateInput {
        let present: Vec<&str> = self.wss.iter().map(|w| w.name.as_str()).collect();
        SubstrateInput {
            repo_root: self.root.clone(),
            stack_lock: self
                .stack
                .clone()
                .ok_or_else(|| "franken-stack.lock is unreadable (fixture: absent)".to_owned()),
            identity: self.registry.as_deref().map_or_else(
                || Err("registries/runtime-identity.toml: unreadable (fixture: absent)".to_owned()),
                Registry::parse,
            ),
            workspaces: self.wss.iter().map(Ws::input).collect(),
            absent: KNOWN_WORKSPACES
                .iter()
                .map(|(n, _)| *n)
                .filter(|n| !present.contains(n))
                .map(str::to_owned)
                .collect(),
        }
    }

    /// The digests of what the fixture is made of (for arm log lines).
    pub fn digests(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for w in &self.wss {
            out.push((
                format!("{}-metadata", w.name),
                digest(w.b.json().as_bytes()),
            ));
            let mut all = String::new();
            for (k, files) in &w.src {
                for (rel, text) in files {
                    all.push_str(&format!("{k}/{rel}\n{text}\n"));
                }
            }
            out.push((format!("{}-sources", w.name), digest(all.as_bytes())));
        }
        if let Some(r) = &self.registry {
            out.push(("runtime-identity.toml".to_owned(), digest(r.as_bytes())));
        }
        if let Some(s) = &self.stack {
            out.push(("franken-stack.lock".to_owned(), digest(s.as_bytes())));
        }
        out
    }

    /// Write the fixture under its (on-disk) root: each workspace's `Cargo.toml` and `Cargo.lock`, every member's files
    /// and CONTRACT.md, the registry and the stack lock when present, the metadata JSON per workspace and a rustdoc dir.
    /// Returns the CLI arguments that point a subcommand at it (`--repo-root`, `--metadata`, `--rustdoc-dir`).
    pub fn write(&self) -> Vec<String> {
        let root = PathBuf::from(&self.root);
        let w = |p: PathBuf, text: &str| {
            std::fs::create_dir_all(p.parent().expect("parent")).expect("dir");
            std::fs::write(&p, text).expect("write");
        };
        if let Some(r) = &self.registry {
            w(root.join("registries/runtime-identity.toml"), r);
        }
        if let Some(s) = &self.stack {
            w(root.join("franken-stack.lock"), s);
        }
        let rd = root.join("target/rustdoc");
        std::fs::create_dir_all(&rd).expect("rustdoc dir");
        let mut args = vec!["--repo-root".to_owned(), self.root.clone()];
        for ws in &self.wss {
            let dir = PathBuf::from(&ws.b.root);
            w(dir.join("Cargo.toml"), "[workspace]\nmembers = []\n");
            if !self.lockless.contains(&ws.name) {
                w(
                    dir.join("Cargo.lock"),
                    &format!("# fixture lock of {}\nversion = 4\n", ws.name),
                );
            }
            let meta = ws.b.meta();
            for m in meta.members() {
                let mdir = PathBuf::from(m.dir());
                w(
                    mdir.join("Cargo.toml"),
                    &format!("[package]\nname = \"{}\"\n", m.name),
                );
                if let Some(c) = ws.contracts.get(&m.name) {
                    w(mdir.join("CONTRACT.md"), c);
                }
                for (rel, text) in ws.src.get(&m.name).cloned().unwrap_or_default() {
                    w(mdir.join(rel), &text);
                }
            }
            for (k, d) in &ws.docs {
                if let Some(text) = d {
                    w(rd.join(format!("{}.json", k.replace('-', "_"))), text);
                }
            }
            let mp = root.join(format!("target/fixture-{}.json", ws.name));
            w(mp.clone(), &ws.b.json());
            args.push("--metadata".to_owned());
            args.push(format!("{}={}", ws.name, mp.display()));
        }
        args.push("--rustdoc-dir".to_owned());
        args.push(rd.display().to_string());
        args
    }
}

/// `(rule, "ws/crate at")` of each finding.
pub fn hits(fs: &[Finding]) -> Vec<(Rule, String)> {
    fs.iter()
        .map(|f| {
            (
                f.rule,
                format!(
                    "{}{}{}",
                    f.workspace,
                    f.krate
                        .as_deref()
                        .map_or_else(String::new, |k| format!("/{k}")),
                    f.at.as_deref()
                        .map_or_else(String::new, |a| format!(" {a}"))
                ),
            )
        })
        .collect()
}

/// The distinct rules of `fs`, sorted.
pub fn rules(fs: &[Finding]) -> Vec<Rule> {
    let mut r: Vec<Rule> = fs.iter().map(|f| f.rule).collect();
    r.sort();
    r.dedup();
    r
}

/// One §56.0 line for a test arm; the outcome is the gate's verdict.
pub fn arm_line(
    bead: &str,
    stage: &str,
    inputs: &[(String, String)],
    ok: bool,
    findings: &[Finding],
    started: Instant,
) -> String {
    let mut l = RunLine::check(bead, stage, started);
    for (n, d) in inputs {
        l = l.input(n, d.clone());
    }
    l.outcome(if ok { "PASS" } else { "FAIL" })
        .extra(
            "findings",
            format!(
                "[{}]",
                findings
                    .iter()
                    .map(|f| jstr(&f.to_string()))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        )
        .render()
        .unwrap_or_else(|e| panic!("{stage}: log line: {e}"))
}

/// Print the lines, write them to `CARGO_TARGET_TMPDIR/<file>` and validate them.
pub fn write_log(file: &str, lines: &[String]) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    emit(dir, file, lines).expect("write log");
    assert_log_valid(&dir.join(file), file);
}

/// Every line of `path` passes the §56.0 validator (and `check-log` when `FCHEM_GIT_REV` is recorded).
pub fn assert_log_valid(path: &Path, what: &str) {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{what}: read log: {e}"));
    assert!(!text.trim().is_empty(), "{what}: empty log");
    let recorded = std::env::var("FCHEM_GIT_REV").is_ok_and(|r| r.len() == 40);
    if recorded {
        let (code, out, err) = cli(&["check-log", path.to_str().expect("utf-8")]);
        assert_eq!(code, 0, "{what}: check-log\n{out}\n{err}");
    }
    for (i, line) in text.lines().enumerate() {
        let bad: Vec<String> = xtask::journey::log::validate_log_line(i + 1, line)
            .into_iter()
            .filter(|f| {
                recorded || !(f.field == "git_rev" && line.contains("\"git_rev\":\"unrecorded\""))
            })
            .map(|f| format!("{}: {}", f.rule, f.field))
            .collect();
        assert!(bad.is_empty(), "{what}: line {} invalid: {bad:?}", i + 1);
    }
}

/// Run the xtask CLI; (exit code, stdout, stderr).
pub fn cli<S: AsRef<str>>(args: &[S]) -> (i32, String, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = xtask::run_cli(args.iter().map(AsRef::as_ref), &mut out, &mut err);
    (
        code,
        String::from_utf8_lossy(&out).into_owned(),
        String::from_utf8_lossy(&err).into_owned(),
    )
}

/// A fresh scratch directory under `CARGO_TARGET_TMPDIR` (never reused, never removed), canonicalised.
pub fn scratch(name: &str) -> String {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("substrate-{name}-{}", std::process::id()));
    assert!(!d.exists(), "scratch dir {} already exists", d.display());
    std::fs::create_dir_all(&d).expect("scratch dir");
    std::fs::canonicalize(&d)
        .expect("canonical scratch dir")
        .to_string_lossy()
        .replace('\\', "/")
}
