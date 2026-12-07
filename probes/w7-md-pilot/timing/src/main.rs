//! CLI runner for `w7-md-timing` (BD-009.04/.05; X-B2-1 pure-Rust MD timing probe).

#![forbid(unsafe_code)]

use w7_md_timing::{MAX_THREADS, MdConfig, MdSystem};

fn require_arg<'a>(args: &'a [String], i: &mut usize, flag: &str) -> &'a str {
    *i += 1;
    match args.get(*i) {
        Some(v) => v.as_str(),
        None => {
            eprintln!("missing value after `{flag}`");
            std::process::exit(2);
        }
    }
}

fn parse_usize(raw: &str, flag: &str) -> usize {
    match raw.parse::<usize>() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("invalid integer `{raw}` for `{flag}`: {e}");
            std::process::exit(2);
        }
    }
}

const USAGE: &str = "Usage: w7-md-timing [--suite] [--kernel lj-rc2.5|aa-equiv] [--threads 1..=8] \
[--cells N] [--warmup N] [--steps N] [--serial-list] [-h|--help]";

fn check_box(cfg: &MdConfig) {
    if cfg.cells_per_side == 0 {
        eprintln!("--cells must be >= 1");
        std::process::exit(2);
    }
    let Some(n) = cfg.checked_n_atoms() else {
        eprintln!(
            "--cells {} overflows u32-indexed atom count (4 * cells^3 <= u32::MAX)",
            cfg.cells_per_side
        );
        std::process::exit(2);
    };
    let box_l = (n as f64 / cfg.rho).cbrt();
    let r_list = cfg.rc + cfg.skin;
    if r_list >= 0.5 * box_l {
        eprintln!(
            "r_list ({r_list:.3}) >= box_l/2 ({:.3}) for cells={}; increase --cells so minimum-image convention holds",
            0.5 * box_l,
            cfg.cells_per_side
        );
        std::process::exit(2);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut threads = 1usize;
    let mut cells = 20usize;
    let mut kernel = "aa-equiv".to_owned();
    let mut warmup = 10usize;
    let mut steps = 40usize;
    let mut serial_list = false;
    let mut suite = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                println!("{USAGE}");
                return;
            }
            "--suite" => {
                suite = true;
            }
            "--threads" => {
                threads = parse_usize(require_arg(&args, &mut i, "--threads"), "--threads");
            }
            "--cells" => {
                cells = parse_usize(require_arg(&args, &mut i, "--cells"), "--cells");
            }
            "--kernel" => {
                kernel = require_arg(&args, &mut i, "--kernel").to_owned();
            }
            "--warmup" => {
                warmup = parse_usize(require_arg(&args, &mut i, "--warmup"), "--warmup");
            }
            "--steps" => {
                steps = parse_usize(require_arg(&args, &mut i, "--steps"), "--steps");
            }
            "--serial-list" => {
                serial_list = true;
            }
            other => {
                eprintln!("unknown argument: {other}");
                std::process::exit(2);
            }
        }
        i += 1;
    }

    if suite {
        let cases = [
            ("lj-rc2.5", MdConfig::lj_rc25(1), 10usize, 200usize, true),
            ("lj-rc2.5", MdConfig::lj_rc25(8), 10, 200, true),
            ("aa-equiv-rc5.88+erfc", MdConfig::aa_equiv(1), 10, 40, true),
            ("aa-equiv-rc5.88+erfc", MdConfig::aa_equiv(8), 10, 40, true),
            ("aa-equiv-rc5.88+erfc", MdConfig::aa_equiv(8), 10, 40, false),
        ];
        for (name, mut c, w, s, par) in cases {
            c.cells_per_side = cells;
            c.parallel_list = par;
            check_box(&c);
            let mut sys = MdSystem::new(c);
            let rep = sys.run_benchmark(w, s);
            println!(
                "{name} N={} threads={} steps={} parallel_list={} neigh_per_atom={:.1} ns_per_atom_step={:.1} list_frac={:.3} drift_per_atom={:.3e} rel_drift={:.3e} temp={:.3} arch={}-{}",
                rep.n_atoms,
                rep.threads,
                rep.timed_steps,
                c.parallel_list,
                rep.neigh_per_atom,
                rep.ns_per_atom_step,
                rep.list_frac,
                rep.drift_per_atom,
                rep.rel_drift,
                rep.final_temp,
                std::env::consts::ARCH,
                std::env::consts::OS,
            );
        }
        return;
    }

    if !(1..=MAX_THREADS).contains(&threads) {
        eprintln!("threads must be in 1..={MAX_THREADS} (RULE 1.1)");
        std::process::exit(2);
    }
    if steps == 0 {
        eprintln!("--steps must be >= 1");
        std::process::exit(2);
    }

    let mut cfg = match kernel.as_str() {
        "lj-rc2.5" => MdConfig::lj_rc25(threads),
        "aa-equiv" | "aa-equiv-rc5.88+erfc" => MdConfig::aa_equiv(threads),
        other => {
            eprintln!("unknown kernel `{other}`; expected `lj-rc2.5` or `aa-equiv`");
            std::process::exit(2);
        }
    };
    cfg.cells_per_side = cells;
    cfg.parallel_list = !serial_list;
    check_box(&cfg);

    let mut sys = MdSystem::new(cfg);
    let rep = sys.run_benchmark(warmup, steps);
    println!(
        "{kernel} N={} threads={} steps={} parallel_list={} neigh_per_atom={:.1} ns_per_atom_step={:.1} list_frac={:.3} drift_per_atom={:.3e} rel_drift={:.3e} temp={:.3} arch={}-{}",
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
}
