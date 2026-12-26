//! A test here can change a file at the one moment that matters: after its digest was made and before the verb runs.

use std::cell::Cell;
use std::collections::BTreeSet;

use super::*;
use crate::json::Value;
use crate::verbs::VERBS;

const RECIPE: &str = "crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml";
const WEIGHED: &str = "crates/fchem-formulation/tests/data/weighings/illustrative-2k-pu-a.toml";
const OTHER: &str = "annex/fchem-cli/examples/inputs/illustrative-2k-pu-index-108.toml";
const LEDGER: &str = "annex/fchem-durability/examples/inputs/hydrolysis.ledger";
const PLAN: &str = "data/journeys/j-b-02-coating-refusal/protocols.toml";
const PACK: &str = "fchem-pcm-polym13121987";
const LOTS: &str = include_str!("../../examples/inputs/duty/assumed-lots.toml");

thread_local! {
    /// How many files this test has opened to read their contents.
    pub(super) static OPENED: Cell<usize> = const { Cell::new(0) };
}

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn words(line: &str) -> Vec<String> {
    line.split(' ').map(str::to_owned).collect()
}

/// One command line for each verb that reads files, and more where one line cannot name every file.
fn commands() -> Vec<Vec<String>> {
    let after = |line: &[String], option: &str, step: usize| {
        line[line.iter().position(|word| word == option).unwrap() + step].clone()
    };
    let foam = example(&["meso", "foam"]).split_off(2);
    let recipe = after(&foam, "--recipe", 1);
    let mut asked = words("formulate recipe");
    asked.push(repository().join(&recipe).to_str().unwrap().to_owned());
    let known = crate::answer_within(&asked).unwrap();
    let known = Value::parse(&known).unwrap();
    let id = known.at("payload.formulation_id").and_then(Value::as_str);
    let mut thermal = words(&format!(
        "meso foam-thermal --thermal-expect-formulation {} --article-point 25 0.85 --specimen x --bulk-k 0.05 0.05 illustrative x --bulk-rho 50 50 illustrative x --bulk-cp 1500 1500 illustrative x --bulk-temperature-domain 285 310 --foam",
        id.unwrap()
    ));
    thermal.extend(foam);
    let capsules = after(
        &example(&["meso", "foam-coupled-recharge"]),
        "--population-binding",
        2,
    );
    let recharge = words(&format!(
        "meso foam-recharge --population-binding mpcm {capsules} 2 x x --thermal-reduction core 290 300 0 30000 0.01 0.01 x --feedback-ratio 0.001 0.002 illustrative x --relaxation-ratio 0.001 0.002 illustrative x --class only 1 0.000005 0.000005 illustrative x x --growth-linear only 90 90 illustrative x 290 300 --stage cool 60 60 illustrative x 294 294 illustrative x --hazard cool only 0.000005 290 300 0.000001 0.000005 1/30 1/30 illustrative x 0 0 illustrative x 0 0 illustrative x --weighed-article {recipe} docs/examples/recipe_coupled_weighing.toml"
    ));
    let groups = "--functionality polyester_diol=2 --functionality triol=3 --functionality hdi_trimer=3 --water-network bifunctional-linker";
    let mut network = words(
        "network --conversion 0.95 1 illustrative x --functionality polyester_diol 2 x --functionality triol 3 x --functionality hdi_trimer 3 x --select-nominals --water-network bifunctional-linker --bound-pu --recipe",
    );
    network.extend(words(&format!(
        "{RECIPE} --residual-water-g 0 0 illustrative x --exclude solvent x --exclude catalyst x"
    )));
    let score = "annex/fchem-cli/examples/inputs/score";
    let tack = "annex/fchem-durability/examples/inputs";
    [
        format!("formulate recipe {RECIPE}"),
        format!("formulate weighed {RECIPE} {WEIGHED}"),
        "formulate limits annex/fchem-cli/examples/inputs/foam-limits.toml".to_owned(),
        format!("compare index {RECIPE} {OTHER}"),
        format!("compare gel {RECIPE} {OTHER} {groups}"),
        format!("compare sol {RECIPE} {OTHER} {groups} --conversion 0.95,0.99 --same-conversion"),
        "compare latent crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml data/journeys/j-a-01-touch/recipes/known-answer.toml --core-heat mpcm=215,245 --capsule-heat pcm=190,210".to_owned(),
        format!("migrate ledger --input {LEDGER}"),
        format!("migrate film --ledger {LEDGER} --transport annex/fchem-durability/examples/inputs/hydrolysis-film.transport"),
        format!("durability screen data/journeys/j-b-02-coating-refusal/tasks/TASK-J-B-02-01.req --plan {PLAN}"),
        format!("score {score}/forecasts/synthetic__bulk-density__model.json {score}/observations.toml {score}/SEAL.toml"),
        "explain SAVED.json".to_owned(),
        "replay SAVED.json".to_owned(),
        "decide touch joint CARRIED.toml --screen SCREEN.json".to_owned(),
        format!("durability crossing {tack}/tack-crossing.exposure"),
        format!("tack trace {tack}/withdrawal.tack"),
        format!("tack panel {tack}/tack-panel/panel.exposure {tack}/tack-panel/a-wet.tack {tack}/tack-panel/a-dry.tack {tack}/tack-panel/b-wet.tack"),
    ]
    .iter()
    .map(|line| words(line))
    .chain([network, thermal, recharge])
    .chain([&["meso", "foam"], &["meso", "foam-coupled-recharge"], &["migrate", "recipe"], &["migrate", "recipe-history"], &["network", "gel-range"]].map(|path| example(path)))
    .collect()
}

