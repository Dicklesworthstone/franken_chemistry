//! FW-60.03 (KILL-VV-04): tests that kill the 65 non-equivalent survivors a cargo-mutants 27.1.0 audit of
//! `fchem-formula` (`lib.rs`, `matrix.rs`, `conservation.rs`, `conservation/crnt.rs`, `stoichiometry.rs`) found.
//! The remaining 11 survivors are mathematically equivalent and recorded with proofs in `docs/rigor/MUTATION_AUDIT.md`.

use fchem_elements::codec::{Encoder, Id, decode, domain_tag_for};
use fchem_elements::{ELEMENT_SYMBOLS, Element, Rational, RefusalCode};
use fchem_formula::conservation::crnt::{
    MAX_NETWORK_REACTIONS, MAX_NETWORK_SPECIES, NetworkReaction, NetworkStructure,
};
use fchem_formula::conservation::{
    MAX_REACTION_ISOTOPE_LABELS, MAX_REACTION_TERMS, MAX_REACTIONS, verify_reaction,
    verify_reaction_set, verify_reaction_with_label_count,
};
use fchem_formula::matrix::{CompositionMatrix, FormulaId, FormulaKind, MAX_SPECIES};
use fchem_formula::{Atom, Formula, MAX_FORMULA_BYTES, balance_reaction};
use std::collections::BTreeMap;

fn f(text: &str) -> Formula {
    Formula::parse(text).unwrap()
}

fn q(n: i128, d: i128) -> Rational {
    Rational::new(n, d).unwrap()
}

/// Build an atom map whose `Formula::canonical()` string has exact byte length `target_len`.
fn formula_of_exact_canonical_len(target_len: usize) -> (BTreeMap<Atom, i128>, String) {
    let h = Element::parse("H").unwrap();
    let mut atoms = BTreeMap::new();
    let mut len = 0usize;
    let mut mass = 1u16;
    while len + 20 < target_len {
        let token = format!("[{mass}]H");
        len += token.len();
        atoms.insert(
            Atom {
                element: h,
                isotope: Some(mass),
            },
            1,
        );
        mass += 1;
    }
    let rem = target_len - len;
    // Append one final `[mass]H<count>` whose exact length is `rem`.
    let prefix = format!("[{mass}]H");
    let digits_needed = rem - prefix.len();
    let count = if digits_needed == 0 {
        1
    } else {
        let mut c = 1i128;
        for _ in 1..digits_needed {
            c *= 10;
        }
        if digits_needed == 1 { 2 } else { c }
    };
    atoms.insert(
        Atom {
            element: h,
            isotope: Some(mass),
        },
        count,
    );
    let canonical = Formula::from_counts(atoms.clone(), 0)
        .map(|x| x.canonical())
        .unwrap_or_else(|_| {
            // For target_len > MAX_FORMULA_BYTES compute canonical text directly.
            let mut out = String::new();
            for (atom, cnt) in &atoms {
                if let Some(iso) = atom.isotope {
                    out.push('[');
                    out.push_str(&iso.to_string());
                    out.push(']');
                }
                out.push_str(atom.element.symbol());
                if *cnt != 1 {
                    out.push_str(&cnt.to_string());
                }
            }
            out
        });
    assert_eq!(canonical.len(), target_len);
    (atoms, canonical)
}

