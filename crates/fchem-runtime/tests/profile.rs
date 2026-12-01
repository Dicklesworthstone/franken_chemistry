//! BD-029.06: the versioned `RuntimeProfile`, its effective-config check and the three
//! `FCHEM-SUB-RUNTIME-PROFILE` refusals.
//!
//! Green proves that entry refuses an absent or ambient profile, an inline-fallback `(0, 0)` pool and a profile
//! whose effective settings (read back through `Runtime::config()` and the blocking handle) differ from the
//! declared ones; that a `Forbidden` pool admits nothing and starts no thread; that the profile version is in
//! the attestation; and that the capture reservations bound counts and bytes. It does not prove the production
//! G-SUB-09 legs (BD-606) or any envelope enforcement (BD-030, BD-602).

mod common;

use asupersync::{Cx, Outcome};
use common::{Case, two_worker_profile};
use fchem_runtime::profile::{
    BlockingAdmission, BlockingBounds, ReservationLimits, RuntimeProfile, Topology,
};
use fchem_runtime::{FchemError, RefusalCode, RuntimeConfig, enter, enter_attested};

const CODE: &str = "FCHEM-SUB-RUNTIME-PROFILE";

fn refusal_of<T: std::fmt::Debug>(outcome: &Outcome<T, FchemError>) -> Option<RefusalCode> {
    match outcome {
        Outcome::Err(e) => e.refusal_code(),
        _ => None,
    }
}

fn run(profile: Option<RuntimeProfile>) -> Outcome<u8, FchemError> {
    enter(RuntimeConfig { profile }, async |_cx: &Cx| Outcome::Ok(7))
}

#[test]
fn an_absent_profile_refuses_runtime_profile() {
    common::bounded(
        "an_absent_profile_refuses_runtime_profile",
        common::TEST_LIMIT,
        || {
            let case = Case::new("BD-029.06", "runtime/profile/ambient_absent");
            let outcome = run(None);
            let code = refusal_of(&outcome);
            case.check(
                code == Some(RefusalCode::RuntimeProfile),
                CODE,
                format!("{outcome:?}"),
                code.map(RefusalCode::as_str),
            );
            case.pass(Some(CODE));
        },
    );
}

#[test]
fn an_ambient_default_profile_refuses_runtime_profile() {
    common::bounded(
        "an_ambient_default_profile_refuses_runtime_profile",
        common::TEST_LIMIT,
        || {
            let case = Case::new("BD-029.06", "runtime/profile/ambient_default").input_bytes(
                "profile",
                RuntimeProfile::ambient_default()
                    .canonical_text()
                    .as_bytes(),
            );
            let outcome = run(Some(RuntimeProfile::ambient_default()));
            let code = refusal_of(&outcome);
            case.check(
                code == Some(RefusalCode::RuntimeProfile),
                CODE,
                format!("{outcome:?}"),
                code.map(RefusalCode::as_str),
            );
            // Version 0 is unversioned, which is an ambient default too.
            let outcome = run(Some(RuntimeProfile::m0("unversioned", 0)));
            let code = refusal_of(&outcome);
            case.check(
                code == Some(RefusalCode::RuntimeProfile),
                CODE,
                format!("{outcome:?}"),
                code.map(RefusalCode::as_str),
            );
            case.pass(Some(CODE));
        },
    );
}

#[test]
fn an_inline_fallback_pool_refuses_runtime_profile() {
    common::bounded(
        "an_inline_fallback_pool_refuses_runtime_profile",
        common::TEST_LIMIT,
        || {
            let mut profile = RuntimeProfile::m0("inline-fallback", 1);
            profile.blocking = BlockingBounds {
                min_threads: 0,
                max_threads: 0,
                admission: BlockingAdmission::Unbounded,
                thread_stack_bytes: 0,
            };
            let case = Case::new("BD-029.06", "runtime/profile/inline_fallback")
                .input_bytes("profile", profile.canonical_text().as_bytes());
            let outcome = run(Some(profile));
            let code = refusal_of(&outcome);
            case.check(
                code == Some(RefusalCode::RuntimeProfile),
                CODE,
                format!("{outcome:?}"),
                code.map(RefusalCode::as_str),
            );
            let reason = format!("{outcome:?}");
            case.check(
                reason.contains("inline-fallback"),
                "reason names inline fallback",
                &reason,
                Some(CODE),
            );
            case.pass(Some(CODE));
        },
    );
}

#[test]
fn an_effective_config_mismatch_refuses_runtime_profile() {
    common::bounded(
        "an_effective_config_mismatch_refuses_runtime_profile",
        common::TEST_LIMIT,
        || {
            // Declared blocking (4, 2): the builder normalises the maximum up to the minimum, so the effective pool is
            // (4, 4) and the declared bound is not what runs.
            let mut blocking = two_worker_profile(1);
            blocking.blocking = BlockingBounds {
                min_threads: 4,
                max_threads: 2,
                admission: BlockingAdmission::Bounded { max_queued: 8 },
                thread_stack_bytes: 0,
            };
            // Declared zero workers: the builder runs one.
            let mut workers = two_worker_profile(1);
            workers.topology = Topology::MultiThread { workers: 0 };
            for (name, profile) in [("blocking_normalised", blocking), ("zero_workers", workers)] {
                let case = Case::new(
                    "BD-029.06",
                    format!("runtime/profile/effective_mismatch/{name}"),
                )
                .input_bytes("profile", profile.canonical_text().as_bytes());
                let outcome = run(Some(profile));
                let code = refusal_of(&outcome);
                case.check(
                    code == Some(RefusalCode::RuntimeProfile),
                    CODE,
                    format!("{outcome:?}"),
                    code.map(RefusalCode::as_str),
                );
                let reason = format!("{outcome:?}");
                case.check(
                    reason.contains("effective-config mismatch"),
                    "reason names the mismatch",
                    &reason,
                    Some(CODE),
                );
                case.pass(Some(CODE));
            }
        },
    );
}

