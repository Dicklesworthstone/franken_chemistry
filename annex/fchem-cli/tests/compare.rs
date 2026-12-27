//! FW-51.10 and FW-51.11: `fchem compare`, against hand arithmetic, against its own symmetries on 2,000 random pairs,
//! and against a separate brute-force search in Python.
//!
//! `docs/delivery/FW-51/compare_oracle.py` shares no code with fchem. The tests need `python3`.
#![forbid(unsafe_code)]

#[allow(
    dead_code,
    reason = "these tests call the library and need only the validator"
)]
#[path = "run/mod.rs"]
mod binary;
mod common;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use binary::assert_valid;
use fchem_cli::json::{self, Value};
use fchem_elements::Rational;
use fchem_elements::codec::document_hash;

/// One ingredient's stated range, e.g. `["108", "116"]`.
type Span = [String; 2];

struct Recipe {
    basis: &'static str,
    /// Name, role, grams, OH range.
    actives: Vec<(&'static str, String, Span)>,
    water: String,
    /// Grams (or `from_index`) and NCO range. The nominal is the low end.
    iso: (String, Span),
    index: &'static str,
    more: &'static str,
}

fn span(lo: &str, hi: &str) -> Span {
    [lo.to_owned(), hi.to_owned()]
}

/// A grade line. The spec hash depends on the name alone, so a name is one ingredient in every file.
fn grade(name: &str) -> String {
    let mut hash = String::new();
    for i in 0..32 {
        let byte = name.as_bytes()[i % name.len()];
        write!(hash, "{byte:02x}").unwrap();
    }
    format!(
        "grade = \"TEST-{name}\", spec = \"blake3:{hash}\", spec_revision = \"test-r1\", tier = \"T-OPEN\""
    )
}

impl Recipe {
    fn toml(&self) -> String {
        let mut slots = String::new();
        for (name, grams, [lo, hi]) in &self.actives {
            writeln!(
                slots,
                "  {{ name = \"{name}\", role = \"polyol\", {}, oh_number = [{lo}, {hi}], nominal = {lo}, amount = \"{grams}\" }},",
                grade(name)
            )
            .unwrap();
        }
        let (grams, [lo, hi]) = &self.iso;
        format!(
            "schema = \"fchem.recipe.v1\"\nvalues = \"illustrative\"\nentry_basis = {}\nconversions = \"PU-CONV-1\"\ntarget_index = {{ value = \"{}\", count_water = true{} }}\nslot = [\n{slots}  {{ name = \"water\", role = \"water\", amount = \"{}\" }},\n  {{ name = \"iso\", role = \"isocyanate\", {}, nco_pct = [{lo}, {hi}], nominal = {lo}, amount = \"{grams}\" }},\n]\n",
            self.basis,
            self.index,
            self.more,
            self.water,
            grade("iso"),
        )
    }
}

/// 100 g of a polyol with an exactly known OH number, and an isocyanate at 21.5 to 22.1 % NCO.
fn worked(iso_grams: &str) -> Recipe {
    Recipe {
        basis: "\"mass_g\"",
        actives: vec![("polyol", "100".to_owned(), span("112", "112"))],
        water: "0".to_owned(),
        iso: (iso_grams.to_owned(), span("21.5", "22.1")),
        index: "100",
        more: "",
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("compare-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn save(dir: &Path, name: &str, recipe: &Recipe) -> String {
    let path = dir.join(name);
    std::fs::write(&path, recipe.toml()).unwrap();
    path.to_str().unwrap().to_owned()
}

fn run(args: &[&str]) -> fchem_cli::Reply {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    fchem_cli::run(&args, &mut std::io::empty(), false)
}

fn parsed(line: &str) -> Value {
    Value::parse(line.trim_end()).unwrap_or_else(|e| panic!("{e}: {line}"))
}

/// The exit code and the envelope, which must fit the verb's schema.
fn fchem(args: &[&str]) -> (u8, Value) {
    let reply = run(args);
    let envelope = parsed(&reply.stdout);
    assert_valid(&[reply.stdout]);
    (reply.exit, envelope)
}

fn text<'a>(envelope: &'a Value, path: &str) -> &'a str {
    envelope
        .at(path)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("no text at {path} in {envelope:?}"))
}

/// Exit 0 and the envelope.
fn answer(args: &[&str]) -> Value {
    let (exit, envelope) = fchem(args);
    assert_eq!(exit, 0, "{args:?}: {envelope:?}");
    envelope
}

fn ratio(envelope: &Value) -> [&str; 2] {
    [
        text(envelope, "payload.ratio.exact_lo"),
        text(envelope, "payload.ratio.exact_hi"),
    ]
}

/// `a/b` or a whole number.
fn number(fraction: &str) -> f64 {
    let (n, d) = fraction.split_once('/').unwrap_or((fraction, "1"));
    n.parse::<f64>().unwrap() / d.parse::<f64>().unwrap()
}

#[test]
fn the_worked_case_depends_on_whether_the_lot_is_shared() {
    let dir = scratch("worked");
    let (a, b) = (
        save(&dir, "a.toml", &worked("42")),
        save(&dir, "b.toml", &worked("41")),
    );

    // Two lots. In grams times percent A spans 903.0 to 928.2 and B 881.5 to 906.1.
    let apart = answer(&["compare", "index", &a, &b]);
    assert_eq!(text(&apart, "payload.verdict"), "not_separated");
    assert_eq!(ratio(&apart), ["9030/9061", "9282/8815"]);
    // A exceeds B by at least 903.0 - 906.1 = -3.1 and at most 928.2 - 881.5 = 46.7, on one scale.
    let bound = |e: &Value, end: &str| number(text(e, &format!("payload.difference.bounds.{end}")));
    let shape = bound(&apart, "exact_lo") / bound(&apart, "exact_hi");
    assert!((shape + 3.1 / 46.7).abs() < 1e-12, "{shape}");
    // 906.1 / 42 = 21.57381 and 903.0 / 41 = 22.02439.
    let next = apart.at("payload.next_measurements").unwrap();
    let next: Vec<&str> = next
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(
        next,
        [
            "A:iso NCO content: recipe A is higher if it is above 21.5739",
            "B:iso NCO content: recipe A is higher if it is below 22.0243",
        ]
    );
    assert_eq!(
        text(&apart, "payload.assays.0.settles_when.0.range.exact_lo"),
        "9061/420"
    );
    assert_eq!(
        text(&apart, "payload.assays.1.settles_when.0.range.exact_hi"),
        "903/41"
    );
    // The two witnesses differ in which recipe leads.
    let lead = |i: usize| number(text(&apart, &format!("payload.witnesses.{i}.exact_ratio"))) - 1.0;
    assert!(lead(0) < 0.0 && lead(1) > 0.0);
    // It says what one lot would change, without assuming it. The polyol has one value, so sharing it changes nothing.
    assert_eq!(text(&apart, "payload.if_one_lot_each.verdict"), "A_higher");

    // One lot. A exceeds B by the assay itself, 21.5 to 22.1, although the separate ranges overlap.
    let together = answer(&["compare", "index", &a, &b, "--shared", "iso"]);
    assert_eq!(text(&together, "payload.verdict"), "A_higher");
    assert_eq!(ratio(&together), ["42/41", "42/41"]);
    assert_eq!(
        together.at("payload.ranges_overlap"),
        Some(&Value::Bool(true))
    );
    let shape = bound(&together, "exact_lo") / bound(&together, "exact_hi");
    assert!((shape - 21.5 / 22.1).abs() < 1e-12, "{shape}");
    for (envelope, class) in [(&apart, "NoClaim"), (&together, "NoClaim")] {
        assert_eq!(text(envelope, "claim_class"), class);
        assert_eq!(
            envelope
                .at("grants")
                .and_then(Value::as_array)
                .map(<[_]>::len),
            Some(0)
        );
    }
}

#[test]
fn swapping_or_repeating_a_recipe_behaves() {
    let dir = scratch("swap");
    let (a, b) = (
        save(&dir, "a.toml", &worked("42")),
        save(&dir, "b.toml", &worked("41")),
    );
    let swapped = answer(&["compare", "index", &b, &a]);
    assert_eq!(ratio(&swapped), ["8815/9282", "9061/9030"]);
    let one_lot = answer(&["compare", "index", &b, &a, "--shared", "iso"]);
    assert_eq!(text(&one_lot, "payload.verdict"), "B_higher");
    // A recipe equals itself from the same lots, but not from two lots.
    let same = answer(&[
        "compare", "index", &a, &a, "--shared", "iso", "--shared", "polyol",
    ]);
    assert_eq!(text(&same, "payload.verdict"), "equal");
    let two_lots = answer(&["compare", "index", &a, &a]);
    assert_eq!(text(&two_lots, "payload.verdict"), "not_separated");
}

#[test]
fn measuring_the_named_assay_does_settle_it() {
    let dir = scratch("settle");
    let b = save(&dir, "b.toml", &worked("41"));
    let measured = |value: &str| {
        let mut recipe = worked("42");
        recipe.iso.1 = span(value, value);
        let a = save(&dir, &format!("a-{value}.toml"), &recipe);
        text(&answer(&["compare", "index", &a, &b]), "payload.verdict").to_owned()
    };
    // The report said: above 21.5739.
    assert_eq!(measured("21.5739"), "A_higher");
    assert_eq!(measured("21.5738"), "not_separated");
}

/// A file that doses from the index gives another dose once a new assay is written into it.
#[test]
fn advice_names_the_dose_that_it_holds_for() {
    let dir = scratch("dose");
    // At 21.5 % NCO the index asks for 39.0124 g. B holds 1.2 % more of an isocyanate at exactly 21.5 %.
    let mut fuller = worked("39.48");
    fuller.iso.1 = span("21.5", "21.5");
    let b = save(&dir, "b.toml", &fuller);
    let ask = |name: &str, grams: &str, nco: Span| {
        let mut recipe = worked(grams);
        recipe.iso.1 = nco;
        answer(&["compare", "index", &save(&dir, name, &recipe), &b])
    };
    let dosed = ask("dosed.toml", "from_index", span("21.5", "22.1"));
    assert_eq!(text(&dosed, "payload.verdict"), "not_separated");
    let advice = text(&dosed, "payload.advice");
    assert!(
        advice.starts_with("Measure A:iso NCO content: recipe A is higher if it is above 21.7577"),
        "{advice}"
    );
    assert!(
        advice.contains("only while the dose stays at about 39.0124 g of iso in recipe A."),
        "{advice}"
    );
    // 22 % is above that limit. It settles the question for the dose in the batch, and not for a new dose.
    let measured = || span("22", "22");
    for (name, grams, verdict) in [
        ("kept.toml", "39.0124", "A_higher"),
        ("dosed-again.toml", "from_index", "B_higher"),
    ] {
        let then = ask(name, grams, measured());
        assert_eq!(text(&then, "payload.verdict"), verdict, "{name}");
    }
    let weighed = ask("weighed.toml", "39.0124", span("21.5", "22.1"));
    assert_eq!(text(&weighed, "payload.verdict"), "not_separated");
    assert!(!text(&weighed, "payload.advice").contains("dose"));
}

#[test]
fn gel_thresholds_match_the_textbook_case() {
    let dir = scratch("gel");
    let exact = |name: &str, index: &'static str| {
        let mut recipe = worked("from_index");
        recipe.iso.1 = span("21.8", "21.8");
        recipe.index = index;
        save(&dir, name, &recipe)
    };
    let (a, b) = (exact("a.toml", "100"), exact("b.toml", "110"));
    // Diol plus triisocyanate at balance: p_c squared is 1 / ((2 - 1)(3 - 1)) = 1/2.
    let groups = ["--functionality", "polyol=2", "--functionality", "iso=3"];
    let run = answer(&[&["compare", "gel", &a, &b][..], &groups].concat());
    assert_eq!(text(&run, "payload.ranges.A.exact_lo_squared"), "1/2");
    assert_eq!(text(&run, "payload.ranges.B.exact_lo_squared"), "11/20");
    assert_eq!(ratio(&run), ["10/11", "10/11"]);
    assert_eq!(text(&run, "payload.verdict"), "B_higher");
    assert_eq!(text(&run, "claim_class"), "Estimated");
    // 1/sqrt(2) = 0.70710678
    assert_eq!(text(&run, "payload.ranges.A.lo"), "0.7071");
    assert_eq!(text(&run, "payload.ranges.A.hi"), "0.7072");

    let told = "\"groups\":[\"polyol=2\",\"iso=3\"]";
    let honest = case_line(
        &a,
        &b,
        &[],
        told,
        &json_of(&["compare", "gel", &a, &b], &groups),
    );
    let (ok, said) = oracle(&honest);
    assert!(ok, "{said}");
    let (ok, said) = oracle(&honest.replacen("\"B_higher\"", "\"A_higher\"", 1));
    assert!(!ok && said.contains("verdict"), "{said}");

    // At index 250 the hydrogens are used up at p = 1, and p_c squared would be 5/4.
    let never = exact("never.toml", "250");
    let (exit, refused) = fchem(&[&["compare", "gel", &a, &never][..], &groups].concat());
    assert_eq!(
        (exit, text(&refused, "refusal.code")),
        (2, "FCHEM-RUNG-OUT-OF-DOMAIN")
    );
}