/// Kills all 11 non-equivalent survivors in `lib.rs` (82, 93 x2, 103 x2, 109, 113 x3, 200, 353).
#[test]
fn formula_lib_bounds_from_counts_display_and_leading_zero_reason_are_pinned() {
    let h = Element::parse("H").unwrap();
    let o = Element::parse("O").unwrap();

    // Display (200)
    assert_eq!(f("OH2").to_string(), "H2O");

    // Leading-zero vs lone-zero refusal reason (353: start + 1 -> start * 1)
    let err_zero = Formula::parse("H0").unwrap_err();
    assert!(
        err_zero.reason.contains("positive integers"),
        "expected lone-zero reason, got: {}",
        err_zero.reason
    );
    let err_lead = Formula::parse("H02").unwrap_err();
    assert!(
        err_lead.reason.contains("must not start with a zero"),
        "expected leading-zero reason, got: {}",
        err_lead.reason
    );

    // Exact 16 KiB boundary for parse (82), parse_bytes (93), and from_counts (113).
    let (atoms_exact, text_exact) = formula_of_exact_canonical_len(MAX_FORMULA_BYTES);
    assert_eq!(Formula::parse(&text_exact).unwrap().canonical().len(), MAX_FORMULA_BYTES);
    assert_eq!(
        Formula::parse_bytes(text_exact.as_bytes()).unwrap().canonical().len(),
        MAX_FORMULA_BYTES
    );
    assert_eq!(
        Formula::from_counts(atoms_exact, 0).unwrap().canonical().len(),
        MAX_FORMULA_BYTES
    );

    // Over-limit invalid UTF-8 must refuse length limit before UTF-8 check (93: > -> ==).
    let over_bad_utf8 = vec![0xFFu8; MAX_FORMULA_BYTES + 2];
    let err_len = Formula::parse_bytes(&over_bad_utf8).unwrap_err();
    assert!(
        err_len.reason.contains("exceeds the 16 KiB"),
        "expected length refusal before UTF-8, got: {}",
        err_len.reason
    );

    // from_counts validation guards (103, 109, 113).
    let mut valid_map = BTreeMap::new();
    valid_map.insert(Atom { element: h, isotope: None }, 2);
    valid_map.insert(Atom { element: o, isotope: None }, 1);
    assert_eq!(Formula::from_counts(valid_map, 0).unwrap().canonical(), "H2O");

    assert!(Formula::from_counts(BTreeMap::new(), 0).is_err());

    let mut zero_cnt = BTreeMap::new();
    zero_cnt.insert(Atom { element: h, isotope: None }, 0);
    assert!(Formula::from_counts(zero_cnt, 0).is_err());

    let mut neg_cnt = BTreeMap::new();
    neg_cnt.insert(Atom { element: h, isotope: None }, -1);
    assert!(Formula::from_counts(neg_cnt, 0).is_err());

    let mut iso_zero = BTreeMap::new();
    iso_zero.insert(Atom { element: h, isotope: Some(0) }, 1);
    assert!(Formula::from_counts(iso_zero, 0).is_err());

    // Over-limit by +2 bytes (kills 113 > -> ==).
    let (atoms_over, _) = formula_of_exact_canonical_len(MAX_FORMULA_BYTES + 2);
    assert!(Formula::from_counts(atoms_over, 0).is_err());
}

/// Kills all 3 non-equivalent survivors in `conservation/crnt.rs` (82:26 and 82:67 x2).
#[test]
fn crnt_exact_species_and_reaction_limits_are_pinned() {
    let mut species_128 = BTreeMap::new();
    for i in 0..MAX_NETWORK_SPECIES {
        species_128.insert(format!("S{i:03}"), f("H"));
    }
    let rxn1 = vec![NetworkReaction {
        id: "r0".to_owned(),
        reactants: vec![("S000".to_owned(), q(1, 1))],
        products: vec![("S001".to_owned(), q(1, 1))],
    }];
    assert!(NetworkStructure::analyze(&species_128, &rxn1).is_ok());

    let mut species_2 = BTreeMap::new();
    species_2.insert("A".to_owned(), f("H"));
    species_2.insert("B".to_owned(), f("H"));
    let make_rxns = |n: usize| -> Vec<NetworkReaction> {
        (0..n)
            .map(|i| NetworkReaction {
                id: format!("r{i}"),
                reactants: vec![("A".to_owned(), q(1, 1))],
                products: vec![("B".to_owned(), q(1, 1))],
            })
            .collect()
    };
    assert!(NetworkStructure::analyze(&species_2, &make_rxns(MAX_NETWORK_REACTIONS)).is_ok());
    let err = NetworkStructure::analyze(&species_2, &make_rxns(MAX_NETWORK_REACTIONS + 2)).unwrap_err();
    assert_eq!(err.code, RefusalCode::Overflow);
}

