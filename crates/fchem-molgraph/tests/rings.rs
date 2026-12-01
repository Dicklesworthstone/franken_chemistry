//! BD-036.03: ring perception (the §41.3 in-house fallback; FD-20 `fnx-algorithms` is not
//! linked, see CONTRACT.md), the thread-cap environment and the source check that nothing
//! sets environment variables.
//!
//! Green proves: hand-derived basis sizes and ring sizes on the fixtures; basis size
//! E − V + C over heavy atoms and relabelling-invariant membership on seeded random graphs.
//! Green does NOT prove anything about `fnx-algorithms` (not a dependency) or about the
//! one-asupersync-id check (not run here; this crate has no asupersync dependency).

mod support;

use fchem_molgraph::{MolGraph, parse_smiles, perceive_rings};
use std::path::Path;
use std::time::Instant;
use support::generator::{GenConfig, case_seed, generate};
use support::{Log, Rng, describe};

#[test]
fn hand_derived_ring_fixtures() {
    let mut log = Log::new("bd036_03_fixtures.jsonl", "BD-036.03");
    // (name, SMILES, basis size, sorted ring sizes, ring-atom count)
    let fixtures: [(&str, &str, usize, &[usize], usize); 7] = [
        ("cyclohexane", "C1CCCCC1", 1, &[6], 6),
        ("naphthalene", "c1ccc2ccccc2c1", 2, &[6, 6], 10),
        ("cubane", "C12C3C4C1C5C2C3C45", 5, &[4, 4, 4, 4, 4], 8),
        ("chain", "CCCCO", 0, &[], 0),
        ("spiro-4.4", "C1CCC2(C1)CCCC2", 2, &[5, 5], 9),
        ("fused-decalin", "C1CCC2CCCCC2C1", 2, &[6, 6], 10),
        ("methylcyclohexane", "CC1CCCCC1", 1, &[6], 6),
    ];
    for (name, smiles, basis, sizes, ring_atoms) in fixtures {
        let started = Instant::now();
        let g = parse_smiles(smiles).unwrap();
        let rings = perceive_rings(&g);
        let ok = rings.basis_size() == basis
            && rings.cyclomatic_number() == basis
            && rings.ring_sizes() == sizes
            && rings.ring_atoms().len() == ring_atoms;
        log.fixture(&format!("rings/{name}"), smiles, ok, None, started);
        assert!(
            ok,
            "{name}: basis {} (expected {basis}), sizes {:?} (expected {sizes:?}), ring atoms {:?}",
            rings.basis_size(),
            rings.ring_sizes(),
            rings.ring_atoms()
        );
        for ring in rings.basis() {
            assert_eq!(
                ring.atoms.len(),
                ring.bonds.len(),
                "{name}: a ring is a closed cycle"
            );
        }
    }
    log.emit();
}

fn heavy_cyclomatic(g: &MolGraph) -> usize {
    let heavy: Vec<bool> = g.vertices().iter().map(|v| v.is_heavy_atom()).collect();
    let v = heavy.iter().filter(|h| **h).count();
    let e = g
        .bonds()
        .iter()
        .filter(|b| heavy[b.a] && heavy[b.b])
        .count();
    // Components of the heavy subgraph by union-find.
    let mut parent: Vec<usize> = (0..g.vertex_count()).collect();
    fn find(p: &mut [usize], mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    for b in g.bonds().iter().filter(|b| heavy[b.a] && heavy[b.b]) {
        let (x, y) = (find(&mut parent, b.a), find(&mut parent, b.b));
        parent[x] = y;
    }
    let c = (0..g.vertex_count())
        .filter(|&i| heavy[i] && find(&mut parent, i) == i)
        .count();
    e + c - v
}

#[test]
fn basis_size_and_membership_over_seeded_random_graphs() {
    let mut log = Log::new("bd036_03_property.jsonl", "BD-036.03");
    let seed = support::master_seed(0x0BD0_3603);
    let cases = 300;
    let started = Instant::now();
    let mut rng = Rng::new(seed);
    for case in 0..cases {
        let g = generate(case_seed(seed, case), &GenConfig::normal()).graph;
        let rings = perceive_rings(&g);
        assert_eq!(
            rings.basis_size(),
            heavy_cyclomatic(&g),
            "seed {seed} case {case}: {}",
            describe(&g)
        );
        let perm = rng.permutation(g.vertex_count());
        let relabeled = g.relabeled(&perm).unwrap();
        let other = perceive_rings(&relabeled);
        for (v, &image) in perm.iter().enumerate() {
            assert_eq!(
                rings.is_ring_atom(v),
                other.is_ring_atom(image),
                "seed {seed} case {case} atom {v}"
            );
        }
        assert_eq!(
            rings.ring_sizes(),
            other.ring_sizes(),
            "seed {seed} case {case}"
        );
    }
    log.property("rings/basis-and-membership", seed, cases, true, started);
    log.emit();
}

#[test]
fn rayon_thread_cap_is_set_for_the_test_binary() {
    let mut log = Log::new("bd036_03_rayon.jsonl", "BD-036.03");
    let started = Instant::now();
    let value = std::env::var("RAYON_NUM_THREADS");
    println!("RAYON_NUM_THREADS seen by the test binary: {value:?}");
    let parsed = value.as_ref().ok().and_then(|v| v.parse::<usize>().ok());
    let ok = parsed.is_some_and(|n| (1..=8).contains(&n));
    log.fixture(
        "rings/rayon-num-threads",
        &format!("{value:?}"),
        ok,
        None,
        started,
    );
    log.emit();
    assert!(
        ok,
        "RAYON_NUM_THREADS must be set and at most 8 (.cargo/config.toml [env]); got {value:?}"
    );
}

fn rust_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn crate_source_never_sets_environment_variables() {
    let mut log = Log::new("bd036_03_no_env_setter.jsonl", "BD-036.03");
    let started = Instant::now();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let needle = ["set", "_var"].concat();
    let mut files = Vec::new();
    for dir in ["src", "tests", "benches"] {
        rust_files(&root.join(dir), &mut files);
    }
    let offenders: Vec<String> = files
        .iter()
        .filter(|p| std::fs::read_to_string(p).unwrap().contains(&needle))
        .map(|p| p.display().to_string())
        .collect();
    let ok = offenders.is_empty() && !files.is_empty();
    log.fixture(
        "rings/no-set-var",
        &format!("{} files", files.len()),
        ok,
        None,
        started,
    );
    log.emit();
    assert!(ok, "files containing the environment setter: {offenders:?}");
}
