//! BD-041.01 and BD-041.02: the `fchem.recipe.v1` reader, `FormulationSpec`/`ExactRecipe`, the derived commanded
//! bases and `FormulationId`.
//!
//! What green does NOT prove: that the illustrative recipes describe any real product, that the datasheet numbers are
//! true, that the reader accepts every valid TOML document (it reads a strict subset), or that a compiled recipe is
//! admitted (`admitted()` is false; `fchem-admit` decides).

mod support;

use fchem_elements::Rational as R;
use fchem_formulation::basis::{FEED, SOLIDS};
use fchem_formulation::recipe::toml;
use fchem_formulation::*;
use std::time::Instant;
use support::{Log, fixture, q};

const COATING: &str = "recipes/illustrative-2k-pu-a.toml";
const FOAM: &str = "recipes/illustrative-visco-pcm-b.toml";

fn compile(text: &str) -> Result<CompiledRecipe, FormulationRefusal> {
    RecipeDecl::from_toml(text)?.compile()
}

/// `text` with the first occurrence of `from` replaced; the fixture must contain `from`.
fn mutate(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "fixture lacks {from:?}");
    text.replacen(from, to, 1)
}

fn coating_dose() -> R {
    R::new(87151535349, 2098471270).unwrap()
}

#[test]
fn the_coating_fixture_compiles_to_exact_commanded_bases() {
    let started = Instant::now();
    let mut log = Log::new("recipe_coating.jsonl", "BD-041.01");
    let text = fixture(COATING);
    let compiled = compile(&text).unwrap();
    let spec = &compiled.spec;
    assert_eq!(spec.entry_basis(), &BasisDecl::MassGrams);
    assert_eq!(
        spec.amounts()["hdi_trimer"],
        coating_dose(),
        "from_index resolved exactly at the nominals"
    );
    let a_total = q("120.11");
    let feed_total = a_total.checked_add(coating_dose()).unwrap();
    assert_eq!(spec.basis_total(FEED), Some(feed_total));
    let feed = spec.basis(FEED).unwrap();
    assert_eq!(
        feed.fractions()["polyester_diol"],
        q("70").checked_div(feed_total).unwrap()
    );
    let sum = feed
        .fractions()
        .values()
        .try_fold(R::ZERO, |acc, v| acc.checked_add(*v))
        .unwrap();
    assert_eq!(sum, R::ONE, "feed closes exactly");
    let package_a = spec.basis("package-A").unwrap();
    assert_eq!(
        package_a.fractions()["triol"],
        q("10").checked_div(a_total).unwrap()
    );
    assert_eq!(
        spec.basis("package-B").unwrap().fractions()["hdi_trimer"],
        R::ONE
    );
    let solids = spec.basis(SOLIDS).unwrap();
    assert!(
        !solids.fractions().contains_key("solvent"),
        "the solvent leaves the film"
    );
    assert_eq!(
        spec.basis_total(SOLIDS),
        Some(feed_total.checked_sub(q("40")).unwrap())
    );
    assert_eq!(
        spec.derived().len(),
        4,
        "feed, package-A, package-B, solids"
    );
    assert!(spec.steps().iter().all(|step| !step.relation.is_empty()));
    assert!(
        !spec.receipts().is_empty()
            && spec
                .receipts()
                .iter()
                .all(|r| r.convention.id == "PU-CONV-1")
    );
    assert_eq!(compiled.route.as_ref().unwrap().ops().len(), 5);
    let candidate = compiled.candidate().unwrap();
    assert_eq!(
        (candidate.formulation(), candidate.architecture()),
        (spec.id(), None)
    );
    assert!(!compiled.admitted());
    log.case(
        "formulation/recipe/coating",
        &text,
        true,
        None,
        &spec.id().display(),
        started,
    );
    log.emit();
}

