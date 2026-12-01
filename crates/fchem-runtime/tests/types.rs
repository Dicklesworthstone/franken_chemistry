//! BD-029.01: the five types and the single asupersync id.
//!
//! Green proves the constant's values, the type shapes the kernels see, and that the lockfile in this checkout
//! holds exactly one asupersync package at the FD-16 rev. It does not prove any envelope is enforced (BD-030),
//! and the lockfile check is a local stand-in, not `xtask check-runtime-identity` (BD-019, not built).

mod common;

use std::time::Duration;

use common::{Case, check_runtime_identity, read, workspace_root};
use fchem_runtime::{
    CancelCause, Cancelled, Checkpoint, Envelope, KernelBudget, LineageId, RULE_1_1,
};

#[test]
fn rule_1_1_is_16_gib_8_cores_3600_s() {
    let case = Case::new("BD-029.01", "runtime/types/rule_1_1");
    let observed = format!("{RULE_1_1:?}");
    case.check(
        RULE_1_1.mem_bytes == 16 * 1024 * 1024 * 1024,
        "mem 17179869184",
        &observed,
        None,
    );
    case.check(RULE_1_1.cores == 8, "cores 8", &observed, None);
    case.check(
        RULE_1_1.wall == Duration::from_secs(3600),
        "wall 3600 s",
        &observed,
        None,
    );
    case.pass(None);
}

#[test]
fn envelope_meet_never_loosens_rule_1_1() {
    let case = Case::new("BD-029.01", "runtime/types/envelope_meet");
    let loose = Envelope {
        mem_bytes: 64 << 30,
        cores: 64,
        wall: Duration::from_secs(86_400),
    };
    let met = loose.meet(RULE_1_1);
    case.check(
        met == RULE_1_1,
        format!("{RULE_1_1:?}"),
        format!("{met:?}"),
        None,
    );
    let tight = Envelope {
        mem_bytes: 1 << 30,
        cores: 2,
        wall: Duration::from_secs(60),
    };
    case.check(
        tight.meet(RULE_1_1) == tight,
        format!("{tight:?}"),
        format!("{:?}", tight.meet(RULE_1_1)),
        None,
    );
    case.check(
        tight.fits_within(&RULE_1_1) && !loose.fits_within(&RULE_1_1),
        "tight fits, loose does not",
        "",
        None,
    );
    case.pass(None);
}

#[test]
fn checkpoint_and_kernel_budget_are_cx_free() {
    // A kernel signature written only with this crate's types compiles without naming asupersync: that is the
    // shape B1 I-2 requires. The live adapter is exercised in tests/enter.rs.
    fn kernel(cp: &mut dyn Checkpoint, kb: KernelBudget) -> Result<u64, Cancelled> {
        cp.checkpoint()?;
        Ok(kb.steps)
    }
    struct Refusing;
    impl Checkpoint for Refusing {
        fn checkpoint(&mut self) -> Result<(), Cancelled> {
            Err(Cancelled {
                cause: CancelCause::User,
            })
        }
    }
    let case = Case::new("BD-029.01", "runtime/types/checkpoint_shape");
    let kb = KernelBudget {
        wall: Duration::from_secs(1),
        steps: 7,
        bytes: 1,
    };
    let observed = kernel(&mut Refusing, kb);
    case.check(
        observed
            == Err(Cancelled {
                cause: CancelCause::User,
            }),
        "Err(User)",
        format!("{observed:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn lineage_id_is_a_content_hash() {
    let case = Case::new("BD-029.01", "runtime/types/lineage_id")
        .input_bytes("lineage-seed", b"lineage-a");
    let a = LineageId(fs_blake3::hash_bytes(b"lineage-a"));
    let b = LineageId(fs_blake3::hash_bytes(b"lineage-b"));
    case.check(
        a != b && a == LineageId(fs_blake3::hash_bytes(b"lineage-a")),
        "distinct, stable",
        format!("{a:?} {b:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn exactly_one_asupersync_id_at_the_fd16_rev() {
    let lock_path = workspace_root().join("Cargo.lock");
    let case = Case::new("BD-029.01", "runtime/types/runtime_identity/honest")
        .input_file("Cargo.lock", &lock_path);
    let result = check_runtime_identity(&read(&lock_path));
    case.check(
        result.is_ok(),
        "one asupersync id at 9c64d5d89",
        format!("{result:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn a_second_asupersync_id_fails_the_identity_check() {
    // Planted: the honest lockfile plus a crates.io asupersync entry. The check must fail.
    let lock_path = workspace_root().join("Cargo.lock");
    let planted = format!(
        "{}\n[[package]]\nname = \"asupersync\"\nversion = \"0.6.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n",
        read(&lock_path)
    );
    let case = Case::new("BD-029.01", "runtime/types/runtime_identity/planted")
        .input_bytes("planted-lock", planted.as_bytes());
    let result = check_runtime_identity(&planted);
    case.check(
        result.is_err(),
        "Err(two asupersync ids)",
        format!("{result:?}"),
        None,
    );
    let off_rev =
        read(&lock_path).replace(common::FD16_REV, "0000000000000000000000000000000000000000");
    let result = check_runtime_identity(&off_rev);
    case.check(
        result.is_err(),
        "Err(not the FD-16 rev)",
        format!("{result:?}"),
        None,
    );
    case.pass(None);
}