/// The threshold formula also gives a number for linear chains, and for one lot with two functionalities.
#[test]
fn gel_points_that_do_not_exist_are_refused() {
    let dir = scratch("no-gel");
    let a = save(&dir, "a.toml", &worked("39.0"));
    let b = save(&dir, "b.toml", &worked("38.8"));
    let gel = |more: &[&str]| fchem(&[&["compare", "gel", &a, &b][..], more].concat());
    let groups = |polyol: &'static str, iso: &'static str| {
        ["--functionality", polyol, "--functionality", iso]
    };
    let linear = [&groups("polyol=2", "iso=2")[..], &["--shared", "iso"]].concat();
    let (exit, refused) = gel(&linear);
    assert_eq!(
        (exit, text(&refused, "refusal.code")),
        (2, "FCHEM-RUNG-OUT-OF-DOMAIN")
    );
    assert!(text(&refused, "refusal.what").contains("branches too little"));
    // One group more on either side is enough.
    for branched in [groups("polyol=3", "iso=2"), groups("polyol=2", "iso=3")] {
        assert_eq!(gel(&branched).0, 0, "{branched:?}");
    }

    // With 4 g of a monol the 2 g of triol are not enough: (fA - 1)(fB - 1) = 0.98 of balance.
    let blend = |name: &str, grams: [&str; 3], iso: &str| {
        let mut recipe = worked(iso);
        recipe.actives = ["diol", "monol", "triol"]
            .into_iter()
            .zip(grams)
            .filter(|(_, g)| *g != "0")
            .map(|(slot, g)| (slot, g.to_owned(), span("112", "112")))
            .collect();
        if iso == "from_index" {
            recipe.iso.1 = span("21.8", "21.8");
        }
        save(&dir, name, &recipe)
    };
    let every = [
        "--functionality",
        "diol=2",
        "--functionality",
        "monol=1",
        "--functionality",
        "triol=3",
        "--functionality",
        "iso=2",
    ];
    let compare = |a: &str, b: &str, more: &[&str]| {
        let (exit, said) = fchem(&[&["compare", "gel", a, b][..], more].concat());
        let code = said.at("refusal.code").and_then(Value::as_str);
        (exit, code.map(str::to_owned), said)
    };
    let stopped = [
        blend("stop-a.toml", ["94", "4", "2"], "38.2"),
        blend("stop-b.toml", ["94", "4", "2"], "38.0"),
    ];
    let shared = [&every[..], &["--shared", "iso"]].concat();
    let (exit, code, _) = compare(&stopped[0], &stopped[1], &shared);
    assert_eq!(
        (exit, code.as_deref()),
        (2, Some("FCHEM-RUNG-OUT-OF-DOMAIN"))
    );
    // As much monol as triol is the limit itself: the network would gel only at full conversion.
    let even = blend("even.toml", ["0", "50", "50"], "from_index");
    let (exit, code, _) = compare(&even, &even, &every[2..]);
    assert_eq!(
        (exit, code.as_deref()),
        (2, Some("FCHEM-RUNG-OUT-OF-DOMAIN"))
    );
    // The other way round it does gel, at p squared = 1 / 1.02.
    let enough = blend("enough.toml", ["94", "2", "4"], "from_index");
    let (exit, _, said) = compare(&enough, &enough, &every);
    assert_eq!(exit, 0, "{said:?}");
    assert_eq!(text(&said, "payload.ranges.A.exact_lo_squared"), "50/51");

    // A triol needs more than half the isocyanate for balance. At 18.6 g the index is at most 49.9.
    let short = |name: &str, iso: &str| blend(name, ["0", "0", "100"], iso);
    let (scarce, plenty) = (short("scarce.toml", "18.6"), short("plenty.toml", "38.4"));
    let (exit, code, _) = compare(&plenty, &scarce, &every[4..]);
    assert_eq!(
        (exit, code.as_deref()),
        (2, Some("FCHEM-RUNG-OUT-OF-DOMAIN"))
    );
    assert_eq!(compare(&plenty, &plenty, &every[4..]).0, 0);

    // Exactly half is the other limit: the triol gels only when the last isocyanate group has reacted.
    let mut half = worked("from_index");
    half.iso.1 = span("21.8", "21.8");
    for (index, expected) in [("50", 2), ("51", 0)] {
        half.index = index;
        let file = save(&dir, &format!("index-{index}.toml"), &half);
        assert_eq!(
            compare(&file, &file, &groups("polyol=3", "iso=2")).0,
            expected
        );
    }

    let two = [
        &groups("A:polyol=2", "B:polyol=3")[..],
        &["--functionality", "iso=3"],
    ]
    .concat();
    let (exit, refused) = gel(&[&two[..], &["--shared", "polyol"]].concat());
    assert_eq!(
        (exit, text(&refused, "refusal.code")),
        (2, "FCHEM-ID-SOURCE-AMBIGUOUS")
    );
    // As separate lots they may differ. Then the note on shared lots must not invent such a lot either.
    let (exit, apart) = gel(&two);
    assert_eq!(exit, 0, "{apart:?}");
    assert!(text(&apart, "payload.if_one_lot_each.refused").contains("groups per molecule"));
}

#[test]
fn latent_heat_matches_the_published_budget() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let file = |path: &str| root.join(path).to_str().unwrap().to_owned();
    let pad = file("data/journeys/j-a-01-touch/recipes/known-answer.toml");
    let range = |e: &Value, side: &str| {
        ["exact_lo", "exact_hi"]
            .map(|end| text(e, &format!("payload.ranges.{side}.{end}")).to_owned())
    };
    // docs/implementation/SR0.md: 3/10 of capsules at 200 J/g gives 60 J per gram of composite.
    let pcm = ["compare", "latent", &pad, &pad, "--capsule-heat"];
    let nominal = answer(&[&pcm[..], &["pcm=200,200"]].concat());
    assert_eq!(range(&nominal, "A"), ["60", "60"]);
    assert_eq!(text(&nominal, "payload.verdict"), "equal");
    assert_eq!(text(&nominal, "claim_class"), "Estimated");
    // The file's capsules are 4/5 core, so 250 J per gram of core is the same capsule.
    let core = answer(&[
        "compare",
        "latent",
        &pad,
        &pad,
        "--core-heat",
        "A:pcm=250,250",
        "--capsule-heat",
        "B:pcm=200,200",
    ]);
    assert_eq!(text(&core, "payload.verdict"), "equal");
    // The card's stated 5 % leaves two lots of one capsule undecided, and one lot equal.
    let lots = answer(&[&pcm[..], &["pcm=190,210"]].concat());
    assert_eq!(range(&lots, "B"), ["57", "63"]);
    assert_eq!(text(&lots, "payload.verdict"), "not_separated");
    assert_eq!(text(&lots, "payload.if_one_lot_each.verdict"), "equal");

    // 15 parts of capsules, 0.80 to 0.90 core, in the foam's whole batch. More than 100 parts are polyol, so even the
    // top of the range is below 15 * 0.9 * 245 / 115 = 28.8 J/g. The pad starts at 57 J/g.
    let foam = file("crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml");
    let apart = answer(&[
        "compare",
        "latent",
        &foam,
        &pad,
        "--core-heat",
        "mpcm=215,245",
        "--capsule-heat",
        "pcm=190,210",
    ]);
    assert_eq!(text(&apart, "payload.verdict"), "B_higher");
    let [lo, hi] = range(&apart, "A").map(|v| number(&v));
    assert!(hi < 28.8, "{hi}");
    // Its ends differ by the two ranges alone, whatever the batch weighs.
    assert!(
        (hi / lo - (0.9 * 245.0) / (0.8 * 215.0)).abs() < 1e-12,
        "{lo} {hi}"
    );

    // The separate search weighs both batches itself, including the isocyanate the foam's index asks for.
    let heats = ["--core-heat", "mpcm=215,245"];
    let mut cases = String::new();
    for (other, shared, heats) in [
        (
            &pad,
            "",
            &[&heats[..], &["--capsule-heat", "pcm=190,210"]].concat(),
        ),
        (&foam, "", &heats.to_vec()),
        (&foam, "mpcm", &heats.to_vec()),
    ] {
        let mut args = [&["compare", "latent", &foam, other][..], heats].concat();
        let shared: Vec<&str> = Some(shared).filter(|s| !s.is_empty()).into_iter().collect();
        for slot in &shared {
            args.extend(["--shared", slot]);
        }
        let reply = run(&args);
        let listed: Vec<String> = heats
            .chunks(2)
            .map(|h| {
                json::strings(&[
                    h[0].trim_start_matches("--").trim_end_matches("-heat"),
                    h[1],
                ])
            })
            .collect();
        writeln!(
            cases,
            "{{\"a\":{},\"b\":{},\"shared\":{},\"heats\":[{}],\"envelope\":{}}}",
            json::string(&foam),
            json::string(other),
            json::strings(&shared),
            listed.join(","),
            reply.stdout.trim_end()
        )
        .unwrap();
    }
    let (ok, said) = oracle(&cases);
    assert!(ok && said.contains("ok: 3 comparisons"), "{said}");

    let refused = |args: &[&str]| {
        let (exit, envelope) = fchem(&[&["compare", "latent"][..], args].concat());
        (exit, text(&envelope, "refusal.code").to_owned())
    };
    let code = |exit: u8, code: &str| (exit, code.to_owned());
    // One number is not a range, and is not taken as exact.
    assert_eq!(
        refused(&[&pad, &pad, "--capsule-heat", "pcm=200"]),
        code(2, "FCHEM-CLM-UNSTATED-UNCERTAINTY")
    );
    assert_eq!(refused(&[&pad, &pad]), code(2, "FCHEM-ID-MISSING-AXIS"));
    assert_eq!(
        refused(&[&pad, &pad, "--capsule-heat", "matrix=1,2"]),
        code(2, "FCHEM-ID-MISSING-AXIS")
    );
    // One lot cannot be stated per gram of core in one recipe and per gram of capsules in the other.
    assert_eq!(
        refused(&[
            &pad,
            &pad,
            "--core-heat",
            "A:pcm=240,250",
            "--capsule-heat",
            "B:pcm=190,210",
            "--shared",
            "pcm"
        ]),
        code(2, "FCHEM-ID-SOURCE-AMBIGUOUS")
    );
}

#[test]
fn a_heat_of_melting_in_joules_per_kilogram_is_refused() {
    // fc-bd-001-bjvxg: one recipe's core heat copied in J/kg from an SI table used to exit 0 and flip the verdict.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let file = |path: &str| root.join(path).to_str().unwrap().to_owned();
    let pad = file("data/journeys/j-a-01-touch/recipes/known-answer.toml");
    let foam = file("crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml");
    let (a, b) = (foam.as_str(), pad.as_str());
    for args in [
        vec![
            a,
            b,
            "--core-heat",
            "mpcm=215000,245000",
            "--capsule-heat",
            "pcm=190,210",
        ],
        vec![b, b, "--capsule-heat", "pcm=190000,210000"],
        vec![
            b,
            b,
            "--capsule-heat",
            "A:pcm=190,210",
            "--capsule-heat",
            "B:pcm=3001,3001",
        ],
        vec![b, b, "--core-heat", "pcm=250,3001"],
    ] {
        let (exit, envelope) = fchem(&[&["compare", "latent"][..], &args[..]].concat());
        assert_eq!(exit, 2, "{args:?}: {envelope:?}");
        assert_eq!(text(&envelope, "refusal.code"), "FCHEM-RUNG-OUT-OF-DOMAIN");
        let what = text(&envelope, "refusal.what");
        assert!(what.contains("slot \"") && what.contains("J/g"), "{what}");
        assert!(what.contains("comparison limit of 3000 J/g"), "{what}");
        assert!(text(&envelope, "refusal.fix").contains("215000 J/kg is 215 J/g"));
    }
    // Ordinary inputs and the inclusive software limit are accepted. Two lots at 215 to 245 J/g can differ, one cannot.
    let pcm = ["compare", "latent", &pad, &pad, "--capsule-heat"];
    for (heat, verdict) in [
        (&["pcm=215,245"][..], "not_separated"),
        (&["pcm=215,245", "--shared", "pcm"], "equal"),
        (&["pcm=333.5,333.5"], "equal"),
        (&["pcm=3000,3000"], "equal"),
    ] {
        assert_eq!(
            text(&answer(&[&pcm[..], heat].concat()), "payload.verdict"),
            verdict,
            "{heat:?}"
        );
    }
    let core = answer(
        &[
            &["compare", "latent", &pad, &pad, "--core-heat"][..],
            &["pcm=3000,3000"],
        ]
        .concat(),
    );
    assert_eq!(text(&core, "payload.verdict"), "equal");
}