#[test]
fn the_foam_fixture_compiles_on_a_pphp_entry_basis() {
    let compiled = compile(&fixture(FOAM)).unwrap();
    let spec = &compiled.spec;
    assert!(matches!(spec.entry_basis(), BasisDecl::Pphp { reference } if reference.len() == 2));
    let pmdi = R::new(1434706003860957, 31374455730100).unwrap();
    assert_eq!(spec.amounts()["pmdi"], pmdi, "45.7285 pphp exactly");
    assert_eq!(
        spec.basis_total(FEED),
        Some(q("118.6").checked_add(pmdi).unwrap())
    );
    assert_eq!(
        spec.derived().len(),
        1,
        "no packages and no volatile slot: feed only"
    );
    assert_eq!(
        compiled.core_fractions["mpcm"].input().nominal(),
        Some(q("0.85"))
    );
}

// A dry, illustrative recipe. At 42.017% NCO the PU-CONV-1 equivalent weight of
// the isocyanate is exactly 100 g/eq. The extender nominal is deliberately off centre.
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

#[test]
fn equivalent_weight_nominal_doses_once_and_keeps_both_index_endpoints() {
    let started = Instant::now();
    let compiled = compile(EXTENDER).unwrap();
    // 44.25/44.25 = 1 equivalent. At that fixed dose the achieved index is
    // 100 * EW / 44.25, increasing with EW, unlike the active-H demand.
    assert_eq!(compiled.spec.amounts()["iso"], q("100"));
    assert_eq!(
        compiled.achieved_index_nominal.as_ref().unwrap().value,
        RationalInterval::point(q("100"))
    );
    let index = compiled.achieved_index_range.as_ref().unwrap().value;
    assert_eq!(index.lo(), R::new(17_600, 177).unwrap());
    assert_eq!(index.hi(), R::new(18_400, 177).unwrap());
    let input = compiled.pu_range.as_ref().unwrap().additional_active_h[0]
        .equivalent_weight
        .input();
    assert_eq!(input.nominal(), Some(q("44.25")));
    assert_eq!(
        input.bounds(),
        RationalInterval::new(q("44"), q("46")).unwrap()
    );
    assert!(!compiled.admitted());
    for (nominal, denominator) in [("44", 44), ("46", 46)] {
        let at_edge = compile(&mutate(
            EXTENDER,
            "nominal = 44.25",
            &format!("nominal = {nominal}"),
        ))
        .unwrap();
        assert_eq!(
            at_edge.spec.amounts()["iso"],
            R::new(4425, denominator).unwrap()
        );
    }
    let mut log = Log::new("recipe_eq_weight.jsonl", "BD-041.01");
    log.case(
        "formulation/recipe/eq-weight",
        EXTENDER,
        true,
        None,
        &index.to_string(),
        started,
    );
    log.emit();
}

#[test]
fn equivalent_weight_requires_a_labelled_in_range_nominal_for_the_index() {
    let unlabelled = mutate(EXTENDER, ", eq_weight_nominal = 44.25", "");
    let missing = compile(&unlabelled).unwrap_err();
    assert_eq!(missing.code.as_str(), "FCHEM-CLM-UNSTATED-UNCERTAINTY");
    assert!(missing.next_actions[0].contains("eq_weight_nominal"));
    let shorthand = mutate(EXTENDER, "eq_weight_nominal", "nominal");
    let refused = RecipeDecl::from_toml(&shorthand).unwrap_err();
    assert_eq!(refused.code.as_str(), "FCHEM-ID-COMPOSITION-UNCLOSED");
    assert!(refused.reason.contains("eq_weight_nominal"));

    // A file with no target index may still describe a range without a nominal.
    let no_index = mutate(
        &unlabelled,
        "target_index = { value = \"100\", count_water = true, count_amines = true }\n",
        "",
    );
    let batch = compile(&mutate(&no_index, "\"from_index\"", "\"100\"")).unwrap();
    assert!(batch.achieved_index_nominal.is_none());
    let input = batch.cards["extender"].equivalent_weight().unwrap().input();
    assert_eq!(input.nominal(), None);
    assert_eq!(
        input.bounds(),
        RationalInterval::new(q("44"), q("46")).unwrap()
    );

    for bad in [
        "eq_weight_nominal = 44.25",
        "eq_weight = \"44.25\", eq_weight_nominal = 44.25",
        "eq_weight = [44, 46], eq_weight_nominal = 43.999",
        "eq_weight = [44, 46], eq_weight_nominal = 46.001",
        "eq_weight = [44, 46], eq_weight_nominal = \"44.25\"",
        "eq_weight = [44, 46], eq_weight_nominal = 44.25, nominal = 44.25",
    ] {
        let text = mutate(
            EXTENDER,
            "eq_weight = [44, 46], eq_weight_nominal = 44.25",
            bad,
        );
        let err = RecipeDecl::from_toml(&text).unwrap_err();
        assert_eq!(
            err.code.as_str(),
            "FCHEM-ID-COMPOSITION-UNCLOSED",
            "{bad}: {err}"
        );
    }
}

