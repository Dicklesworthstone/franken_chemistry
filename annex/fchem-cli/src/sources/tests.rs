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
    // copied() gives each position its own file. Challenge both captures independently.
    let mut mwd = example(&["polymer", "mwd"]);
    mwd.extend(["--against".to_owned(), mwd[2].clone()]);
    let retention = example(&["durability", "retention"]);
    let mut ramp = retention.clone();
    ramp.extend(words("--through-k 301"));
    let mut joint = example(&["tack", "panel"]);
    joint.push("--shared-force-gain".to_owned());
    [
        format!("formulate recipe {RECIPE}"),
        format!("formulate weighed {RECIPE} {WEIGHED}"),
        "formulate limits annex/fchem-cli/examples/inputs/foam-limits.toml".to_owned(),
        format!("compare index {RECIPE} {OTHER}"),
        format!("compare gel {RECIPE} {OTHER} {groups}"),
        format!("compare sol {RECIPE} {OTHER} {groups} --conversion 0.95,0.99 --same-conversion"),
        "compare latent crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml data/journeys/j-a-01-touch/recipes/known-answer.toml --core-heat mpcm=215,245 --capsule-heat pcm=190,210".to_owned(),
        "meso touch --thickness-mm 20 --conductivity 0.04 --density 100 --heat-capacity 1.5 --start 25.85 --skin 27.85 --resistance 0.03 --source synthetic --instantaneous-scan docs/examples/pcm-retention.toml --cycle 50 --scan-gain 1 --scan-mass-mg 8 --seconds 60".to_owned(),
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
    .chain([network, thermal, recharge, mwd, joint, retention, ramp, example(&["formulate", "limits"]), example(&["polymer", "uptake"]), example(&["screen", "fusion"]), example(&["screen", "liquidus"])])
    .chain([&["meso", "foam"], &["meso", "foam-coupled-recharge"], &["migrate", "recipe"], &["migrate", "recipe-history"], &["network", "formed"], &["network", "gel-range"], &["polymer", "solution"]].map(|path| example(path)))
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
        format!(
            "meso foam-thermal --foam --bound-pu --recipe {RECIPE} --residual-water-g 0 0 illustrative x"
        ),
        format!(
            "meso foam-recharge --foam --bound-pu --recipe {RECIPE} --residual-water-g 0 0 illustrative x"
        ),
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
fn a_literal_root_in_an_option_value_cannot_choose_the_corpus() {
    let root = new_root();
    for command in [
        "catalog query --property --root",
        "catalog query --pack --root",
        "journey run J0-touch --profile --root",
    ] {
        let line = at_root(command, &root);
        let (verb, args) = crate::find(&line).ok().expect("corpus command");
        let sources = Sources::read(verb, args, &mut std::io::empty()).unwrap();
        assert_eq!(sources.root, root.0, "{command}");
        assert!(
            sources
                .private_root(&root.0)
                .unwrap()
                .join("data/chemdb")
                .is_dir()
        );
    }
    // Exercise the catalog lookup, including its own reading of the flags.
    let line = at_root("catalog query --property --root", &root);
    let why = answer(&line, |_| {}).1.unwrap_err().what;
    assert!(
        why.contains("no property name") && why.contains("--root"),
        "{why}"
    );
    assert_eq!(
        corpus_root(&words("--property --root --pack a")),
        Path::new(".")
    );
    assert_eq!(corpus_root(&words("--root --root")), Path::new("--root"));
}

#[test]
fn a_root_that_is_not_there_is_named_as_given() {
    let line = words("pack verify --root /no/such/root");
    let (_, outcome) = answer(&line, |_| {});
    let refused = outcome.unwrap_err();
    assert_eq!(refused.what, "/no/such/root has no data/chemdb");

    // An option in place of a date is neither a date nor a corpus selector.
    let line = words(&format!("pack rights {PACK} --date --root /no/such/root"));
    let refused = answer(&line, |_| {}).1.unwrap_err();
    assert_eq!(refused.what, "--date needs a date before --root");

    let line = words(&format!("pack rights {PACK} --date"));
    let refused = answer(&line, |_| {}).1.unwrap_err();
    assert_eq!(refused.what, "--date needs a value");
}

/// Otherwise the wall limit could pass between the two, and the file would hold an answer that the program refused.
#[test]
fn a_receipt_is_saved_only_after_the_answer_was_claimed() {
    let scratch = Copy(new_folder().unwrap());
    let path = scratch.0.join("answer.json");
    let mut line = words("formula parse C3H8 --out-receipt");
    line.push(path.to_str().unwrap().to_owned());
    let claims = Cell::new(0);
    let started = std::time::Instant::now();
    crate::run_since(&line, &mut std::io::empty(), false, started, &|| {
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

#[test]
fn root_corpus_capture_enforces_aggregate_file_budget_without_swallowing_baselines() {
    let mut overflow = CaptureBudget::new(u64::MAX, usize::MAX);
    overflow.bytes = u64::MAX;
    let Err(bytes_overflow) = overflow.charge_bytes(1) else {
        panic!("expected byte-budget overflow refusal");
    };
    assert_eq!(
        (bytes_overflow.code.as_str(), bytes_overflow.exit),
        ("FCHEM-WK-BUDGET", 3)
    );
    overflow.entries = usize::MAX;
    let Err(entries_overflow) = overflow.charge_entry() else {
        panic!("expected entry-budget overflow refusal");
    };
    assert_eq!(
        (entries_overflow.code.as_str(), entries_overflow.exit),
        ("FCHEM-WK-BUDGET", 3)
    );

    let root = Copy(new_folder().unwrap());
    let chemdb = root.0.join("data/chemdb");
    std::fs::create_dir_all(&chemdb).unwrap();
    std::fs::write(chemdb.join("a.tsv"), b"12345678").unwrap();
    std::fs::write(chemdb.join("b.tsv"), b"abcdefgh").unwrap();

    let pack_line = at_root("pack verify", &root);
    let Ok((pack_verb, pack_args)) = crate::find(&pack_line) else {
        panic!("pack verify")
    };
    assert!(
        Sources::read_with_limits(
            pack_verb,
            pack_args,
            &mut std::io::empty(),
            16,
            MAX_ROOT_ENTRIES,
        )
        .is_ok()
    );
    let Err(over_pack) = Sources::read_with_limits(
        pack_verb,
        pack_args,
        &mut std::io::empty(),
        15,
        MAX_ROOT_ENTRIES,
    ) else {
        panic!("expected aggregate byte budget refusal for pack verify");
    };
    assert_eq!(
        (over_pack.code.as_str(), over_pack.exit),
        ("FCHEM-WK-BUDGET", 3)
    );
    assert!(over_pack.what.contains("48 MiB"), "{}", over_pack.what);

    // Budget refusals inside `ledger/journeys` must not be swallowed into `Kind::Unreadable`,
    // while non-budget unreadable baseline shapes stay isolated to their own journey.
    let jb01 = root.0.join("ledger/journeys/J-B-01");
    std::fs::create_dir_all(&jb01).unwrap();
    std::fs::write(jb01.join("baseline.json"), b"01234567").unwrap();
    let bad_dir = root.0.join("ledger/journeys/J-A-01/baseline.json");
    std::fs::create_dir_all(&bad_dir).unwrap();

    let journey_line = at_root("journey run J-B-02", &root);
    let Ok((journey_verb, journey_args)) = crate::find(&journey_line) else {
        panic!("journey run")
    };
    let ok_journey = Sources::read_with_limits(
        journey_verb,
        journey_args,
        &mut std::io::empty(),
        24,
        MAX_ROOT_ENTRIES,
    )
    .unwrap();
    let isolated = ok_journey
        .unreadable(Path::new("ledger/journeys/J-A-01/baseline.json"))
        .unwrap();
    assert_eq!(isolated.exit, 1);

    let Err(over_journey) = Sources::read_with_limits(
        journey_verb,
        journey_args,
        &mut std::io::empty(),
        23,
        MAX_ROOT_ENTRIES,
    ) else {
        panic!("expected aggregate byte budget refusal for journey run");
    };
    assert_eq!(
        (over_journey.code.as_str(), over_journey.exit),
        ("FCHEM-WK-BUDGET", 3)
    );
}

#[test]
fn root_corpus_capture_bounds_zero_byte_files_empty_dirs_and_ignored_entries() {
    // 3 declared PACK roots (data/chemdb, data/chemreg, data/inferred) + 2 zero-byte files + 2 empty dirs = 7 entries, 0 bytes.
    let root = Copy(new_folder().unwrap());
    let chemdb = root.0.join("data/chemdb");
    std::fs::create_dir_all(chemdb.join("empty-a")).unwrap();
    std::fs::create_dir_all(chemdb.join("empty-b")).unwrap();
    std::fs::write(chemdb.join("zero-a.tsv"), b"").unwrap();
    std::fs::write(chemdb.join("zero-b.tsv"), b"").unwrap();

    let pack_line = at_root("pack verify", &root);
    let Ok((pack_verb, pack_args)) = crate::find(&pack_line) else {
        panic!("pack verify")
    };
    assert!(Sources::read_with_limits(pack_verb, pack_args, &mut std::io::empty(), 0, 7).is_ok());
    let Err(over_entries) =
        Sources::read_with_limits(pack_verb, pack_args, &mut std::io::empty(), 0, 6)
    else {
        panic!("expected entry budget refusal for zero-byte files and empty dirs");
    };
    assert_eq!(
        (over_entries.code.as_str(), over_entries.exit),
        ("FCHEM-WK-BUDGET", 3)
    );
    assert!(
        over_entries.what.contains(&MAX_ROOT_ENTRIES.to_string()),
        "{}",
        over_entries.what
    );

    // Ignored non-baseline entries under `ledger/journeys/<id>` are still counted before allocation,
    // and hitting the entry cap there refuses exit 3 instead of being swallowed as `Kind::Unreadable`.
    // 6 declared JOURNEY roots + 4 chemdb children + J-B-01 + baseline.json + 2 ignored files = 14 entries.
    let jb01 = root.0.join("ledger/journeys/J-B-01");
    std::fs::create_dir_all(&jb01).unwrap();
    std::fs::write(jb01.join("baseline.json"), b"").unwrap();
    std::fs::write(jb01.join("ignored-a.json"), b"").unwrap();
    std::fs::write(jb01.join("ignored-b.json"), b"").unwrap();

    let journey_line = at_root("journey run J-B-02", &root);
    let Ok((journey_verb, journey_args)) = crate::find(&journey_line) else {
        panic!("journey run")
    };
    assert!(
        Sources::read_with_limits(journey_verb, journey_args, &mut std::io::empty(), 0, 14).is_ok()
    );
    let Err(over_journey_entries) =
        Sources::read_with_limits(journey_verb, journey_args, &mut std::io::empty(), 0, 13)
    else {
        panic!("expected entry budget refusal inside ledger/journeys");
    };
    assert_eq!(
        (
            over_journey_entries.code.as_str(),
            over_journey_entries.exit
        ),
        ("FCHEM-WK-BUDGET", 3)
    );
}

// A complete, inventory-independent transport declaration. Selections are
// matched to the actual inventory only after a valid recipe can be read.
fn film_controls() -> Vec<String> {
    words(
        "--thickness-m 1 --cells 8 --temperature-k 300 --state dry --geometry-source src \
         --fixed-domain 1 1 1 0 fixed --time-s 1 --time-control 0.01 0.1 1e-10 1e-5 1e-12 1e-12 100000",
    )
}

#[test]
fn file_positions_captures_dashed_wrapped_paths_without_stealing_literal_sources() {
    let find_verb = |path: &[&str]| VERBS.iter().find(|verb| verb.path == path).unwrap();
    let list = |items: &[&str]| {
        items
            .iter()
            .map(|&word| word.to_owned())
            .collect::<Vec<_>>()
    };

    // All ten wrapped verbs that call File::open directly capture `--`-prefixed file arguments.
    let net_args = list(&[
        "--conversion",
        "0.95",
        "1",
        "illustrative",
        "--recipe",
        "--functionality",
        "polyol",
        "2",
        "x",
        "--bound-pu",
        "--recipe",
        "--illustrative",
        "--residual-water-g",
        "0",
        "0",
        "illustrative",
        "--recipe",
        "--exclude",
        "solvent",
        "--recipe",
        "--exclude",
        "catalyst",
        "x",
    ]);
    assert_eq!(file_positions(find_verb(&["network"]), &net_args), vec![11]);
    assert_eq!(
        file_positions(find_verb(&["migrate", "recipe"]), &net_args),
        vec![11]
    );
    // `--conversion` is not a foam or foam-thermal option, so it must not open a file there.
    assert_eq!(
        file_positions(find_verb(&["meso", "foam"]), &net_args),
        Vec::<usize>::new()
    );
    assert_eq!(
        file_positions(find_verb(&["meso", "foam-thermal"]), &net_args),
        Vec::<usize>::new()
    );

    let foam_args = list(&[
        "--retained-co2-fraction",
        "0",
        "0",
        "illustrative",
        "--recipe",
        "--bound-pu",
        "--recipe",
        "--illustrative",
        "--residual-water-g",
        "0",
        "0",
        "illustrative",
        "--recipe",
        "--exclude",
        "mpcm",
        "--recipe",
    ]);
    assert_eq!(
        file_positions(find_verb(&["meso", "foam"]), &foam_args),
        vec![7]
    );
    let mut thermal_args = list(&["--specimen", "--recipe", "--foam"]);
    thermal_args.extend(foam_args);
    assert_eq!(
        file_positions(find_verb(&["meso", "foam-thermal"]), &thermal_args),
        vec![10]
    );

    let mut history_args = list(&[
        "--bound-pu",
        "--recipe",
        "--illustrative",
        "--residual-water-g",
        "0",
        "0",
        "illustrative",
        "--film",
        "--exclude",
        "solvent",
        "--film",
        "--film",
        "--area-m2",
        "5.5",
    ]);
    let history = find_verb(&["migrate", "recipe-history"]);
    assert!(file_positions(history, &history_args).is_empty());
    history_args.extend(film_controls());
    assert_eq!(file_positions(history, &history_args), vec![2]);
    // Expand only the numeric film fields. These two different bin IDs
    // would collide if an exponent-looking identifier were rewritten.
    let mut with_film = history_args.clone();
    with_film.extend(list(&[
        "--select",
        "5e2",
        "least",
        "1e-6",
        "--history",
        "--select",
        "500",
        "most",
        "1e-5",
        "source",
        "--history",
        "--advance",
        "1e-2",
    ]));
    assert_eq!(file_positions(history, &with_film), vec![2]);
    with_film.push("--bad-action".to_owned());
    assert!(file_positions(history, &with_film).is_empty());
    assert!(
        file_positions(
            history,
            &list(&[
                "--bound-pu",
                "--recipe",
                "-",
                "--residual-water-g",
                "0",
                "0",
                "illustrative",
                "x",
                "--film",
                "--time-s",
                "1",
                "--time-s",
                "1",
            ])
        )
        .is_empty()
    );
    // Without a nonempty `--film ...` tail, `migrate recipe-history` cannot open a `--`-prefixed recipe.
    assert_eq!(
        file_positions(find_verb(&["migrate", "recipe-history"]), &net_args),
        Vec::<usize>::new()
    );

    for path in [
        &["meso", "foam-recharge"][..],
        &["meso", "foam-coupled-recharge"][..],
    ] {
        let verb = find_verb(path);
        // Literal `--bound-pu --recipe` + `--residual-water-g` inside preceding option values
        // must not hijack or skip the real `--weighed-article` files.
        let weighed = if path == ["meso", "foam-recharge"] {
            list(&[
                "--population-binding",
                "mpcm",
                "id",
                "2",
                "--bound-pu",
                "--recipe",
                "--growth-instantaneous",
                "--residual-water-g",
                "x",
                "--weighed-article",
                "--rec.toml",
                "--weigh.toml",
                "--check-command",
            ])
        } else {
            list(&[
                "--population-binding",
                "mpcm",
                "id",
                "2",
                "--bound-pu",
                "--recipe",
                "--thermal-assumption",
                "--residual-water-g",
                "--weighed-article",
                "--rec.toml",
                "--weigh.toml",
                "--check-command",
            ])
        };
        let wa = weighed
            .iter()
            .position(|word| word == "--weighed-article")
            .unwrap();
        assert_eq!(
            file_positions(verb, &weighed),
            vec![wa + 1, wa + 2],
            "{path:?}"
        );

        // A weighing file literally named `--check-command` at the tail is still captured.
        let check_named = list(&["--weighed-article", "--rec.toml", "--check-command"]);
        assert_eq!(file_positions(verb, &check_named), vec![1, 2], "{path:?}");

        // Option-boundary grammar disambiguates `--weighed-article` deterministically:
        // when the first `--weighed-article` stands at an option boundary it opens `[1, 2]`;
        // when consumed as a preceding option value the second `--weighed-article` opens `[7, 8]`.
        assert_eq!(
            file_positions(
                verb,
                &list(&[
                    "--weighed-article",
                    "--weighed-article",
                    "record.toml",
                    "--check-co2",
                ])
            ),
            vec![1, 2],
            "{path:?}"
        );
        assert_eq!(
            file_positions(
                verb,
                &list(&[
                    "--weighed-article",
                    "--weighed-article",
                    "record.toml",
                    "--check-command",
                    "--check-co2",
                ])
            ),
            vec![1, 2],
            "{path:?}"
        );
        assert_eq!(
            file_positions(
                verb,
                &list(&[
                    "--weighed-article",
                    "./--weighed-article",
                    "record.toml",
                    "--check-co2",
                ])
            ),
            vec![1, 2],
            "{path:?}"
        );
        assert_eq!(
            file_positions(
                verb,
                &list(&[
                    "--population-binding",
                    "mpcm",
                    "id",
                    "2",
                    "x",
                    "--weighed-article",
                    "--weighed-article",
                    "record.toml",
                    "--check-co2",
                ])
            ),
            vec![7, 8],
            "{path:?}"
        );
        // An unknown or duplicate check flag after an option-boundary `--weighed-article` opens nothing.
        assert_eq!(
            file_positions(
                verb,
                &list(&[
                    "--weighed-article",
                    "--weighed-article",
                    "record.toml",
                    "./--check-co2",
                ])
            ),
            Vec::<usize>::new(),
            "{path:?}"
        );
        assert_eq!(
            file_positions(
                verb,
                &list(&[
                    "--weighed-article",
                    "--rec.toml",
                    "--weigh.toml",
                    "--check-co2",
                    "--check-co2",
                ])
            ),
            Vec::<usize>::new(),
            "{path:?}"
        );

        // A literal `--recipe` source inside `--foam --core-dsc` must not be mistaken for a recipe file,
        // while an explicit `./--illustrative` recipe path is still captured.
        let decoy_and_explicit = list(&[
            "--foam",
            "--core-dsc",
            "J/g-core",
            "190",
            "210",
            "--recipe",
            "r1",
            "efefefefefefefefefefefefefefefefefefefefefefefefefefefefefefefef",
            "T-QUARANTINE",
            "melting",
            "10",
            "2",
            RECIPE,
            "molecule",
            "CCCCCCCCCCCCCCCCCC",
            "--bound-pu",
            "--recipe",
            "./--illustrative",
            "--residual-water-g",
            "0",
            "0",
            "illustrative",
            "x",
        ]);
        assert_eq!(
            file_positions(verb, &decoy_and_explicit),
            vec![17],
            "{path:?}"
        );

        let weighed_with_recipe_source = list(&[
            "--population-binding",
            "mpcm",
            "id",
            "2",
            "--recipe",
            RECIPE,
            "--weighed-article",
            "./--rec.toml",
            "--weigh.toml",
        ]);
        assert_eq!(
            file_positions(verb, &weighed_with_recipe_source),
            vec![7, 8],
            "{path:?}"
        );

        // A literal `--weighed-article` inside `--exclude` of a `--foam --bound-pu --recipe` tail
        // must not hijack `--batch-g` or `100` as weighed-article files.
        let foam_tail = list(&[
            "--foam",
            "--bound-pu",
            "--recipe",
            "--illustrative",
            "--residual-water-g",
            "0",
            "0",
            "illustrative",
            "x",
            "--exclude",
            "mpcm",
            "--weighed-article",
            "--batch-g",
            "100",
        ]);
        assert_eq!(file_positions(verb, &foam_tail), vec![3], "{path:?}");
    }

    assert_eq!(
        file_positions(
            find_verb(&["network", "gel-range"]),
            &list(&["--input", "--gel-doc"])
        ),
        vec![1]
    );
    assert_eq!(
        file_positions(
            find_verb(&["migrate", "ledger"]),
            &list(&["--input", "--ledger-doc"])
        ),
        vec![1]
    );
    assert_eq!(
        file_positions(
            find_verb(&["migrate", "film"]),
            &list(&["--ledger", "--l", "--transport", "--t"])
        ),
        vec![1, 3]
    );

    // Missing filenames and literal `--source` values on non-direct-open verbs stay uncaptured.
    assert_eq!(
        file_positions(
            find_verb(&["network"]),
            &list(&[
                "--bound-pu",
                "--recipe",
                "--residual-water-g",
                "0",
                "0",
                "illustrative",
                "x",
            ])
        ),
        Vec::<usize>::new()
    );
    assert_eq!(
        file_positions(
            find_verb(&["migrate", "film"]),
            &list(&["--ledger", "--transport", "a.transport"])
        ),
        Vec::<usize>::new()
    );
    assert_eq!(
        file_positions(
            find_verb(&["meso", "touch"]),
            &list(&["--source", "--instantaneous-scan", "--seconds", "60"])
        ),
        Vec::<usize>::new()
    );
    assert_eq!(
        file_positions(
            find_verb(&["formulate", "weighed"]),
            &list(&[
                "recipe.toml",
                "record.toml",
                "--balance-point",
                "1",
                "0",
                "--replay-point",
                "--feed-reading",
                "polyol",
                "70",
            ])
        ),
        vec![0, 1]
    );
}

#[test]
fn stdin_reads_at_most_one_byte_past_the_remaining_capture_budget() {
    let verb = VERBS
        .iter()
        .find(|v| v.path == ["formulate", "weighed"])
        .unwrap();
    let path = |name| repository().join(name).to_str().unwrap().to_owned();
    let recipe = path(RECIPE);
    let record = path(WEIGHED);
    let named = std::fs::metadata(&recipe).unwrap().len();
    let args = [recipe.clone(), "-".to_owned()];
    let capture = |input: &mut dyn Read, free| {
        Sources::read_with_limits(verb, &args, input, named + free, MAX_ROOT_ENTRIES)
    };
    for left in [0_u64, 2] {
        // There is no reason to request any more bytes from a held pipe.
        let mut input = std::io::Cursor::new(b"abcdef");
        let Err(over) = capture(&mut input, left) else {
            panic!("aggregate capture limit ignored");
        };
        assert_eq!(input.position(), left + 1);
        assert_eq!((over.code.as_str(), over.exit), ("FCHEM-WK-BUDGET", 3));
        assert!(over.what.contains("48 MiB"), "{}", over.what);
    }
    assert!(capture(&mut std::io::empty(), 0).is_ok());
    assert!(capture(&mut &b"ok"[..], 2).is_ok());
    let Err(invalid) = capture(&mut &[0xff][..], 1) else {
        panic!("text input must be UTF-8");
    };
    assert!(invalid.what.contains("UTF-8"));

    // A split multibyte character at the probe is not a text error.
    let mut split = std::io::Cursor::new("a€".as_bytes());
    let Err(over) = capture(&mut split, 2) else {
        panic!("split character exceeded the aggregate budget");
    };
    assert_eq!(split.position(), 3);
    assert_eq!(over.code, "FCHEM-WK-BUDGET");

    let two_files = named + std::fs::metadata(&record).unwrap().len();
    let replay = [recipe, record, "--replay-point".to_owned(), "-".to_owned()];
    let mut input = std::io::Cursor::new([0xff, 0, 1, 2]);
    let Err(over) =
        Sources::read_with_limits(verb, &replay, &mut input, two_files + 1, MAX_ROOT_ENTRIES)
    else {
        panic!("binary replay exceeded the aggregate budget");
    };
    assert_eq!(input.position(), 2);
    assert_eq!((over.code.as_str(), over.exit), ("FCHEM-WK-BUDGET", 3));
    assert!(over.what.contains("48 MiB"), "{}", over.what);
    assert!(
        Sources::read_with_limits(
            verb,
            &replay,
            &mut &[0xff][..],
            two_files + 1,
            MAX_ROOT_ENTRIES,
        )
        .is_ok()
    );
}

#[test]
fn malformed_score_arguments_never_open_the_named_files() {
    let verb = VERBS.iter().find(|v| v.path == ["score"]).unwrap();
    let file = repository().join("annex/fchem-cli/examples/inputs/score/observations.toml");
    let path = file.to_str().unwrap();
    let capture = |args: &[&str]| {
        let words: Vec<_> = args.iter().map(|word| (*word).to_owned()).collect();
        Sources::read(verb, &words, &mut std::io::empty())
    };
    let before = OPENED.get();
    for args in [
        &[path, path][..],
        &[path, path, path, "extra"],
        &[path, "--bad", path],
        &[path, path, "-x"],
        &[path, "-"],
        &["-", path, path, "extra"],
        &["-", "--bad", path],
        &[path, "-x", "-"],
    ] {
        let sources = capture(args).unwrap();
        assert!(sources.positions().is_empty(), "{args:?}");
    }
    assert!(capture(&[path, "-", path]).is_err());
    assert_eq!(OPENED.get(), before);

    // This measures capture only. Equal paths in a valid argument list are opened once.
    let valid = capture(&[path, path, path]).unwrap();
    assert_eq!(valid.positions(), &[0, 1, 2]);
    assert_eq!(OPENED.get(), before + 1);
}

#[test]
fn option_boundary_grammar_captures_only_real_file_arguments() {
    let find_verb = |path: &[&str]| VERBS.iter().find(|verb| verb.path == path).unwrap();
    let list = |items: &[&str]| {
        items
            .iter()
            .map(|&word| word.to_owned())
            .collect::<Vec<_>>()
    };

    // 1. Pre-`--bound-pu` literal values that look like `--bound-pu --recipe ... --residual-water-g ... --film`
    //    must not trigger a false ambiguity refusal or capture `--inventory-source`, even with exponent tokens.
    let mut history_decoy = list(&[
        "--film-basis",
        "retained-batch",
        "x",
        "--network-bin",
        "polyol",
        "3",
        "loose-polyol",
        "1e-17",
        "1E-15",
        "illustrative",
        "x",
        "--bin-assumption",
        "loose-polyol",
        "--bound-pu",
        "--recipe",
        "--inventory-source",
        "--residual-water-g",
        "--select-nominals",
        "--functionality",
        "polyol",
        "3",
        "--film",
        "--bound-pu",
        "--recipe",
        "--coat.toml",
        "--batch-g",
        "300",
        "--residual-water-g",
        "0",
        "0",
        "illustrative",
        "x",
        "--film",
        "--area-m2",
        "5.5",
    ]);
    history_decoy.extend(film_controls());
    let coat_at = history_decoy
        .iter()
        .position(|w| w == "--coat.toml")
        .unwrap();
    assert_eq!(
        file_positions(find_verb(&["migrate", "recipe-history"]), &history_decoy),
        vec![coat_at]
    );

    let migrate_decoy = list(&[
        "--conversion",
        "0.8",
        "0.95",
        "illustrative",
        "x",
        "--bin-assumption",
        "loose-polyol",
        "--bound-pu",
        "--recipe",
        "--inventory-source",
        "--residual-water-g",
        "--select-nominals",
        "--model",
        "finite-slab",
        "--bound-pu",
        "--recipe",
        "--coat.toml",
        "--residual-water-g",
        "0",
        "0",
        "illustrative",
        "x",
    ]);
    let mig_coat_at = migrate_decoy
        .iter()
        .position(|w| w == "--coat.toml")
        .unwrap();
    assert_eq!(
        file_positions(find_verb(&["migrate", "recipe"]), &migrate_decoy),
        vec![mig_coat_at]
    );

    // 2. Valid zero-file `--bound-pu ... --design` and invalid commands smuggling a real path
    //    inside an option value must capture zero positions and open zero files on disk.
    let real_recipe = repository().join(RECIPE).to_str().unwrap().to_owned();
    let real_weighed = repository().join(WEIGHED).to_str().unwrap().to_owned();
    let real_ledger = repository().join(LEDGER).to_str().unwrap().to_owned();
    let zero_open_cases = [
        (
            &["network"][..],
            list(&[
                "--conversion",
                "0.95",
                "1",
                "illustrative",
                "x",
                "--bound-pu",
                "--batch-g",
                "100",
                "--design",
                "--basis",
                "pphp",
                "--slot",
                "iso",
                "50",
                "isocyanate",
                "--bound-pu",
                "--recipe",
                &real_recipe,
                "--residual-water-g",
                "r2",
                "0101010101010101010101010101010101010101010101010101010101010101",
                "T-QUARANTINE",
                "--whole-feed",
            ]),
        ),
        (
            &["meso", "foam"][..],
            list(&[
                "--bound-pu",
                "--design",
                "--slot",
                "iso",
                "50",
                "isocyanate",
                "--bound-pu",
                "--recipe",
                &real_recipe,
                "--residual-water-g",
                "r2",
                "0101010101010101010101010101010101010101010101010101010101010101",
                "T-QUARANTINE",
                "--whole-feed",
            ]),
        ),
        (
            &["migrate", "recipe-history"][..],
            list(&[
                "--inventory-source",
                "--bound-pu",
                "--recipe",
                &real_recipe,
                "--residual-water-g",
                "0",
                "0",
                "illustrative",
                "x",
                "--film",
                "y",
            ]),
        ),
        (
            &["network"][..],
            list(&[
                "--conversion",
                "0.9",
                "0.9",
                "illustrative",
                "--bound-pu",
                "--recipe",
                &real_recipe,
                "--residual-water-g",
                "0",
                "0",
                "illustrative",
                "x",
            ]),
        ),
        (
            &["meso", "foam-thermal"][..],
            list(&[
                "--specimen",
                "--foam",
                "--bound-pu",
                "--recipe",
                &real_recipe,
                "--residual-water-g",
                "0",
                "0",
                "illustrative",
                "x",
            ]),
        ),
        (
            &["meso", "foam-recharge"][..],
            list(&[
                "--class",
                "c",
                "1",
                "5e-6",
                "5e-6",
                "--weighed-article",
                &real_recipe,
                &real_weighed,
            ]),
        ),
        (
            &["meso", "foam-coupled-recharge"][..],
            list(&[
                "--heat-capacity-j-k",
                "1",
                "2",
                "illustrative",
                "--weighed-article",
                &real_recipe,
                &real_weighed,
            ]),
        ),
        (
            &["migrate", "film"][..],
            list(&["--ledger", "--transport", &real_ledger]),
        ),
        (
            &["migrate", "ledger"][..],
            list(&["--extra", "--input", &real_ledger]),
        ),
        (
            &["network", "gel-range"][..],
            list(&["--extra", "--input", &real_ledger]),
        ),
    ];
    for (path, args) in zero_open_cases {
        let verb = find_verb(path);
        let opened = OPENED.get();
        let sources = Sources::read(verb, &args, &mut std::io::empty()).unwrap();
        assert!(sources.positions().is_empty(), "{path:?}: {args:?}");
        assert_eq!(OPENED.get(), opened, "must not open files for {path:?}");
    }

    // 3. Variable-arity options skip values accurately (including exponents) and fail closed when malformed.
    let mixture = list(&[
        "--functionality-mixture",
        "polyol",
        "2",
        "--bound-pu",
        "2",
        "0.5",
        "0.5",
        "3",
        "5e-1",
        "5e-1",
        "--bound-pu",
        "--recipe",
        "--mix.toml",
        "--residual-water-g",
        "0",
        "0",
        "illustrative",
        "x",
    ]);
    let mix_at = mixture.iter().position(|w| w == "--mix.toml").unwrap();
    assert_eq!(
        file_positions(find_verb(&["network"]), &mixture),
        vec![mix_at]
    );
    let mut bad_mixture = mixture.clone();
    bad_mixture[2] = "0".to_owned();
    assert_eq!(
        file_positions(find_verb(&["network"]), &bad_mixture),
        Vec::<usize>::new()
    );

    let dsc_polymer = list(&[
        "--core-dsc",
        "J/g-core",
        "190",
        "210",
        "x",
        "r1",
        "efefefefefefefefefefefefefefefefefefefefefefefefefefefefefefefef",
        "T-QUARANTINE",
        "melting",
        "10",
        "2",
        "x",
        "polymer",
        "id",
        "fchem:polymer:0000",
        "--bound-pu",
        "--recipe",
        "--poly.toml",
        "--residual-water-g",
        "0",
        "0",
        "illustrative",
        "x",
    ]);
    let poly_at = dsc_polymer.iter().position(|w| w == "--poly.toml").unwrap();
    assert_eq!(
        file_positions(find_verb(&["meso", "foam"]), &dsc_polymer),
        vec![poly_at]
    );
    let mut bad_dsc_polymer = dsc_polymer;
    bad_dsc_polymer[13] = "moments".to_owned();
    assert_eq!(
        file_positions(find_verb(&["meso", "foam"]), &bad_dsc_polymer),
        Vec::<usize>::new()
    );

    let coupled_variable = list(&[
        "--crystallization-dsc",
        "J/g-core",
        "190",
        "210",
        "x",
        "r1",
        "cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd",
        "T-QUARANTINE",
        "crystallization",
        "10",
        "2",
        "x",
        "grade",
        "sup",
        "gr",
        "r1",
        "cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd",
        "T-QUARANTINE",
        "--class-growth",
        "c1",
        "instantaneous",
        "--weighed-article",
        "--class-growth",
        "c2",
        "linear",
        "90",
        "90",
        "illustrative",
        "--weighed-article",
        "290",
        "300",
        "--empirical",
        "--weighed-article",
        "--count",
        "2",
        "--balance-point",
        "1",
        "0",
        "50",
        "0.85",
        "200",
        "1.5e0",
        "--weighed-article",
        "--feed-reading",
        "polyol",
        "70",
        "--weighed-article",
        "--rec.toml",
        "--weigh.toml",
    ]);
    let rec_at = coupled_variable
        .iter()
        .position(|w| w == "--rec.toml")
        .unwrap();
    assert_eq!(
        file_positions(
            find_verb(&["meso", "foam-coupled-recharge"]),
            &coupled_variable
        ),
        vec![rec_at, rec_at + 1]
    );

    // `--empirical` without `--count` fails closed before opening trailing files.
    let bad_empirical = list(&[
        "--empirical",
        "src",
        "--weighed-article",
        &real_recipe,
        &real_weighed,
    ]);
    assert_eq!(
        file_positions(
            find_verb(&["meso", "foam-coupled-recharge"]),
            &bad_empirical
        ),
        Vec::<usize>::new()
    );
}

#[test]
fn read_file_checks_regular_file_before_and_after_open() {
    let scratch = Copy(new_folder().unwrap());
    let recipe_path = repository().join(RECIPE);
    let expected = std::fs::read(&recipe_path).unwrap();

    // Positive controls: a regular file (and a symlink to one) reads once through both checks.
    let before = OPENED.get();
    assert_eq!(read_file(&recipe_path).unwrap(), expected);
    assert_eq!(OPENED.get(), before + 1);

    let mut regular = std::fs::File::open(&recipe_path).unwrap();
    assert_eq!(
        read_opened_regular(&mut regular, MAX_INPUT_BYTES).unwrap(),
        expected
    );
    assert_eq!(OPENED.get(), before + 2);

    // A named file and a captured corpus entry get the same short probe as stdin.
    let mut short = std::fs::File::open(&recipe_path).unwrap();
    let probe = read_opened_regular(&mut short, 2).unwrap();
    assert_eq!(probe, expected[..3]);
    assert_eq!(std::io::Seek::stream_position(&mut short).unwrap(), 3);
    assert_eq!(read_file_within(&recipe_path, 0).unwrap(), expected[..1]);

    #[cfg(unix)]
    {
        let link = scratch.0.join("recipe-link.toml");
        std::os::unix::fs::symlink(&recipe_path, &link).unwrap();
        let linked = OPENED.get();
        assert_eq!(read_file(&link).unwrap(), expected);
        assert_eq!(OPENED.get(), linked + 1);
    }

    // Pre-open check refuses a directory and Unix device nodes without consuming bytes.
    let opened = OPENED.get();
    let dir_err = read_file(&scratch.0).unwrap_err();
    assert_eq!(dir_err.to_string(), "it is not a regular file");
    assert_eq!(OPENED.get(), opened);

    #[cfg(unix)]
    for path in [
        Path::new("/dev/zero"),
        Path::new("/dev/null"),
        scratch.0.as_path(),
    ] {
        let pre_err = read_file(path).unwrap_err();
        assert_eq!(
            pre_err.to_string(),
            "it is not a regular file",
            "pre-open {}",
            path.display()
        );
        // Post-open `file.metadata()` check directly refuses an already-opened non-regular handle
        // (matching a device substituted between stat and open) without reading from `/dev/zero`
        // or returning empty bytes from `/dev/null`.
        let mut handle = std::fs::File::open(path).unwrap();
        let post_err = read_opened_regular(&mut handle, 0).unwrap_err();
        assert_eq!(
            post_err.to_string(),
            "it is not a regular file",
            "post-open {}",
            path.display()
        );
        assert_eq!(OPENED.get(), opened, "{}", path.display());
    }

    let missing = scratch.0.join("missing.toml");
    assert_eq!(read_file(&missing).unwrap_err().kind(), ErrorKind::NotFound);
    assert_eq!(OPENED.get(), opened);
}

#[test]
fn formulate_weighed_keeps_literal_replay_slot_data_and_binds_real_replay_files() {
    let scratch = Copy(new_folder().unwrap());
    let orig_recipe = std::fs::read_to_string(repository().join(RECIPE)).unwrap();
    let orig_weighed = std::fs::read_to_string(repository().join(WEIGHED)).unwrap();
    let old_id = fchem_formulation::RecipeDecl::from_toml(&orig_recipe)
        .unwrap()
        .compile()
        .unwrap()
        .spec
        .id()
        .display();
    let renamed_recipe = orig_recipe.replace("\"polyester_diol\"", "\"--replay-point\"");
    assert_ne!(renamed_recipe, orig_recipe);
    let new_id = fchem_formulation::RecipeDecl::from_toml(&renamed_recipe)
        .unwrap()
        .compile()
        .unwrap()
        .spec
        .id()
        .display();
    let renamed_weighed = orig_weighed
        .replace(old_id.as_str(), new_id.as_str())
        .replace("polyester_diol =", "\"--replay-point\" =");
    assert_ne!(renamed_weighed, orig_weighed);

    let recipe_path = scratch.0.join("recipe.toml");
    let weighed_path = scratch.0.join("weighed.toml");
    std::fs::write(&recipe_path, renamed_recipe).unwrap();
    std::fs::write(&weighed_path, renamed_weighed).unwrap();

    let recipe = recipe_path.to_str().unwrap().to_owned();
    let weighed = weighed_path.to_str().unwrap().to_owned();
    let line = [
        "formulate",
        "weighed",
        recipe.as_str(),
        weighed.as_str(),
        "--balance-point",
        "1",
        "0",
        "src",
        "--feed-reading",
        "--replay-point",
        "70",
        "--feed-reading",
        "triol",
        "10",
        "--feed-reading",
        "solvent",
        "40",
        "--feed-reading",
        "catalyst",
        "0.05",
        "--feed-reading",
        "water",
        "0.06",
        "--feed-reading",
        "hdi_trimer",
        "41.5",
        "--article-reading",
        "125",
    ]
    .map(str::to_owned);
    let Ok((verb, args)) = crate::find(&line) else {
        panic!("formulate weighed");
    };
    assert_eq!(file_positions(verb, args), vec![0, 1]);

    let before = OPENED.get();
    let sources = Sources::read(verb, args, &mut std::io::empty()).unwrap();
    assert_eq!(OPENED.get() - before, 2);
    let payload = sources.as_given((verb.run)(args, &sources)).unwrap();
    assert!(
        payload.contains("\"balance_point\":{") && payload.contains("\"slot\":\"--replay-point\""),
        "{payload}"
    );

    // Literal `--replay-sample` inside `--empirical` / `--save-point` and misplaced replay flags
    // stay data, while real replay flags after optional checks (and malformed/duplicate stdin
    // guards) keep their exact file positions.
    let list = |items: &[&str]| items.iter().map(|&w| w.to_owned()).collect::<Vec<_>>();
    assert_eq!(
        file_positions(
            verb,
            &list(&[
                &recipe,
                &weighed,
                "--check-command",
                "--empirical",
                "src",
                "--count",
                "1",
                "--balance-point",
                "1",
                "0",
                "p1",
                "--feed-reading",
                "--replay-sample",
                "70",
            ])
        ),
        vec![0, 1]
    );
    assert_eq!(
        file_positions(
            verb,
            &list(&[
                &recipe,
                &weighed,
                "--replay-point",
                "--replay-sample",
                &recipe,
            ])
        ),
        vec![0, 1]
    );
    let real_replay = list(&[
        &recipe,
        &weighed,
        "--check-command",
        "--check-co2",
        "--replay-sample",
        "-",
    ]);
    assert_eq!(file_positions(verb, &real_replay), vec![0, 1, 5]);
    assert!(is_binary_stdin(verb, &real_replay, 5));
    let malformed = list(&[&recipe, "--replay-point", "-"]);
    assert_eq!(file_positions(verb, &malformed), vec![0, 2]);
    assert!(!is_binary_stdin(verb, &malformed, 2));
    assert_eq!(
        file_positions(
            verb,
            &list(&[
                &recipe,
                &weighed,
                "--replay-point",
                "-",
                "--replay-sample",
                "-"
            ])
        ),
        vec![0, 1, 3, 5]
    );
}
