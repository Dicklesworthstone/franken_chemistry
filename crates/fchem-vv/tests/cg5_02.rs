//! G-VV-CG5-02 both ways, x86-64 arm (BD-062.06; plan §48.8 CG5-02, §45.4; PD-40). Planted: PD-40, the known-answer
//! golden re-frozen at a changed computation (its recipe's amounts moved) without a coupling bump, fails the change
//! check, and the frozen digest no longer reproduces. Honest: the committed registry reproduces at this ISA and mode,
//! and the same re-freeze with a coupling bump and a history row passes.
//!
//! Only the x86-64 debug/release arm is registered live; the cross-ISA arm is the deferred capability in
//! `docs/delivery/SINGLE_ISA_BRANCH.md` (never `PASS`, never counted live). On a platform with no frozen digest the
//! honest arm's reproduction is an observation (`PENDING`), so a liveness capture must come from an x86-64 lane. What
//! green does NOT prove: that the committed registry changed only with bumps since its base revision.

mod support;

use std::path::Path;
use std::time::Instant;

use fchem_vv::gauntlet::det::cg5_02::{
    Computed, Couplings, KNOWN_ANSWER, RunOutcome, check_change, check_registry, check_run,
    compute, current_key,
};
use fchem_vv::gauntlet::det::isa_branch::IsaMatrix;
use fchem_vv::harness::log::{LogLine, b3, json_str};
use support::Log;

const REGISTRY: &str = "registries/fchem-golden-couplings.json";
const GOLDEN: &str = "pcm-known-answer-spec";

fn ws_text(rel: &str) -> String {
    std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(rel),
    )
    .unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

/// The changed computation: the known-answer recipe at w_pcm = 2/5 (a fixture change a re-freeze would follow).
fn changed_digest() -> String {
    let text = KNOWN_ANSWER
        .replacen("amount = \"3/10\"", "amount = \"2/5\"", 1)
        .replacen("amount = \"7/10\"", "amount = \"3/5\"", 1);
    assert_ne!(text, KNOWN_ANSWER);
    let compiled = fchem_formulation::RecipeDecl::from_toml(&text)
        .and_then(|d| d.compile())
        .expect("the changed recipe compiles");
    b3(compiled.spec.id().display().as_bytes())
}

/// Golden `GOLDEN`'s digests replaced by `digest`; with `bump`, coupling_version 2 and a history row.
fn refreeze(text: &str, frozen: &Couplings, digest: &str, bump: bool) -> String {
    let mut out = text.to_owned();
    for d in frozen.goldens[GOLDEN].digests.values() {
        out = out.replace(d.as_str(), digest);
    }
    if bump {
        let start = out.find(&format!("\"{GOLDEN}\": {{")).expect("golden");
        let v = start
            + out[start..]
                .find("\"coupling_version\": 1")
                .expect("version");
        out.replace_range(
            v..v + "\"coupling_version\": 1".len(),
            "\"coupling_version\": 2",
        );
        let h = start
            + out[start..]
                .find("\"change\": \"initial freeze")
                .expect("history row");
        let eol = h + out[h..].find('\n').expect("eol");
        out.insert_str(
            eol,
            "\n        },\n        {\n          \"version\": 2,\n          \"bead\": \"BD-062.06\",\n          \
             \"change\": \"re-frozen after the known-answer fixture moved to w_pcm = 2/5\"",
        );
    }
    out
}

fn log_arm(
    file: &'static str,
    arm: &str,
    t: Instant,
    reg: &str,
    now: &str,
    ok: bool,
    findings: &[String],
) {
    let mut log = Log::new(file);
    log.push(
        LogLine::check("BD-062.06", format!("cg5-02/{arm}"), t)
            .input("base_registry", b3(reg.as_bytes()))
            .input("candidate_registry", b3(now.as_bytes()))
            .outcome(if ok { "PASS" } else { "FAIL" })
            .extra("key", json_str(&current_key()))
            .extra(
                "findings",
                format!(
                    "[{}]",
                    findings
                        .iter()
                        .map(|f| json_str(f))
                        .collect::<Vec<_>>()
                        .join(",")
                ),
            ),
    );
    log.finish();
}