#[test]
fn existing_recipe_ids_still_match_their_weighings() {
    // Independently recorded in tests/data/weighings/illustrative-2k-pu-a.toml
    // and docs/examples/recipe_foam_balance.toml, respectively.
    for (recipe, expected) in [
        (
            COATING,
            "fchem:formulation:8b4c185efa68bbbb8975f39cd32438d4950eb8e15b9d28e358a9659f9d5e8eca",
        ),
        (
            FOAM,
            "fchem:formulation:6374108c27a0e5ca12311991a837a8b00aaf19a712ce106464a5b9ff5bbd3a40",
        ),
    ] {
        assert_eq!(
            compile(&fixture(recipe)).unwrap().spec.id().display(),
            expected,
            "{recipe}"
        );
    }
}

#[test]
fn the_strict_reader_refuses_and_never_repairs() {
    let started = Instant::now();
    let mut log = Log::new("recipe_reader_refusals.jsonl", "BD-041.01");
    let text = fixture(COATING);
    let unclosed = "FCHEM-ID-COMPOSITION-UNCLOSED";
    let missing = "FCHEM-ID-MISSING-AXIS";
    let unstated = "FCHEM-CLM-UNSTATED-UNCERTAINTY";
    let cases: [(&str, &str, &str); 22] = [
        (
            "schema = \"fchem.recipe.v1\"\n",
            "schema = \"fchem.recipe.v1\"\nflavour = \"x\"\n",
            unclosed,
        ),
        ("values = \"illustrative\"\n", "", missing),
        (
            "conversions = \"PU-CONV-1\"",
            "conversions = \"PU-CONV-2\"",
            missing,
        ),
        ("amount = \"70\"", "amount = 70", unclosed),
        ("nominal = 112", "nominal = 120", unclosed),
        (", nominal = 112", "", unstated),
        (
            "smiles = \"CCCCOC(C)=O\"",
            "smiles = \"CCCCOC(C)=O\", grade = \"X\"",
            unclosed,
        ),
        ("role = \"solvent\"", "role = \"thinner\"", unclosed),
        ("name = \"triol\"", "name = \"polyester_diol\"", unclosed),
        ("\"cure 30 min 353 K\"", "\"bake 30 min 353 K\"", unclosed),
        ("tier = \"T-OPEN\"", "tier = \"T-OPENISH\"", unclosed),
        (", spec_revision = \"illustrative-r1\"", "", missing),
        ("spec = \"blake3:", "spec = \"sha256:", missing),
        (
            "target_index = { value = \"105\", count_water = true }\n",
            "",
            missing,
        ),
        (
            "  { name = \"water\"",
            "  { name = \"filler\", role = \"filler\", amount = \"1\" },\n  { name = \"water\"",
            missing,
        ),
        ("amount = \"0.05\"", "amount = \"from_index\"", unclosed),
        ("package = \"A\"", "package = \" \"", unclosed),
        (
            "target_index = { value = \"105\"",
            "target_index = { value = 105",
            unclosed,
        ),
        // fc-bd-001-ftm27: an NCO:OH ratio in place of the index, as a decimal or a fraction, and an index of 0.
        (
            "target_index = { value = \"105\"",
            "target_index = { value = \"1.05\"",
            unclosed,
        ),
        (
            "target_index = { value = \"105\"",
            "target_index = { value = \"21/20\"",
            unclosed,
        ),
        (
            "target_index = { value = \"105\"",
            "target_index = { value = \"0\"",
            unclosed,
        ),
        (
            "entry_basis = \"mass_g\"",
            "entry_basis = \"moles\"",
            missing,
        ),
    ];
    for (from, to, code) in cases {
        let refused = compile(&mutate(&text, from, to)).unwrap_err();
        assert_eq!(refused.code.as_str(), code, "{from:?} -> {to:?}: {refused}");
        log.case(
            "formulation/recipe/reader-refusal",
            &format!("{from}=>{to}"),
            true,
            Some(code),
            &refused.reason,
            started,
        );
    }
    let bad_smiles = compile(&mutate(
        &text,
        "smiles = \"CCCCOC(C)=O\"",
        "smiles = \"CC(\"",
    ))
    .unwrap_err();
    assert!(
        bad_smiles.code.as_str().starts_with("FCHEM-IO-SMILES"),
        "{bad_smiles}"
    );
    log.emit();
}

