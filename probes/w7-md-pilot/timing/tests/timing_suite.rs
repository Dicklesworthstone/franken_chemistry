//! Release-mode X-B2-1 timing suite (`probes/w7-md-pilot/timing/tests/timing_suite.rs`).
//!
//! Marked `#[ignore]` so `cargo test` stays fast; run under `--release` through `rch`:
//! `cargo test --release --manifest-path probes/w7-md-pilot/Cargo.toml --test timing_suite -- --ignored --nocapture`

#![forbid(unsafe_code)]

use w7_md_timing::{MdConfig, MdSystem};

#[test]
#[ignore = "release timing benchmark (~80s under RULE 1.1 <= 8 cores)"]
fn x_b2_1_timing_suite() {
    let cases = [
        ("lj-rc2.5", MdConfig::lj_rc25(1), 10usize, 200usize, true),
        ("lj-rc2.5", MdConfig::lj_rc25(8), 10, 200, true),
        ("aa-equiv-rc5.88+erfc", MdConfig::aa_equiv(1), 10, 40, true),
        ("aa-equiv-rc5.88+erfc", MdConfig::aa_equiv(8), 10, 40, true),
        ("aa-equiv-rc5.88+erfc", MdConfig::aa_equiv(8), 10, 40, false),
    ];
    for (name, mut cfg, warmup, steps, parallel_list) in cases {
        cfg.parallel_list = parallel_list;
        let mut sys = MdSystem::new(cfg);
        let rep = sys.run_benchmark(warmup, steps);
        println!(
            "{name} N={} threads={} steps={} parallel_list={} neigh_per_atom={:.1} ns_per_atom_step={:.1} list_frac={:.3} drift_per_atom={:.3e} rel_drift={:.3e} temp={:.3} arch={}-{}",
            rep.n_atoms,
            rep.threads,
            rep.timed_steps,
            cfg.parallel_list,
            rep.neigh_per_atom,
            rep.ns_per_atom_step,
            rep.list_frac,
            rep.drift_per_atom,
            rep.rel_drift,
            rep.final_temp,
            std::env::consts::ARCH,
            std::env::consts::OS,
        );
        assert!(
            rep.rel_drift < 1e-2,
            "{name} drift too large: rel={} per_atom={}",
            rep.rel_drift,
            rep.drift_per_atom
        );
    }
}