#[test]
fn cg5_02_planted_pd40_refrozen_without_coupling_bump_fails() {
    let t = Instant::now();
    let text = ws_text(REGISTRY);
    let base = Couplings::parse(&text).expect("registry");
    let now_text = refreeze(&text, &base, &changed_digest(), false);
    let now = Couplings::parse(&now_text).expect("the re-frozen registry parses");
    let findings: Vec<String> = check_change(&base, &now)
        .iter()
        .map(ToString::to_string)
        .collect();
    log_arm(
        "bd062_06_planted.jsonl",
        "pd40-planted",
        t,
        &text,
        &now_text,
        findings.is_empty(),
        &findings,
    );
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert!(
        findings[0].starts_with("[cg5-02/refrozen-without-bump] pcm-known-answer-spec"),
        "{}",
        findings[0]
    );
    // The re-frozen digest is not the computation's: the run fails wherever a digest is frozen.
    let c: Computed = compute(GOLDEN).expect("golden");
    for key in now.goldens[GOLDEN].digests.keys() {
        assert!(
            matches!(check_run(&now, &c, key), RunOutcome::Failed(_)),
            "{key}"
        );
    }
}

#[test]
fn cg5_02_honest_x86_64_goldens_reproduce_and_bumped_refreeze_passes() {
    let t = Instant::now();
    let text = ws_text(REGISTRY);
    let base = Couplings::parse(&text).expect("registry");
    let matrix = IsaMatrix::parse(&ws_text("docs/delivery/SINGLE_ISA_BRANCH.md")).expect("matrix");
    let mut findings: Vec<String> = check_registry(&base, &matrix)
        .iter()
        .map(ToString::to_string)
        .collect();
    let key = current_key();
    for name in base.goldens.keys().chain(base.never_frozen.keys()) {
        let c = compute(name).expect("in the suite");
        match check_run(&base, &c, &key) {
            RunOutcome::Reproduced | RunOutcome::RefusedAsListed(_) => {}
            RunOutcome::Observation(eq) => {
                println!("{name}: observation at {key} (matches frozen lane: {eq:?})")
            }
            RunOutcome::Failed(e) => findings.push(format!("{name}: {e}")),
        }
    }
    let now_text = refreeze(&text, &base, &changed_digest(), true);
    let now = Couplings::parse(&now_text).expect("the bumped registry parses");
    findings.extend(check_change(&base, &now).iter().map(ToString::to_string));
    log_arm(
        "bd062_06_honest.jsonl",
        "pd40-honest",
        t,
        &text,
        &now_text,
        findings.is_empty(),
        &findings,
    );
    assert!(findings.is_empty(), "{findings:#?}");
    assert_eq!(now.goldens[GOLDEN].coupling_version, 2);
}

#[path = "support/nulls.rs"]
mod nulls;