#[test]
fn water_must_be_declared_and_counted() {
    let text = fixture(COATING);
    let water_line = "  { name = \"water\", role = \"water\", package = \"A\", amount = \"0.06\" },  # 0.05 % residual moisture in part A\n";
    let no_slot = compile(&mutate(&text, water_line, "")).unwrap_err();
    assert_eq!(
        no_slot.code.as_str(),
        "FCHEM-CLM-UNSTATED-UNCERTAINTY",
        "an absent water slot is not dry"
    );
    // Honest control: an explicit zero is the dry declaration, and the dose then ignores no water.
    let dry = compile(&mutate(&text, "amount = \"0.06\"", "amount = \"0\"")).unwrap();
    let dry_dose = q("1.05")
        .checked_mul(R::new(2228, 11221).unwrap())
        .unwrap()
        .checked_mul(q("4201.7").checked_div(q("21.8")).unwrap())
        .unwrap();
    assert_eq!(dry.spec.amounts()["hdi_trimer"], dry_dose);
    let foam = fixture(FOAM);
    let no_amines = compile(&mutate(&foam, ", count_amines = true", "")).unwrap_err();
    assert_eq!(
        no_amines.code.as_str(),
        "FCHEM-ID-MISSING-AXIS",
        "DEOA's EW counts NH sites"
    );
}

#[test]
fn declared_totals_must_match_and_are_never_normalized() {
    let text = fixture(COATING);
    let ok = format!("{text}[totals]\npackage-A = \"120.11\"\n");
    assert!(compile(&ok).is_ok());
    let wrong = format!("{text}[totals]\npackage-A = \"120.10\"\n");
    let refused = compile(&wrong).unwrap_err();
    assert_eq!(refused.code.as_str(), "FCHEM-ID-COMPOSITION-UNCLOSED");
    assert!(refused.reason.contains("mass-balance error"), "{refused}");
    let pphp = mutate(&fixture(FOAM), "amount = \"30\"", "amount = \"31\"");
    let refused = compile(&pphp).unwrap_err();
    assert!(
        refused.reason.contains("not 100"),
        "pphp reference must total 100: {refused}"
    );
}

