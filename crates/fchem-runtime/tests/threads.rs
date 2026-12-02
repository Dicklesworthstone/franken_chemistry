//! BD-030.04: the ≤ 8-core grant and `RAYON_NUM_THREADS`.
//!
//! Green proves that `enter` refuses a `RAYON_NUM_THREADS` above the profile's grant in-process and an unset one in a
//! subprocess, without re-executing; and, through the dedicated fixture binary, that `ensure_thread_env` re-executes
//! exactly once in place (same PID) for an unset or too-large value, not at all for a correct one, and never twice
//! when the re-executed image still sees a bad value. It does not prove that non-Rayon threads a foreign crate starts
//! are bounded (a recorded known gap, §46.3), nor any OS limit: there is no `setrlimit` FFI.

mod common;

use std::process::Command;

use asupersync::{Cx, Outcome};
use common::Case;
use fchem_runtime::envelope::threads::{
    RAYON_NUM_THREADS, THREAD_ENV_EXECS, apply_thread_env, core_grant, verify_thread_env,
};
use fchem_runtime::profile::RuntimeProfile;
use fchem_runtime::{Envelope, FchemError, RULE_1_1, ResourceError, RuntimeConfig, enter};

const FIXTURE: &str = env!("CARGO_BIN_EXE_fchem-runtime-thread-env-fixture");

/// What one fixture run printed: the PID and exec marker of every image start, and the final line.
#[derive(Debug)]
struct Run {
    starts: Vec<(String, String)>,
    last: String,
}

fn fixture(args: &[&str], rayon: Option<&str>, marker: Option<&str>) -> Run {
    let mut cmd = Command::new(FIXTURE);
    cmd.args(args).env_remove(THREAD_ENV_EXECS);
    match rayon {
        Some(v) => cmd.env(RAYON_NUM_THREADS, v),
        None => cmd.env_remove(RAYON_NUM_THREADS),
    };
    if let Some(m) = marker {
        cmd.env(THREAD_ENV_EXECS, m);
    }
    let out = cmd
        .output()
        .unwrap_or_else(|e| panic!("cannot run the fixture {FIXTURE}: {e}"));
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let field = |line: &str, key: &str| {
        line.split_whitespace()
            .find_map(|w| w.strip_prefix(key))
            .unwrap_or("")
            .to_owned()
    };
    Run {
        starts: text
            .lines()
            .filter(|l| l.starts_with("start "))
            .map(|l| (field(l, "pid="), field(l, "execs=")))
            .collect(),
        last: text.lines().last().unwrap_or("").to_owned(),
    }
}

fn pid_of(line: &str) -> String {
    line.split_whitespace()
        .find_map(|w| w.strip_prefix("pid="))
        .unwrap_or("")
        .to_owned()
}

#[test]
fn enter_refuses_a_rayon_num_threads_above_the_grant_without_re_executing() {
    let case = Case::new("BD-030.04", "envelope/threads/enter_over_grant");
    let pid = std::process::id();
    let current = std::env::var(RAYON_NUM_THREADS).ok();
    let mut profile = RuntimeProfile::m0("threads-test", 1);
    profile.envelope = Envelope {
        cores: 2,
        ..RULE_1_1
    };
    let outcome = enter(RuntimeConfig::with_profile(profile), async |_cx: &Cx| {
        Outcome::Ok(())
    });
    let expected = match current.as_deref() {
        None => "ThreadEnvUnset",
        Some(_) => "ThreadEnvOverGrant",
    };
    let refused = match &outcome {
        Outcome::Err(FchemError::Resource(ResourceError::ThreadEnvUnset { grant: 2 })) => {
            "ThreadEnvUnset"
        }
        Outcome::Err(FchemError::Resource(ResourceError::ThreadEnvOverGrant {
            grant: 2, ..
        })) => "ThreadEnvOverGrant",
        _ => "other",
    };
    case.check(
        refused == expected && std::process::id() == pid,
        format!("{expected} with the grant 2 (RAYON_NUM_THREADS={current:?}), same process"),
        format!("{outcome:?}"),
        None,
    );
    let text = format!("{outcome:?}");
    case.check(!text.contains("FCHEM-"), "no FCHEM-* string", text, None);
    case.pass(None);
}