/// The documented example of a verb.
fn example(path: &[&str]) -> Vec<String> {
    let verb = VERBS.iter().find(|verb| verb.path == path).unwrap();
    let line = verb.path.iter().chain(verb.example);
    line.map(|word| (*word).to_owned()).collect()
}

/// The example lots, but the new one is dodecanol and takes its melting point from a screen.
fn carried() -> String {
    let (head, rest) = LOTS.split_once("[evidence.new-melting]").unwrap();
    let (_, rest) = rest.split_once("[evidence.new-fusion]").unwrap();
    let head = head.replace(
        "role = \"rival\"",
        "role = \"rival\"\nstructure = \"alcohol:12\"",
    );
    format!(
        "{head}[evidence.new-fusion]{rest}\n[transfer.crystal-to-lot]\nfrom = \"screen\"\nlot = \"new\"\nproperty = \"melting\"\nendpoint = \"midpoint\"\nshift = \"-0.7\"\nunit = \"K\"\nstatus = \"assumed\"\nsource = \"a guess\"\nerror = [{{ half_width = \"0.5\", unit = \"K\", means = \"range\", source = \"a guess\" }}]\n"
    )
}

/// The files that `commands` names and that no folder holds.
fn made(name: &str) -> Option<String> {
    let answer = |line: &str| crate::answer_within(&words(line)).unwrap();
    match name {
        "SAVED.json" => Some(answer("formula parse C3H8")),
        "SCREEN.json" => Some(answer(
            "screen melting alcohol:12 --reference alcohol:10=290 --reference alcohol:14=310",
        )),
        "CARRIED.toml" => Some(carried()),
        _ => None,
    }
}

/// `line` with every file copied to a new folder, together with the files beside it.
fn copied(line: &[String], scratch: &Path) -> Vec<String> {
    let mut line = line.to_vec();
    for (i, word) in line.iter_mut().enumerate() {
        let folder = scratch.join(i.to_string());
        if let Some(text) = made(word) {
            std::fs::create_dir(&folder).unwrap();
            std::fs::write(folder.join(&*word), text).unwrap();
        } else if repository().join(&*word).is_file() {
            copy(repository().join(&*word).parent().unwrap(), &folder, false);
        } else {
            continue;
        }
        let name = Path::new(&*word).file_name().unwrap();
        *word = folder.join(name).to_str().unwrap().to_owned();
    }
    line
}

fn copy(from: &Path, to: &Path, deep: bool) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let to = to.join(entry.file_name());
        if entry.file_type().unwrap().is_file() {
            // `fs::copy` would keep the permissions, and an export can be read-only.
            std::fs::write(to, std::fs::read(entry.path()).unwrap()).unwrap();
        } else if deep {
            copy(&entry.path(), &to, true);
        }
    }
}