#[test]
fn formulation_id_ignores_batch_size_entry_basis_and_route() {
    let started = Instant::now();
    let mut log = Log::new("recipe_formulation_id.jsonl", "BD-041.05");
    let text = fixture(COATING);
    let base = compile(&text).unwrap().spec.id();
    let mut doubled = text.clone();
    for (from, to) in [
        ("\"70\"", "\"140\""),
        ("\"10\"", "\"20\""),
        ("\"40\"", "\"80\""),
        ("\"0.05\"", "\"0.10\""),
        ("\"0.06\"", "\"0.12\""),
    ] {
        doubled = mutate(
            &doubled,
            &format!("amount = {from}"),
            &format!("amount = {to}"),
        );
    }
    let doubled = compile(&doubled).unwrap();
    assert_eq!(
        doubled.spec.amounts()["hdi_trimer"],
        coating_dose().checked_mul(R::integer(2)).unwrap()
    );
    assert_eq!(doubled.spec.id(), base, "batch size is not identity");
    let rerouted = compile(&mutate(
        &text,
        "\"cure 30 min 353 K\"",
        "\"cure 40 min 353 K\"",
    ))
    .unwrap();
    assert_eq!(rerouted.spec.id(), base, "the route is hashed separately");
    assert_ne!(
        rerouted.route.unwrap().id(),
        compile(&text).unwrap().route.unwrap().id()
    );
    let foam = fixture(FOAM);
    let in_grams = mutate(
        &foam,
        "entry_basis = { pphp = [\"polyol_a\", \"polyol_b\"] }",
        "entry_basis = \"mass_g\"",
    );
    let (pphp, grams) = (compile(&foam).unwrap(), compile(&in_grams).unwrap());
    assert_ne!(pphp.spec.entry_basis(), grams.spec.entry_basis());
    assert_eq!(
        pphp.spec.id(),
        grams.spec.id(),
        "the entry basis is not identity; the derived simplices are"
    );
    // Every hashed field changes the id.
    let edits = [
        ("amount = \"70\"", "amount = \"71\""),
        (
            "name = \"triol\", role = \"crosslinker\"",
            "name = \"triol\", role = \"polyol\"",
        ),
        (
            "name = \"catalyst\", role = \"catalyst\", package = \"A\"",
            "name = \"catalyst\", role = \"catalyst\", package = \"B\"",
        ),
        (
            "smiles = \"CCCCOC(C)=O\"",
            "smiles = \"CCCCOC(C)=O\", volatile = false",
        ),
        (
            "name = \"water\", role = \"water\"",
            "name = \"water\", role = \"water\", stage = \"premix\"",
        ),
        ("name = \"solvent\"", "name = \"solvent_1\""),
        ("smiles = \"CCCCOC(C)=O\"", "smiles = \"CCOC(C)=O\""),
    ];
    for (from, to) in edits {
        assert_ne!(
            compile(&mutate(&text, from, to)).unwrap().spec.id(),
            base,
            "{from:?} -> {to:?}"
        );
    }
    assert!(base.display().starts_with("fchem:formulation:"));
    log.case(
        "formulation/recipe/formulation-id",
        &text,
        true,
        None,
        &base.display(),
        started,
    );
    log.emit();
}

#[test]
fn formulation_content_round_trips_through_the_codec() {
    use fchem_elements::codec;
    use fchem_formulation::recipe::FormulationContent;
    let spec = compile(&fixture(FOAM)).unwrap().spec;
    let content = spec.content();
    let decoded = codec::decode::<FormulationContent>(&codec::encode(&content)).unwrap();
    assert_eq!(decoded, content);
    assert_eq!(fchem_elements::codec::Id::of(&decoded), spec.id());
    assert!(
        codec::decode::<FormulationSpec>(&codec::encode(&spec)).is_err(),
        "a spec is not rebuilt from its id"
    );
}

#[test]
fn explicit_tables_cannot_reopen_inline_tables() {
    for bad in [
        "a = {}\n[a]\n",
        "a = {}\n[a.b]\n",
        "[batch]\ncal = { scale = 1 }\n[batch.cal.source]\n",
        "a = { b = {} }\n[a.b]\n",
        "[a.b]\n[a.b]\n",
        "[a]\nx = 1\n[a.x.y]\n",
    ] {
        let error = toml::parse(bad).expect_err(bad);
        assert_eq!(error.code.as_str(), "FCHEM-ID-COMPOSITION-UNCLOSED");
    }
    let ok = toml::parse("[a.b]\nx = {}\n[a.c]\ny = 1\n[\"a.b\"]\nz = 2").unwrap();
    assert_eq!(ok.len(), 2);
    assert!(matches!(&ok["a"], toml::Value::Table(t) if t.len() == 2));
}

#[test]
fn header_and_value_share_one_nesting_limit() {
    let path = |n| vec!["slot"; n].join(".");
    for (levels, value) in [(16, "1"), (15, "[1]"), (14, "{a = [1]}")] {
        let input = |n| format!("[{}]\nvalue = {value}", path(n));
        toml::parse(&input(levels)).unwrap();
        let error = toml::parse(&input(levels + 1)).unwrap_err();
        assert_eq!(error.code.as_str(), "FCHEM-ID-COMPOSITION-UNCLOSED");
    }
    assert!(toml::parse(&format!("[{}]", path(17))).is_err());
}