/// Kills all 7 survivors in `matrix.rs`: negative-count alias in `Formula::decode_fields` (72),
/// `MAX_SPECIES` boundaries (105 x2), and `CompositionMatrix::decode_fields` integrity checks (247, 253, 254, 255).
#[test]
fn matrix_decode_guards_and_species_limits_are_pinned() {
    // matrix.rs:72: atoms={H: -2}, charge=0 produces canonical() == "H-2", which parses as Ok({H: 1}, charge=-2) != original!
    let mut forged_atoms: BTreeMap<Atom, i128> = BTreeMap::new();
    forged_atoms.insert(
        Atom {
            element: Element::parse("H").unwrap(),
            isotope: None,
        },
        -2,
    );
    let mut enc = Encoder::new();
    enc.str_field(&domain_tag_for(&f("H")));
    enc.field(&forged_atoms);
    enc.field(&0i128);
    assert!(
        decode::<Formula>(&enc.finish()).is_err(),
        "negative atom count aliasing charge string must fail decode"
    );

    // matrix.rs:105: exact MAX_SPECIES (512) ok, MAX_SPECIES + 2 (514) refused.
    let h2o = f("H2O");
    assert!(CompositionMatrix::build(&vec![h2o.clone(); MAX_SPECIES]).is_ok());
    assert!(CompositionMatrix::build(&vec![h2o.clone(); MAX_SPECIES + 2]).is_err());

    // matrix.rs:247, 253, 254, 255: CompositionMatrix::decode_fields checks every derived field independently.
    let valid_matrix = CompositionMatrix::build(&[f("H2O"), f("O2")]).unwrap();
    let formulas: Vec<Formula> = valid_matrix.species().iter().map(|(_, fm)| fm.clone()).collect();
    let elements: Vec<Element> = valid_matrix.elements().to_vec();
    let ids: Vec<FormulaId> = valid_matrix.species().iter().map(|(id, _)| *id).collect();
    let columns: Vec<Vec<i128>> = (0..formulas.len())
        .map(|i| valid_matrix.column(i).unwrap().to_vec())
        .collect();
    let charges: Vec<i128> = valid_matrix.charges();

    let encode_raw = |fs: &[Formula], els: &[Element], id_list: &[FormulaId], cols: &[Vec<i128>], chgs: &[i128]| {
        let mut e = Encoder::new();
        e.str_field(&domain_tag_for(&valid_matrix));
        e.canonical_seq(fs);
        e.field(&els.to_vec());
        e.field(&id_list.to_vec());
        e.field(&cols.to_vec());
        e.field(&chgs.to_vec());
        e.finish()
    };

    // Honest control decodes.
    assert_eq!(
        decode::<CompositionMatrix>(&encode_raw(&formulas, &elements, &ids, &columns, &charges)).unwrap(),
        valid_matrix
    );

    // Duplicate formula list [H2O, H2O] with matching 1-species derived fields kills 247 (&& -> ||).
    let m1 = CompositionMatrix::build(&[f("H2O")]).unwrap();
    let m1_els = m1.elements().to_vec();
    let m1_ids: Vec<FormulaId> = m1.species().iter().map(|(id, _)| *id).collect();
    let m1_cols = vec![m1.column(0).unwrap().to_vec()];
    let m1_chgs = m1.charges();
    assert!(
        decode::<CompositionMatrix>(&encode_raw(&[f("H2O"), f("H2O")], &m1_els, &m1_ids, &m1_cols, &m1_chgs))
            .is_err()
    );

    // Corrupt ONLY elements (kills 253 || -> &&).
    let mut bad_els = elements.clone();
    bad_els.push(Element::parse("C").unwrap());
    assert!(decode::<CompositionMatrix>(&encode_raw(&formulas, &bad_els, &ids, &columns, &charges)).is_err());

    // Corrupt ONLY ids (kills 253/254 || -> &&).
    let mut bad_ids = ids.clone();
    bad_ids[0] = Id::<FormulaKind>::from_full_bytes([0u8; 32]);
    assert!(decode::<CompositionMatrix>(&encode_raw(&formulas, &elements, &bad_ids, &columns, &charges)).is_err());

    // Corrupt ONLY columns (kills 254/255 || -> &&).
    let mut bad_cols = columns.clone();
    bad_cols[0][0] += 1;
    assert!(decode::<CompositionMatrix>(&encode_raw(&formulas, &elements, &ids, &bad_cols, &charges)).is_err());

    // Corrupt ONLY charges (kills 255 || -> &&).
    let mut bad_chgs = charges.clone();
    bad_chgs[0] += 1;
    assert!(decode::<CompositionMatrix>(&encode_raw(&formulas, &elements, &ids, &columns, &bad_chgs)).is_err());
}