/// The digests of what `line` reads, and what it answers. `meddle` runs between the two.
fn answer(line: &[String], meddle: impl FnOnce(&mut Sources)) -> ([String; 2], Outcome) {
    let (verb, args) = crate::find(line).ok().expect("a verb of the table");
    let mut sources = Sources::read(verb, args, &mut std::io::empty()).unwrap();
    let inputs = crate::digest(verb.path, args, &sources.parts(args), &[], None);
    let canonical = sources.with_corpus(&inputs, &verb.stamp);
    meddle(&mut sources);
    let outcome = (verb.run)(args, &sources);
    ([inputs, canonical], timeless(sources.as_given(outcome)))
}

/// Two records say when they were written, and how long that took.
fn timeless(outcome: Outcome) -> Outcome {
    fn blank(value: &mut Value) {
        match value {
            Value::Object(fields) => {
                fields.retain(|(key, _)| !matches!(key.as_str(), "ts" | "elapsed_ms"));
                fields.iter_mut().for_each(|(_, value)| blank(value));
            }
            Value::Array(items) => items.iter_mut().for_each(blank),
            _ => {}
        }
    }
    outcome.map(|payload| {
        let mut value = Value::parse(&payload).unwrap();
        blank(&mut value);
        format!("{value:?}")
    })
}

#[test]
fn a_file_that_changes_after_it_was_read_changes_nothing() {
    let mut covered = BTreeSet::new();
    for line in commands() {
        let scratch = Copy(new_folder().unwrap());
        let line = copied(&line, &scratch.0);
        let before = OPENED.get();
        let honest = answer(&line, |_| {});
        let opened = OPENED.get() - before;
        // The coating example ends in a refusal, with a plan that only the two files can give.
        let answered = match &honest.1 {
            Ok(_) => true,
            Err(refused) => refused.payload.is_some(),
        };
        assert!(answered, "{line:?}: {:?}", honest.1);

        let Ok((verb, args)) = crate::find(&line) else {
            unreachable!()
        };
        let files: Vec<&String> = file_positions(verb, args)
            .iter()
            .map(|&at| &args[at])
            .collect();
        assert!(!files.is_empty(), "{line:?}");
        // `score` also opens the two other sealed files that lie beside the forecast.
        let beside = if verb.path == ["score"] { 2 } else { 0 };
        assert_eq!(opened, files.len() + beside, "{line:?}");
        let other = "not what was read\n";
        let kept: Vec<Vec<u8>> = files.iter().map(|f| std::fs::read(f).unwrap()).collect();
        let restore = || {
            files
                .iter()
                .zip(&kept)
                .for_each(|(f, old)| std::fs::write(f, old).unwrap())
        };

        let changed = answer(&line, |_| {
            files.iter().for_each(|f| std::fs::write(f, other).unwrap())
        });
        assert_eq!(changed, honest, "{line:?}");
        restore();
        let gone = answer(&line, |_| {
            files.iter().for_each(|f| std::fs::remove_file(f).unwrap())
        });
        assert_eq!(gone, honest, "{line:?}");
        restore();
        // The control: each file decides the answer, when it changes before it is read.
        for file in &files {
            std::fs::write(file, other).unwrap();
            let changed = answer(&line, |_| {});
            assert_ne!(changed.0, honest.0, "{file}");
            assert_ne!(changed.1, honest.1, "{file}");
            restore();
        }
        covered.insert(verb.path);
    }
    let reading: BTreeSet<_> = VERBS
        .iter()
        .filter(|v| !v.files.is_empty())
        .map(|v| v.path)
        .collect();
    assert_eq!(covered, reading);
}

