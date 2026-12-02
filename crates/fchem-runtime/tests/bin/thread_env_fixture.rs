//! The dedicated subprocess fixture for `ensure_thread_env` and `enter`'s thread check (BD-030.04, BD-030.08).
//!
//! `fchem-runtime-thread-env-fixture ensure <max_cores>` prints `start pid=<pid> execs=<marker>` at every image
//! start (the marker is what a previous image passed across the exec), then calls `ensure_thread_env` and prints
//! `ok pid=<pid> execs=<n> value=<v>` or `err pid=<pid> <error>`. `fchem-runtime-thread-env-fixture enter` calls
//! `enter` with the M0 profile and prints `admitted` or `refused <error>`. It is a test fixture: no other binary
//! runs it.
#![forbid(unsafe_code)]

use std::io::Write as _;

use fchem_runtime::envelope::threads::THREAD_ENV_EXECS;
use fchem_runtime::profile::RuntimeProfile;
use fchem_runtime::{RuntimeConfig, ensure_thread_env, enter};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let pid = std::process::id();
    let marker = std::env::var(THREAD_ENV_EXECS).unwrap_or_else(|_| "none".to_owned());
    println!("start pid={pid} execs={marker}");
    let _ = std::io::stdout().flush();
    match args.first().map(String::as_str) {
        Some("ensure") => {
            let max = args.get(1).and_then(|v| v.parse::<u16>().ok()).unwrap_or(8);
            match ensure_thread_env(max) {
                Ok(t) => println!("ok pid={pid} execs={} value={}", t.execs, t.value),
                Err(e) => println!("err pid={pid} {e}"),
            }
        }
        Some("enter") => {
            let outcome = enter(
                RuntimeConfig::with_profile(RuntimeProfile::m0("thread-env-fixture", 1)),
                async |_cx: &asupersync::Cx| asupersync::Outcome::Ok(()),
            );
            match outcome {
                asupersync::Outcome::Ok(()) => println!("admitted pid={pid}"),
                asupersync::Outcome::Err(e) => println!("refused pid={pid} {e}"),
                other => println!("other pid={pid} {other:?}"),
            }
        }
        _ => {
            println!("usage: fchem-runtime-thread-env-fixture (ensure <max_cores> | enter)");
            std::process::exit(2);
        }
    }
}
