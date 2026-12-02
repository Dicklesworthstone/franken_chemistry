//! BD-056.03: the corpus census and the per-endpoint refusal baseline at the pinned FrankenSim rev (§32.2, §11.1).
//!
//! Green proves: recounting at the same rev gives identical tables, the committed `docs/delivery/BD-056/census.toml`
//! is that recount byte for byte, every §32.2 figure has a count beside it with its difference, and the baseline is
//! internally consistent (every endpoint asked of every imported record; refusals equal their codes and named axes).
//! Planted: a lock at another rev, and a record set naming a pack the lock does not lock, refuse.
//!
//! Green does NOT prove: that the corpus or §32.2's figures are right (a difference is listed, never an error), that
//! FrankenSim's compiler reads the files as this text count does, or a §11.3 control band (this is its M0 baseline).

mod support;

use fchem_packs::Rule;
use fchem_packs::import::census::{CENSUS_FILE, PLAN_FIGURES, census};
use fchem_packs::import::lock::{LOCK_FILE, Lockfile};
use fchem_packs::import::{self};
use std::path::PathBuf;
use std::time::Instant;
use support::{Line, b3, b3_of, emit, fchem_pack, json_str, scratch, workspace};

fn frankensim() -> PathBuf {
    let home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cargo")));
    let explicit = std::env::var_os("FCHEM_FRANKENSIM_ROOT").map(PathBuf::from);
    // Fails, never skips: the pinned checkout is a build input of this crate.
    import::locate_frankensim(&workspace(), explicit, home)
        .expect("pinned FrankenSim checkout with data/matdb/seed-v1")
}

fn locked() -> Lockfile {
    Lockfile::load(&workspace().join(LOCK_FILE)).expect("upstream.lock")
}

#[test]
fn census_recount_at_the_pinned_rev_matches_the_committed_tables() {
    let started = Instant::now();
    let fs = frankensim();
    let lock = locked();
    let rekey = workspace().join("data/chemreg/rekey");
    let a = census(&fs, &lock, &rekey).expect("census");
    let b = census(&fs, &lock, &rekey).expect("recount");
    assert_eq!(a, b, "recounting at the same rev gives identical tables");
    let text = a.to_toml();
    let committed =
        std::fs::read_to_string(workspace().join(CENSUS_FILE)).expect("committed census");
    assert_eq!(
        text, committed,
        "stage census: expected the committed tables, observed a different recount (rerun `fchem-pack census --write`)"
    );
    let census_b3 = b3(committed.as_bytes());
    let tree = b3_of(&a.matdb.digest);
    let mut lines = Vec::new();
    let differences = a.differences();
    assert_eq!(
        differences.len(),
        PLAN_FIGURES.len(),
        "every §32.2 figure has a count"
    );
    for (name, value, plan, diff) in &differences {
        assert_eq!(*diff, *value as i64 - *plan as i64);
        lines.push(
            Line::check("BD-056.03", format!("census/{name}"), started)
                .input("matdb_tree", tree.clone())
                .input("census", census_b3.clone())
                .extra("value", value.to_string())
                .extra("plan_value", plan.to_string())
                .extra("difference", diff.to_string())
                .extra("frankensim_rev", json_str(&a.frankensim_rev))
                .render(),
        );
    }
    let kitchen: u64 = a.kitchen.values().sum();
    assert_eq!(a.count("kitchen_v1_manifests"), Some(kitchen));
    lines.push(
        Line::check("BD-056.03", "census/kitchen_v1_manifests", started)
            .input("matdb_tree", tree.clone())
            .input("census", census_b3.clone())
            .extra("value", kitchen.to_string())
            .extra("plan_value", "118".to_owned())
            .render(),
    );
    assert_eq!(
        a.records.len(),
        5,
        "the five re-keyed seed-v1 Tg rows are the imported records"
    );
    for e in &a.endpoints {
        assert_eq!(
            e.asked,
            a.records.len() as u64,
            "{}: asked of every imported record",
            e.key
        );
        assert_eq!(e.codes.values().sum::<u64>(), e.refused, "{}", e.key);
        assert_eq!(e.axes.values().sum::<u64>(), e.refused, "{}", e.key);
        assert!(
            e.codes.keys().all(|c| c == "FCHEM-ID-MISSING-AXIS"),
            "{}: only the mandatory-axis refusal: {:?}",
            e.key,
            e.codes
        );
        if e.mandatory_axes == 0 {
            assert_eq!(
                e.refused, 0,
                "{}: a key with no mandatory axis refuses nothing",
                e.key
            );
        }
        lines.push(
            Line::check("BD-056.03", format!("refusal-baseline/{}", e.key), started)
                .input("census", census_b3.clone())
                .input("upstream_lock", b3(lock.encode().as_bytes()))
                .extra("method", json_str(e.method))
                .extra("asked", e.asked.to_string())
                .extra("refused", e.refused.to_string())
                .extra(
                    "refusal_rate",
                    json_str(&format!("{}/{}", e.refused, e.asked)),
                )
                .render(),
        );
    }
    let (code, out, err) = fchem_pack(&["census", "--root", workspace().to_str().expect("utf-8")]);
    assert_eq!(code, Some(0), "fchem-pack census: {out}{err}");
    assert!(
        out.contains(&format!("census\t{CENSUS_FILE}\tagrees\n")),
        "{out}"
    );
    emit("bd056_03_census.jsonl", &lines);
}

#[test]
fn census_refuses_another_rev_and_an_unlocked_record() {
    let started = Instant::now();
    let fs = frankensim();
    let lock = locked();
    let mut lines = Vec::new();
    let mut bumped = lock.clone();
    bumped.frankensim_rev = "0123456789abcdef0123456789abcdef01234567".to_owned();
    let refusal =
        census(&fs, &bumped, &workspace().join("data/chemreg/rekey")).expect_err("another rev");
    assert_eq!(
        refusal.rule,
        Rule::UpstreamHash,
        "stage census/other-rev: {refusal}"
    );
    lines.push(
        Line::check("BD-056.03", "census/other-rev", started)
            .input("planted", b3(bumped.encode().as_bytes()))
            .refused(&refusal)
            .render(),
    );
    // A record set whose first record names a pack the lock does not lock.
    let dir = scratch("bd056-census-unlocked").join("rekey");
    std::fs::create_dir_all(&dir).expect("mkdir");
    let records = fchem_registry::record::rekey::load_dir(&workspace().join("data/chemreg/rekey"))
        .expect("records");
    for r in &records {
        std::fs::write(dir.join(r.file_name()), r.to_text()).expect("copy record");
    }
    let mut partial = lock.clone();
    let dropped = records[0].pack().pack_id().to_owned();
    partial.packs.retain(|p| p.pack_id != dropped);
    let refusal = census(&fs, &partial, &dir).expect_err("unlocked record");
    assert_eq!(
        refusal.rule,
        Rule::UpstreamHash,
        "stage census/unlocked-record: {refusal}"
    );
    assert!(refusal.reason.contains(&dropped), "{refusal}");
    lines.push(
        Line::check("BD-056.03", "census/unlocked-record", started)
            .input("planted", b3(partial.encode().as_bytes()))
            .refused(&refusal)
            .render(),
    );
    emit("bd056_03_planted.jsonl", &lines);
}