#[test]
fn the_toml_subset_reader_is_strict() {
    for bad in [
        "a = 01\n",
        "a = -00.1\n",
        "a = +.1\n",
        "a = \"raw\rreturn\"\n",
        "a = { b = 1, b = 2 }\n",
        "a = [1 2]\n",
        "a = { b = 2, }\n",
        "a = \"1\"\na = \"2\"\n",
        "[[slot]]\n",
        "a = 1e3\n",
        "a = 1_000\n",
        "a = 'literal'\n",
        "a = \"open\n",
        "[t]\n[t]\na = 1\n",
        "a = 1 b = 2\n",
        "a = 1.\n",
    ] {
        let refused = toml::parse(bad).unwrap_err();
        assert_eq!(
            refused.code.as_str(),
            "FCHEM-ID-COMPOSITION-UNCLOSED",
            "{bad:?}"
        );
    }
    let big = "a = \"x\"\n".repeat(toml::MAX_DOCUMENT_BYTES / 8 + 1);
    assert!(
        toml::parse(&big).is_err(),
        "oversized documents refuse before parsing"
    );
    let ok = toml::parse("a = { b = 1,\r\n c = [2, 3] }\r\n# comment\r\n[t.u]\r\nd = -4.25\r\n")
        .unwrap();
    let text =
        toml::parse("k = [\"µ\\n\\t\\\\\\\"\", # UTF-8\r\n +0.50,] # no final newline").unwrap();
    assert!(matches!(&text["k"], toml::Value::Array(items)
        if items == &[toml::Value::Str("µ\n\t\\\"".into()), toml::Value::Num { text: "+0.50".into(), float: true }]));
    assert!(matches!(&ok["a"], toml::Value::Table(t) if t.len() == 2));
    assert!(
        matches!(&ok["t"], toml::Value::Table(t) if matches!(&t["u"], toml::Value::Table(u) if u["d"] == toml::Value::Num { text: "-4.25".into(), float: true }))
    );
}

/// A pasted recipe often holds a character that cannot be seen or looks right. The refusal names it and the line.
#[test]
fn the_toml_subset_reader_names_what_it_found() {
    for (bad, line, found) in [
        (
            "a = 1\nb = \u{201c}polyol\u{201d}\n",
            2,
            "the curly quote \u{201c}: type straight quotes",
        ),
        (
            "\u{2018}a\u{2019} = 1\n",
            1,
            "expected a key, found the curly quote \u{2018}",
        ),
        ("a = [\u{a0}1]\n", 1, "found a no-break space"),
        (
            "a = 'polyol'\n",
            1,
            "expected a value, found a single quote: type double quotes",
        ),
        (
            "a = polyol\n",
            1,
            "expected a value with its text in quotes, found 'p'",
        ),
        ("a = \n", 1, "expected a value, found the end of the line"),
        ("a =", 1, "expected a value, found the end of the file"),
        ("a = .5\n", 1, "one digit or more before the point"),
        ("a = 007\n", 1, "no leading zeros"),
        (
            "a = \"open\nb = 1\n",
            1,
            "its last straight quote (\") is missing",
        ),
        ("a = \"open", 1, "its last straight quote (\") is missing"),
        (
            "a = 1\nb = [\n  { c = 1 },\n",
            2,
            "the bracket opened here has no closing ']'",
        ),
        (
            "b = [\n  { c = 1\n",
            2,
            "the bracket opened here has no closing '}'",
        ),
        (
            "b = [\n  { c = 1 }\n",
            1,
            "the bracket opened here has no closing ']'",
        ),
        ("b = { c = 1 d = 2 }\n", 1, "expected ',' or '}', found 'd'"),
        ("a = 1e3\n", 1, "expected the end of the line, found 'e'"),
        (
            "[[slot]]\nname = 1\n",
            1,
            "write slot = [ { ... }, { ... } ]",
        ),
        (
            "a = 1\n\u{200b}b = 2\n",
            2,
            "expected a key, found the character U+200B",
        ),
    ] {
        let refused = toml::parse(bad).unwrap_err();
        assert!(
            refused
                .reason
                .starts_with(&format!("recipe file line {line}: "))
                && refused.reason.contains(found),
            "{bad:?}: {}",
            refused.reason
        );
    }

    // A byte-order mark is no part of the recipe. Anywhere else it is refused.
    let text = fixture(COATING);
    let marked = compile(&format!("\u{feff}{text}")).unwrap();
    assert_eq!(marked.spec.id(), compile(&text).unwrap().spec.id());
    assert!(toml::parse("a = 1\n\u{feff}b = 2\n").is_err());
}