/// The library would look for `-` in standard input itself, and that is used up by then.
#[test]
fn a_file_and_the_same_text_on_standard_input_give_the_same_answer() {
    let ask = |line: &[String], mut stdin: &[u8]| {
        let (verb, args) = crate::find(line).ok().expect("a verb of the table");
        let sources = Sources::read(verb, args, &mut stdin).unwrap();
        let outcome = timeless(sources.as_given((verb.run)(args, &sources)));
        format!("{outcome:?}")
    };
    let mut covered = BTreeSet::new();
    for line in commands() {
        let scratch = Copy(new_folder().unwrap());
        let line = copied(&line, &scratch.0);
        let (verb, args) = crate::find(&line).ok().expect("a verb of the table");
        if !verb.stdin {
            continue;
        }
        let honest = ask(&line, b"");
        for at in file_positions(verb, args) {
            let file = &args[at];
            let mut piped = line.clone();
            piped[line.len() - args.len() + at] = "-".to_owned();
            // Some answers name their files, and this one is then called `-`.
            let named = honest.replace(file, "-");
            assert_eq!(
                ask(&piped, &std::fs::read(file).unwrap()),
                named,
                "{piped:?}"
            );
            assert_ne!(ask(&piped, b"not what was read\n"), named, "{piped:?}");
        }
        covered.insert(verb.path);
    }
    let reading: BTreeSet<_> = VERBS.iter().filter(|v| v.stdin).map(|v| v.path).collect();
    assert_eq!(covered, reading);
}

#[test]
fn a_command_that_opens_files_gets_private_copies_of_all_of_them() {
    let foams = [
        format!("meso foam-thermal --foam --recipe {RECIPE}"),
        format!("meso foam-recharge --foam --recipe {RECIPE}"),
        format!("meso foam-recharge --weighed-article {RECIPE} {WEIGHED}"),
        format!("meso foam-coupled-recharge --weighed-article {RECIPE} {WEIGHED}"),
    ];
    for line in foams.iter().map(|line| words(line)).chain(commands()) {
        let scratch = Copy(new_folder().unwrap());
        let line = copied(&line, &scratch.0);
        let (verb, args) = crate::find(&line).ok().expect("a verb of the table");
        let sources = Sources::read(verb, args, &mut std::io::empty()).unwrap();
        let private = sources.private(args).unwrap();
        let folder = sources.folder().unwrap().to_owned();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let mode = std::fs::metadata(&folder).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o700);
        }
        for (at, (given, private)) in args.iter().zip(&private).enumerate() {
            if file_positions(verb, args).contains(&at) {
                assert!(Path::new(private).starts_with(&folder), "{private}");
                assert_eq!(
                    std::fs::read(private).unwrap(),
                    std::fs::read(given).unwrap()
                );
            } else {
                assert_eq!(given, private);
            }
        }
        drop(sources);
        assert!(!folder.exists());
    }
}

#[test]
fn one_path_in_two_places_is_read_once() {
    let verb = VERBS
        .iter()
        .find(|v| v.path == ["compare", "index"])
        .unwrap();
    let path = repository().join(RECIPE).to_str().unwrap().to_owned();
    let args = [path.clone(), path];
    let before = OPENED.get();
    let sources = Sources::read(verb, &args, &mut std::io::empty()).unwrap();
    assert_eq!(OPENED.get() - before, 1);
    assert_eq!(sources.files.len(), 1);
    let [(0, first), (1, second)] = sources.parts(&args)[..] else {
        panic!("two places")
    };
    assert!(std::ptr::eq(first, second));
}

#[test]
fn the_size_limit_is_exact() {
    let scratch = Copy(new_folder().unwrap());
    let path = scratch.0.join("saved.json");
    let line = ["explain".to_owned(), path.to_str().unwrap().to_owned()];
    let Ok((verb, args)) = crate::find(&line) else {
        panic!("explain")
    };
    let file = std::fs::File::create(&path).unwrap();
    file.set_len(MAX_INPUT_BYTES).unwrap();
    assert!(Sources::read(verb, args, &mut std::io::empty()).is_ok());
    file.set_len(MAX_INPUT_BYTES + 1).unwrap();
    let refused = Sources::read(verb, args, &mut std::io::empty())
        .err()
        .unwrap();
    assert!(
        refused.what.contains("larger than 16 MiB"),
        "{}",
        refused.what
    );
    assert_eq!(
        (refused.code.as_str(), refused.exit),
        ("FCHEM-WK-BUDGET", 3)
    );
}