#[test]
fn comparisons_that_mean_nothing_are_refused() {
    let dir = scratch("refuse");
    let a = save(&dir, "a.toml", &worked("42"));
    let mut parts = worked("42");
    parts.basis = "{ pphp = [\"polyol\"] }";
    let parts = save(&dir, "pphp.toml", &parts);
    let mut acids = worked("42");
    acids.more = ", count_acids = true";
    let acids = save(&dir, "acids.toml", &acids);
    let mut other_range = worked("41");
    other_range.iso.1 = span("23", "24");
    let other_range = save(&dir, "range.toml", &other_range);
    let mut wet = worked("41");
    wet.water = "0.5".to_owned();
    let wet = save(&dir, "wet.toml", &wet);

    let f = ["--functionality", "polyol=2", "--functionality", "iso=3"];
    let cases: Vec<(Vec<&str>, u8, &str)> = vec![
        (vec!["index", &a, &parts], 2, "FCHEM-ID-ESTIMAND-MISMATCH"),
        (vec!["index", &a, &acids], 2, "FCHEM-ID-ESTIMAND-MISMATCH"),
        (
            vec!["index", &a, &a, "--shared", "iso=polyol"],
            2,
            "FCHEM-ID-SOURCE-AMBIGUOUS",
        ),
        (
            vec!["index", &a, &other_range, "--shared", "iso"],
            2,
            "FCHEM-ID-SOURCE-AMBIGUOUS",
        ),
        (
            vec!["index", &a, &a, "--shared", "water"],
            1,
            "FCHEM-IO-SCHEMA-INVALID",
        ),
        (vec!["index", &a], 1, "FCHEM-IO-SCHEMA-INVALID"),
        (
            vec!["index", &a, &a, "--functionality", "iso=3"],
            1,
            "FCHEM-IO-SCHEMA-INVALID",
        ),
        (
            vec!["gel", &a, &a, "--functionality", "iso=3"],
            2,
            "FCHEM-ID-MISSING-AXIS",
        ),
        (
            vec!["gel", &a, &a, "--functionality", "iso=0"],
            1,
            "FCHEM-IO-SCHEMA-INVALID",
        ),
        (
            [&["gel", a.as_str(), &wet][..], &f].concat(),
            2,
            "FCHEM-ID-MISSING-AXIS",
        ),
        (
            vec![
                "gel",
                &a,
                &a,
                "--functionality",
                "polyol=1",
                "--functionality",
                "iso=3",
            ],
            2,
            "FCHEM-RUNG-OUT-OF-DOMAIN",
        ),
    ];
    for (args, exit, code) in cases {
        let args = [&["compare"][..], &args].concat();
        let (got, envelope) = fchem(&args);
        assert_eq!(
            (got, text(&envelope, "refusal.code")),
            (exit, code),
            "{args:?}"
        );
    }
    // Two files that cannot be one lot still get an answer; only the side question is refused.
    let apart = answer(&["compare", "index", &a, &other_range]);
    assert!(text(&apart, "payload.if_one_lot_each.refused").contains("no value in common"));
}

/// Send comparisons to the Python search. It prints one line per case.
fn oracle(cases: &str) -> (bool, String) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut child = Command::new("python3")
        .args(["-I", "docs/delivery/FW-51/compare_oracle.py", "--batch"])
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("these tests need python3");
    let mut input = child.stdin.take().unwrap();
    // A search with many complaints fills its output before it has read every case. If this waited until all cases were
    // sent, neither side would go on. A search that gives up early takes no more cases, and says why.
    let out = std::thread::scope(|scope| {
        scope.spawn(move || input.write_all(cases.as_bytes()));
        child.wait_with_output().unwrap()
    });
    let said = [out.stdout, out.stderr].concat();
    (
        out.status.success(),
        String::from_utf8_lossy(&said).into_owned(),
    )
}

/// One case for the Python search. `told` is what it must know besides the files.
fn case_line(a: &str, b: &str, shared: &[&str], told: &str, envelope: &str) -> String {
    format!(
        "{{\"a\":{},\"b\":{},\"shared\":{},{told}{}\"envelope\":{envelope}}}\n",
        json::string(a),
        json::string(b),
        json::strings(shared),
        if told.is_empty() { "" } else { "," },
    )
}

/// The envelope a successful command prints.
fn json_of(command: &[&str], options: &[&str]) -> String {
    let args = [command, options].concat();
    let reply = run(&args);
    assert_eq!(reply.exit, 0, "{args:?}: {}", reply.stdout);
    no_rank_or_odds(&reply.stdout);
    reply.stdout.trim_end().to_owned()
}

/// A comparison ranks nothing that it has no licence for, and gives no odds.
fn no_rank_or_odds(printed: &str) {
    let said = printed.to_lowercase();
    assert!(!said.contains("rankgrant"), "{said}");
    assert_eq!(
        said.matches("probab").count(),
        said.matches("not a probability").count(),
        "{said}"
    );
}

fn turned(verdict: &str) -> &str {
    match verdict {
        "A_higher" => "B_higher",
        "B_higher" => "A_higher",
        same => same,
    }
}

/// A fixed-seed linear congruential generator (Knuth's MMIX constants).
struct Draw(u64);

impl Draw {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % n
    }
}

const LOTS: [&str; 3] = ["diol", "triol", "iso"];

/// Low and high ends of the diol, triol and isocyanate assays, in tenths.
type Ranges = [[u64; 2]; 3];

/// The masses of one random recipe.
struct Masses {
    diol: u64,
    triol: u64,
    water_tenths: u64,
    iso_tenths: u64,
}

impl Masses {
    fn random(draw: &mut Draw) -> Self {
        Self {
            diol: 70 + draw.below(5),
            triol: 8 + draw.below(4),
            water_tenths: draw.below(4),
            iso_tenths: 400 + draw.below(25),
        }
    }

    fn save(&self, dir: &Path, name: &str, ranges: Ranges) -> String {
        let tenths = |v: u64| format!("{}.{}", v / 10, v % 10);
        let [diol, triol, iso] = ranges.map(|[lo, hi]| span(&tenths(lo), &tenths(hi)));
        let recipe = Recipe {
            basis: "\"mass_g\"",
            actives: vec![
                ("diol", self.diol.to_string(), diol),
                ("triol", self.triol.to_string(), triol),
            ],
            water: tenths(self.water_tenths),
            iso: (tenths(self.iso_tenths), iso),
            index: "100",
            more: "",
        };
        save(dir, name, &recipe)
    }
}

/// One finished comparison and the line it printed.
struct Compared {
    line: String,
    envelope: Value,
}

impl Compared {
    fn new(a: &str, b: &str, shared: &[&str]) -> Self {
        let mut args = vec!["compare", "index", a, b];
        for slot in shared {
            args.extend(["--shared", slot]);
        }
        let reply = run(&args);
        assert_eq!(reply.exit, 0, "{args:?}: {}", reply.stdout);
        no_rank_or_odds(&reply.stdout);
        let envelope = parsed(&reply.stdout);
        let grants = envelope.at("grants").and_then(Value::as_array);
        assert_eq!(grants.map(<[_]>::len), Some(0));
        Self {
            line: reply.stdout.trim_end().to_owned(),
            envelope,
        }
    }

    fn verdict(&self) -> &str {
        text(&self.envelope, "payload.verdict")
    }

    fn separated(&self) -> bool {
        ["A_higher", "B_higher"].contains(&self.verdict())
    }

    fn ends(&self, path: &str) -> [Rational; 2] {
        ["exact_lo", "exact_hi"].map(|end| {
            text(&self.envelope, &format!("payload.{path}.{end}"))
                .parse()
                .unwrap()
        })
    }

    /// The bounds on the difference, when they are exact.
    fn exact_difference(&self) -> Option<[Rational; 2]> {
        (self.envelope.at("payload.difference.attained") == Some(&Value::Bool(true)))
            .then(|| self.ends("difference.bounds"))
    }

    /// One case for the Python search, which may be told something else about the lots.
    fn case(&self, a: &str, b: &str, shared: &[&str]) -> String {
        format!(
            "{{\"a\":{},\"b\":{},\"shared\":{},\"envelope\":{}}}\n",
            json::string(a),
            json::string(b),
            json::strings(shared),
            self.line
        )
    }
}

fn within(inner: [Rational; 2], outer: [Rational; 2]) -> bool {
    outer[0] <= inner[0] && inner[1] <= outer[1]
}

/// 500 random pairs. Four of these run side by side.
fn random_pairs(seed: u64) {
    const PAIRS: usize = 500;
    const AT_ONCE: usize = 100;
    let started = Instant::now();
    let dir = scratch(&format!("random-{seed:x}"));
    let mut draw = Draw(seed);
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut caught = [0_usize; 2];
    let mut revision = None;
    for _ in 0..PAIRS / AT_ONCE {
        let mut cases = String::new();
        let mut lines = Vec::new();
        let mut miscounted = [None, None];
        for place in 0..AT_ONCE {
            // The stated ranges belong to the ingredient, so both recipes quote the same ones.
            let mut range = |base: u64, spread: u64, least: u64, wide: u64| {
                let lo = base + draw.below(spread);
                [lo, lo + least + draw.below(wide)]
            };
            let ranges = [
                range(1080, 100, 0, 100),
                range(3200, 100, 0, 300),
                range(215, 5, 1, 10),
            ];
            let masses = [Masses::random(&mut draw), Masses::random(&mut draw)];
            let a = masses[0].save(&dir, &format!("{place}-a.toml"), ranges);
            let b = masses[1].save(&dir, &format!("{place}-b.toml"), ranges);
            let bits = draw.below(8);
            let some: Vec<&str> = (0..3)
                .filter(|i| bits >> i & 1 == 1)
                .map(|i| LOTS[i])
                .collect();
            let context = format!("seed {seed:#x}, {a}, {b}, shared {some:?}");

            let apart = Compared::new(&a, &b, &[]);
            let partly = Compared::new(&a, &b, &some);
            let one_lot = Compared::new(&a, &b, &LOTS);
            // Knowing that lots are shared only ever narrows the answer.
            for (known, unknown) in [(&partly, &apart), (&one_lot, &partly)] {
                assert!(
                    within(known.ends("ratio"), unknown.ends("ratio")),
                    "{context}"
                );
                if let (Some(d), Some(e)) = (known.exact_difference(), unknown.exact_difference()) {
                    assert!(within(d, e), "{context}");
                }
            }
            // A recipe equals itself from the same lots.
            let itself = Compared::new(&a, &a, &LOTS);
            assert_eq!(itself.verdict(), "equal", "{context}");
            assert_eq!(
                itself.ends("difference.bounds"),
                [Rational::ZERO; 2],
                "{context}"
            );
            // Swapping the files turns the answer round.
            let swapped = Compared::new(&b, &a, &some);
            assert_eq!(swapped.verdict(), turned(partly.verdict()), "{context}");
            let ([lo, hi], [back_lo, back_hi]) = (partly.ends("ratio"), swapped.ends("ratio"));
            for (one, other) in [(lo, back_hi), (hi, back_lo)] {
                assert_eq!(one.checked_mul(other).unwrap(), Rational::ONE, "{context}");
            }
            // Narrowing one datasheet range never loses a verdict.
            let mut narrower = ranges;
            let [lo, hi] = &mut narrower[draw.below(3) as usize];
            *lo += draw.below(*hi - *lo + 1);
            *hi -= draw.below(*hi - *lo + 1);
            let narrow_a = masses[0].save(&dir, "narrow-a.toml", narrower);
            let narrow_b = masses[1].save(&dir, "narrow-b.toml", narrower);
            let narrow = Compared::new(&narrow_a, &narrow_b, &some);
            assert!(
                within(narrow.ends("ratio"), partly.ends("ratio")),
                "{context}"
            );
            if partly.separated() {
                assert_eq!(narrow.verdict(), partly.verdict(), "{context}");
            }

            *seen.entry(partly.verdict().to_owned()).or_default() += 1;
            cases.push_str(&partly.case(&a, &b, &some));
            lines.extend([&apart, &partly, &one_lot].map(|c| format!("{}\n", c.line)));
            if one_lot.separated() && !apart.separated() {
                // Planted: separate lots counted as one, and one lot counted as separate.
                miscounted = [
                    Some(one_lot.case(&a, &b, &[])),
                    Some(apart.case(&a, &b, &LOTS)),
                ];
            }
            if revision.is_none() {
                revision = partly
                    .envelope
                    .at("git_rev")
                    .and_then(Value::as_str)
                    .map(str::to_owned);
            }
        }
        assert_valid(&lines);
        // The search tries corners, inside points and every settling claim, and rejects a verdict it can contradict.
        let (ok, said) = oracle(&cases);
        assert!(ok, "seed {seed:#x}: {said}");
        assert!(
            said.contains(&format!("ok: {AT_ONCE} comparisons")),
            "{said}"
        );
        for (count, planted) in caught.iter_mut().zip(miscounted) {
            let planted = planted.expect("no pair whose verdict depends on the lots");
            let (ok, said) = oracle(&planted);
            assert!(
                !ok && said.contains("verdict"),
                "a planted defect passed: {said}"
            );
            *count += 1;
        }
    }
    // The set must exercise all three answers, or agreement would mean little.
    for verdict in ["A_higher", "B_higher", "not_separated"] {
        assert!(seen.get(verdict).is_some_and(|n| *n >= 50), "{seen:?}");
    }
    common::Line {
        bead: "FW-51.11",
        stage: "compare-properties",
        detail: format!(
            "\"pairs\":{PAIRS},\"verdicts\":{},\"planted_lot_errors_caught\":[{},{}]",
            json::string(&format!("{seen:?}")),
            caught[0],
            caught[1]
        ),
        inputs: format!("{{\"seed\":{seed}}}"),
        outcome: "PASS",
        refusal: None,
        git_rev: revision.as_deref(),
        elapsed_ms: started.elapsed().as_millis(),
    }
    .print();
}

#[test]
fn random_pairs_first_500() {
    random_pairs(0x5110_2026_1221);
}

#[test]
fn random_pairs_second_500() {
    random_pairs(0x5111_2026_1221);
}