/// Kills all 23 non-equivalent survivors in `conservation.rs` (29, 66 x3, 109 x3, 140/141/143, 156, 195 x3,
/// 234/235/237, 249, 258, 267, 286 x2, 301).
#[test]
fn conservation_limits_one_sided_reasons_scaling_and_label_budgets_are_pinned() {
    let base_rxn = vec![(f("H2"), q(-2, 1)), (f("O2"), q(-1, 1)), (f("H2O"), q(2, 1))];
    let base_iso = vec![(f("[2]H2"), q(-2, 1)), (f("O2"), q(-1, 1)), (f("[2]H2O"), q(2, 1))];

    // verify_reaction_set limits (66: || -> &&, > -> ==, >=).
    let empty_sets: &[Vec<(Formula, Rational)>] = &[];
    assert!(verify_reaction_set(empty_sets).is_err());
    assert!(verify_reaction_set(&vec![base_rxn.clone(); MAX_REACTIONS]).is_ok());
    assert!(verify_reaction_set(&vec![base_rxn.clone(); MAX_REACTIONS + 2]).is_err());

    // primitive_column term limits (109) and verify_reaction_with_label_count term limits (195).
    assert!(verify_reaction(&[]).is_err());
    assert!(verify_reaction_with_label_count(&[]).is_err());
    let mut terms_512 = base_rxn.clone();
    terms_512.extend(std::iter::repeat_n((f("He"), q(0, 1)), MAX_REACTION_TERMS - 3));
    assert!(verify_reaction(&terms_512).is_ok());
    let mut terms_514 = terms_512.clone();
    terms_514.push((f("He"), q(0, 1)));
    terms_514.push((f("He"), q(0, 1)));
    assert!(verify_reaction(&terms_514).is_err());

    let mut iso_512 = base_iso.clone();
    iso_512.extend(std::iter::repeat_n((f("He"), q(0, 1)), MAX_REACTION_TERMS - 3));
    assert!(verify_reaction_with_label_count(&iso_512).is_ok());
    let mut iso_514 = iso_512.clone();
    iso_514.push((f("He"), q(0, 1)));
    iso_514.push((f("He"), q(0, 1)));
    assert!(verify_reaction_with_label_count(&iso_514).is_err());

    // One-sided reactions on both paths must cite the two-sided refusal reason (140, 141, 143, 234, 235, 237).
    for (label, err) in [
        ("ordinary +", verify_reaction(&[(f("H2"), q(1, 1))]).unwrap_err()),
        ("ordinary -", verify_reaction(&[(f("H2"), q(-1, 1))]).unwrap_err()),
        ("labelled +", verify_reaction_with_label_count(&[(f("[2]H2"), q(1, 1))]).unwrap_err()),
        ("labelled -", verify_reaction_with_label_count(&[(f("[2]H2"), q(-1, 1))]).unwrap_err()),
    ] {
        assert!(
            err.reason.contains("both a nonzero reactant and a nonzero product"),
            "{label}: unexpected reason {}",
            err.reason
        );
    }

    // Large shared-factor denominators kill `denominator / common -> *` on both paths (156, 249).
    let p = 1_000_000_000_000_000_003_i128;
    let shared_ord = vec![(f("H2"), q(-1, 2 * p)), (f("O2"), q(-1, 4 * p)), (f("H2O"), q(1, 2 * p))];
    assert!(verify_reaction(&shared_ord).is_ok());
    let shared_iso = vec![(f("[2]H2"), q(-1, 2 * p)), (f("O2"), q(-1, 4 * p)), (f("[2]H2O"), q(1, 2 * p))];
    assert!(verify_reaction_with_label_count(&shared_iso).is_ok());

    // Fractional labelled scaling (258: / -> *) and gcd reduction (267: /= -> *=).
    let (cert_base, n1) = verify_reaction_with_label_count(&base_iso).unwrap();
    let (cert_frac, n2) = verify_reaction_with_label_count(&[
        (f("[2]H2"), q(-1, 2)),
        (f("O2"), q(-1, 4)),
        (f("[2]H2O"), q(1, 2)),
    ])
    .unwrap();
    let (cert_scaled, n3) = verify_reaction_with_label_count(&[
        (f("[2]H2"), q(-4, 1)),
        (f("O2"), q(-2, 1)),
        (f("[2]H2O"), q(4, 1)),
    ])
    .unwrap();
    assert_eq!((n1, n2, n3), (1, 1, 1));
    assert_eq!(cert_base, cert_frac);
    assert_eq!(cert_base, cert_scaled);

    // Exact 1,024 distinct nuclide labels shared across sides kills `!labels.contains_key` deletion (301).
    let labels_1024: String = (1..=MAX_REACTION_ISOTOPE_LABELS)
        .map(|m| format!("[{m}]H"))
        .collect();
    let ( _, count_1024) = verify_reaction_with_label_count(&[
        (f(&labels_1024), q(-1, 1)),
        (f("O"), q(-1, 1)),
        (f(&format!("{labels_1024}O")), q(1, 1)),
    ])
    .unwrap();
    assert_eq!(count_1024, MAX_REACTION_ISOTOPE_LABELS);

    // Exact 118 elements x 512 distinct species = MAX_ELEMENT_CELLS (60,416) balanced labelled reaction.
    // Kills MAX_ELEMENT_CELLS = 118 * 512 -> 118 + 512 (29) and > -> == / >= (286).
    let other_116: String = ELEMENT_SYMBOLS
        .iter()
        .copied()
        .filter(|sym| *sym != "H" && *sym != "O")
        .collect();
    let mut full_cell_rxn = Vec::with_capacity(MAX_REACTION_TERMS);
    full_cell_rxn.push((f(&format!("[2]H1O{other_116}")), q(-1, 1)));
    for k in 2..=256usize {
        full_cell_rxn.push((f(&format!("[2]H{}O", 2 * k - 1)), q(-1, 1)));
    }
    for k in 1..=255usize {
        full_cell_rxn.push((f(&format!("[2]H{}O", 2 * k)), q(1, 1)));
    }
    full_cell_rxn.push((f(&format!("[2]H256O{other_116}")), q(1, 1)));
    assert_eq!(full_cell_rxn.len(), MAX_REACTION_TERMS);
    assert!(verify_reaction_with_label_count(&full_cell_rxn).is_ok());
}

