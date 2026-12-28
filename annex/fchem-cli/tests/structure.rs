//! FW-76.10: `fchem structure inspect` reads one SMILES. Its masses and the numbers for a recipe are compared with published
//! ones, and used in a recipe.
#![forbid(unsafe_code)]

mod common;
mod run;

use fchem_cli::json::{self, Value};
use fchem_elements::codec::document_hash;
use run::{Ran, assert_valid, fchem};

fn inspect(args: &[&str]) -> Ran {
    fchem(&[&["structure", "inspect"], args].concat())
}

fn answer(args: &[&str]) -> Ran {
    let ran = inspect(args);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    ran
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap()
}

fn whole(value: &Value, key: &str) -> i64 {
    match value.get(key) {
        Some(Value::Number(text)) => text.parse().unwrap(),
        other => panic!("{key}: {other:?}"),
    }
}

/// The two ends and the unit of a printed range.
fn range(value: &Value) -> (f64, f64, &str) {
    let end = |key| text(value, key).parse::<f64>().unwrap();
    (end("lo"), end("hi"), text(value, "unit"))
}

/// The range holds `wanted` and is at most 0.1% wide.
fn holds(value: &Value, wanted: f64, unit: &str) {
    let (lo, hi, of) = range(value);
    assert!(
        lo <= wanted && wanted <= hi && hi - lo <= 1e-3 * wanted,
        "{wanted} is not in {lo} to {hi}, or that is too wide"
    );
    assert_eq!(of, unit);
}

fn groups(ran: &Ran) -> &[Value] {
    ran.payload().get("groups").unwrap().as_array().unwrap()
}