#[test]
fn random_pairs_third_500() {
    random_pairs(0x5112_2026_1221);
}

#[test]
fn random_pairs_fourth_500() {
    random_pairs(0x5113_2026_1221);
}

fn tenths(v: u64) -> String {
    format!("{}.{}", v / 10, v % 10)
}

/// A stated range in tenths, from `base` upwards.
fn some_range(draw: &mut Draw, base: u64, spread: u64, wide: u64) -> Span {
    let lo = base + draw.below(spread);
    [tenths(lo), tenths(lo + 1 + draw.below(wide))]
}

/// Random pairs with kinds of input that the 2,000 above leave out, each compared with the separate search.
struct Wider {
    verb: &'static str,
    options: &'static [&'static str],
    told: &'static str,
    lots: &'static [&'static str],
    seed: u64,
    ranges: fn(&mut Draw) -> Vec<Span>,
    recipe: fn(&mut Draw, &[Span]) -> String,
}

impl Wider {
    fn check_polyester(self) {
        self.check("ranged");
        Self {
            ranges: polyester_exact_ranges,
            ..self
        }
        .check("exact");
    }

    /// The number of answers whose sums were rounded.
    fn check(&self, set: &str) -> usize {
        const PAIRS: usize = 24;
        let started = Instant::now();
        let dir = scratch(&format!("wider-{}-{set}", self.verb));
        let mut draw = Draw(self.seed);
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        let mut cases = String::new();
        let mut rounded = 0;
        let mut revision = None;
        for place in 0..PAIRS {
            let ranges = (self.ranges)(&mut draw);
            let [a, b] = ["a", "b"].map(|side| {
                let path = dir.join(format!("{place}-{side}.toml"));
                std::fs::write(&path, (self.recipe)(&mut draw, &ranges)).unwrap();
                path.to_str().unwrap().to_owned()
            });
            let bits = draw.below(1 << self.lots.len());
            let shared: Vec<&str> = (0..self.lots.len())
                .filter(|i| bits >> i & 1 == 1)
                .map(|i| self.lots[i])
                .collect();
            let mut options = self.options.to_vec();
            for slot in &shared {
                options.extend(["--shared", slot]);
            }
            let line = json_of(&["compare", self.verb, &a, &b], &options);
            rounded += usize::from(line.contains(ROUNDED));
            let envelope = parsed(&line);
            *seen
                .entry(text(&envelope, "payload.verdict").to_owned())
                .or_default() += 1;
            revision = Some(text(&envelope, "git_rev").to_owned());
            cases.push_str(&case_line(&a, &b, &shared, self.told, &line));
        }
        let (ok, said) = oracle(&cases);
        assert!(
            ok && said.contains(&format!("ok: {PAIRS} comparisons")),
            "{said}"
        );
        assert!(
            seen.len() > 1 && seen.contains_key("not_separated"),
            "{seen:?}"
        );
        common::Line {
            bead: "FW-51.11",
            stage: "compare-wider",
            detail: format!(
                "\"verb\":\"{}\",\"set\":\"{set}\",\"pairs\":{PAIRS},\"rounded\":{rounded},\"verdicts\":{}",
                self.verb,
                json::string(&format!("{seen:?}"))
            ),
            inputs: format!("{{\"seed\":{}}}", self.seed),
            outcome: "PASS",
            refusal: None,
            git_rev: revision.as_deref(),
            elapsed_ms: started.elapsed().as_millis(),
        }
        .print();
        rounded
    }
}

/// Said when the exact fractions do not fit and the sums are rounded.
const ROUNDED: &str = "The exact fractions of these recipes are too long to calculate with.";

fn hundredths(v: u64) -> String {
    format!("{}.{:02}", v / 100, v % 100)
}

/// OH numbers of three polyols, the core fraction of the capsules, the NCO content and two more OH numbers that are
/// stated as one value. All have the digits of a real data sheet.
fn foam_ranges(draw: &mut Draw) -> Vec<Span> {
    [
        (5400, 300, 200),
        (16_000, 900, 700),
        (3300, 300, 200),
        (8100, 500, 400),
        (3050, 50, 70),
        (2400, 400, 0),
        (4500, 500, 0),
    ]
    .into_iter()
    .enumerate()
    .map(|(place, (base, spread, wide))| {
        let lo = base + draw.below(spread);
        let hi = if wide == 0 {
            lo
        } else {
            lo + 30 + draw.below(wide)
        };
        [lo, hi].map(|v| {
            if place == 3 {
                format!("0.{v}")
            } else {
                hundredths(v)
            }
        })
    })
    .collect()
}

/// The value that the certificate of one delivery gives: somewhere in the range, and with as many digits.
fn typical(draw: &mut Draw, [lo, hi]: &Span) -> String {
    let places = lo.split_once('.').unwrap().1.len();
    let [low, high] = [lo, hi].map(|v| v.replace('.', "").parse::<u64>().unwrap());
    let value = if high > low {
        low + 1 + draw.below(high - low)
    } else {
        low
    };
    let unit = 10_u64.pow(places.try_into().unwrap());
    format!("{}.{:0places$}", value / unit, value % unit)
}

/// A foam recipe as one would write it down: weighed to four digits, and the isocyanate dosed from the index.
fn foam(draw: &mut Draw, ranges: &[Span]) -> String {
    let names = ["base", "soft", "opener", "graft", "tail"];
    let mut parts: Vec<u64> = [(4000, 900), (2000, 500), (1000, 300), (700, 300)]
        .map(|(least, spread)| least + draw.below(spread))
        .to_vec();
    parts.push(10_000 - parts.iter().sum::<u64>());
    let mut polyols = String::new();
    for ((name, grams), place) in names.into_iter().zip(parts).zip([0, 1, 2, 5, 6]) {
        let [lo, hi] = &ranges[place];
        writeln!(
            polyols,
            "  {{ name = \"{name}\", role = \"polyol\", {}, oh_number = [{lo}, {hi}], nominal = {}, amount = \"{}\" }},",
            grade(name),
            typical(draw, &ranges[place]),
            hundredths(grams)
        )
        .unwrap();
    }
    let ([low_core, high_core], [low_nco, high_nco]) = (&ranges[3], &ranges[4]);
    format!(
        r#"schema = "fchem.recipe.v1"
values = "illustrative"
entry_basis = {{ pphp = ["base", "soft", "opener", "graft", "tail"] }}
conversions = "PU-CONV-1"
target_index = {{ value = "{}", count_water = true, count_amines = true }}
slot = [
{polyols}  {{ name = "water", role = "water", amount = "1.{}" }},
  {{ name = "deoa", role = "crosslinker", smiles = "OCCNCCO", eq_weight = "105.14/3", amount = "0.{}" }},
  {{ name = "silicone", role = "surfactant", {}, amount = "1.{}" }},
  {{ name = "capsules", role = "pcm_capsule", subassembly = "capsule", amount = "{}" }},
  {{ name = "iso", role = "isocyanate", {}, nco_pct = [{low_nco}, {high_nco}], nominal = {}, amount = "from_index" }},
]
[subassembly.capsule]
core = {{ smiles = "CCCCCCCCCCCCCCCCCC" }}
shell = {{ {} }}
core_mass_fraction = [{low_core}, {high_core}]
core_mass_fraction_nominal = {}
"#,
        hundredths(8800 + draw.below(1200)),
        500 + draw.below(400),
        3000 + draw.below(3000),
        grade("silicone"),
        100 + draw.below(300),
        hundredths(1200 + draw.below(600)),
        grade("iso"),
        typical(draw, &ranges[4]),
        grade("shell"),
        typical(draw, &ranges[3]),
    )
}

const FOAM_NETWORK: &[&str] = &[
    "--functionality",
    "base=3",
    "--functionality",
    "soft=3",
    "--functionality",
    "opener=3",
    "--functionality",
    "graft=3",
    "--functionality",
    "tail=3",
    "--functionality",
    "deoa=3",
    "--functionality",
    "iso=3",
    "--water-network",
    "bifunctional-linker",
];

/// fc-bd-001-cclew: 60 of these 72 pairs got `FCHEM-NUM-OVERFLOW` instead of an answer.
#[test]
fn recipes_with_the_digits_of_a_data_sheet_get_an_answer() {
    for (least, wider) in [
        (
            12,
            Wider {
                verb: "index",
                options: &[],
                told: "",
                lots: &["base", "soft", "opener", "iso"],
                seed: 0x5117_2026_1224,
                ranges: foam_ranges,
                recipe: foam,
            },
        ),
        // Most of these overflowed only while the command checked that both recipes gel.
        (
            4,
            Wider {
                verb: "gel",
                options: FOAM_NETWORK,
                told: "\"groups\":[\"base=3\",\"soft=3\",\"opener=3\",\"graft=3\",\"tail=3\",\"deoa=3\",\"iso=3\"]",
                lots: &["base", "soft", "opener", "iso"],
                seed: 0x5118_2026_1224,
                ranges: foam_ranges,
                recipe: foam,
            },
        ),
        (
            12,
            Wider {
                verb: "latent",
                options: &["--core-heat", "capsules=187.4,212.9"],
                told: "\"heats\":[[\"core\",\"capsules=187.4,212.9\"]]",
                lots: &["capsules"],
                seed: 0x5119_2026_1224,
                ranges: foam_ranges,
                recipe: foam,
            },
        ),
    ] {
        let rounded = wider.check("four-digits");
        // Pairs whose exact fractions fit would only repeat what the other tests show.
        assert!(
            rounded >= least,
            "{}: only {rounded} answers were rounded",
            wider.verb
        );
    }
}

/// The separate search must see what rounding may not do: leave the exact range, or go without a word about it.
#[test]
fn a_rounded_answer_is_held_to_the_exact_one() {
    let dir = scratch("rounded");
    let mut draw = Draw(0x511a_2026_1224);
    let ranges = foam_ranges(&mut draw);
    let [a, b] = ["a", "b"].map(|side| {
        let path = dir.join(format!("{side}.toml"));
        std::fs::write(&path, foam(&mut draw, &ranges)).unwrap();
        path.to_str().unwrap().to_owned()
    });
    let options = ["--core-heat", "capsules=187.4,212.9"];
    let told = "\"heats\":[[\"core\",\"capsules=187.4,212.9\"]]";
    let line = json_of(&["compare", "latent", &a, &b], &options);
    let judge = |line: &str| oracle(&case_line(&a, &b, &[], told, line));
    let (ok, said) = judge(&line);
    assert!(ok, "{said}");
    // An exact answer gets no room, so one that keeps quiet about its rounding fails.
    let quiet = line.replacen(ROUNDED, "", 1);
    assert_ne!(quiet, line);
    let (ok, said) = judge(&quiet);
    assert!(!ok && said.contains("ratio"), "{said}");
    // Both ends of the ratio moved up by one part in 10^6: the lower one is now inside the exact range.
    let envelope = parsed(&line);
    let mut moved = line.clone();
    for end in ratio(&envelope) {
        let value: Rational = end.parse().unwrap();
        let shift = Rational::new(1_000_001, 1_000_000).unwrap();
        let up = value.checked_mul(shift).unwrap().to_string();
        moved = moved.replace(&format!("\"{end}\""), &format!("\"{up}\""));
    }
    let (ok, said) = judge(&moved);
    assert!(!ok && said.contains("ratio"), "{said}");
}

/// A recipe and its copy, from the same lots, tie. The check whether they gel outgrew 128 bits before that could be seen.
#[test]
fn a_long_recipe_equals_its_copy() {
    let dir = scratch("copy");
    let mut draw = Draw(0x511b_2026_1224);
    let ranges = foam_ranges(&mut draw);
    let path = dir.join("recipe.toml");
    std::fs::write(&path, foam(&mut draw, &ranges)).unwrap();
    let path = path.to_str().unwrap();
    let mut args = vec!["compare", "gel", path, path];
    args.extend(FOAM_NETWORK);
    for lot in ["base", "soft", "opener", "iso"] {
        args.extend(["--shared", lot]);
    }
    let same = answer(&args);
    assert_eq!(text(&same, "payload.verdict"), "equal", "{same:?}");
}

/// OH and acid numbers, extender equivalent weight, NCO content.
fn polyester_ranges(draw: &mut Draw) -> Vec<Span> {
    let weight = 440 + draw.below(20);
    vec![
        some_range(draw, 1080, 60, 60),
        some_range(draw, 5, 10, 20),
        [tenths(weight), tenths(weight + 1)],
        some_range(draw, 215, 5, 8),
    ]
}

/// Keep the original exact-weight controls with the same seed and draw sequence.
fn polyester_exact_ranges(draw: &mut Draw) -> Vec<Span> {
    let mut ranges = polyester_ranges(draw);
    ranges[2][1] = ranges[2][0].clone();
    ranges
}

fn polyester_recipe(draw: &mut Draw, ranges: &[Span]) -> String {
    let (polyester, extender) = (92 + draw.below(6), tenths(45 + draw.below(6)));
    let (water, iso) = (tenths(draw.below(3)), tenths(570 + draw.below(60)));
    polyester_text(ranges, [&polyester.to_string(), &extender, &water, &iso])
}