/// Build a uniquely balanced chain reaction with `n` reactants and `n` products (`2n` total species,
/// using `2n - 1` distinct elements starting at `start_elem_idx` in `ELEMENT_SYMBOLS`).
fn chain_reaction(n: usize, start_elem_idx: usize) -> (Vec<Formula>, Vec<Formula>) {
    let e = |k: usize| ELEMENT_SYMBOLS[start_elem_idx + k];
    let mut reactants = Vec::with_capacity(n);
    let mut products = Vec::with_capacity(n);
    reactants.push(f(e(0)));
    for k in 1..n {
        reactants.push(f(&format!("{}{}", e(2 * k - 1), e(2 * k))));
    }
    for k in 0..n - 1 {
        products.push(f(&format!("{}{}", e(2 * k), e(2 * k + 1))));
    }
    products.push(f(e(2 * n - 2)));
    (reactants, products)
}

/// Kills all 21 non-equivalent survivors in `stoichiometry.rs` (76-78 x8, 120/127/129 x9, 160, 289, 306, 318).
#[test]
fn stoichiometry_bounds_nullity_work_budget_and_lcm_are_pinned() {
    // 1. Species count guards (76, 77, 78): empty sides (pinning the guard reason), 65 reactants, 32+32=64 ok, 33+33=66 refused.
    let err_empty_r = balance_reaction(&[], &[f("H2O")]).unwrap_err();
    assert!(
        err_empty_r.reason.contains("nonempty reactant and product sides"),
        "{}",
        err_empty_r.reason
    );
    let err_empty_p = balance_reaction(&[f("H2")], &[]).unwrap_err();
    assert!(
        err_empty_p.reason.contains("nonempty reactant and product sides"),
        "{}",
        err_empty_p.reason
    );
    let many_r: Vec<Formula> = (1..=65).map(|k| f(&format!("H{k}"))).collect();
    assert!(balance_reaction(&many_r, &[f("O")]).is_err());

    let (r32, p32) = chain_reaction(32, 0);
    assert!(balance_reaction(&r32, &p32).is_ok());
    let (r33, p33) = chain_reaction(33, 0);
    assert!(balance_reaction(&r33, &p33).is_err());

    // 2. Balance cell budget (max_atom_rows = 16384 / 16 - 1 = 1023) on 16-species chain (120 x3, 129 x3).
    // Chain of 8+8 uses 15 elements starting at He (index 1..=15); add L labelled H atoms onto R_0 and P_0.
    let run_16 = |extra_h_labels: usize| {
        let (mut rs, mut ps) = chain_reaction(8, 1);
        let suffix: String = (1..=extra_h_labels).map(|m| format!("[{m}]H")).collect();
        rs[0] = f(&format!("{}{suffix}", rs[0].canonical()));
        ps[0] = f(&format!("{}{suffix}", ps[0].canonical()));
        balance_reaction(&rs, &ps)
    };
    // 15 + 1008 = 1023 == max_atom_rows (and 1008 <= 1024 labels): Ok!
    assert!(run_16(1008).is_ok());
    // 15 + 1009 = 1024 > 1023 (and 1009 <= 1024 labels): Err! (kills 120 +, /, *, 129 ||)
    assert!(run_16(1009).is_err());
    // 15 + 1010 = 1025 > 1023 and != 1023 (and 1010 <= 1024 labels): Err! (kills 129 > -> ==)
    assert!(run_16(1010).is_err());

    // 3. Nuclide-label budget on 3-species reaction (max_atom_rows = 5460) kills 127 *= and 129:71 == / >=.
    let run_3_iso = |n_labels: usize| {
        let s: String = (1..=n_labels).map(|m| format!("[{m}]H")).collect();
        balance_reaction(&[f(&s), f("O")], &[f(&format!("{s}O"))])
    };
    assert!(run_3_iso(MAX_REACTION_ISOTOPE_LABELS).is_ok());
    let err_iso = run_3_iso(MAX_REACTION_ISOTOPE_LABELS + 2).unwrap_err();
    assert!(
        err_iso.reason.contains("nuclide-label budget"),
        "expected stoichiometry nuclide-label budget guard, got: {}",
        err_iso.reason
    );

    // 4. Nullity calculation (160: columns - pivots -> /): 5 species, 3 pivots => nullity 2 (while 5 / 3 == 1).
    let err_nullity = balance_reaction(&[f("H2"), f("O2"), f("N2")], &[f("H2O"), f("NH3")]).unwrap_err();
    assert!(
        err_nullity.reason.contains("nullspace has dimension 2"),
        "expected nullity-2 refusal, got: {}",
        err_nullity.reason
    );

    // 5. LCM scaling in primitive_integers (318: denominator / common -> *):
    // Canonical order: C{4p} < H{2p} < HC2, so HC2 is free (ratio 1) and both reactants have ratio 1/(2p).
    let p = 1_000_000_000_000_000_003_i128;
    let balanced_big = balance_reaction(
        &[f(&format!("C{}", 4 * p)), f(&format!("H{}", 2 * p))],
        &[f("HC2")],
    )
    .unwrap();
    assert_eq!(balanced_big.products()[0].coefficient(), 2 * p);

    // 6. RREF work-budget boundary (289: skip(col + 1) -> skip(col * 1) and 306: spend -> Ok(())).
    // 64 species with dense (1 + I) counts over R labelled H atoms:
    //   R = 248 -> 997,984 ops (<= 1,000,000 original; 1,029,600 > 1,000,000 under mutant 289)
    //   R = 250 -> 1,006,048 ops (> 1,000,000 original; passes reduce under mutant 306)
    let make_dense_64 = |rows: usize| -> (Vec<Formula>, Vec<Formula>) {
        let mut all = Vec::with_capacity(64);
        for j in 0..64usize {
            let mut s = String::new();
            for i in 0..rows {
                if i == j {
                    s.push_str(&format!("[{}]H2", i + 1));
                } else {
                    s.push_str(&format!("[{}]H", i + 1));
                }
            }
            all.push(f(&s));
        }
        let products = all.split_off(32);
        (all, products)
    };
    let (r248, p248) = make_dense_64(248);
    let err248 = balance_reaction(&r248, &p248).unwrap_err();
    assert!(
        err248.reason.contains("no nonzero stoichiometric balance"),
        "R=248 should finish RREF under budget, got: {}",
        err248.reason
    );
    let (r250, p250) = make_dense_64(250);
    let err250 = balance_reaction(&r250, &p250).unwrap_err();
    assert!(
        err250.reason.contains("arithmetic-work limit"),
        "R=250 should trip work budget, got: {}",
        err250.reason
    );
}