/// BD-065.03: the exact PU inputs a compiled recipe carries recompile to its reported balances (nominal and range), so
/// a K-VER `PuStoichiometry` definition built from them recomputes the same quantities; a recipe with no target index
/// carries none. Green does NOT prove the balances are right (the PU-CONV-1 tests do), only that inputs and results
/// are the same computation.
#[test]
fn the_compiled_pu_inputs_recompile_to_the_reported_balances() {
    let started = Instant::now();
    let mut log = Log::new("recipe_pu_inputs.jsonl", "BD-065.03");
    let text = fixture(COATING);
    let compiled = compile(&text).unwrap();
    let nominal = compiled
        .pu_nominal
        .as_ref()
        .expect("a target index gives PU inputs");
    let range = compiled.pu_range.as_ref().expect("range inputs");
    assert_eq!(Some(compile_pu(nominal).unwrap()), compiled.balance_nominal);
    assert_eq!(Some(compile_pu(range).unwrap()), compiled.balance_range);
    assert_eq!(nominal.polyols.len(), range.polyols.len());
    let foam = compile(&fixture(FOAM)).unwrap();
    assert_eq!(foam.pu_nominal.is_some(), foam.balance_nominal.is_some());
    assert_eq!(foam.pu_range.is_some(), foam.balance_range.is_some());
    // The same coating with no target index (and its B-side dose commanded, since `from_index` needs one) compiles
    // no balance, so it carries no PU inputs either.
    let untargeted = mutate(
        &mutate(
            &text,
            "target_index = { value = \"105\", count_water = true }\n",
            "",
        ),
        "amount = \"from_index\"",
        "amount = \"41.53\"",
    );
    let untargeted = compile(&untargeted).unwrap();
    assert_eq!(untargeted.target_index, None);
    assert_eq!(
        (
            untargeted.balance_nominal.is_some(),
            untargeted.balance_range.is_some(),
            untargeted.pu_nominal.is_some(),
            untargeted.pu_range.is_some()
        ),
        (false, false, false, false)
    );
    log.case(
        "formulation/recipe/pu-inputs",
        &text,
        true,
        None,
        &compiled.spec.id().display(),
        started,
    );
    log.emit();
}