/// The same with stated masses.
fn polyester_text(ranges: &[Span], [polyester, extender, water, iso]: [&str; 4]) -> String {
    let [
        [oh, oh_hi],
        [acid, acid_hi],
        [weight, weight_hi],
        [nco, nco_hi],
    ] = ranges
    else {
        panic!("four ranges")
    };
    let ew = if weight == weight_hi {
        format!("\"{weight}\"")
    } else {
        format!("[{weight}, {weight_hi}], eq_weight_nominal = {weight}")
    };
    let grades = ["polyester", "extender", "iso"].map(grade);
    format!(
        r#"schema = "fchem.recipe.v1"
values = "illustrative"
entry_basis = "mass_g"
conversions = "PU-CONV-1"
target_index = {{ value = "100", count_water = true, count_amines = true, count_acids = true }}
slot = [
  {{ name = "polyester", role = "polyol", {}, oh_number = [{oh}, {oh_hi}], oh_number_nominal = {oh}, acid_number = [{acid}, {acid_hi}], acid_number_nominal = {acid}, amount = "{polyester}" }},
  {{ name = "extender", role = "extender", {}, eq_weight = {ew}, amount = "{extender}" }},
  {{ name = "water", role = "water", amount = "{water}" }},
  {{ name = "iso", role = "isocyanate", {}, nco_pct = [{nco}, {nco_hi}], nominal = {nco}, amount = "{iso}" }},
]
"#,
        grades[0], grades[1], grades[2]
    )
}

/// A range by itself cannot supply the nominal needed by the index.
#[test]
fn an_unlabelled_equivalent_weight_range_is_refused() {
    let mut draw = Draw(1);
    let ranges = polyester_exact_ranges(&mut draw);
    let exact = polyester_recipe(&mut draw, &ranges);
    let (from, to) = (format!("\"{}\", amount", ranges[2][0]), "[44, 46], amount");
    assert_eq!(exact.matches(&from).count(), 1, "{exact}");
    let path = scratch("weight").join("ranged.toml");
    std::fs::write(&path, exact.replace(&from, to)).unwrap();
    let path = path.to_str().unwrap();
    let (exit, refused) = fchem(&["compare", "index", path, path]);
    assert_eq!(
        (exit, text(&refused, "refusal.code")),
        (2, "FCHEM-CLM-UNSTATED-UNCERTAINTY")
    );
}

#[test]
fn a_labelled_range_doses_at_the_nominal_and_compares_at_both_ends() {
    const EXTENDER: &str = r#"schema = "fchem.recipe.v1"
values = "illustrative"
entry_basis = "mass_g"
conversions = "PU-CONV-1"
target_index = { value = "100", count_water = true, count_amines = true }
slot = [
  { name = "extender", role = "extender", smiles = "OCCCCO", eq_weight = [44, 46], eq_weight_nominal = 44.25, amount = "44.25" },
  { name = "water", role = "water", amount = "0" },
  { name = "iso", role = "isocyanate", smiles = "O=C=NCCCCCCN=C=O", nco_pct = [42.017, 42.017], nominal = 42.017, amount = "from_index" },
]
"#;
    let path = scratch("weight-labelled").join("labelled.toml");
    std::fs::write(&path, EXTENDER).unwrap();
    let path = path.to_str().unwrap();
    let mut cases = String::new();
    for shared in [false, true] {
        let mut args = vec!["compare", "index", path, path];
        if shared {
            args.extend(["--shared", "extender"]);
        }
        let out = Command::new(env!("CARGO_BIN_EXE_fchem"))
            .args(&args)
            .output()
            .unwrap();
        let line = String::from_utf8(out.stdout).unwrap();
        assert!(out.status.success(), "{line}");
        let e = parsed(&line);
        // 44.25 g at the nominal needs exactly 100 g isocyanate. At that
        // fixed dose the index is 100 * EW / 44.25 for either lot.
        assert_eq!(text(&e, "payload.ranges.A.exact_lo"), "17600/177");
        assert_eq!(text(&e, "payload.ranges.A.exact_hi"), "18400/177");
        let lots: &[&str] = if shared {
            assert_eq!(ratio(&e), ["1", "1"]);
            &["extender"]
        } else {
            assert_eq!(ratio(&e), ["22/23", "23/22"]);
            assert_eq!(text(&e, "payload.assays.0.unit"), "g/eq");
            &[]
        };
        cases.push_str(&case_line(path, path, lots, "", line.trim_end()));
    }
    let (ok, said) = oracle(&cases);
    assert!(ok && said.contains("ok: 2 comparisons"), "{said}");
}

#[test]
fn index_with_acids_and_an_equivalent_weight() {
    Wider {
        verb: "index",
        options: &[],
        told: "",
        lots: &["polyester", "extender", "iso"],
        seed: 0x5114_2026_1221,
        ranges: polyester_ranges,
        recipe: polyester_recipe,
    }
    .check_polyester();
}

#[test]
fn gel_over_ranges_and_shared_lots() {
    Wider {
        verb: "gel",
        options: &[
            "--functionality",
            "polyester=2",
            "--functionality",
            "extender=3",
            "--functionality",
            "iso=3",
            "--water-network",
            "bifunctional-linker",
        ],
        told: "\"groups\":[\"polyester=2\",\"extender=3\",\"iso=3\"]",
        lots: &["polyester", "extender", "iso"],
        seed: 0x5115_2026_1221,
        ranges: polyester_ranges,
        recipe: polyester_recipe,
    }
    .check_polyester();
}

/// Random mixtures near both edges of gelling. The search looks at every corner, so it checks refusals and answers alike.
#[test]
fn gel_is_refused_exactly_when_some_stated_value_does_not_gel() {
    let dir = scratch("edge");
    let lots = ["diol", "monol", "branched", "iso"];
    let mixture = |name: &str, grams: [u64; 3], oh: [[u64; 2]; 3], iso: u64, nco: [u64; 2]| {
        let mut recipe = worked(&tenths(iso));
        recipe.actives = (0..3)
            .map(|i| (lots[i], grams[i].to_string(), oh[i].map(tenths)))
            .collect();
        recipe.iso.1 = nco.map(tenths);
        save(&dir, name, &recipe)
    };
    let gel = |file: &str, groups: &[&str]| {
        let mut args = vec!["compare", "gel", file, file];
        for (slot, group) in lots.iter().zip(groups) {
            args.extend(["--shared", slot, "--functionality", group]);
        }
        let reply = run(&args);
        let line = reply.stdout.trim_end().to_owned();
        if reply.exit != 0 {
            let refused = parsed(&line);
            assert_eq!(
                text(&refused, "refusal.code"),
                "FCHEM-RUNG-OUT-OF-DOMAIN",
                "{line}"
            );
        }
        (reply.exit, line)
    };

    // All low ends gel, and all high ends. The most monol with the least of the others does not.
    let groups = ["diol=2", "monol=1", "branched=6", "iso=2"];
    let grams = [18, 31, 24];
    let (low, high) = ([1173, 1158, 1052], [1554, 1478, 1085]);
    let at =
        |name: &str, oh: [[u64; 2]; 3], nco| gel(&mixture(name, grams, oh, 218, nco), &groups).0;
    for (n, end) in [low, high].iter().enumerate() {
        assert_eq!(
            at(&format!("end-{n}.toml"), end.map(|v| [v, v]), [218, 227]),
            0
        );
    }
    let whole = [0, 1, 2].map(|i| [low[i], high[i]]);
    assert_eq!(at("whole.toml", whole, [218, 227]), 2);

    let groups = ["diol=2", "monol=1", "branched=4", "iso=2"];
    let told = format!("\"groups\":{}", json::strings(&groups));
    let mut draw = Draw(0x5117_2026_1221);
    let (mut cases, mut answered) = (String::new(), 0);
    for pair in 0..200 {
        let grams = [5 + draw.below(30), 20 + draw.below(40), 20 + draw.below(40)];
        let oh = [(); 3].map(|()| {
            let lo = 1000 + draw.below(200);
            [lo, lo + 1 + draw.below(600)]
        });
        let nco = 215 + draw.below(6);
        let nco = [nco, nco + 1 + draw.below(10)];
        // The isocyanate goes from 15 to 109 % of the most that this much branching allows.
        let most = (grams[0] * oh[0][0] + 3 * grams[2] * oh[2][0]) * 42_017 / (561_056 * nco[1]);
        let iso = most * (15 + draw.below(95)) / 10;
        let file = mixture(&format!("{pair}.toml"), grams, oh, iso, nco);
        let (exit, line) = gel(&file, &groups);
        answered += u32::from(exit == 0);
        cases.push_str(&case_line(&file, &file, &lots, &told, &line));
    }
    let (ok, said) = oracle(&cases);
    assert!(ok && said.contains("ok: 200 comparisons"), "{said}");
    assert!((40..=120).contains(&answered), "{answered} of 200 answered");
}

/// Two kinds of capsule in one batch: one with a heat per gram of capsules, one per gram of core.
#[test]
fn latent_heat_of_two_capsules() {
    Wider {
        verb: "latent",
        options: &[
            "--capsule-heat",
            "warm=195,205",
            "--core-heat",
            "cool=225,235",
        ],
        told: "\"heats\":[[\"capsule\",\"warm=195,205\"],[\"core\",\"cool=225,235\"]]",
        lots: &["warm", "cool"],
        seed: 0x5116_2026_1221,
        ranges: |draw| {
            let lo = 80 + draw.below(5);
            let hi = lo + 1 + draw.below(5);
            vec![[format!("0.{lo}"), format!("0.{hi}")]]
        },
        recipe: |draw, ranges| {
            let [lo, hi] = &ranges[0];
            let (warm, cool) = (tenths(110 + draw.below(20)), tenths(90 + draw.below(20)));
            let matrix = 74 + draw.below(6);
            let shell = grade("shell");
            format!(
                r#"schema = "fchem.recipe.v1"
values = "illustrative"
entry_basis = "mass_g"
conversions = "PU-CONV-1"
slot = [
  {{ name = "warm", role = "pcm_capsule", subassembly = "warm-capsule", amount = "{warm}" }},
  {{ name = "cool", role = "pcm_capsule", subassembly = "cool-capsule", amount = "{cool}" }},
  {{ name = "matrix", role = "matrix", {}, amount = "{matrix}" }},
]
[subassembly.warm-capsule]
core = {{ smiles = "CCCCCCCCCCCCCCCCCCCC" }}
shell = {{ {shell} }}
core_mass_fraction = [0.85, 0.85]
[subassembly.cool-capsule]
core = {{ smiles = "CCCCCCCCCCCCCCCCCC" }}
shell = {{ {shell} }}
core_mass_fraction = [{lo}, {hi}]
core_mass_fraction_nominal = {lo}
"#,
                grade("matrix")
            )
        },
    }
    .check("capsules");
}

/// 42 g in both batches, and B's isocyanate is at the bottom of A's range. There the two tie.
#[test]
fn a_tie_at_the_end_of_a_range_is_left_out() {
    let dir = scratch("tie");
    let a = save(&dir, "a.toml", &worked("42"));
    let mut lowest = worked("42");
    lowest.iso.1 = span("21.5", "21.5");
    let b = save(&dir, "b.toml", &lowest);
    let run = Compared::new(&a, &b, &[]);
    assert_eq!(run.verdict(), "not_separated");
    let when = |field: &str| {
        let path = format!("payload.assays.0.settles_when.0.{field}");
        text(&run.envelope, &path).to_owned()
    };
    assert_eq!(when("higher"), "A");
    assert_eq!(when("range.exact_lo"), "43/2");
    assert_eq!(when("range.exact_hi"), "221/10");
    assert!(
        when("result").starts_with("above 21.5"),
        "{}",
        when("result")
    );
    let excluded = "\"excluded_ends\":[\"lo\"]";
    assert!(run.line.contains(excluded), "{}", run.line);
    let honest = run.case(&a, &b, &[]);
    let (ok, said) = oracle(&honest);
    assert!(ok, "{said}");
    let (ok, said) = oracle(&honest.replacen(excluded, "\"excluded_ends\":[]", 1));
    assert!(!ok && said.contains("claimed"), "{said}");
}

#[test]
fn the_separate_search_rejects_planted_errors() {
    let dir = scratch("planted");
    let a = save(&dir, "a.toml", &worked("42"));
    let b = save(&dir, "b.toml", &worked("41"));
    let honest = Compared::new(&a, &b, &[]).case(&a, &b, &[]);
    let (ok, said) = oracle(&honest);
    assert!(ok, "{said}");
    let planted = [
        (
            "\"assays\":[",
            "\"assays\":[],\"unlisted\":[",
            "assays listed",
        ),
        (
            "\"verdict\":\"not_separated\"",
            "\"verdict\":\"A_higher\"",
            "verdict",
        ),
        ("\"exact_lo\":\"", "\"exact_lo\":\"1", "is not"),
        (
            "\"witnesses\":[",
            "\"witnesses\":[],\"unused\":[",
            "witnesses",
        ),
        // The limit 906.1 / 42, moved down: a value just above it would not settle anything.
        (
            "\"exact_lo\":\"9061/420\"",
            "\"exact_lo\":\"9031/420\"",
            "claimed",
        ),
        // The second reading for A must not silently overwrite the first.
        (
            "\"at\":[",
            r#""at":[{"assay":"A:iso NCO content","value":"22","unit":"mass percent"},"#,
            "repeated assay",
        ),
        (
            "\"exact_ratio\":",
            "\"exact_ratio\":\"1/0\",\"previous\":",
            "invalid witness",
        ),
        // The same limit moved by 0.013, which is less than the search's steps through the range.
        (
            "\"exact_lo\":\"9061/420\"",
            "\"exact_lo\":\"21561/1000\"",
            "is not the limit",
        ),
        ("\"9282/8815\"", "\"9281/8815\"", "is not"),
        // What people read: the sentence, the advice, the rounded numbers and the answer for one lot of each.
        (
            "\"answer\":\"The files do not settle",
            "\"answer\":\"Recipe A has the higher",
            "reads",
        ),
        (
            "\"advice\":\"Measure ",
            "\"advice\":\"Do not measure ",
            "the advice does not start",
        ),
        (
            "\"could_settle\":true",
            "\"could_settle\":false",
            "could_settle disagrees",
        ),
        ("\"lo\":\"", "\"lo\":\"1", "is printed for"),
        ("\"42/41\"", "\"43/41\"", "with one lot each the ratio"),
    ];
    for (right, wrong, complaint) in planted {
        assert!(honest.contains(right), "{right} is not in {honest}");
        let (ok, said) = oracle(&honest.replacen(right, wrong, 1));
        assert!(!ok && said.contains(complaint), "{wrong} passed: {said}");
    }
}