/// Name, SMILES, formula, molar mass and, for each group in the order printed: name, count, and the number for a recipe.
type Known = (
    &'static str,
    &'static str,
    &'static str,
    f64,
    &'static [(&'static str, i64, Option<(&'static str, f64)>)],
);

/// Molar masses from the conventional atomic weights H 1.008, C 12.011, N 14.007, O 15.999. The other numbers follow with
/// NCO 42.017 and KOH 56.105 g/mol. To the digits that suppliers and handbooks print, they are the usual ones: 48.2% NCO
/// for TDI, 33.6% for MDI, 37.8% for IPDI, OH numbers of 1828 for glycerol and 1245 for butanediol, and 85 g/eq for
/// isophorone diamine.
#[rustfmt::skip]
const KNOWN: [Known; 29] = [
    ("HDI", "O=C=NCCCCCCN=C=O", "C8H12N2O2", 168.196, &[("isocyanate", 2, Some(("nco_pct", 49.962)))]),
    ("IPDI", "CC1(C)CC(N=C=O)CC(C)(CN=C=O)C1", "C12H18N2O2", 222.288, &[("isocyanate", 2, Some(("nco_pct", 37.804)))]),
    ("4,4'-MDI", "O=C=Nc1ccc(Cc2ccc(cc2)N=C=O)cc1", "C15H10N2O2", 250.257, &[("isocyanate", 2, Some(("nco_pct", 33.579)))]),
    ("2,4-TDI", "Cc1ccc(cc1N=C=O)N=C=O", "C9H6N2O2", 174.159, &[("isocyanate", 2, Some(("nco_pct", 48.251)))]),
    ("1,4-butanediol", "OCCCCO", "C4H10O2", 90.122, &[("hydroxyl", 2, Some(("oh_number", 1245.09)))]),
    ("glycerol", "OCC(O)CO", "C3H8O3", 92.094, &[("hydroxyl", 3, Some(("oh_number", 1827.64)))]),
    ("trimethylolpropane", "CCC(CO)(CO)CO", "C6H14O3", 134.175, &[("hydroxyl", 3, Some(("oh_number", 1254.44)))]),
    ("diethylene glycol", "OCCOCCO", "C4H10O3", 106.121, &[("hydroxyl", 2, Some(("oh_number", 1057.38)))]),
    ("phenol", "Oc1ccccc1", "C6H6O", 94.113, &[("hydroxyl", 1, Some(("oh_number", 596.15)))]),
    ("lauric acid", "CCCCCCCCCCCC(=O)O", "C12H24O2", 200.322, &[("carboxylic acid", 1, Some(("acid_number", 280.07)))]),
    ("adipic acid", "OC(=O)CCCCC(=O)O", "C6H10O4", 146.142, &[("carboxylic acid", 2, Some(("acid_number", 767.81)))]),
    // An acid's OH is not a hydroxyl group here, and a hydroxyl is not an acid.
    ("dimethylolpropionic acid", "CC(CO)(CO)C(=O)O", "C5H10O4", 134.131,
        &[("hydroxyl", 2, Some(("oh_number", 836.57))), ("carboxylic acid", 1, Some(("acid_number", 418.29)))]),
    ("isophorone diamine", "NC1CC(C)(C)CC(C)(CN)C1", "C10H22N2", 170.3, &[("amine", 2, Some(("eq_weight", 85.15)))]),
    ("4,4'-methylenedianiline", "Nc1ccc(Cc2ccc(N)cc2)cc1", "C13H14N2", 198.269, &[("amine", 2, Some(("eq_weight", 99.1345)))]),
    // An OH number for the two hydroxyls alone would leave out a third of what reacts. The foam recipe of this repository
    // has 105.14/3 g/eq.
    ("diethanolamine", "OCCNCCO", "C4H11NO2", 105.137,
        &[("hydroxyl", 2, None), ("amine", 1, None), ("all that react with isocyanate", 3, Some(("eq_weight", 105.14 / 3.0)))]),
    ("2-mercaptoethanol", "OCCS", "C2H6OS", 78.129,
        &[("hydroxyl", 1, None), ("thiol", 1, None), ("all that react with isocyanate", 2, Some(("eq_weight", 39.0645)))]),
    ("PETMP", "SCCC(=O)OCC(COC(=O)CCS)(COC(=O)CCS)COC(=O)CCS", "C17H28O8S4", 488.643, &[("thiol", 4, Some(("eq_weight", 122.161)))]),
    // A recipe file refuses an acid number beside an equivalent weight.
    ("lysine", "NCCCCC(N)C(=O)O", "C6H14N2O2", 146.19, &[("amine", 2, Some(("eq_weight", 73.095))), ("carboxylic acid", 1, None)]),
    // Its water reacts with isocyanate too.
    ("piperazine hexahydrate", "C1CNCCN1.O.O.O.O.O.O", "C4H22N2O6", 194.228, &[("amine", 2, None), ("water", 6, None)]),
    ("adipic dihydrazide", "NNC(=O)CCCCC(=O)NN", "C6H14N4O2", 174.204, &[("amine", 2, Some(("eq_weight", 87.102)))]),
    ("sulfoisophthalic acid", "OC(=O)c1cc(cc(c1)S(=O)(=O)O)C(=O)O", "C8H6O7S", 246.19,
        &[("carboxylic acid", 2, None), ("acid on sulfur or phosphorus", 1, None)]),
    ("3-phosphonopropionic acid", "OC(=O)CCP(=O)(O)O", "C3H7O5P", 154.058,
        &[("carboxylic acid", 1, None), ("acid on sulfur or phosphorus", 2, None)]),
    // Sulfur in place of oxygen leaves an acid an acid.
    ("O-methyl carboxymethylphosphonothioic acid", "OC(=O)CP(O)(=S)OC", "C3H7O4PS", 170.119,
        &[("carboxylic acid", 1, None), ("acid on sulfur or phosphorus", 1, None)]),
    // The same acid with its hydrogen on either atom, and neither a thiol nor a hydroxyl.
    ("thioacetic acid", "CC(=O)S", "C2H4OS", 76.113, &[("acid on sulfur or phosphorus", 1, None)]),
    ("thioacetic acid, O-H form", "CC(=S)O", "C2H4OS", 76.113, &[("acid on sulfur or phosphorus", 1, None)]),
    // The C=N of a ring of six shifts, and its amino groups react.
    ("melamine", "Nc1nc(N)nc(N)n1", "C3H6N6", 126.123, &[("amine", 3, Some(("eq_weight", 42.041)))]),
    // The N-H of a carbazole is no amine, so the hydroxyl alone reacts and has its number.
    ("2-(9H-carbazol-3-yl)ethanol", "OCCc1ccc2[nH]c3ccccc3c2c1", "C14H13NO", 211.264, &[("hydroxyl", 1, Some(("oh_number", 265.57)))]),
    // An amine on a ring that is written with fixed double bonds is an amine like any other.
    ("5-(hydroxymethyl)thiophen-2-amine", "NC1=CC=C(CO)S1", "C5H7NOS", 129.177,
        &[("hydroxyl", 1, None), ("amine", 1, None), ("all that react with isocyanate", 2, Some(("eq_weight", 64.5885)))]),
    ("indoline", "C1CC2=CC=CC=C2N1", "C8H9N", 119.167, &[("amine", 1, Some(("eq_weight", 119.167)))]),
];

/// Compounds with a group that looks like one of the counted ones.
const NONE: [&str; 19] = [
    "NC#N",                     // cyanamide
    "CCOCC",                    // ether
    "CCCCOC(C)=O",              // ester
    "CCNC(=O)OCC",              // urethane
    "CCNC(=O)NCC",              // urea
    "O=C1CCCCCN1",              // lactam
    "CS(=O)(=O)NC",             // sulfonamide
    "c1cc[nH]c1",               // pyrrole
    "CCC(C)=NO",                // oxime
    "C[Si](C)(C)O",             // silanol
    "CC(=O)SC",                 // thioester
    "CCN=C=NCC",                // carbodiimide
    "C[NH3+].CC(=O)[O-]",       // ionised amine and acid
    "c1ccc2c(c1)[nH]c1ccccc12", // carbazole
    "c1ccc2[nH]ccc2c1",         // indole
    "c1c[nH]cn1",               // imidazole
    "CN[N+](=O)[O-]",           // nitramine
    "CNN=O",                    // nitrosamine
    "CC(=N)N",                  // amidine
];

#[test]
fn known_compounds_have_their_published_mass_groups_and_numbers() {
    let mut lines = Vec::new();
    for (name, smiles, formula, mass, wanted) in KNOWN {
        let ran = answer(&[smiles]);
        let payload = ran.payload();
        assert_eq!(text(payload, "formula"), formula, "{name}");
        holds(payload.get("molar_mass").unwrap(), mass, "g/mol");
        assert_eq!(text(payload, "mass_basis"), "standard atomic weights");
        assert_eq!(groups(&ran).len(), wanted.len(), "{name}: {}", ran.line);
        for (group, &(kind, count, number)) in groups(&ran).iter().zip(wanted) {
            assert_eq!(text(group, "group"), kind, "{name}");
            assert_eq!(whole(group, "count"), count, "{name}");
            let per = group.get("equivalent_mass").unwrap();
            // PU-CONV-1: one water takes up two isocyanate groups.
            let equivalents = if kind == "water" { 2.0 } else { 1.0 };
            holds(per, mass / (equivalents * count as f64), "g/eq");
            let Some((field, value)) = number else {
                for key in ["recipe_field", "recipe_value"] {
                    assert_eq!(group.get(key), Some(&Value::Null), "{name}: {kind}");
                }
                continue;
            };
            assert_eq!(text(group, "recipe_field"), field, "{name}");
            let unit = match field {
                "nco_pct" => "mass percent",
                "eq_weight" => "g/eq",
                _ => "mg KOH/g",
            };
            holds(group.get("recipe_value").unwrap(), value, unit);
        }
        assert_eq!(ran.text("claim_class"), Some("NoClaim"));
        common::Line {
            bead: "FW-76.10",
            stage: "structure",
            detail: format!(
                "\"compound\":{},\"formula\":{},\"groups\":{}",
                json::string(name),
                json::string(formula),
                wanted.len()
            ),
            inputs: format!(
                "{{\"smiles\":\"b3:{}\",\"seed\":0}}",
                document_hash(smiles).to_hex()
            ),
            outcome: "PASS",
            refusal: None,
            git_rev: ran.text("git_rev").filter(|rev| rev.len() == 40),
            elapsed_ms: ran.elapsed_ms,
        }
        .print();
        lines.push(ran.line);
    }
    for smiles in NONE {
        let ran = answer(&[smiles]);
        assert_eq!(groups(&ran), [], "{smiles}");
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

fn limitations(ran: &Ran) -> Vec<&str> {
    let all = ran
        .payload()
        .get("limitations")
        .unwrap()
        .as_array()
        .unwrap();
    all.iter().map(|line| line.as_str().unwrap()).collect()
}

/// fc-bd-001-60p7v: water is two equivalents a molecule, as in PU-CONV-1, and a structure with isocyanate beside water or
/// beside a group that reacts with it gets counts and no number for a recipe.
#[test]
fn water_and_structures_that_react_with_themselves_follow_pu_conv_1() {
    // 18.015 g/mol in two equivalents: 9.0075 g/eq, the water equivalent weight that fchem formulate pu uses.
    let water = answer(&["O"]);
    let [group] = groups(&water) else {
        panic!("{}", water.line)
    };
    assert_eq!(text(group, "group"), "water");
    holds(group.get("equivalent_mass").unwrap(), 9.0075, "g/eq");
    assert!(
        limitations(&water)
            .iter()
            .any(|l| l.contains("two equivalents"))
    );
    for (smiles, kinds, note) in [
        (
            "O=C=NCCCCCCN=C=O.O",
            ["isocyanate", "water"],
            "two equivalents",
        ),
        ("O=C=NCCO", ["isocyanate", "hydroxyl"], "reactive partner"),
        ("O=C=NCCS", ["isocyanate", "thiol"], "reactive partner"),
        (
            "O=C=NCCC(=O)O",
            ["isocyanate", "carboxylic acid"],
            "reactive partner",
        ),
        (
            "O=C=NCCCCCCN=C=O.NCCN",
            ["isocyanate", "amine"],
            "reactive partner",
        ),
    ] {
        let ran = answer(&[smiles]);
        let found: Vec<&str> = groups(&ran).iter().map(|g| text(g, "group")).collect();
        assert_eq!(found, kinds, "{smiles}");
        for group in groups(&ran) {
            for key in ["recipe_field", "recipe_value"] {
                assert_eq!(group.get(key), Some(&Value::Null), "{smiles}: {}", ran.line);
            }
        }
        assert!(
            limitations(&ran).iter().any(|l| l.contains(note)),
            "{smiles}: {}",
            ran.line
        );
    }
    // HDI alone keeps its NCO content, and neither note.
    let hdi = answer(&["O=C=NCCCCCCN=C=O"]);
    assert_eq!(text(&groups(&hdi)[0], "recipe_field"), "nco_pct");
    let notes = limitations(&hdi);
    assert!(
        !notes
            .iter()
            .any(|l| l.contains("two equivalents") || l.contains("reactive partner"))
    );
}

/// One mole of a pure diol needs one mole of a pure diisocyanate at index 100. `fchem formulate pu` finds that mass from
/// the printed numbers alone.
#[test]
fn the_printed_numbers_dose_a_recipe_mole_for_mole() {
    let number = |smiles: &str| {
        let ran = answer(&[smiles]);
        let value = groups(&ran)[0].get("recipe_value").unwrap();
        ["lo", "hi"].map(|end| text(value, end).to_owned())
    };
    let [oh_lo, oh_hi] = number("OCCCCO");
    for (smiles, mass) in [("O=C=NCCCCCCN=C=O", 168.196), (KNOWN[2].1, 250.257)] {
        let [nco_lo, nco_hi] = number(smiles);
        let ran = fchem(&[
            "formulate",
            "pu",
            "--polyol",
            "diol",
            "90.122",
            &oh_lo,
            &oh_hi,
            "--water",
            "0",
            "--nco",
            &nco_lo,
            &nco_hi,
            "--index",
            "100",
        ]);
        assert_eq!(ran.exit, 0, "{}", ran.line);
        let dose = ran
            .payload()
            .at("quantities.required_isocyanate_mass")
            .unwrap();
        let end = |key| {
            let (n, d) = text(dose, key).split_once('/').unwrap();
            n.parse::<f64>().unwrap() / d.parse::<f64>().unwrap()
        };
        let (lo, hi) = (end("lo"), end("hi"));
        assert!(
            lo <= mass && mass <= hi && hi - lo < 1e-3 * mass,
            "{smiles}: {lo} to {hi}, not {mass}"
        );
    }
}

#[test]
fn the_formula_is_in_hill_order_and_can_be_read_again() {
    for (smiles, hill, by_atomic_number) in [
        ("BrCCl", "CH2BrCl", "H2CClBr"),
        ("OS(=O)(=O)O", "H2O4S", "H2O4S"),
        ("[Na+].[Cl-]", "ClNa", "NaCl"),
        ("[NH4+]", "H4N+", "H4N+"),
        ("[O-]C(=O)C(=O)[O-]", "C2O4-2", "C2O4-2"),
        ("[13CH3]CO", "C[13]CH6O", "H6C[13]CO"),
    ] {
        let ran = answer(&[smiles]);
        assert_eq!(text(ran.payload(), "formula"), hill, "{smiles}");
        let parsed = fchem(&["formula", "parse", hill]);
        assert_eq!(parsed.text("payload.canonical"), Some(by_atomic_number));
    }
}

#[test]
fn one_molecule_has_one_identity_however_it_is_written() {
    let read = |smiles: &str| {
        let ran = answer(&[smiles]);
        let payload = ran.payload();
        ["molecule", "canonical_smiles", "formula"].map(|key| text(payload, key).to_owned())
    };
    for spellings in [
        &["CCO", "OCC", "C(O)C", "[CH3][CH2][OH]"][..],
        &["c1ccccc1", "C1=CC=CC=C1", "C=1C=CC=CC1"],
        &["C[C@H](O)C(=O)O", "OC(=O)[C@@H](O)C"],
        &["[Na+].[Cl-]", "[Cl-].[Na+]"],
    ] {
        let first = read(spellings[0]);
        for other in spellings {
            assert_eq!(read(other), first, "{other}");
        }
        // What is printed as canonical is read as the same molecule.
        assert_eq!(read(&first[1]), first);
    }
    // One formula and two molecules, two mirror images, and one whose hand is not stated.
    let mut seen = Vec::new();
    for smiles in [
        "CCO",
        "COC",
        "C[C@H](O)C(=O)O",
        "C[C@@H](O)C(=O)O",
        "CC(O)C(=O)O",
    ] {
        let [id, ..] = read(smiles);
        assert!(!seen.contains(&id), "{smiles}");
        seen.push(id);
    }
}

/// fc-bd-001-ypejj: the pruned canonical search of 17c25efb and 3b37e149 must give every structure the molecule id that
/// the full search gave before it. These ids were printed by `fchem structure inspect` built from b8f701f0, whose
/// fchem-molgraph, fchem-formula and fchem-elements equal those of 03e93784, the commit before the pruning. The structures
/// are copies of one stereo part, the case where the pruning bounds and the stereo flip trials do the most: R and S
/// 2-fluorobutane, the two relative configurations A and B of 1,4-dimethylcyclohexane, E and Z 2-butene, and M,
/// 2-methyl-2-butene, whose double bond has no configuration even when one is written. Each case gives every order of
/// its parts and parts respelled in another atom order.
#[test]
fn copies_of_one_stereo_part_keep_the_identity_of_the_full_search() {
    #[rustfmt::skip]
    let cases: [(&str, &str, &[&str]); 13] = [
        ("R.R", "6454ad3de2221f501bb736c90a2b87cd0d7e4d0b1c4a8b38637b47f7cc98a3a2", &["C[C@H](F)CC.C[C@H](F)CC", "CC[C@@H](F)C.CC[C@@H](F)C", "F[C@@H](C)CC.F[C@@H](C)CC", "C[C@H](F)CC.CC[C@@H](F)C", "CC[C@@H](F)C.F[C@@H](C)CC", "F[C@@H](C)CC.C[C@H](F)CC"]),
        ("S.S", "51cf32e83ff7d6ec0e362e5ba8a950cacaf21d0b1d79128a471e38322f1a7d8c", &["C[C@@H](F)CC.C[C@@H](F)CC", "CC[C@H](F)C.CC[C@H](F)C", "F[C@H](C)CC.F[C@H](C)CC", "C[C@@H](F)CC.CC[C@H](F)C", "CC[C@H](F)C.F[C@H](C)CC", "F[C@H](C)CC.C[C@@H](F)CC"]),
        ("R.S", "4af1d3fd017575d759b5016d40361033d6adef41bc4411177a443806bd106fc4", &["C[C@H](F)CC.C[C@@H](F)CC", "CC[C@@H](F)C.CC[C@H](F)C", "F[C@@H](C)CC.F[C@H](C)CC", "C[C@@H](F)CC.C[C@H](F)CC", "CC[C@H](F)C.CC[C@@H](F)C", "F[C@H](C)CC.F[C@@H](C)CC", "C[C@H](F)CC.CC[C@H](F)C", "CC[C@@H](F)C.F[C@H](C)CC", "F[C@@H](C)CC.C[C@@H](F)CC", "C[C@@H](F)CC.CC[C@@H](F)C", "CC[C@H](F)C.F[C@@H](C)CC", "F[C@H](C)CC.C[C@H](F)CC"]),
        ("R.R.S", "669fc7effe16d128b09645e7b4462e3014c9e2649dd13aba29b1476940511f24", &["C[C@H](F)CC.C[C@H](F)CC.C[C@@H](F)CC", "C[C@H](F)CC.CC[C@@H](F)C.F[C@H](C)CC"]),
        ("R.S.S", "f98637527b77d2d13ec0c3a4617719b6968c7d5114fe37cb749f6291e027a8f1", &["C[C@H](F)CC.C[C@@H](F)CC.C[C@@H](F)CC", "C[C@H](F)CC.CC[C@H](F)C.F[C@H](C)CC"]),
        ("A.A", "64721b524b6d99b25efd781d52825c3f498027db8838eb14a90c15dc754e8211", &["C[C@H]1CC[C@@H](C)CC1.C[C@H]1CC[C@@H](C)CC1", "C[C@@H]1CC[C@H](C)CC1.C[C@@H]1CC[C@H](C)CC1", "C[C@H]1CC[C@@H](C)CC1.C[C@@H]1CC[C@H](C)CC1", "C[C@@H]1CC[C@H](C)CC1.C[C@H]1CC[C@@H](C)CC1"]),
        ("B.B", "a36b543c2a150e2304dafdcd101a2e9e307ead820df78b7bee70eddae12dfb1f", &["C[C@H]1CC[C@H](C)CC1.C[C@H]1CC[C@H](C)CC1", "C[C@@H]1CC[C@@H](C)CC1.C[C@@H]1CC[C@@H](C)CC1", "C[C@H]1CC[C@H](C)CC1.C[C@@H]1CC[C@@H](C)CC1", "C[C@@H]1CC[C@@H](C)CC1.C[C@H]1CC[C@H](C)CC1"]),
        ("A.B", "2b01a7892d1bf5971a9c1ce540926986616f4a87bf4a9744b80ae36c5a1cd753", &["C[C@H]1CC[C@@H](C)CC1.C[C@H]1CC[C@H](C)CC1", "C[C@@H]1CC[C@H](C)CC1.C[C@@H]1CC[C@@H](C)CC1", "C[C@H]1CC[C@H](C)CC1.C[C@H]1CC[C@@H](C)CC1", "C[C@@H]1CC[C@@H](C)CC1.C[C@@H]1CC[C@H](C)CC1", "C[C@H]1CC[C@@H](C)CC1.C[C@@H]1CC[C@@H](C)CC1", "C[C@@H]1CC[C@H](C)CC1.C[C@H]1CC[C@H](C)CC1", "C[C@H]1CC[C@H](C)CC1.C[C@@H]1CC[C@H](C)CC1", "C[C@@H]1CC[C@@H](C)CC1.C[C@H]1CC[C@@H](C)CC1"]),
        ("E.E", "ee0d37ee96baee528c6b5d79db72fa6386aed0172c0602568cfe125f5b9fa04f", &["C/C=C/C.C/C=C/C", "C\\C=C\\C.C\\C=C\\C", "C/C=C/C.C\\C=C\\C", "C\\C=C\\C.C/C=C/C"]),
        ("Z.Z", "b21ece5fe1760c75b3e2b5491f46f79dd942feb77b7aca4e4498c3bae723cdf6", &["C/C=C\\C.C/C=C\\C", "C\\C=C/C.C\\C=C/C", "C/C=C\\C.C\\C=C/C", "C\\C=C/C.C/C=C\\C"]),
        ("E.Z", "4d68fe7a22019bc3438e90d0c0728fa7a0dc8c72a1fe24421d695d441839ffca", &["C/C=C/C.C/C=C\\C", "C\\C=C\\C.C\\C=C/C", "C/C=C\\C.C/C=C/C", "C\\C=C/C.C\\C=C\\C", "C/C=C/C.C\\C=C/C", "C\\C=C\\C.C/C=C\\C", "C/C=C\\C.C\\C=C\\C", "C\\C=C/C.C/C=C/C"]),
        ("M.M", "af2cb59e77874b7f53e09bd2fa25608e8a0a18713be192d8d9f9497ab948eba3", &["C/C(C)=C/C.C/C(C)=C/C", "CC(C)=CC.CC(C)=CC", "C/C(C)=C/C.CC(C)=CC", "CC(C)=CC.C/C(C)=C/C"]),
        ("R.S.A.Z", "ebdbfedc889698b69e7c04af30eb9fd46760be621792c219032ac660d65a2015", &["C[C@H](F)CC.C[C@@H](F)CC.C[C@H]1CC[C@@H](C)CC1.C/C=C\\C", "C[C@H](F)CC.C[C@H]1CC[C@@H](C)CC1.C/C=C\\C.C[C@@H](F)CC", "C[C@@H](F)CC.C[C@H](F)CC.C[C@H]1CC[C@@H](C)CC1.C/C=C\\C", "C[C@@H](F)CC.C[C@H]1CC[C@@H](C)CC1.C/C=C\\C.C[C@H](F)CC", "C[C@H]1CC[C@@H](C)CC1.C[C@H](F)CC.C[C@@H](F)CC.C/C=C\\C", "C[C@H]1CC[C@@H](C)CC1.C[C@@H](F)CC.C/C=C\\C.C[C@H](F)CC", "C/C=C\\C.C[C@H](F)CC.C[C@@H](F)CC.C[C@H]1CC[C@@H](C)CC1", "C/C=C\\C.C[C@@H](F)CC.C[C@H]1CC[C@@H](C)CC1.C[C@H](F)CC", "C[C@H](F)CC.CC[C@H](F)C.C[C@H]1CC[C@@H](C)CC1.C\\C=C/C", "C[C@H](F)CC.C[C@@H]1CC[C@H](C)CC1.C/C=C\\C.C[C@@H](F)CC", "C[C@@H](F)CC.CC[C@@H](F)C.C[C@H]1CC[C@@H](C)CC1.C\\C=C/C", "C[C@@H](F)CC.C[C@@H]1CC[C@H](C)CC1.C/C=C\\C.C[C@H](F)CC", "C[C@H]1CC[C@@H](C)CC1.CC[C@@H](F)C.F[C@H](C)CC.C\\C=C/C", "C[C@H]1CC[C@@H](C)CC1.CC[C@H](F)C.C/C=C\\C.C[C@H](F)CC", "C/C=C\\C.CC[C@@H](F)C.F[C@H](C)CC.C[C@@H]1CC[C@H](C)CC1", "C/C=C\\C.CC[C@H](F)C.C[C@H]1CC[C@@H](C)CC1.C[C@H](F)CC"]),
    ];
    let mut ids = Vec::new();
    for (name, id, spellings) in cases {
        let id = format!("fchem:molecule:{id}");
        for smiles in spellings {
            let ran = answer(&[smiles]);
            assert_eq!(text(ran.payload(), "molecule"), id, "{name}: {smiles}");
        }
        assert!(!ids.contains(&id), "{name} has the id of another case");
        ids.push(id);
    }
}

#[test]
fn stereo_charge_parts_rings_and_isotopes_are_stated() {
    let facts = |smiles: &str| {
        let ran = answer(&[smiles]);
        let payload = ran.payload();
        let rings: Vec<String> = payload
            .get("ring_sizes")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|size| match size {
                Value::Number(text) => text.clone(),
                other => panic!("{other:?}"),
            })
            .collect();
        let numbers = [
            "charge",
            "separate_parts",
            "heavy_atoms",
            "stereo_stated",
            "stereo_open",
        ]
        .map(|key| whole(payload, key));
        (numbers, rings.join(" "))
    };
    assert_eq!(facts("CC(O)C(=O)O"), ([0, 1, 6, 0, 1], String::new()));
    assert_eq!(facts("C[C@H](O)C(=O)O"), ([0, 1, 6, 1, 0], String::new()));
    assert_eq!(facts("CC=CC"), ([0, 1, 4, 0, 1], String::new()));
    assert_eq!(facts("C/C=C/C"), ([0, 1, 4, 1, 0], String::new()));
    assert_eq!(facts("[NH4+]"), ([1, 1, 1, 0, 0], String::new()));
    assert_eq!(facts("[Na+].[Cl-]"), ([0, 2, 2, 0, 0], String::new()));
    assert_eq!(
        facts("c1ccc2ccccc2c1"),
        ([0, 1, 10, 0, 0], "6 6".to_owned())
    );

    // Heavy water: 2 x 2.014102 + 15.999.
    let ran = answer(&["[2H]O[2H]"]);
    holds(ran.payload().get("molar_mass").unwrap(), 20.0272, "g/mol");
    assert!(text(ran.payload(), "mass_basis").starts_with("nuclide masses"));
}

#[test]
fn a_pattern_of_the_user_is_counted() {
    let count = |smiles: &str, pattern: &str| {
        let ran = answer(&[smiles, "--count", pattern]);
        let last = groups(&ran).last().unwrap().clone();
        assert_eq!(text(&last, "group"), "--count");
        assert_eq!(text(&last, "pattern"), pattern);
        for key in ["recipe_field", "recipe_value"] {
            assert_eq!(last.get(key), Some(&Value::Null), "a pattern has no number");
        }
        last
    };
    // The epoxide groups of bisphenol A diglycidyl ether, 340.42 g/mol: the usual 170 g/eq.
    let epoxide = count("CC(C)(c1ccc(OCC2CO2)cc1)c1ccc(OCC2CO2)cc1", "C1OC1");
    assert_eq!(whole(&epoxide, "count"), 2);
    holds(
        epoxide.get("equivalent_mass").unwrap(),
        340.419 / 2.0,
        "g/eq",
    );
    // Thiophene is read with fixed double bonds, and every answer to --count says so.
    for (pattern, found) in [("c1ccsc1", 0), ("C1=CSC=C1", 1)] {
        assert_eq!(
            whole(&count("Cc1ccsc1", pattern), "count"),
            found,
            "{pattern}"
        );
    }
    let said = |args: &[&str], words: &str| answer(args).line.contains(words);
    assert!(said(
        &["Cc1ccsc1", "--count", "C"],
        "c1ccsc1 finds none of them"
    ));
    assert!(!said(&["Cc1ccsc1"], "c1ccsc1 finds none of them"));
    // An ion lacks an electron, and the answer says that its mass does not.
    assert!(said(&["[NH4+]"], "mass is that of the neutral atoms"));
    assert!(!said(&["N"], "neutral atoms"));
    // A symmetrical pattern matches a ring in 12 ways, which is one group.
    assert_eq!(whole(&count("Cc1ccccc1", "c1ccccc1"), "count"), 1);
    let none = count("CCO", "[NX3]");
    assert_eq!(whole(&none, "count"), 0);
    assert_eq!(none.get("equivalent_mass"), Some(&Value::Null));
    // Several patterns keep their order.
    let ran = answer(&["OCC(O)CO", "--count", "C", "--count", "O"]);
    let counts: Vec<i64> = groups(&ran).iter().map(|g| whole(g, "count")).collect();
    assert_eq!(counts, [3, 3, 3]);
    assert_eq!(text(&groups(&ran)[1], "pattern"), "C");
}

#[test]
fn what_it_cannot_read_or_finish_is_refused() {
    let long = "C".repeat(201);
    let chain = format!("*{}", "~*".repeat(23));
    let inside = format!("[$({chain})]");
    let wordy = format!("[C{}]", "&!F".repeat(400));
    // Every inner atom has three neighbours, so the number of walks grows with each step.
    let coronene = "c1cc2ccc3ccc4ccc5ccc6ccc1c7c2c3c4c5c67";
    let mut lines = Vec::new();
    for (args, exit, code) in [
        (vec!["CC("], 2, "FCHEM-IO-SMILES-SYNTAX"),
        (vec!["C(C)(C)(C)(C)C"], 2, "FCHEM-IO-SMILES-VALENCE"),
        (vec![long.as_str()], 2, "FCHEM-IO-GRAPH-SIZE-CAP"),
        // An open end has no formula.
        (vec!["*CCO*"], 2, "FCHEM-ID-COMPOSITION-UNCLOSED"),
        (
            vec!["CCO", "--count", "[C"],
            2,
            "FCHEM-IO-SMARTS-UNSUPPORTED",
        ),
        // Too many partial matches: a long chain of any atoms, the same inside an atom, and separate parts.
        (
            vec![coronene, "--count", chain.as_str()],
            3,
            "FCHEM-WK-BUDGET",
        ),
        (
            vec![coronene, "--count", inside.as_str()],
            3,
            "FCHEM-WK-BUDGET",
        ),
        (
            vec![coronene, "--count", "*.*.*.*.*.*"],
            3,
            "FCHEM-WK-BUDGET",
        ),
        (vec!["CCO", "--count", wordy.as_str()], 3, "FCHEM-WK-BUDGET"),
        (vec![], 1, "FCHEM-IO-SCHEMA-INVALID"),
        (vec!["CCO", "CCC"], 1, "FCHEM-IO-SCHEMA-INVALID"),
        (vec!["CCO", "--count"], 1, "FCHEM-IO-SCHEMA-INVALID"),
        (vec!["CCO", "--rings"], 1, "FCHEM-IO-SCHEMA-INVALID"),
    ] {
        let ran = inspect(&args);
        assert_eq!(
            (ran.exit, ran.code()),
            (exit, code),
            "{args:?}: {}",
            ran.line
        );
        assert_eq!(ran.payload(), &Value::Null);
        assert!(ran.elapsed_ms < 10_000, "{args:?}: {} ms", ran.elapsed_ms);
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

/// fc-bd-001-x1zf1: a name or an abbreviation was answered as broken SMILES grammar, without saying names are not read.
#[test]
fn a_name_or_an_abbreviation_is_told_that_fchem_reads_smiles() {
    const SAYS: &str = "fchem reads a structure written in SMILES, not a name or an abbreviation: ethanol, for example, is CCO. ";
    for (given, read) in [
        ("ethanol", "unexpected 'e'"),
        ("acetic acid", "text after whitespace"),
        ("1-butanol", "a ring bond number must follow an atom"),
        ("HDI", "unexpected 'H'"),
    ] {
        let ran = inspect(&[given]);
        assert_eq!(
            (ran.exit, ran.code()),
            (2, "FCHEM-IO-SMILES-SYNTAX"),
            "{}",
            ran.line
        );
        let what = ran.text("refusal.what").unwrap_or_default();
        assert!(
            what.starts_with(&format!("{given:?}: {read}")),
            "{}",
            ran.line
        );
        let fix = ran.text("refusal.fix").unwrap_or_default();
        assert!(fix.starts_with(SAYS), "{}", ran.line);
        assert!(
            fix.len() > SAYS.len(),
            "the grammar advice stays: {}",
            ran.line
        );
    }
    // Broken SMILES, or SMILES with a title after it, is not taken for a name.
    for given in ["CC(", "CCO ethanol"] {
        let ran = inspect(&[given]);
        assert_eq!(ran.code(), "FCHEM-IO-SMILES-SYNTAX", "{}", ran.line);
        let fix = ran.text("refusal.fix").unwrap_or_default();
        assert!(!fix.contains("not a name"), "{}", ran.line);
    }
}

/// Naming fourteen equal, symmetric parts used to take longer than anyone waits (fc-bd-001-ypejj).
#[test]
fn fourteen_equal_parts_have_an_answer() {
    let ran = answer(&[&["CC(C)(C)C"; 14].join(".")]);
    assert_eq!(text(ran.payload(), "formula"), "C70H168");
    assert_eq!(whole(ran.payload(), "separate_parts"), 14);
    assert_eq!(whole(ran.payload(), "heavy_atoms"), 70);
    assert_valid(&[ran.line]);
}

/// The recipe comes from a pipe that stays open, so no speed of the command ends this run. No command polls a clock.
#[test]
fn the_wall_limit_stops_a_command_that_does_not_end() {
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(["formulate", "recipe", "-", "--budget-wall-s", "1"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let began = std::time::Instant::now();
    while child.try_wait().unwrap().is_none() {
        if began.elapsed().as_secs() > 60 {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("nothing stopped it");
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(3));
    let line = String::from_utf8(out.stdout).unwrap();
    let envelope = Value::parse(line.trim_end()).unwrap();
    assert_eq!(
        envelope.at("refusal.code").and_then(Value::as_str),
        Some("FCHEM-WK-BUDGET")
    );
    assert!(
        line.contains(r#""command":["formulate","recipe"]"#),
        "{line}"
    );
    assert!(line.contains(r#""limit_wall_s":1,"#), "{line}");
    assert_valid(&[line.trim_end().to_owned()]);
}
