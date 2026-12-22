//! FW-51.10 and FW-51.11: `fchem compare`, against hand arithmetic, against its own symmetries on 2,000 random pairs,
//! and against a separate brute-force search in Python.
//!
//! `docs/delivery/FW-51/compare_oracle.py` shares no code with fchem. The tests need `python3`.
#![forbid(unsafe_code)]

mod common;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use fchem_cli::json::{self, Value};
use fchem_elements::Rational;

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

fn fchem(args: &[&str]) -> (u8, Value) {
    let reply = run(args);
    (reply.exit, parsed(&reply.stdout))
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
    child
        .stdin
        .take()
        .unwrap()
        .write_all(cases.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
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
    reply.stdout.trim_end().to_owned()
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
        // It ranks nothing it has no licence for, and gives no odds.
        let said = reply.stdout.to_lowercase();
        assert!(!said.contains("rankgrant"), "{said}");
        assert_eq!(
            said.matches("probab").count(),
            said.matches("not a probability").count(),
            "{said}"
        );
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
            assert_eq!(Compared::new(&a, &a, &LOTS).verdict(), "equal", "{context}");
            // Swapping the files turns the answer round.
            let swapped = Compared::new(&b, &a, &some);
            let turned = match partly.verdict() {
                "A_higher" => "B_higher",
                "B_higher" => "A_higher",
                same => same,
            };
            assert_eq!(swapped.verdict(), turned, "{context}");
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

    fn check(&self, set: &str) {
        const PAIRS: usize = 24;
        let started = Instant::now();
        let dir = scratch(&format!("wider-{}-{set}", self.verb));
        let mut draw = Draw(self.seed);
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        let mut cases = String::new();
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
                "\"verb\":\"{}\",\"set\":\"{set}\",\"pairs\":{PAIRS},\"verdicts\":{}",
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
    }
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
    let (polyester, extender) = (92 + draw.below(6), tenths(45 + draw.below(6)));
    let (water, iso) = (tenths(draw.below(3)), tenths(570 + draw.below(60)));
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
    ];
    for (right, wrong, complaint) in planted {
        assert!(honest.contains(right), "{right} is not in {honest}");
        let (ok, said) = oracle(&honest.replacen(right, wrong, 1));
        assert!(!ok && said.contains(complaint), "{wrong} passed: {said}");
    }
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
    let runs = [
        (&a, &b, None, "not_separated"),
        (&a, &b, Some("iso"), "A_higher"),
        (&coating, &other, None, "not_separated"),
    ];
    for (a, b, shared, verdict) in runs {
        let mut args = vec!["compare", "index", a, b];
        if let Some(slot) = shared {
            args.extend(["--shared", slot]);
        }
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
        let bound = |end: &str| text(&envelope, &format!("payload.difference.bounds.{end}"));
        common::Line {
            bead: "FW-51.11",
            stage: "compare-e2e",
            detail: format!(
                "\"verdict\":{},\"difference\":{}",
                json::string(verdict),
                json::strings(&[bound("exact_lo"), bound("exact_hi")])
            ),
            inputs: format!(
                "{{\"arguments\":{}}}",
                json::string(text(&envelope, "inputs_blake3"))
            ),
            outcome: "PASS",
            refusal: None,
            git_rev: envelope.at("git_rev").and_then(Value::as_str),
            elapsed_ms,
        }
        .print();
    }
}