/// The line that FW-51.10 asks for: which recipes, which lots they share, the difference and the verdict.
fn log_comparison(envelope: &Value, files: [&str; 2], elapsed_ms: u128) {
    let [a, b] = files.map(|file| {
        let digest = document_hash(std::fs::read(file).unwrap());
        format!("\"b3:{}\"", digest.to_hex())
    });
    // Gel points are square roots, so they have no exact difference. A sol fraction has decimal bounds.
    let end = |exact: &str, decimal: &str| {
        let bound = |name| envelope.at(&format!("payload.difference.bounds.{name}"));
        bound(exact)
            .or_else(|| bound(decimal))
            .and_then(Value::as_str)
    };
    let difference = match (end("exact_lo", "lo"), end("exact_hi", "hi")) {
        (Some(lo), Some(hi)) => json::strings(&[lo, hi]),
        _ => "null".to_owned(),
    };
    let pairs = envelope.at("payload.shared_lots").and_then(Value::as_array);
    let pairs: Vec<String> = pairs
        .unwrap()
        .iter()
        .map(|pair| format!("{}={}", text(pair, "A"), text(pair, "B")))
        .collect();
    let pairs: Vec<&str> = pairs.iter().map(String::as_str).collect();
    common::Line {
        bead: "FW-51.10",
        stage: "compare",
        detail: format!(
            "\"quantity\":{},\"verdict\":{},\"difference\":{difference},\"shared\":{}",
            json::string(text(envelope, "payload.quantity")),
            json::string(text(envelope, "payload.verdict")),
            json::strings(&pairs)
        ),
        inputs: format!(
            "{{\"a\":{a},\"arguments\":{},\"b\":{b}}}",
            json::string(text(envelope, "inputs_blake3"))
        ),
        outcome: "PASS",
        refusal: None,
        git_rev: envelope.at("git_rev").and_then(Value::as_str),
        elapsed_ms,
    }
    .print();
}

/// The program itself, on the worked case and on the two coating recipes from the documentation.
#[test]
fn the_program_prints_the_same_answers() {
    let dir = scratch("program");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let file = |path: &str| root.join(path).to_str().unwrap().to_owned();
    let a = save(&dir, "a.toml", &worked("42"));
    let b = save(&dir, "b.toml", &worked("41"));
    let coating = file("crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml");
    let other = file("annex/fchem-cli/examples/inputs/illustrative-2k-pu-index-108.toml");
    let network = [
        "--functionality",
        "polyester_diol=2",
        "--functionality",
        "triol=3",
        "--functionality",
        "hdi_trimer=3",
        "--water-network",
        "bifunctional-linker",
    ];
    let cured = [&network[..], &["--conversion", "0.95,0.99"]].concat();
    let runs: [(&str, &str, &str, &[&str], &str); 5] = [
        ("index", &a, &b, &[], "not_separated"),
        ("index", &a, &b, &["--shared", "iso"], "A_higher"),
        ("index", &coating, &other, &[], "not_separated"),
        ("gel", &coating, &other, &network, "not_separated"),
        ("sol", &coating, &other, &cured, "not_separated"),
    ];
    for (quantity, a, b, options, verdict) in runs {
        let args = [&["compare", quantity, a, b][..], options].concat();
        let started = Instant::now();
        let out = Command::new(env!("CARGO_BIN_EXE_fchem"))
            .args(&args)
            .output()
            .unwrap();
        let elapsed_ms = started.elapsed().as_millis();
        let line = String::from_utf8(out.stdout).unwrap();
        assert!(out.status.success(), "{args:?}: {line}");
        let envelope = parsed(&line);
        assert_eq!(text(&envelope, "payload.verdict"), verdict, "{args:?}");
        let in_process = parsed(&run(&args).stdout);
        assert_eq!(envelope.at("payload"), in_process.at("payload"), "{args:?}");
        log_comparison(&envelope, [a, b], elapsed_ms);
    }
}

/// Functionality of the slots that [`Masses`] writes, and water as a linker.
const COATING: [&str; 8] = [
    "--functionality",
    "diol=2",
    "--functionality",
    "triol=3",
    "--functionality",
    "iso=3",
    "--water-network",
    "bifunctional-linker",
];

/// A sol comparison of two files, and the case the Python search needs to judge it.
fn sol(a: &str, b: &str, shared: &[&str], conversion: &str, same: bool) -> (Value, String) {
    let groups = ["diol=2", "triol=3", "iso=3"];
    sol_of(groups, a, b, shared, conversion, same)
}

/// The same for any three reactive slots.
fn sol_of(
    groups: [&str; 3],
    a: &str,
    b: &str,
    shared: &[&str],
    conversion: &str,
    same: bool,
) -> (Value, String) {
    let mut options = vec!["--water-network", "bifunctional-linker"];
    for group in groups {
        options.extend(["--functionality", group]);
    }
    options.extend(["--conversion", conversion]);
    if same {
        options.push("--same-conversion");
    }
    for slot in shared {
        options.extend(["--shared", slot]);
    }
    let started = Instant::now();
    let line = json_of(&["compare", "sol", a, b], &options);
    log_comparison(&parsed(&line), [a, b], started.elapsed().as_millis());
    let told = format!(
        "\"groups\":{},\"conversion\":[{}],\"same_conversion\":{same}",
        json::strings(&groups),
        json::string(conversion)
    );
    let case = case_line(a, b, shared, &told, &line);
    (parsed(&line), case)
}

/// A coating with `iso_tenths` of isocyanate, in a batch of `times` the usual size.
fn coating(dir: &Path, iso_tenths: u64, times: u64) -> String {
    let masses = Masses {
        diol: 72 * times,
        triol: 10 * times,
        water_tenths: times,
        iso_tenths: iso_tenths * times,
    };
    let name = format!("iso-{iso_tenths}-times-{times}.toml");
    masses.save(dir, &name, [[1100, 1130], [3250, 3350], [215, 221]])
}

/// Two coatings on either side of index 1: 40 g of isocyanate against 43 g.
fn two_indices(dir: &Path) -> [String; 2] {
    [400, 430].map(|iso_tenths| coating(dir, iso_tenths, 1))
}

/// Two coatings that lack isocyanate at every stated assay, so the one with more of it leaves less sol.
fn two_lean(dir: &Path) -> [String; 2] {
    [370, 380].map(|iso_tenths| coating(dir, iso_tenths, 1))
}

#[test]
fn sol_order_depends_on_what_the_batches_share() {
    let dir = scratch("sol-shared");
    let [lean, rich] = two_lean(&dir);
    let cure = "0.94,0.97";
    let (together, honest) = sol(&lean, &rich, &LOTS, cure, true);
    let said = text(&together, "payload.verdict");
    assert_eq!(said, "A_higher", "{together:?}");
    assert_eq!(
        together.at("payload.ranges_overlap"),
        Some(&Value::Bool(true))
    );
    assert!(text(&together, "payload.answer").contains("never happens in one pair"));
    let (swapped, back) = sol(&rich, &lean, &LOTS, cure, true);
    assert_ne!(text(&swapped, "payload.verdict"), said);
    let (apart, open) = sol(&lean, &rich, &[], cure, false);
    assert_eq!(text(&apart, "payload.verdict"), "not_separated");
    assert_eq!(
        text(&apart, "payload.if_one_lot_each.options"),
        "--shared diol --shared iso --shared triol"
    );
    let (ok, judged) = oracle(&[honest.as_str(), &back, &open].concat());
    assert!(ok, "{judged}");

    // The search must notice an answer that is wrong.
    let flipped = honest.replacen("\"verdict\":\"A_higher\"", "\"verdict\":\"B_higher\"", 1);
    let settled = open.replacen(
        "\"verdict\":\"not_separated\"",
        "\"verdict\":\"A_higher\"",
        1,
    );
    let hi = text(&apart, "payload.ranges.A.hi");
    let narrowed = open.replacen(&format!("\"hi\":\"{hi}\""), "\"hi\":\"0.0001\"", 1);
    for planted in [flipped, settled, narrowed] {
        assert!(planted != honest && planted != open);
        let (ok, judged) = oracle(&planted);
        assert!(!ok, "a planted error passed: {judged}");
    }

    // The fields that no printed point can show: one planted error each, and the words that it must be caught with.
    let one = text(&apart, "payload.if_one_lot_each.verdict");
    let lots = "--shared triol\",\"verdict\":\"";
    for (from, to, caught) in [
        (
            "\"verdict\":\"not_separated\"".to_owned(),
            "\"verdict\":\"undecided\"".to_owned(),
            "undecided, but a search",
        ),
        (
            format!("\"hi\":\"{hi}\""),
            "\"hi\":\"0.9999\"".to_owned(),
            "said to be attained",
        ),
        (
            "\"ranges_overlap\":true".to_owned(),
            "\"ranges_overlap\":null".to_owned(),
            "said to be unknown",
        ),
        (
            format!("{lots}{one}\""),
            format!("{lots}equal\""),
            "with one lot each: equal",
        ),
    ] {
        assert!(open.contains(&from), "{from}");
        let (ok, judged) = oracle(&open.replacen(&from, &to, 1));
        assert!(
            !ok && judged.contains(caught),
            "a planted error passed: {judged}"
        );
    }
}

/// The sol fraction is least at index 1. With a coating on either side of it, the order depends on the isocyanate's
/// assay even if both batches share every lot.
/// Recipe A leaves the least sol where its index is 1, which is inside its ranges and at none of their ends.
#[test]
fn the_separate_search_looks_between_its_samples() {
    let dir = scratch("sol-inside");
    let [a, b] = [
        ("a.toml", 370, [[1080, 1180], [3200, 3400], [212, 227]]),
        ("b.toml", 390, [[1130, 1130], [3300, 3300], [220, 220]]),
    ]
    .map(|(name, iso_tenths, ranges)| {
        let masses = Masses {
            diol: 64,
            triol: 13,
            water_tenths: 0,
            iso_tenths,
        };
        masses.save(&dir, name, ranges)
    });
    let (envelope, honest) = sol(&a, &b, &[], "0.8,0.8", true);
    assert_eq!(text(&envelope, "payload.verdict"), "not_separated");
    let (ok, judged) = oracle(&honest);
    assert!(ok, "{judged}");
    let open = "\"verdict\":\"not_separated\"";
    let (ok, judged) = oracle(&honest.replacen(open, "\"verdict\":\"A_higher\"", 1));
    assert!(
        !ok && judged.contains("A_higher, but the difference can be -0.0045"),
        "{judged}"
    );
}

#[test]
fn sharing_every_lot_does_not_settle_the_order_across_index_one() {
    let dir = scratch("sol-across");
    let [lean, rich] = two_indices(&dir);
    let (open, case) = sol(&lean, &rich, &LOTS, "0.94,0.97", true);
    assert_eq!(text(&open, "payload.verdict"), "not_separated");
    let advice = text(&open, "payload.advice");
    assert!(
        advice.starts_with("Measure A+B:iso NCO content: recipe A is higher if it is 21.6"),
        "{advice}"
    );
    let (ok, judged) = oracle(&case);
    assert!(ok, "{judged}");

    // Planted error: the part where A is higher ends at 21.78 % NCO, where B can be higher by 0.0012.
    let part = "payload.assays.0.settles_when.0";
    assert_eq!(text(&open, &format!("{part}.higher")), "A");
    let limit = text(&open, &format!("{part}.range.exact_hi"));
    let planted = case.replacen(
        &format!("\"exact_hi\":\"{limit}\""),
        "\"exact_hi\":\"1089/50\"",
        1,
    );
    assert_ne!(planted, case);
    let (ok, judged) = oracle(&planted);
    assert!(
        !ok && judged.contains("does not settle it for A"),
        "a planted error passed: {judged}"
    );
}

/// A copy of the recipe file `path` with one more ingredient.
fn also(path: &str, name: &str, slot: &str) -> String {
    let recipe = std::fs::read_to_string(path).unwrap();
    let water = "  { name = \"water\"";
    assert_eq!(recipe.matches(water).count(), 1);
    let file = Path::new(path).with_file_name(name);
    std::fs::write(&file, recipe.replace(water, &format!("  {slot},\n{water}"))).unwrap();
    file.to_str().unwrap().to_owned()
}