/// FW-60.02b: G-VV-CG5-02's null run over 1,024 seeded respellings of the honest arm's three inputs: the committed
/// couplings registry, the bumped re-freeze candidate `refreeze` builds from it, and the ISA matrix in
/// `docs/delivery/SINGLE_ISA_BRANCH.md`.
/// - Registries: object members move at every depth (the reader's objects are maps; `history` arrays keep their order,
///   which is meaning), padding goes between tokens, and string characters are written as `\uXXXX` or `\/`. Integers
///   keep their spelling: the JSON reader refuses `1.0`, `1e0`, `+1` and leading zeros.
/// - Matrix: the two ISA rows swap at random (the reader keys them by ISA and refuses a repeat), cells are padded, the
///   separator's dashes change, and each ISA is written in a spelling `Isa::parse` reads as it (`x86_64` or `x86-64`,
///   `aarch64` or `arm64`, bare or in backticks).
///
/// A false alarm is a registry or matrix that reads back unequal, or registry, change or run findings (each golden at
/// this binary's key) that differ from the committed inputs'. The planted checks depend on format: one pinned to the
/// registry bytes (the arm's §56.0 input), and a positional one that reads the registry's object keys in text order.
/// Both must alarm on the same variants.
#[test]
fn fw60_02b_cg5_02_null_variants_over_respelled_registries_and_matrix() {
    use fchem_vv::journey::receipt::Json;
    const VARIANTS: u64 = 1_024;
    let seed = support::master_seed(600_246);
    let text = ws_text(REGISTRY);
    let matrix_text = ws_text("docs/delivery/SINGLE_ISA_BRANCH.md");
    let base = Couplings::parse(&text).expect("registry");
    let now_text = refreeze(&text, &base, &changed_digest(), true);
    let now = Couplings::parse(&now_text).expect("the bumped registry parses");
    let matrix = IsaMatrix::parse(&matrix_text).expect("matrix");
    let (base_json, now_json) = (
        Json::parse(&text).expect("json"),
        Json::parse(&now_text).expect("json"),
    );
    let key = current_key();
    let computed: Vec<Computed> = base
        .goldens
        .keys()
        .chain(base.never_frozen.keys())
        .map(|n| compute(n).expect("in the suite"))
        .collect();
    let judge = |b: &Couplings, n: &Couplings, m: &IsaMatrix| {
        (
            check_registry(b, m),
            check_change(b, n),
            computed
                .iter()
                .map(|c| check_run(b, c, &key))
                .collect::<Vec<RunOutcome>>(),
        )
    };
    let want = judge(&base, &now, &matrix);
    assert!(want.0.is_empty() && want.1.is_empty(), "{want:?}");
    let isa =
        |c: &[String]| c.iter().any(|x| x == "ISA") && c.iter().any(|x| x == "Recorded lanes");
    let spell = |col: usize, c: &str, rng: &mut support::Rng| -> String {
        let names: &[&str] = match (col, c) {
            (0, "x86_64") => &["x86_64", "x86-64", "`x86_64`", "`x86-64`"],
            (0, "aarch64") => &["aarch64", "arm64", "`aarch64`", "`arm64`"],
            _ => return c.to_owned(),
        };
        names[rng.below(names.len() as u64) as usize].to_owned()
    };
    let keys0 = nulls::json_keys_in_text_order(&text);
    let (mut variants, mut false_alarms, mut first) = (0usize, 0usize, Vec::new());
    let (mut planted_text, mut planted_order) = (0usize, 0usize);
    for i in 0..VARIANTS {
        let mut rng = support::Rng::new(support::case_seed(seed, i));
        let b = nulls::json_variant(&base_json, &mut rng);
        let n = nulls::json_variant(&now_json, &mut rng);
        let m = nulls::table_variant(&matrix_text, &mut rng, None, &isa, true, &spell);
        variants += 1;
        let got = match (
            Couplings::parse(&b),
            Couplings::parse(&n),
            IsaMatrix::parse(&m),
        ) {
            (Ok(gb), Ok(gn), Ok(gm)) if gb == base && gn == now && gm == matrix => {
                Ok(judge(&gb, &gn, &gm))
            }
            other => Err(format!("{other:?}")),
        };
        if got.as_ref() != Ok(&want) {
            false_alarms += 1;
            if first.len() < 3 {
                first.push(format!(
                    "case {i}: {got:?}\n--- base\n{b}\n--- now\n{n}\n--- matrix\n{m}"
                ));
            }
        }
        planted_text += usize::from(b != text);
        planted_order += usize::from(nulls::json_keys_in_text_order(&b) != keys0);
    }
    println!(
        "FW60NULL {{\"seed\":{seed},\"gates\":[\"G-VV-CG5-02\"],\"variants\":{variants},\
         \"false_alarms\":{false_alarms},\"planted_text_alarms\":{planted_text},\
         \"planted_order_alarms\":{planted_order},\"key\":\"{key}\"}}"
    );
    assert_eq!(false_alarms, 0, "seed {seed}: {first:#?}");
    assert!(
        planted_text > 0 && planted_order > 0,
        "a planted check raised no alarm"
    );
}