/// fc-bd-001-m57ln: recipe reader refusals name the written value (never Rust `Some(Str(...))`
/// or `None` debug text), name the offending key on a type mismatch, use the right indefinite
/// article (`an integer`, `an array`), and show the table form for `target_index`.
#[test]
fn recipe_reader_refusals_name_value_key_and_article() {
    let text = fixture(COATING);

    // 1. entry_basis = "grams": no Rust debug text `Some(Str(...))`.
    let grams = compile(&mutate(
        &text,
        "entry_basis = \"mass_g\"",
        "entry_basis = \"grams\"",
    ))
    .unwrap_err();
    assert_eq!(grams.code.as_str(), "FCHEM-ID-MISSING-AXIS");
    assert_eq!(grams.reason, "entry_basis: found \"grams\"");
    assert!(!grams.reason.contains("Some("), "{grams}");
    assert!(!grams.reason.contains("Str("), "{grams}");

    // Missing or wrong-typed root keys also avoid Rust Option/Value debug syntax.
    let missing_basis = compile(&mutate(&text, "entry_basis = \"mass_g\"\n", "")).unwrap_err();
    assert_eq!(missing_basis.code.as_str(), "FCHEM-ID-MISSING-AXIS");
    assert_eq!(missing_basis.reason, "entry_basis: missing");
    assert!(!missing_basis.reason.contains("None"), "{missing_basis}");

    let array_basis = compile(&mutate(
        &text,
        "entry_basis = \"mass_g\"",
        "entry_basis = [1]",
    ))
    .unwrap_err();
    assert_eq!(array_basis.code.as_str(), "FCHEM-ID-MISSING-AXIS");
    assert_eq!(array_basis.reason, "entry_basis: found an array");
    assert!(!array_basis.reason.contains("Some("), "{array_basis}");
    assert!(!array_basis.reason.contains("a array"), "{array_basis}");

    for (from, to) in [
        ("schema = \"fchem.recipe.v1\"\n", "schema = \"other\"\n"),
        ("values = \"illustrative\"\n", "values = \"real\"\n"),
        (
            "conversions = \"PU-CONV-1\"\n",
            "conversions = \"PU-CONV-2\"\n",
        ),
    ] {
        let err = compile(&mutate(&text, from, to)).unwrap_err();
        assert_eq!(err.code.as_str(), "FCHEM-ID-MISSING-AXIS");
        assert!(!err.reason.contains("Some("), "{from} -> {to}: {err}");
        assert!(!err.reason.contains("None"), "{from} -> {to}: {err}");
    }

    // 2. nco_pct = ["21.5%", "22.1%"]: type mismatch names the slot and the key.
    let bad_nco = compile(&mutate(
        &text,
        "nco_pct = [21.5, 22.1]",
        "nco_pct = [\"21.5%\", \"22.1%\"]",
    ))
    .unwrap_err();
    assert_eq!(bad_nco.code.as_str(), "FCHEM-ID-COMPOSITION-UNCLOSED");
    assert_eq!(
        bad_nco.reason,
        "slot \"hdi_trimer\" nco_pct: expected a number, found a string"
    );

    let bad_nominal = compile(&mutate(&text, "nominal = 112", "nominal = \"112\"")).unwrap_err();
    assert_eq!(bad_nominal.code.as_str(), "FCHEM-ID-COMPOSITION-UNCLOSED");
    assert_eq!(
        bad_nominal.reason,
        "slot \"polyester_diol\" nominal: expected a number, found a string"
    );

    let bad_volatile = compile(&mutate(
        &text,
        "smiles = \"CCCCOC(C)=O\"",
        "smiles = \"CCCCOC(C)=O\", volatile = 1",
    ))
    .unwrap_err();
    assert_eq!(bad_volatile.code.as_str(), "FCHEM-ID-COMPOSITION-UNCLOSED");
    assert_eq!(
        bad_volatile.reason,
        "slot \"solvent\" volatile: expected true or false, found an integer"
    );
    assert!(!bad_volatile.reason.contains("a integer"), "{bad_volatile}");

    // 3. target_index = 105: uses "an integer" and shows the table form in the repair.
    let int_index = compile(&mutate(
        &text,
        "target_index = { value = \"105\", count_water = true }",
        "target_index = 105",
    ))
    .unwrap_err();
    assert_eq!(int_index.code.as_str(), "FCHEM-ID-COMPOSITION-UNCLOSED");
    assert_eq!(
        int_index.reason,
        "target_index: expected a table, found an integer"
    );
    assert!(!int_index.reason.contains("a integer"), "{int_index}");
    assert!(
        int_index.next_actions[0].contains("{ value = \"105\", count_water = true }"),
        "{int_index:?}"
    );

    let arr_index = compile(&mutate(
        &text,
        "target_index = { value = \"105\", count_water = true }",
        "target_index = [105]",
    ))
    .unwrap_err();
    assert_eq!(arr_index.code.as_str(), "FCHEM-ID-COMPOSITION-UNCLOSED");
    assert_eq!(
        arr_index.reason,
        "target_index: expected a table, found an array"
    );
    assert!(!arr_index.reason.contains("a array"), "{arr_index}");
}