/// The loose share of a dry film that holds so many grams of reactive ingredients, of additives and of solids.
fn loose_in(envelope: &Value, side: &str, [reactive, additive, solid]: [f64; 3]) {
    let number = |path: String| text(envelope, &path).parse::<f64>().unwrap();
    for (end, sign) in [("lo", -1.0), ("hi", 1.0)] {
        let sol = number(format!("payload.ranges.{side}.{end}"));
        let said = number(format!("payload.dry_film.loose_share.{side}.{end}"));
        let exact = (sol * reactive + additive) / (reactive + additive + solid);
        // Both numbers are rounded outwards to 0.0001, so they differ by less than a step.
        let over = sign * (said - exact);
        assert!(
            (-1.01e-4..=1.01e-4).contains(&over),
            "{side}.{end}: {said} differs from {exact}"
        );
    }
}

/// Nothing ties a plasticizer to the network, so all of it is loose, and the sol fraction does not show it.
#[test]
fn a_plasticizer_is_loose_and_a_filler_or_a_solvent_is_not() {
    let dir = scratch("sol-additives");
    let plain = coating(&dir, 400, 1);
    let oil = "{ name = \"oil\", role = \"plasticizer\", smiles = \"CCCCOC(=O)CCCCC(=O)OCCCC\", amount = \"12\" }";
    let oily = also(&plain, "oily.toml", oil);
    let chalk = format!(
        "{{ name = \"chalk\", role = \"filler\", {}, amount = \"30\" }}",
        grade("chalk")
    );
    let filled = also(&plain, "filled.toml", &chalk);
    let thinner =
        "{ name = \"thinner\", role = \"solvent\", smiles = \"CCCCOC(C)=O\", amount = \"40\" }";
    let thinned = also(&plain, "thinned.toml", thinner);

    let cure = "0.95,0.99";
    let ask = |a: &str, b: &str| sol(a, b, &LOTS, cure, true).0;
    let said = ask(&plain, &oily);
    // The networks are the same, and only the films differ.
    assert_eq!(text(&said, "payload.verdict"), "equal");
    assert_eq!(text(&said, "payload.dry_film.more_in"), "B");
    assert_eq!(text(&said, "payload.dry_film.additives.B.oil"), "0.0895");
    let none = said.at("payload.dry_film.additives.A").cloned();
    assert_eq!(none, Some(Value::Object(Vec::new())));
    loose_in(&said, "A", [122.1, 0.0, 0.0]);
    loose_in(&said, "B", [122.1, 12.0, 0.0]);
    let percent = |side: &str, end: &str| {
        let share = text(&said, &format!("payload.dry_film.loose_share.{side}.{end}"));
        format!("{:.2}", 100.0 * share.parse::<f64>().unwrap())
    };
    let sentence = format!(
        " In the whole dry film, additives and fillers included, recipe B keeps more loose material: {} to {}% against {} to {}%.",
        percent("B", "lo"),
        percent("B", "hi"),
        percent("A", "lo"),
        percent("A", "hi")
    );
    let answer = text(&said, "payload.answer");
    assert!(answer.ends_with(&sentence), "{sentence}: {answer}");
    let swapped = ask(&oily, &plain);
    assert_eq!(text(&swapped, "payload.dry_film.more_in"), "A");
    assert!(text(&swapped, "payload.answer").contains("recipe A keeps more loose material"));

    // A filler takes up a part of the film. Here the ranges overlap, so nothing is said about the order.
    let said = ask(&plain, &filled);
    assert_eq!(said.at("payload.dry_film.more_in"), Some(&Value::Null));
    assert!(!text(&said, "payload.answer").contains("loose material"));
    loose_in(&said, "B", [122.1, 0.0, 30.0]);
    assert_eq!(text(&said, "payload.dry_film.solids.B.chalk"), "0.1972");
    let most =
        |side: &str| text(&said, &format!("payload.dry_film.loose_share.{side}.hi")).to_owned();
    assert!(most("B") < most("A"), "{} {}", most("B"), most("A"));

    // A solvent is gone and changes no share.
    let said = ask(&plain, &thinned);
    let shares = ["A", "B"].map(|side| said.at(&format!("payload.dry_film.loose_share.{side}")));
    assert!(shares[0].is_some() && shares[0] == shares[1], "{shares:?}");
    // 40 g beside a dry film of 122.1 g.
    let gone = "payload.dry_film.evaporated.B.thinner";
    assert_eq!(text(&said, gone), "0.3276");
    loose_in(&said, "B", [122.1, 0.0, 0.0]);

    // The networks alone can settle it too.
    let [well, badly] = ["A:0.99,1", "B:0.8,0.85"];
    let cured = [&COATING[..], &["--conversion", well, "--conversion", badly]].concat();
    let line = json_of(&["compare", "sol", &plain, &filled], &cured);
    let said = parsed(&line);
    assert_eq!(text(&said, "payload.verdict"), "B_higher");
    assert_eq!(text(&said, "payload.dry_film.more_in"), "B");
    let answer = text(&said, "payload.answer");
    assert!(
        answer.contains(" recipe B keeps more loose material"),
        "{answer}"
    );
    loose_in(&said, "B", [122.1, 0.0, 30.0]);

    // Without a network nothing holds the filler, so both films are loose as a whole.
    let said = sol(&plain, &filled, &LOTS, "0.3,0.3", true).0;
    for side in ["A", "B"] {
        for end in ["lo", "hi"] {
            let share = format!("payload.dry_film.loose_share.{side}.{end}");
            assert_eq!(text(&said, &share), "1.0000");
        }
    }
    assert_eq!(said.at("payload.dry_film.more_in"), Some(&Value::Null));
    assert!(!text(&said, "payload.answer").contains("loose material"));
}

/// The recipe file says what leaves the film, and the role says what the rest is.
#[test]
fn volatile_and_role_decide_what_is_loose() {
    let dir = scratch("sol-volatile");
    let plain = coating(&dir, 400, 1);
    let ask = |b: &str| sol(&plain, b, &LOTS, "0.95,0.99", true).0;
    let share = |said: &Value, kind: &str, name: &str| {
        text(said, &format!("payload.dry_film.{kind}.B.{name}")).to_owned()
    };

    let oil = "{ name = \"oil\", role = \"plasticizer\", volatile = true, smiles = \"CCCCOC(=O)CCCCC(=O)OCCCC\", amount = \"12\" }";
    let said = ask(&also(&plain, "gone.toml", oil));
    assert_eq!(share(&said, "evaporated", "oil"), "0.0983");
    loose_in(&said, "B", [122.1, 0.0, 0.0]);
    assert_eq!(said.at("payload.dry_film.more_in"), Some(&Value::Null));

    let thinner = "{ name = \"thinner\", role = \"solvent\", volatile = false, smiles = \"CCCCOC(C)=O\", amount = \"40\" }";
    let said = ask(&also(&plain, "stuck.toml", thinner));
    assert_eq!(share(&said, "additives", "thinner"), "0.2468");
    loose_in(&said, "B", [122.1, 40.0, 0.0]);
    assert_eq!(text(&said, "payload.dry_film.more_in"), "B");

    let slots = [
        ("foamer", "surfactant", "2", "additives", "0.0133"),
        ("tin", "catalyst", "1", "additives", "0.0067"),
        ("beads", "pcm_capsule", "20", "solids", "0.1332"),
        ("binder", "matrix", "5", "solids", "0.0333"),
    ];
    let lines = slots.map(|(name, role, amount, ..)| {
        let grade = grade(name);
        format!("{{ name = \"{name}\", role = \"{role}\", {grade}, amount = \"{amount}\" }}")
    });
    let said = ask(&also(&plain, "roles.toml", &lines.join(",\n  ")));
    for (name, _, _, kind, part) in slots {
        assert_eq!(share(&said, kind, name), part, "{name}");
    }
    loose_in(&said, "B", [122.1, 3.0, 25.0]);
}

/// The coating of the plan, with its solvent and its catalyst, and the same with a plasticizer. The sol fraction cannot tell
/// them apart.
#[test]
fn the_coating_of_the_plan_is_looser_with_a_plasticizer() {
    let dir = scratch("sol-plan");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let recipe = "crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml";
    let plan = dir.join("plan.toml");
    std::fs::copy(root.join(recipe), &plan).unwrap();
    let plan = plan.to_str().unwrap();
    let oil = "{ name = \"oil\", role = \"plasticizer\", smiles = \"CCCCOC(=O)CCCCC(=O)OCCCC\", amount = \"12\" }";
    let soft = also(plan, "soft.toml", oil);
    let groups = ["polyester_diol=2", "triol=3", "hdi_trimer=3"];
    let (said, _) = sol_of(groups, plan, &soft, &[], "0.95,0.99", true);
    assert_eq!(text(&said, "payload.verdict"), "not_separated");
    assert_eq!(text(&said, "payload.dry_film.more_in"), "B");
    let answer = text(&said, "payload.answer");
    assert!(
        answer.contains(" recipe B keeps more loose material"),
        "{answer}"
    );
    // 80 g of polyols, 0.06 g of water and the trimer for index 105. The catalyst weighs 0.05 g.
    let groups = (70.0 * 112.0 + 10.0 * 330.0) / 56105.0 + 2.0 * 0.06 / 18.015;
    let reactive = 80.06 + groups * 1.05 * 4201.7 / 21.8;
    loose_in(&said, "A", [reactive, 0.05, 0.0]);
    loose_in(&said, "B", [reactive, 12.05, 0.0]);
}

/// Below the gel point both sol fractions are 1, and an exact conversion there answers the question.
#[test]
fn a_conversion_that_leaves_both_ungelled_settles_a_tie() {
    let dir = scratch("sol-tie");
    let [a, b] = [400, 402].map(|iso_tenths| coating(&dir, iso_tenths, 1));
    let (open, case) = sol(&a, &b, &[], "0.5,0.9", true);
    assert_eq!(text(&open, "payload.verdict"), "not_separated");
    let (ok, judged) = oracle(&case);
    assert!(ok, "{judged}");
    let advice = text(&open, "payload.advice");
    assert!(
        advice.starts_with("Measure A+B:conversion: both are the same if it is 0."),
        "{advice}"
    );
    let first = "payload.assays.0";
    assert_eq!(text(&open, &format!("{first}.assay")), "A+B:conversion");
    let part = format!("{first}.settles_when.0");
    assert_eq!(text(&open, &format!("{part}.higher")), "neither");
    let limit = text(&open, &format!("{part}.range.exact_hi"));
    let (measured, _) = sol(&a, &b, &[], &format!("{limit},{limit}"), true);
    assert_eq!(text(&measured, "payload.verdict"), "equal");

    // The search must notice a tie that is hidden, and one that is claimed for the whole range.
    let hidden = case
        .replacen("\"could_settle\":true", "\"could_settle\":false", 1)
        .replacen(
            &format!(
                "\"open_share_of_range\":\"{}\"",
                text(&open, &format!("{first}.open_share_of_range"))
            ),
            "\"open_share_of_range\":\"0.0000\"",
            1,
        );
    let claimed = case.replacen(
        &format!("\"exact_hi\":\"{limit}\""),
        "\"exact_hi\":\"9/10\"",
        1,
    );
    for planted in [hidden, claimed] {
        assert_ne!(planted, case);
        let (ok, judged) = oracle(&planted);
        assert!(
            !ok && judged.contains("settle it"),
            "a planted error passed: {judged}"
        );
    }
}

#[test]
fn one_recipe_in_two_batch_sizes_is_equal() {
    let dir = scratch("sol-batch");
    let [small, large] = [1, 2].map(|times| coating(&dir, 400, times));
    let mut cases = String::new();
    for cure in ["0.95,0.95", "0.94,0.97"] {
        let (same, case) = sol(&small, &large, &LOTS, cure, true);
        assert_eq!(text(&same, "payload.verdict"), "equal", "{same:?}");
        assert_eq!(text(&same, "payload.difference.bounds.lo"), "0.0000");
        assert_eq!(text(&same, "payload.difference.bounds.hi"), "0.0000");
        cases.push_str(&case);
        // Planted error: the batch size counts, so the question stays open.
        let planted = case.replacen("\"verdict\":\"equal\"", "\"verdict\":\"undecided\"", 1);
        assert_ne!(planted, case);
        let (ok, judged) = oracle(&planted);
        assert!(
            !ok && judged.contains("both files hold one recipe"),
            "a planted error passed: {judged}"
        );
    }
    let (ok, judged) = oracle(&cases);
    assert!(ok, "{judged}");
}

#[test]
fn a_measurement_in_the_stated_part_settles_the_sol_question() {
    let dir = scratch("sol-advice");
    let [lean, rich] = two_lean(&dir);
    // One lot of everything, but each batch was cured on its own.
    let (open, _) = sol(&lean, &rich, &LOTS, "0.94,0.97", false);
    assert_eq!(text(&open, "payload.verdict"), "not_separated");
    let assays = open.at("payload.assays").and_then(Value::as_array).unwrap();
    let mut followed = 0;
    for assay in assays {
        let name = text(assay, "assay");
        let Some(side) = name.strip_suffix(":conversion") else {
            continue;
        };
        for part in assay.at("settles_when").and_then(Value::as_array).unwrap() {
            for end in ["range.exact_lo", "range.exact_hi"] {
                let value = text(part, end);
                let measured = format!("{side}:{value},{value}");
                let other = if side == "A" { "B" } else { "A" };
                let rest = format!("{other}:0.94,0.97");
                let mut args = vec!["compare", "sol", &lean, &rich];
                args.extend(COATING);
                args.extend(["--conversion", &measured, "--conversion", &rest]);
                for slot in LOTS {
                    args.extend(["--shared", slot]);
                }
                let after = answer(&args);
                let expected = format!("{}_higher", text(part, "higher"));
                assert_eq!(text(&after, "payload.verdict"), expected, "{measured}");
                followed += 1;
            }
        }
    }
    assert!(followed > 0, "no conversion could settle it: {open:?}");
}