#[test]
fn enter_refuses_an_unset_rayon_num_threads_in_a_subprocess() {
    let case = Case::new("BD-030.04", "envelope/threads/enter_unset");
    let unset = fixture(&["enter"], None, None);
    let set = fixture(&["enter"], Some("8"), None);
    case.check(
        unset.last.starts_with("refused ")
            && unset.last.contains(RAYON_NUM_THREADS)
            && unset.starts.len() == 1,
        "refused, one image, no exec",
        format!("{unset:?}"),
        None,
    );
    case.check(
        set.last.starts_with("admitted ") && set.starts.len() == 1,
        "8 on the 8-core M0 profile admitted",
        format!("{set:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn ensure_thread_env_execs_once_in_place_for_an_unset_or_too_large_value() {
    let case = Case::new("BD-030.04", "envelope/threads/ensure_planted");
    for planted in [None, Some("64"), Some("0"), Some("eight")] {
        let run = fixture(&["ensure", "4"], planted, None);
        let same_pid = run.starts.len() == 2
            && run.starts[0].0 == run.starts[1].0
            && run.starts[0].0 == pid_of(&run.last);
        case.check(
            same_pid
                && run.starts[0].1 == "none"
                && run.starts[1].1 == "1"
                && run.last.starts_with("ok ")
                && run.last.contains("execs=1")
                && run.last.contains("value=4"),
            format!("planted {planted:?}: exactly one exec, same PID, value 4"),
            format!("{run:?}"),
            None,
        );
    }
    case.pass(None);
}

#[test]
fn ensure_thread_env_does_not_exec_for_a_correct_value() {
    let case = Case::new("BD-030.04", "envelope/threads/ensure_honest");
    for good in ["1", "2", "4"] {
        let run = fixture(&["ensure", "4"], Some(good), None);
        case.check(
            run.starts.len() == 1
                && run.last.starts_with("ok ")
                && run.last.contains("execs=0")
                && run.last.contains(&format!("value={good}")),
            format!("{good}: no exec"),
            format!("{run:?}"),
            None,
        );
    }
    case.pass(None);
}

#[test]
fn ensure_thread_env_never_execs_twice() {
    let case = Case::new("BD-030.04", "envelope/threads/ensure_no_loop");
    let run = fixture(&["ensure", "4"], Some("64"), Some("1"));
    case.check(
        run.starts.len() == 1 && run.last.starts_with("err ") && run.last.contains("after"),
        "an image that already exec'd and still sees a bad value refuses",
        format!("{run:?}"),
        None,
    );
    let over = fixture(&["ensure", "9"], Some("4"), None);
    case.check(
        over.starts.len() == 1 && over.last.starts_with("err "),
        "a 9-core grant is refused before any exec",
        format!("{over:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn verify_and_apply_follow_the_grant() {
    let case = Case::new("BD-030.04", "envelope/threads/verify_apply");
    use std::ffi::OsStr;
    let v = |s: &str| verify_thread_env(Some(OsStr::new(s)), 4);
    case.check(
        v("4") == Ok(4) && v("1") == Ok(1) && v("5").is_err() && v("0").is_err() && v("x").is_err(),
        "1..=4 accepted on a 4-core grant; 0, 5 and garbage refused",
        format!("{:?} {:?} {:?}", v("4"), v("5"), v("0")),
        None,
    );
    case.check(
        verify_thread_env(None, 4) == Err(ResourceError::ThreadEnvUnset { grant: 4 }),
        "unset refused",
        "",
        None,
    );
    case.check(
        core_grant(8) == Ok(8) && core_grant(9).is_err() && core_grant(0).is_err(),
        "grants 1..=8",
        "",
        None,
    );
    let mut cmd = Command::new(FIXTURE);
    apply_thread_env(&mut cmd, 3);
    let set = cmd
        .get_envs()
        .find(|(k, _)| *k == OsStr::new(RAYON_NUM_THREADS))
        .and_then(|(_, v)| v.map(|v| v.to_owned()));
    case.check(
        set.as_deref() == Some(OsStr::new("3")),
        "a child spawn carries RAYON_NUM_THREADS = grant",
        format!("{set:?}"),
        None,
    );
    case.pass(None);
}