fn new_root() -> Copy {
    let root = Copy(new_folder().unwrap());
    for part in [
        "data/chemdb",
        "data/chemreg",
        "data/inferred",
        "data/journeys",
    ] {
        copy(&repository().join(part), &root.0.join(part), true);
    }
    let claims = "fchem-claims.json";
    std::fs::write(
        root.0.join(claims),
        std::fs::read(repository().join(claims)).unwrap(),
    )
    .unwrap();
    root
}

fn at_root(line: &str, root: &Copy) -> Vec<String> {
    let mut line = words(line);
    line.extend(["--root".to_owned(), root.0.to_str().unwrap().to_owned()]);
    line
}

/// The answer without the times that a journey records.
fn steady(outcome: &Outcome, verb: &str) -> String {
    let payload = outcome.as_ref().unwrap();
    if verb != "journey" {
        return payload.clone();
    }
    // `timeless` has printed the value, so this looks at the printed fields up to the receipt.
    payload.split_once("(\"receipt\"").unwrap().0.to_owned()
}

#[test]
fn a_root_that_goes_away_after_it_was_read_changes_nothing() {
    let lines = [
        "pack verify".to_owned(),
        format!("pack inspect {PACK}"),
        format!("pack rights {PACK}"),
        "catalog query --property bulk_density".to_owned(),
        "journey run J-A-01 --profile known-answer".to_owned(),
        "journey run J-B-01".to_owned(),
    ];
    let mut covered = BTreeSet::new();
    for text in lines {
        let root = new_root();
        let line = at_root(&text, &root);
        let honest = answer(&line, |_| {});
        let gone = answer(&line, |_| std::fs::remove_dir_all(&root.0).unwrap());
        assert_eq!(gone.0, honest.0, "{text}");
        assert_eq!(
            steady(&gone.1, &line[0]),
            steady(&honest.1, &line[0]),
            "{text}"
        );
        // What a verb says names the root that it was given, and never the copy.
        let copies = std::env::temp_dir().join(format!("fchem-{}-", std::process::id()));
        let shown = honest.1.unwrap().replace(root.0.to_str().unwrap(), "");
        assert!(!shown.contains(copies.to_str().unwrap()), "{shown}");
        covered.insert(line[..2].join(" "));
    }
    let reading: BTreeSet<_> = VERBS
        .iter()
        .filter(|v| !v.stamp.reads.is_empty())
        .map(|v| v.path.join(" "))
        .collect();
    assert_eq!(covered, reading);
}

#[test]
fn what_a_root_does_not_let_us_read_is_never_taken_for_absent() {
    let root = new_root();
    let ask = |text: &str| {
        let line = at_root(text, &root);
        let Ok((verb, args)) = crate::find(&line) else {
            panic!("{text}")
        };
        let sources = Sources::read(verb, args, &mut std::io::empty())?;
        sources.as_given((verb.run)(args, &sources))
    };
    let rights = format!("pack rights {PACK}");
    let honest = ask(&rights).unwrap();

    // A folder that is named itself may be a link. It is read through.
    let chemdb = root.0.join("data/chemdb");
    let elsewhere = root.0.join("elsewhere");
    std::fs::rename(&chemdb, &elsewhere).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&elsewhere, &chemdb).unwrap();
    assert_eq!(ask(&rights).unwrap(), honest);

    // A freeze latch that leads nowhere looked like no freeze to the reader of the rights.
    let latch = root.0.join("data/chemreg/rights/freeze-latch.toml");
    let kept = std::fs::read(&latch).unwrap();
    std::fs::remove_file(&latch).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("nowhere", &latch).unwrap();
    let refused = ask(&rights).unwrap_err();
    assert!(
        refused
            .what
            .contains("freeze-latch.toml: it is a symbolic link"),
        "{}",
        refused.what
    );
    std::fs::remove_file(&latch).unwrap();
    let large = std::fs::File::create(&latch).unwrap();
    large.set_len(MAX_INPUT_BYTES + 1).unwrap();
    let refused = ask(&rights).unwrap_err();
    assert_eq!(
        (refused.code.as_str(), refused.exit),
        ("FCHEM-WK-BUDGET", 3)
    );
    assert!(
        refused.what.contains("freeze-latch.toml"),
        "{}",
        refused.what
    );
    std::fs::write(&latch, kept).unwrap();
    assert_eq!(ask(&rights).unwrap(), honest);

    let deep = root
        .0
        .join("data/inferred")
        .join(["x"; MAX_DEPTH + 1].join("/"));
    std::fs::create_dir_all(deep).unwrap();
    assert!(ask(&rights).unwrap_err().what.contains("too deep"));
}