#[test]
fn sol_agrees_with_the_separate_search_on_random_pairs() {
    const SEED: u64 = 89_146_880_592_289;
    let started = Instant::now();
    let dir = scratch("sol-random");
    let mut draw = Draw(SEED);
    // For the changed questions, so that the pairs above stay the same.
    let mut other = Draw(SEED + 1);
    let mut revision = None;
    let mut cases = String::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for index in 0..24 {
        let ranges = [[1080, 60], [3200, 200], [212, 10]].map(|[base, wide]| {
            let lo = base + draw.below(wide);
            [lo, lo + draw.below(wide)]
        });
        let masses = [Masses::random(&mut draw), Masses::random(&mut draw)];
        let save = |set: &str, ranges: Ranges| {
            [0, 1].map(|i| masses[i].save(&dir, &format!("{index}-{set}-{i}.toml"), ranges))
        };
        let [a, b] = save("stated", ranges);
        let shared: Vec<&str> = LOTS.into_iter().filter(|_| draw.below(3) > 0).collect();
        let lo = 900 + draw.below(90);
        let cure = format!("0.{lo},0.{}", lo + draw.below(1000 - lo));
        let same = draw.below(3) > 0;
        let (envelope, case) = sol(&a, &b, &shared, &cure, same);
        let verdict = text(&envelope, "payload.verdict").to_owned();
        cases.push_str(&case);
        if index % 2 == 0 {
            // Swapping the files turns the answer round.
            let (swapped, case) = sol(&b, &a, &shared, &cure, same);
            let back = text(&swapped, "payload.verdict");
            assert_eq!(back, turned(&verdict), "{a} {b} {shared:?} {cure} {same}");
            cases.push_str(&case);
        } else {
            // Narrowing one range never turns a settled question into an open one.
            let mut narrower = ranges;
            let [lo, hi] = &mut narrower[other.below(3) as usize];
            *lo += other.below(*hi - *lo + 1);
            *hi -= other.below(*hi - *lo + 1);
            let [a, b] = save("narrow", narrower);
            let (narrow, case) = sol(&a, &b, &shared, &cure, same);
            if verdict.ends_with("_higher") {
                let now = text(&narrow, "payload.verdict");
                assert_eq!(now, verdict, "{a} {b} {shared:?} {cure} {same}");
            }
            cases.push_str(&case);
        }
        revision = Some(text(&envelope, "git_rev").to_owned());
        *seen.entry(verdict).or_default() += 1;
    }
    println!("sol verdicts: {seen:?}");
    let (ok, judged) = oracle(&cases);
    assert!(ok, "{judged}");
    assert!(
        seen.contains_key("not_separated") && seen.len() > 1,
        "{seen:?}"
    );
    assert!(seen.get("undecided").copied().unwrap_or(0) <= 2, "{seen:?}");
    common::Line {
        bead: "FW-51.11",
        stage: "compare-sol-properties",
        detail: format!(
            "\"pairs\":24,\"changed_pairs\":24,\"verdicts\":{}",
            json::string(&format!("{seen:?}"))
        ),
        inputs: format!("{{\"seed\":{SEED}}}"),
        outcome: "PASS",
        refusal: None,
        git_rev: revision.as_deref(),
        elapsed_ms: started.elapsed().as_millis(),
    }
    .print();
}

#[test]
fn sol_comparisons_that_lack_a_fact_are_refused() {
    let dir = scratch("sol-refused");
    let [a, b] = two_indices(&dir);
    let refused = |more: &[&str]| -> (String, String) {
        let (exit, said) = fchem(&[&["compare", "sol", &a, &b][..], more].concat());
        assert_ne!(exit, 0, "{more:?}");
        (
            text(&said, "refusal.code").to_owned(),
            text(&said, "refusal.what").to_owned(),
        )
    };
    let with = |more: &[&'static str]| [&COATING[..], more].concat();
    let (code, what) = refused(&with(&[]));
    assert_eq!(code, "FCHEM-ID-MISSING-AXIS");
    assert!(what.contains("no conversion"), "{what}");
    let (code, _) = refused(&with(&["--conversion", "A:0.9,1"]));
    assert_eq!(code, "FCHEM-ID-MISSING-AXIS");
    let (code, _) = refused(&with(&["--conversion", "0.95"]));
    assert_eq!(code, "FCHEM-CLM-UNSTATED-UNCERTAINTY");
    for impossible in ["0.95,1.01", "0,0.5"] {
        let (_, what) = refused(&with(&["--conversion", impossible]));
        assert!(what.contains("above 0 and not above 1"), "{what}");
    }
    let (_, what) = refused(&with(&["--conversion", "0.9,1", "--conversion", "B:0.8,1"]));
    assert!(what.contains("a second range"), "{what}");
    let two = ["--conversion", "A:0.9,1", "--conversion", "B:0.8,1"];
    let (_, what) = refused(&with(&[&two[..], &["--same-conversion"]].concat()));
    assert!(what.contains("one range for both"), "{what}");
    let (_, what) = refused(&[&COATING[..6], &["--conversion", "0.9,1"]].concat());
    assert!(what.contains("water takes part"), "{what}");
    let (_, what) = refused(&[&COATING[2..], &["--conversion", "0.9,1"]].concat());
    assert!(what.contains("how many groups"), "{what}");
}

#[test]
fn ungelled_coatings_have_equal_sol_and_full_cure_leaves_the_excess() {
    let dir = scratch("sol-ends");
    let [lean, rich] = two_indices(&dir);
    let (early, first) = sol(&lean, &rich, &LOTS, "0.2,0.4", true);
    assert_eq!(text(&early, "payload.verdict"), "equal");
    for side in ["A", "B"] {
        for end in ["lo", "hi"] {
            assert_eq!(
                text(&early, &format!("payload.ranges.{side}.{end}")),
                "1.0000"
            );
        }
    }
    let (full, second) = sol(&lean, &rich, &LOTS, "1,1", true);
    let stated = full.at("payload.stated_as_one_value").unwrap();
    assert!(format!("{stated:?}").contains("A+B:conversion"));
    let (ok, judged) = oracle(&[first, second].concat());
    assert!(ok, "{judged}");
}

/// One slot with two assays, and one whose assay is the inverse of what the search divides.
#[test]
fn sol_with_acids_and_an_equivalent_weight() {
    let dir = scratch("sol-polyester");
    let mut draw = Draw(0x5118_2026_1222);
    let mut cases = String::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for index in 0..16 {
        let ranges = polyester_ranges(&mut draw);
        let [a, b] = ["a", "b"].map(|side| {
            let path = dir.join(format!("{index}-{side}.toml"));
            std::fs::write(&path, polyester_recipe(&mut draw, &ranges)).unwrap();
            path.to_str().unwrap().to_owned()
        });
        // Mostly one lot of everything, and at times a conversion known to a tenth of a percent.
        let lots = ["polyester", "extender", "iso"];
        let shared: Vec<&str> = lots.into_iter().filter(|_| draw.below(4) > 0).collect();
        let lo = 900 + draw.below(80);
        let cure = format!("0.{lo},0.{}", lo + [1, 5, 15][draw.below(3) as usize]);
        let groups = ["polyester=2", "extender=3", "iso=3"];
        let (envelope, case) = sol_of(groups, &a, &b, &shared, &cure, draw.below(4) > 0);
        *seen
            .entry(text(&envelope, "payload.verdict").to_owned())
            .or_default() += 1;
        cases.push_str(&case);
    }
    println!("sol verdicts with acids: {seen:?}");
    let (ok, judged) = oracle(&cases);
    assert!(ok, "{judged}");
    assert!(
        seen.contains_key("not_separated") && seen.len() > 1,
        "{seen:?}"
    );
}

/// The search divides the inverse of an equivalent weight, so the printed limits come from a conversion that can go wrong.
/// The recipes above never depend on it. These two differ by 0.4 g of isocyanate and have a lot of extender each.
#[test]
fn an_exact_equivalent_weight_can_settle_the_sol_order() {
    let dir = scratch("sol-weight");
    let ranges = [["110", "111"], ["1", "2"], ["44", "46"], ["21.6", "21.8"]]
        .map(|ends| ends.map(str::to_owned));
    let [a, b] = [("a", "55"), ("b", "55.4")].map(|(name, iso)| {
        let path = dir.join(format!("{name}.toml"));
        std::fs::write(&path, polyester_text(&ranges, ["94", "4.8", "0.1", iso])).unwrap();
        path.to_str().unwrap().to_owned()
    });
    let groups = ["polyester=2", "extender=3", "iso=3"];
    let lots = ["polyester", "iso"];
    let (open, case) = sol_of(groups, &a, &b, &lots, "0.95,0.95", true);
    assert_eq!(text(&open, "payload.verdict"), "not_separated");
    // More groups per gram of extender leave more of them without isocyanate: a low weight for A, a high one for B.
    let assays = open.at("payload.assays").and_then(Value::as_array).unwrap();
    for (name, end) in [("A:", "range.exact_lo"), ("B:", "range.exact_hi")] {
        let assay = assays
            .iter()
            .find(|x| text(x, "assay") == format!("{name}extender equivalent weight"))
            .unwrap_or_else(|| panic!("{open:?}"));
        let parts = assay.at("settles_when").and_then(Value::as_array).unwrap();
        assert_eq!(parts.len(), 1, "{assay:?}");
        assert_eq!(text(&parts[0], "higher"), "A", "{assay:?}");
        let limit = if end.ends_with("lo") { "44" } else { "46" };
        assert_eq!(text(&parts[0], end), limit, "{assay:?}");
    }
    let (ok, judged) = oracle(&case);
    assert!(ok, "{judged}");
}

#[test]
fn one_recipe_against_itself_is_equal_only_if_nothing_can_differ() {
    let dir = scratch("sol-itself");
    let [lean, _] = two_indices(&dir);
    let (same, first) = sol(&lean, &lean, &LOTS, "0.95,0.95", false);
    assert_eq!(text(&same, "payload.verdict"), "equal");
    let (lots, second) = sol(&lean, &lean, &["diol", "triol"], "0.95,0.95", false);
    assert_eq!(text(&lots, "payload.verdict"), "not_separated");
    let (cures, third) = sol(&lean, &lean, &LOTS, "0.95,0.96", false);
    assert_eq!(text(&cures, "payload.verdict"), "not_separated");
    let (ok, judged) = oracle(&[first, second, third].concat());
    assert!(ok, "{judged}");
}

#[test]
fn ranges_that_share_nothing_are_never_said_to_overlap_once_the_order_is_settled() {
    let dir = scratch("sol-overlap");
    let [lean, rich] = two_indices(&dir);
    // Far apart, then closer together than the printed bounds are tight.
    for conversion in [
        ["A:0.8,0.81", "B:0.98,0.99"],
        ["A:0.95,0.95", "B:0.95,0.95"],
    ] {
        let mut args = vec!["compare", "sol", &lean, &rich];
        args.extend(COATING);
        for range in conversion {
            args.extend(["--conversion", range]);
        }
        let apart = answer(&args);
        let separated = text(&apart, "payload.verdict").ends_with("_higher");
        let overlap = apart.at("payload.ranges_overlap").unwrap();
        assert_eq!(*overlap, Value::Bool(!separated), "{apart:?}");
        assert!(
            !text(&apart, "payload.answer").contains("separate ranges overlap"),
            "{apart:?}"
        );
    }
}

/// fc-bd-001-7484a: a mistyped slot was told only to name an isocyanate or active-hydrogen slot, not which ones.
#[test]
fn a_mistyped_slot_is_told_the_slot_names() {
    let dir = scratch("slot-names");
    let a = save(&dir, "a.toml", &worked("39.0"));
    let b = save(&dir, "b.toml", &worked("38.8"));
    let gel = |polyol: &str| {
        let args = ["compare", "gel", &a, &b, "--functionality", polyol];
        fchem(&[&args[..], &["--functionality", "iso=3"]].concat())
    };
    let (exit, near) = gel("polyl=2");
    assert_eq!(
        (exit, text(&near, "refusal.code")),
        (1, "FCHEM-IO-SCHEMA-INVALID")
    );
    assert!(text(&near, "refusal.what").contains("\"polyl\""));
    assert_eq!(text(&near, "refusal.fix"), "Did you mean polyol?");
    let (exit, far) = gel("xyz=2");
    assert_eq!(exit, 1, "{far:?}");
    let fix = text(&far, "refusal.fix");
    assert!(
        fix.starts_with("Name a slot with an isocyanate or active-hydrogen assay: "),
        "{fix}"
    );
    assert!(fix.contains("iso") && fix.contains("polyol"), "{fix}");
    assert_eq!(gel("polyol=2").0, 0);
}