#[test]
fn a_declared_profile_is_admitted_and_its_version_attested() {
    common::bounded(
        "a_declared_profile_is_admitted_and_its_version_attested",
        common::TEST_LIMIT,
        || {
            let profile = RuntimeProfile::m0("fchem-m0", 3);
            let case = Case::new("BD-029.06", "runtime/profile/declared_admitted")
                .input_bytes("profile", profile.canonical_text().as_bytes());
            let attested = enter_attested(
                RuntimeConfig::with_profile(profile.clone()),
                async |_cx: &Cx| Outcome::Ok(7u8),
            );
            case.check(
                matches!(attested.value, Outcome::Ok(7)),
                "Ok(7)",
                format!("{:?}", attested.value),
                None,
            );
            let Some(att) = attested.attestation else {
                case.check(false, "an attestation", "None", None);
                unreachable!()
            };
            case.check(
                att.version == 3 && att.name == "fchem-m0",
                "fchem-m0 v3",
                format!("{} v{}", att.name, att.version),
                None,
            );
            case.check(
                att.canonical_text == profile.canonical_text(),
                "canonical text of the admitted profile",
                &att.canonical_text,
                None,
            );
            case.check(
                att.asupersync_rev == common::FD16_REV,
                common::FD16_REV,
                att.asupersync_rev,
                None,
            );
            case.check(
                att.runnable_grant <= usize::from(profile.envelope.cores),
                "grant <= cores",
                att.runnable_grant,
                None,
            );
            case.pass(None);
        },
    );
}

#[test]
fn forbidden_admission_starts_no_thread() {
    common::bounded(
        "forbidden_admission_starts_no_thread",
        common::TEST_LIMIT,
        || {
            let profile = RuntimeProfile::m0("forbidden", 1);
            let case = Case::new("BD-029.06", "runtime/profile/forbidden_no_thread")
                .input_bytes("profile", profile.canonical_text().as_bytes());
            let attested =
                enter_attested(RuntimeConfig::with_profile(profile), async |_cx: &Cx| {
                    Outcome::Ok(())
                });
            let probe = attested
                .attestation
                .as_ref()
                .and_then(|a| a.effective.forbidden_probe);
            let ok = probe.is_some_and(|p| p.refused && p.threads_started == 0);
            case.check(
                ok,
                "probe refused with 0 threads",
                format!("{probe:?}"),
                None,
            );
            case.pass(None);
        },
    );
}

#[test]
fn capture_reservations_bound_counts_and_bytes_and_release_on_retire() {
    common::bounded(
        "capture_reservations_bound_counts_and_bytes_and_release_on_retire",
        common::TEST_LIMIT,
        || {
            let mut profile = RuntimeProfile::m0("reservations", 1);
            profile.captures = ReservationLimits {
                captures: 2,
                bytes: 100,
            };
            profile.control = ReservationLimits {
                captures: 1,
                bytes: 10,
            };
            let case = Case::new("BD-029.06", "runtime/profile/reservations");
            let pool = profile.capture_reservations();
            let a = pool.try_reserve(60);
            case.check(a.is_ok(), "first 60 B admitted", format!("{a:?}"), None);
            let over_bytes = pool.try_reserve(41);
            case.check(
                over_bytes.is_err(),
                "41 B over the byte bound refused",
                format!("{over_bytes:?}"),
                None,
            );
            let b = pool.try_reserve(40);
            case.check(b.is_ok(), "40 B admitted", format!("{b:?}"), None);
            let over_count = pool.try_reserve(0);
            case.check(
                over_count.is_err(),
                "third capture refused",
                format!("{over_count:?}"),
                None,
            );
            // The control pool is separate: a saturated general pool does not block a ledger handoff.
            let control = profile.control_reservations();
            let handoff = control.try_reserve(10);
            case.check(
                handoff.is_ok(),
                "control reservation admitted",
                format!("{handoff:?}"),
                None,
            );
            drop(a);
            case.check(
                pool.held() == (1, 40),
                "(1, 40) after one retires",
                format!("{:?}", pool.held()),
                None,
            );
            drop(b);
            case.check(
                pool.held() == (0, 0),
                "(0, 0) after both retire",
                format!("{:?}", pool.held()),
                None,
            );
            case.pass(None);
        },
    );
}

#[test]
fn a_zero_queue_bound_refuses_runtime_profile() {
    common::bounded(
        "a_zero_queue_bound_refuses_runtime_profile",
        common::TEST_LIMIT,
        || {
            let mut profile = RuntimeProfile::m0("zero-bound", 1);
            profile.blocking = BlockingBounds {
                min_threads: 0,
                max_threads: 2,
                admission: BlockingAdmission::Bounded { max_queued: 0 },
                thread_stack_bytes: 0,
            };
            let case = Case::new("BD-029.06", "runtime/profile/zero_bound");
            let refused = profile.validate_declared();
            case.check(
                refused
                    .as_ref()
                    .is_err_and(|r| r.code == RefusalCode::RuntimeProfile),
                CODE,
                format!("{refused:?}"),
                Some(CODE),
            );
            case.pass(Some(CODE));
        },
    );
}