#[test]
fn a_root_that_is_not_there_is_named_as_given() {
    let line = words("pack verify --root /no/such/root");
    let (_, outcome) = answer(&line, |_| {});
    let refused = outcome.unwrap_err();
    assert_eq!(refused.what, "/no/such/root has no data/chemdb");

    // `--date` takes the next word, so the root is not where it seems to be.
    let line = words(&format!("pack rights {PACK} --date --root /no/such/root"));
    let refused = answer(&line, |_| {}).1.unwrap_err();
    assert!(refused.what.contains("--root"), "{}", refused.what);
}

/// Otherwise the wall limit could pass between the two, and the file would hold an answer that the program refused.
#[test]
fn a_receipt_is_saved_only_after_the_answer_was_claimed() {
    let scratch = Copy(new_folder().unwrap());
    let path = scratch.0.join("answer.json");
    let mut line = words("formula parse C3H8 --out-receipt");
    line.push(path.to_str().unwrap().to_owned());
    let claims = Cell::new(0);
    crate::run_with(&line, &mut std::io::empty(), false, &|| {
        assert!(!path.exists(), "saved before it was claimed");
        claims.set(claims.get() + 1);
    });
    assert_eq!(claims.get(), 1);
    assert!(std::fs::read_to_string(&path).unwrap().contains("C3H8"));
}

#[test]
fn a_refusal_shows_the_path_that_the_caller_gave() {
    let scratch = Copy(new_folder().unwrap());
    let given = scratch
        .0
        .join("an \"odd\" name.toml")
        .to_str()
        .unwrap()
        .to_owned();
    std::fs::write(&given, "x").unwrap();
    let args = ["formulate".to_owned(), "recipe".to_owned(), given.clone()];
    let Ok((verb, args)) = crate::find(&args) else {
        panic!("formulate recipe")
    };
    let sources = Sources::read(verb, args, &mut std::io::empty()).unwrap();
    let copy = sources.private(args).unwrap().remove(0);
    assert_ne!(copy, given);
    let mut refused = Refused::usage(format!("cannot open {copy}"), format!("Repair {copy}."));
    refused.payload = Some(format!("{{\"path\":{}}}", json::string(&copy)));
    let refused = sources.as_given(Err(refused)).unwrap_err();
    assert_eq!(refused.what, format!("cannot open {given}"));
    assert_eq!(refused.fix, format!("Repair {given}."));
    let payload = Value::parse(&refused.payload.unwrap()).unwrap();
    assert_eq!(
        payload.get("path").and_then(Value::as_str),
        Some(given.as_str())
    );
}

#[test]
fn a_journey_that_used_another_contract_or_date_is_refused() {
    let root = new_root();
    let line = at_root("journey run J-B-01", &root);
    let with = |edit: &dyn Fn(usize, &str) -> String| {
        answer(&line, |sources| {
            let lines = sources.surroundings.lines().enumerate();
            sources.surroundings = lines.map(|(i, line)| edit(i, line) + "\n").collect();
        })
        .1
    };
    assert!(with(&|_, line| line.to_owned()).is_ok());
    // Another last digit in the digest of each contract, as if the runner had read other files.
    let refused = with(&|i, line| {
        let (start, last) = line.split_at(line.len() - 1);
        let last = if i < 2 {
            last
        } else if last == "0" {
            "1"
        } else {
            "0"
        };
        format!("{start}{last}")
    });
    assert!(refused.unwrap_err().what.contains("CONTRACT.md"));
    let refused = with(&|i, line| {
        if i == 0 {
            "2000-01-01".to_owned()
        } else {
            line.to_owned()
        }
    });
    assert!(refused.unwrap_err().what.contains("the date"));
}
