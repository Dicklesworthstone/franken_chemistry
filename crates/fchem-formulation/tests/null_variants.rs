//! FW-60.02d: null runs for three formulation gates. The gates are G-VV-CG0-03 (positivity), G-VV-CG0-04 (the exact
//! simplex) and G-VV-CG3-07 (merging by ingredient identity).
//!
//! The honest input is the §31.5 coating recipe. Each variant is meant to keep its meaning, and must compile to the
//! same composition. A false alarm is a refusal or a changed composition.
//!
//! Three planted checks raise alarms on the same variants. Each depends on something a variant changes: the slot
//! order, hash-map iteration, or the file's text. That shows the variants reach the gates.
//!
//! The variant families:
//! - presentation: slot order, key order inside a slot, whitespace, line breaks and comments, and amount and datasheet
//!   number spellings;
//! - scale: every commanded amount times one positive factor;
//! - split: one ingredient split into two slots with the same identity.
//!
//! What green does NOT prove: anything about recipes other than this fixture, or about variants outside these
//! families.

mod support;

use fchem_elements::Rational as R;
use fchem_formulation::basis::FEED;
use fchem_formulation::*;
use std::collections::HashMap;
use support::{Rng, fixture, master_seed};

/// One slot entry: its `key = value` pairs as source text, in file order.
type Entry = Vec<(String, String)>;

const PRESENTATION: usize = 1_500;
const SCALE: usize = 500;
const SPLIT: usize = 500;
/// Slots that hold an exact amount of a non-water ingredient, so splitting one keeps the recipe's meaning.
const SPLITTABLE: [&str; 4] = ["polyester_diol", "triol", "solvent", "catalyst"];

/// The index just past the `}` that closes the `{` at the start of `text`, skipping strings.
fn closing_brace(text: &str) -> usize {
    let (mut depth, mut in_string) = (0usize, false);
    for (i, c) in text.char_indices() {
        match c {
            '"' => in_string = !in_string,
            '{' if !in_string => depth += 1,
            '}' if !in_string => {
                depth -= 1;
                if depth == 0 {
                    return i;
                }
            }
            _ => {}
        }
    }
    panic!("unclosed inline table")
}

/// The `key = value` pairs of an inline table's inside, split at top-level commas.
fn pairs(inner: &str) -> Entry {
    let (mut out, mut depth, mut in_string, mut start) = (Vec::new(), 0usize, false, 0);
    let mut push = |piece: &str| {
        let piece = piece.trim();
        if !piece.is_empty() {
            let (k, v) = piece.split_once('=').unwrap();
            out.push((k.trim().to_owned(), v.trim().to_owned()));
        }
    };
    for (i, c) in inner.char_indices() {
        match c {
            '"' => in_string = !in_string,
            '[' | '{' if !in_string => depth += 1,
            ']' | '}' if !in_string => depth -= 1,
            ',' if !in_string && depth == 0 => {
                push(&inner[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    push(&inner[start..]);
    out
}

/// The recipe split at its slot array: the text before it, the entries, and the text after it.
fn split_slots(text: &str) -> (String, Vec<Entry>, String) {
    let open = text.find("slot = [\n").unwrap() + "slot = [\n".len();
    let close = open + text[open..].find("\n]\n").unwrap() + 1;
    let (mut entries, mut rest) = (Vec::new(), &text[open..close]);
    while let Some(start) = rest.find('{') {
        let end = start + closing_brace(&rest[start..]);
        entries.push(pairs(&rest[start + 1..end]));
        rest = &rest[end + 1..];
    }
    (text[..open].to_owned(), entries, text[close..].to_owned())
}

fn get<'a>(entry: &'a Entry, key: &str) -> &'a str {
    &entry.iter().find(|(k, _)| k == key).unwrap().1
}

fn set(entry: &mut Entry, key: &str, value: String) {
    entry.iter_mut().find(|(k, _)| k == key).unwrap().1 = value;
}

/// The exact commanded amount of an entry, or `None` for `"from_index"`.
fn amount(entry: &Entry) -> Option<R> {
    get(entry, "amount").trim_matches('"').parse().ok()
}

/// `n/d` as a finite decimal with `extra` trailing zeros, when `d` has no prime factor other than 2 and 5.
fn decimal(n: i128, d: i128, extra: usize) -> Option<String> {
    let (mut twos, mut fives, mut rest) = (0usize, 0usize, d);
    while rest % 2 == 0 {
        rest /= 2;
        twos += 1;
    }
    while rest % 5 == 0 {
        rest /= 5;
        fives += 1;
    }
    if rest != 1 {
        return None;
    }
    let places = twos.max(fives) + extra;
    let scaled = n * 10i128.pow(places as u32) / d;
    let digits = format!("{:0>width$}", scaled.unsigned_abs(), width = places + 1);
    let (int, frac) = digits.split_at(digits.len() - places);
    let sign = if n < 0 { "-" } else { "" };
    Some(if places == 0 {
        format!("{sign}{int}")
    } else {
        format!("{sign}{int}.{frac}")
    })
}

/// An equivalent spelling of an exact amount: a scaled ratio, a decimal with trailing zeros, or the plain form.
fn spell(value: R, rng: &mut Rng) -> String {
    let (n, d) = (value.numerator(), value.denominator());
    match rng.below(3) {
        0 => {
            let k = 2 + rng.below(8) as i128;
            format!("{}/{}", n * k, d * k)
        }
        1 => decimal(n, d, rng.below(3)).unwrap_or_else(|| value.to_string()),
        _ => value.to_string(),
    }
}

/// An equivalent spelling of an unquoted datasheet number, or of each number in an array: trailing zeros.
fn respell_numbers(value: &str, rng: &mut Rng) -> String {
    let one = |text: &str, rng: &mut Rng| {
        let zeros = "0".repeat(rng.below(3));
        if zeros.is_empty() {
            text.to_owned()
        } else if text.contains('.') {
            format!("{text}{zeros}")
        } else {
            format!("{text}.{zeros}")
        }
    };
    if let Some(inner) = value.strip_prefix('[').and_then(|v| v.strip_suffix(']')) {
        let items: Vec<String> = inner.split(',').map(|x| one(x.trim(), rng)).collect();
        format!("[{}]", items.join(", "))
    } else if value.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        one(value, rng)
    } else {
        value.to_owned()
    }
}

/// How one presentation variant is written.
#[derive(Clone, Copy)]
struct Style {
    permute: bool,
    keys: bool,
    space: bool,
    comments: bool,
    amounts: bool,
    numbers: bool,
}

fn emit(head: &str, entries: &[Entry], tail: &str, style: Style, rng: &mut Rng) -> String {
    let mut text = head.to_owned();
    for (n, entry) in entries.iter().enumerate() {
        if style.comments && rng.below(2) == 0 {
            text.push_str(&format!("  # null-variant comment {n}\n\n"));
        }
        let mut entry = entry.clone();
        if style.keys {
            let perm = rng.permutation(entry.len());
            let mut shuffled = entry.clone();
            for (old, new) in perm.into_iter().enumerate() {
                shuffled[new] = entry[old].clone();
            }
            entry = shuffled;
        }
        text.push_str("  {");
        for (i, (key, value)) in entry.iter().enumerate() {
            let value = match key.as_str() {
                "amount" if style.amounts => match value.trim_matches('"').parse::<R>() {
                    Ok(v) => format!("\"{}\"", spell(v, rng)),
                    Err(_) => value.clone(),
                },
                "oh_number" | "nominal" | "nco_pct" if style.numbers => respell_numbers(value, rng),
                _ => value.clone(),
            };
            let sep = if i == 0 {
                " "
            } else if style.space && rng.below(3) == 0 {
                ",\n      "
            } else {
                ", "
            };
            let eq = if style.space && rng.below(2) == 0 {
                "  =   "
            } else {
                " = "
            };
            text.push_str(&format!("{sep}{key}{eq}{value}"));
        }
        text.push_str(" },\n");
    }
    text.push_str(tail);
    text
}

fn compile(text: &str) -> Result<CompiledRecipe, String> {
    RecipeDecl::from_toml(text)
        .and_then(|decl| decl.compile())
        .map_err(|r| format!("{}: {}", r.code.as_str(), r.reason))
}

/// Gate checks shared by every family: each derived basis sums to exactly one (CG0-04), and every basis's
/// ingredient-merged fractions equal the honest ones (CG3-07).
fn simplex_and_merge(honest: &CompiledRecipe, got: &CompiledRecipe) -> (bool, bool) {
    let sums_to_one = got.spec.derived().values().all(|simplex| {
        simplex
            .fractions()
            .values()
            .try_fold(R::ZERO, |a, b| a.checked_add(*b))
            .is_ok_and(|s| s == R::ONE)
    });
    let merged = honest.spec.derived().keys().all(|basis| {
        got.spec.ingredient_fractions(basis).ok() == honest.spec.ingredient_fractions(basis).ok()
    });
    (sums_to_one, merged)
}

/// A balance's numbers without its conversion trace. `PuBalance::receipts` holds one receipt per polyol slot, named by
/// the slot, so splitting a polyol adds a receipt while every equivalent, requirement and dose stays the same.
fn balance_numbers(
    balance: &Option<pu::PuBalance>,
) -> Option<([RationalInterval; 8], pu::AcidConvention)> {
    balance.as_ref().map(|b| {
        (
            [
                b.hydroxyl_equivalents,
                b.water_equivalents,
                b.additional_equivalents,
                b.acid_equivalents,
                b.total_active_h_equivalents,
                b.required_nco_equivalents,
                b.nco_equivalent_weight,
                b.required_isocyanate_mass_g,
            ],
            b.acid_convention,
        )
    })
}

#[derive(Default)]
struct Tally {
    variants: usize,
    refused: usize,
    cg0_04: usize,
    cg3_07: usize,
    other: usize,
    first: Vec<String>,
}

impl Tally {
    fn alarm(&mut self, what: String) {
        if self.first.len() < 5 {
            self.first.push(what);
        }
    }
    fn json(&self, family: &str) -> String {
        format!(
            "{{\"family\":\"{family}\",\"variants\":{},\"refused\":{},\"cg0_04_alarms\":{},\"cg3_07_alarms\":{},\"other_alarms\":{}}}",
            self.variants, self.refused, self.cg0_04, self.cg3_07, self.other
        )
    }
    fn false_alarms(&self) -> usize {
        self.refused + self.cg0_04 + self.cg3_07 + self.other
    }
}

#[test]
fn fw60_02d_formulation_gates_raise_no_false_alarm_on_null_variants() {
    let seed = master_seed(600_210);
    let mut rng = Rng::new(seed);
    let text = fixture("recipes/illustrative-2k-pu-a.toml");
    let honest = compile(&text).unwrap();
    let (head, entries, tail) = split_slots(&text);
    assert_eq!(
        entries.len(),
        honest.spec.slots().len(),
        "every slot entry parsed"
    );
    let names: Vec<String> = entries
        .iter()
        .map(|e| get(e, "name").trim_matches('"').to_owned())
        .collect();
    let feed = honest.spec.basis(FEED).unwrap().fractions().clone();
    let in_order =
        |order: &[String], fractions: &std::collections::BTreeMap<String, R>| -> Vec<(String, R)> {
            order.iter().map(|n| (n.clone(), fractions[n])).collect()
        };
    let honest_order = in_order(&names, &feed);
    let honest_hashed: Vec<R> = feed
        .iter()
        .collect::<HashMap<_, _>>()
        .into_values()
        .copied()
        .collect();

    // Presentation: the same recipe, written differently.
    let (mut present, mut ids_changed) = (Tally::default(), 0usize);
    let (mut plant_order, mut plant_hash, mut plant_text) = (0usize, 0usize, 0usize);
    for n in 0..PRESENTATION {
        let all = n % 5 == 4;
        let style = Style {
            permute: all || n % 5 == 0,
            keys: all || n % 5 == 1,
            space: all || n % 5 == 1,
            comments: all || n % 5 == 1,
            amounts: all || n % 5 == 2,
            numbers: all || n % 5 == 3,
        };
        let mut order: Vec<usize> = (0..entries.len()).collect();
        if style.permute {
            let perm = rng.permutation(entries.len());
            for (old, new) in perm.into_iter().enumerate() {
                order[new] = old;
            }
        }
        let shuffled: Vec<Entry> = order.iter().map(|&i| entries[i].clone()).collect();
        let variant = emit(&head, &shuffled, &tail, style, &mut rng);
        present.variants += 1;
        let got = match compile(&variant) {
            Ok(got) => got,
            Err(e) => {
                present.refused += 1;
                present.alarm(format!("refused: {e}\n{variant}"));
                continue;
            }
        };
        let (sums, merged) = simplex_and_merge(&honest, &got);
        if !sums || got.spec.derived() != honest.spec.derived() {
            present.cg0_04 += 1;
            present.alarm(format!("simplex changed\n{variant}"));
        }
        if !merged {
            present.cg3_07 += 1;
            present.alarm(format!("merged fractions changed\n{variant}"));
        }
        if got.balance_nominal != honest.balance_nominal
            || got.balance_range != honest.balance_range
        {
            present.other += 1;
            present.alarm(format!("balance changed\n{variant}"));
        }
        if got.spec.id() != honest.spec.id() {
            ids_changed += 1;
            present.alarm(format!("formulation id changed\n{variant}"));
        }
        // The planted checks, over the same variants.
        let declared: Vec<String> = order.iter().map(|&i| names[i].clone()).collect();
        let got_feed = got.spec.basis(FEED).unwrap().fractions();
        plant_order += usize::from(in_order(&declared, got_feed) != honest_order);
        let hashed: Vec<R> = got_feed
            .iter()
            .collect::<HashMap<_, _>>()
            .into_values()
            .copied()
            .collect();
        plant_hash += usize::from(hashed != honest_hashed);
        plant_text += usize::from(variant != text);
    }
    present.other += ids_changed;

    // Scale: every commanded amount times one positive factor leaves every fraction unchanged (G-DATA-90).
    let mut scale = Tally::default();
    let honest_hdi = honest.spec.amounts()["hdi_trimer"];
    let plain = Style {
        permute: false,
        keys: false,
        space: false,
        comments: false,
        amounts: false,
        numbers: false,
    };
    for _ in 0..SCALE {
        let factor = R::new(1 + rng.below(999) as i128, 1 + rng.below(999) as i128).unwrap();
        let scaled: Vec<Entry> = entries
            .iter()
            .map(|e| {
                let mut e = e.clone();
                if let Some(v) = amount(&e) {
                    set(
                        &mut e,
                        "amount",
                        format!("\"{}\"", v.checked_mul(factor).unwrap()),
                    );
                }
                e
            })
            .collect();
        let variant = emit(&head, &scaled, &tail, plain, &mut rng);
        scale.variants += 1;
        let got = match compile(&variant) {
            Ok(got) => got,
            Err(e) => {
                scale.refused += 1;
                scale.alarm(format!("refused at factor {factor}: {e}"));
                continue;
            }
        };
        let (sums, merged) = simplex_and_merge(&honest, &got);
        if !sums || got.spec.derived() != honest.spec.derived() {
            scale.cg0_04 += 1;
            scale.alarm(format!("simplex changed at factor {factor}"));
        }
        if !merged {
            scale.cg3_07 += 1;
            scale.alarm(format!("merged fractions changed at factor {factor}"));
        }
        if got.spec.amounts()["hdi_trimer"] != honest_hdi.checked_mul(factor).unwrap() {
            scale.other += 1;
            scale.alarm(format!("isocyanate dose not scaled by {factor}"));
        }
    }

    // Split: one ingredient in two slots with the same identity is the same composition (CG3-07, PD-31).
    let mut split = Tally::default();
    for _ in 0..SPLIT {
        let target = SPLITTABLE[rng.below(SPLITTABLE.len())];
        let at = names.iter().position(|n| n == target).unwrap();
        let whole = amount(&entries[at]).unwrap();
        let part = whole
            .checked_mul(R::new(1 + rng.below(99) as i128, 100).unwrap())
            .unwrap();
        let mut first = entries[at].clone();
        let mut second = entries[at].clone();
        set(&mut first, "amount", format!("\"{part}\""));
        set(
            &mut second,
            "amount",
            format!("\"{}\"", whole.checked_sub(part).unwrap()),
        );
        set(&mut second, "name", format!("\"{target}_part2\""));
        let mut split_entries = entries.clone();
        split_entries[at] = first;
        split_entries.insert(rng.below(split_entries.len() + 1), second);
        let variant = emit(&head, &split_entries, &tail, plain, &mut rng);
        split.variants += 1;
        let got = match compile(&variant) {
            Ok(got) => got,
            Err(e) => {
                split.refused += 1;
                split.alarm(format!("refused splitting {target}: {e}"));
                continue;
            }
        };
        let (sums, merged) = simplex_and_merge(&honest, &got);
        if !sums {
            split.cg0_04 += 1;
            split.alarm(format!(
                "a basis does not sum to one after splitting {target}"
            ));
        }
        if !merged {
            split.cg3_07 += 1;
            split.alarm(format!("merged fractions changed after splitting {target}"));
        }
        if got.spec.amounts()["hdi_trimer"] != honest_hdi
            || balance_numbers(&got.balance_nominal) != balance_numbers(&honest.balance_nominal)
            || balance_numbers(&got.balance_range) != balance_numbers(&honest.balance_range)
        {
            split.other += 1;
            split.alarm(format!("dose or balance changed after splitting {target}"));
        }
    }

    let false_alarms = present.false_alarms() + scale.false_alarms() + split.false_alarms();
    let variants = present.variants + scale.variants + split.variants;
    println!(
        "FW60NULL {{\"seed\":{seed},\"gates\":[\"G-VV-CG0-03\",\"G-VV-CG0-04\",\"G-VV-CG3-07\"],\"variants\":{variants},\
         \"false_alarms\":{false_alarms},\"families\":[{},{},{}],\"ids_changed\":{ids_changed},\
         \"planted_order_alarms\":{plant_order},\"planted_hash_alarms\":{plant_hash},\"planted_text_alarms\":{plant_text}}}",
        present.json("presentation"),
        scale.json("scale"),
        split.json("split")
    );
    let first: Vec<&String> = present
        .first
        .iter()
        .chain(&scale.first)
        .chain(&split.first)
        .collect();
    assert_eq!(
        false_alarms, 0,
        "seed {seed}: false alarms on null variants:\n{first:#?}"
    );
    assert!(
        plant_order > 0 && plant_hash > 0 && plant_text > 0,
        "a planted check raised no alarm"
    );
}

// ===============================================================================================================
// FW-60.08: G-DATA-15 equivalence null-variant challenge on illustrative-2k-pu-a (§31.5) and
// illustrative-visco-pcm-b (§31.6) with independent exact-rational reference expressions, planted
// regressions (order-sensitive + 1-unit exact error + original 3 planted recipes), and deterministic replay.

mod g_data_15_equivalence {
    use super::*;
    use fchem_elements::RationalInterval as I;
    use fchem_formulation::basis::{SOLIDS, package_basis};
    use fchem_formulation::equivalents::achieved_index;
    use std::collections::{BTreeMap, BTreeSet};

    const COATING_PATH: &str = "recipes/illustrative-2k-pu-a.toml";
    const FOAM_PATH: &str = "recipes/illustrative-visco-pcm-b.toml";
    const VARIANTS_PER_RECIPE: usize = 1_024;
    const DEFAULT_SEED: u64 = 600_801;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum RecipeKind {
        Coating,
        Foam,
    }

    impl RecipeKind {
        const fn name(self) -> &'static str {
            match self {
                Self::Coating => "illustrative-2k-pu-a",
                Self::Foam => "illustrative-visco-pcm-b",
            }
        }
        const fn fixture_path(self) -> &'static str {
            match self {
                Self::Coating => COATING_PATH,
                Self::Foam => FOAM_PATH,
            }
        }
        const fn tag(self) -> u64 {
            match self {
                Self::Coating => 0xC0A7_1001,
                Self::Foam => 0xF0A3_2002,
            }
        }
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct FinalAfterCo2Ref {
        co2_loss: I,
        final_mass: I,
        capsule_fraction: I,
        capsule_fraction_complete_conversion: R,
        core_fraction: I,
        core_fraction_nominal: R,
    }

    /// Exact scientific projection computed directly from the §31.5 / §31.6 plan expressions,
    /// independent of `RecipeDecl::compile`.
    #[derive(Clone, Debug, PartialEq, Eq)]
    struct IndependentRef {
        iso_slot: &'static str,
        iso_dose_nom: R,
        balance_nom: [I; 8],
        balance_range: [I; 8],
        acid_convention: pu::AcidConvention,
        achieved_index_nom: I,
        achieved_index_range: I,
        counterfactual_without_water: R,
        basis_totals: BTreeMap<String, R>,
        basis_fractions: BTreeMap<String, BTreeMap<String, R>>,
        final_after_co2: Option<FinalAfterCo2Ref>,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct CaseMismatch {
        recipe: &'static str,
        case_index: usize,
        seed: u64,
        input_digest: String,
        field: String,
        expected: String,
        actual: String,
    }

    fn q(text: &str) -> R {
        support::q(text)
    }

    fn mul_div(expr: &[(&str, &str)]) -> R {
        expr.iter().fold(R::ONE, |acc, (op, value)| match *op {
            "*" => acc.checked_mul(q(value)).unwrap(),
            "/" => acc.checked_div(q(value)).unwrap(),
            _ => unreachable!(),
        })
    }

    fn sum_r(values: &[R]) -> R {
        values
            .iter()
            .try_fold(R::ZERO, |acc, v| acc.checked_add(*v))
            .unwrap()
    }

    fn fractions_of(amounts: &[(&str, R)]) -> (R, BTreeMap<String, R>) {
        let total = amounts
            .iter()
            .try_fold(R::ZERO, |acc, (_, v)| acc.checked_add(*v))
            .unwrap();
        let mut out = BTreeMap::new();
        for &(name, value) in amounts {
            out.insert(name.to_owned(), value.checked_div(total).unwrap());
        }
        (total, out)
    }

    fn coating_reference() -> IndependentRef {
        // §31.5 exact plan expressions.
        let diol_nom = mul_div(&[("*", "70"), ("*", "112"), ("/", "56105")]);
        let diol_lo = mul_div(&[("*", "70"), ("*", "108"), ("/", "56105")]);
        let diol_hi = mul_div(&[("*", "70"), ("*", "116"), ("/", "56105")]);
        let triol_nom = mul_div(&[("*", "10"), ("*", "330"), ("/", "56105")]);
        let triol_lo = mul_div(&[("*", "10"), ("*", "320"), ("/", "56105")]);
        let triol_hi = mul_div(&[("*", "10"), ("*", "340"), ("/", "56105")]);

        let oh_nom = sum_r(&[diol_nom, triol_nom]);
        let oh_lo = sum_r(&[diol_lo, triol_lo]);
        let oh_hi = sum_r(&[diol_hi, triol_hi]);
        let water_eq = mul_div(&[("*", "0.06"), ("/", "9.0075")]);
        let active_nom = sum_r(&[oh_nom, water_eq]);
        let active_lo = sum_r(&[oh_lo, water_eq]);
        let active_hi = sum_r(&[oh_hi, water_eq]);

        let idx = q("1.05");
        let req_nco_nom = idx.checked_mul(active_nom).unwrap();
        let req_nco_lo = idx.checked_mul(active_lo).unwrap();
        let req_nco_hi = idx.checked_mul(active_hi).unwrap();

        let ew_nco_nom = mul_div(&[("*", "4201.7"), ("/", "21.8")]);
        let ew_nco_lo = mul_div(&[("*", "4201.7"), ("/", "22.1")]);
        let ew_nco_hi = mul_div(&[("*", "4201.7"), ("/", "21.5")]);

        let dose_nom = req_nco_nom.checked_mul(ew_nco_nom).unwrap();
        let dose_lo = req_nco_lo.checked_mul(ew_nco_lo).unwrap();
        let dose_hi = req_nco_hi.checked_mul(ew_nco_hi).unwrap();

        let ach_lo = dose_nom
            .checked_div(ew_nco_hi)
            .unwrap()
            .checked_mul(R::integer(100))
            .unwrap()
            .checked_div(active_hi)
            .unwrap();
        let ach_hi = dose_nom
            .checked_div(ew_nco_lo)
            .unwrap()
            .checked_mul(R::integer(100))
            .unwrap()
            .checked_div(active_lo)
            .unwrap();

        let counterfactual_without_water = idx
            .checked_mul(oh_nom)
            .unwrap()
            .checked_mul(ew_nco_nom)
            .unwrap();

        let all = [
            ("polyester_diol", q("70")),
            ("triol", q("10")),
            ("solvent", q("40")),
            ("catalyst", q("0.05")),
            ("water", q("0.06")),
            ("hdi_trimer", dose_nom),
        ];
        let pkg_a = [
            ("polyester_diol", q("70")),
            ("triol", q("10")),
            ("solvent", q("40")),
            ("catalyst", q("0.05")),
            ("water", q("0.06")),
        ];
        let pkg_b = [("hdi_trimer", dose_nom)];
        let solids = [
            ("polyester_diol", q("70")),
            ("triol", q("10")),
            ("catalyst", q("0.05")),
            ("water", q("0.06")),
            ("hdi_trimer", dose_nom),
        ];

        let mut basis_totals = BTreeMap::new();
        let mut basis_fractions = BTreeMap::new();
        for (name, items) in [
            (FEED.to_owned(), &all[..]),
            (package_basis("A"), &pkg_a[..]),
            (package_basis("B"), &pkg_b[..]),
            (SOLIDS.to_owned(), &solids[..]),
        ] {
            let (total, frac) = fractions_of(items);
            basis_totals.insert(name.clone(), total);
            basis_fractions.insert(name, frac);
        }

        let zero = I::point(R::ZERO);
        IndependentRef {
            iso_slot: "hdi_trimer",
            iso_dose_nom: dose_nom,
            balance_nom: [
                I::point(oh_nom),
                I::point(water_eq),
                zero,
                zero,
                I::point(active_nom),
                I::point(req_nco_nom),
                I::point(ew_nco_nom),
                I::point(dose_nom),
            ],
            balance_range: [
                I::new(oh_lo, oh_hi).unwrap(),
                I::point(water_eq),
                zero,
                zero,
                I::new(active_lo, active_hi).unwrap(),
                I::new(req_nco_lo, req_nco_hi).unwrap(),
                I::new(ew_nco_lo, ew_nco_hi).unwrap(),
                I::new(dose_lo, dose_hi).unwrap(),
            ],
            acid_convention: pu::AcidConvention::ExcludeDeclared,
            achieved_index_nom: I::point(q("105")),
            achieved_index_range: I::new(ach_lo, ach_hi).unwrap(),
            counterfactual_without_water,
            basis_totals,
            basis_fractions,
            final_after_co2: None,
        }
    }

    fn foam_reference() -> IndependentRef {
        // §31.6 exact plan expressions.
        let pa_nom = mul_div(&[("*", "70"), ("*", "56"), ("/", "56105")]);
        let pa_lo = mul_div(&[("*", "70"), ("*", "54"), ("/", "56105")]);
        let pa_hi = mul_div(&[("*", "70"), ("*", "58"), ("/", "56105")]);
        let pb_nom = mul_div(&[("*", "30"), ("*", "170"), ("/", "56105")]);
        let pb_lo = mul_div(&[("*", "30"), ("*", "160"), ("/", "56105")]);
        let pb_hi = mul_div(&[("*", "30"), ("*", "180"), ("/", "56105")]);

        let oh_nom = sum_r(&[pa_nom, pb_nom]);
        let oh_lo = sum_r(&[pa_lo, pb_lo]);
        let oh_hi = sum_r(&[pa_hi, pb_hi]);
        let water_eq = mul_div(&[("*", "1.8"), ("/", "9.0075")]);
        let deoa_eq = q("0.5")
            .checked_div(mul_div(&[("*", "105.14"), ("/", "3")]))
            .unwrap();

        let active_nom = sum_r(&[oh_nom, water_eq, deoa_eq]);
        let active_lo = sum_r(&[oh_lo, water_eq, deoa_eq]);
        let active_hi = sum_r(&[oh_hi, water_eq, deoa_eq]);

        let idx = q("0.90");
        let req_nco_nom = idx.checked_mul(active_nom).unwrap();
        let req_nco_lo = idx.checked_mul(active_lo).unwrap();
        let req_nco_hi = idx.checked_mul(active_hi).unwrap();

        let ew_pmdi_nom = mul_div(&[("*", "4201.7"), ("/", "31.0")]);
        let ew_pmdi_lo = mul_div(&[("*", "4201.7"), ("/", "31.5")]);
        let ew_pmdi_hi = mul_div(&[("*", "4201.7"), ("/", "30.5")]);

        let pmdi_nom = req_nco_nom.checked_mul(ew_pmdi_nom).unwrap();
        let pmdi_lo = req_nco_lo.checked_mul(ew_pmdi_lo).unwrap();
        let pmdi_hi = req_nco_hi.checked_mul(ew_pmdi_hi).unwrap();

        let ach_lo = pmdi_nom
            .checked_div(ew_pmdi_hi)
            .unwrap()
            .checked_mul(R::integer(100))
            .unwrap()
            .checked_div(active_hi)
            .unwrap();
        let ach_hi = pmdi_nom
            .checked_div(ew_pmdi_lo)
            .unwrap()
            .checked_mul(R::integer(100))
            .unwrap()
            .checked_div(active_lo)
            .unwrap();

        let counterfactual_without_water = idx
            .checked_mul(sum_r(&[oh_nom, deoa_eq]))
            .unwrap()
            .checked_mul(ew_pmdi_nom)
            .unwrap();

        let all = [
            ("polyol_a", q("70")),
            ("polyol_b", q("30")),
            ("water", q("1.8")),
            ("deoa", q("0.5")),
            ("surfactant", q("1.0")),
            ("catalysts", q("0.3")),
            ("mpcm", q("15")),
            ("pmdi", pmdi_nom),
        ];
        let (feed_total, feed_frac) = fractions_of(&all);
        let mut basis_totals = BTreeMap::new();
        let mut basis_fractions = BTreeMap::new();
        basis_totals.insert(FEED.to_owned(), feed_total);
        basis_fractions.insert(FEED.to_owned(), feed_frac);

        // §31.6 derivation-only final-after-co2 rows (never an achieved-state measurement).
        let co2_hi = mul_div(&[("*", "1.8"), ("/", "18.015"), ("*", "44.009")]);
        let co2_lo = req_nco_nom
            .checked_sub(sum_r(&[oh_nom, deoa_eq]))
            .unwrap()
            .checked_div(R::integer(2))
            .unwrap()
            .checked_mul(q("44.009"))
            .unwrap();
        let final_lo = feed_total.checked_sub(co2_hi).unwrap();
        let final_hi = feed_total.checked_sub(co2_lo).unwrap();
        let cap_lo = q("15").checked_div(final_hi).unwrap();
        let cap_hi = q("15").checked_div(final_lo).unwrap();
        let core_lo = cap_lo.checked_mul(q("0.80")).unwrap();
        let core_hi = cap_hi.checked_mul(q("0.90")).unwrap();
        let core_nom = cap_hi.checked_mul(q("0.85")).unwrap();

        let zero = I::point(R::ZERO);
        IndependentRef {
            iso_slot: "pmdi",
            iso_dose_nom: pmdi_nom,
            balance_nom: [
                I::point(oh_nom),
                I::point(water_eq),
                I::point(deoa_eq),
                zero,
                I::point(active_nom),
                I::point(req_nco_nom),
                I::point(ew_pmdi_nom),
                I::point(pmdi_nom),
            ],
            balance_range: [
                I::new(oh_lo, oh_hi).unwrap(),
                I::point(water_eq),
                I::point(deoa_eq),
                zero,
                I::new(active_lo, active_hi).unwrap(),
                I::new(req_nco_lo, req_nco_hi).unwrap(),
                I::new(ew_pmdi_lo, ew_pmdi_hi).unwrap(),
                I::new(pmdi_lo, pmdi_hi).unwrap(),
            ],
            acid_convention: pu::AcidConvention::ExcludeDeclared,
            achieved_index_nom: I::point(q("90")),
            achieved_index_range: I::new(ach_lo, ach_hi).unwrap(),
            counterfactual_without_water,
            basis_totals,
            basis_fractions,
            final_after_co2: Some(FinalAfterCo2Ref {
                co2_loss: I::new(co2_lo, co2_hi).unwrap(),
                final_mass: I::new(final_lo, final_hi).unwrap(),
                capsule_fraction: I::new(cap_lo, cap_hi).unwrap(),
                capsule_fraction_complete_conversion: cap_hi,
                core_fraction: I::new(core_lo, core_hi).unwrap(),
                core_fraction_nominal: core_nom,
            }),
        }
    }

    fn case_rng(seed: u64, kind: RecipeKind, case_index: usize) -> Rng {
        let mut mixer =
            Rng::new(seed ^ kind.tag() ^ (case_index as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let derived = mixer.next_u64() ^ mixer.next_u64().rotate_left(17);
        Rng::new(derived)
    }

    fn spell_quoted_decimal_or_ratio(text: &str, rng: &mut Rng) -> String {
        if let Some((num_s, den_s)) = text.split_once('/') {
            let num = q(num_s);
            let den = q(den_s);
            let ratio = num.checked_div(den).unwrap();
            return match rng.below(4) {
                0 => {
                    let z1 = "0".repeat(1 + rng.below(3));
                    let z2 = "0".repeat(1 + rng.below(2));
                    let ns = if num_s.contains('.') {
                        format!("{num_s}{z1}")
                    } else {
                        format!("{num_s}.{z1}")
                    };
                    let ds = if den_s.contains('.') {
                        format!("{den_s}{z2}")
                    } else {
                        format!("{den_s}.{z2}")
                    };
                    format!("{ns}/{ds}")
                }
                1 => {
                    let k = 2 + rng.below(7) as i128;
                    format!("{}/{}", ratio.numerator() * k, ratio.denominator() * k)
                }
                2 => format!("{}/{}", ratio.numerator(), ratio.denominator()),
                _ => text.to_owned(),
            };
        }
        let val = q(text);
        let (n, d) = (val.numerator(), val.denominator());
        match rng.below(4) {
            0 | 1 => decimal(n, d, 1 + rng.below(4)).unwrap_or_else(|| val.to_string()),
            2 => {
                let k = 2 + rng.below(9) as i128;
                format!("{}/{}", n * k, d * k)
            }
            _ => decimal(n, d, 0).unwrap_or_else(|| val.to_string()),
        }
    }

    fn shuffle_vec<T>(mut items: Vec<T>, rng: &mut Rng) -> Vec<T> {
        let perm = rng.permutation(items.len());
        let mut out: Vec<Option<T>> = (0..items.len()).map(|_| None).collect();
        for (item, new_idx) in items.drain(..).zip(perm) {
            out[new_idx] = Some(item);
        }
        out.into_iter().map(Option::unwrap).collect()
    }

    fn render_inline_table(
        pairs: &[(String, String)],
        multiline: bool,
        wide_eq: bool,
        rng: &mut Rng,
    ) -> String {
        let mut out = String::from("{");
        for (i, (k, v)) in pairs.iter().enumerate() {
            let sep = if i == 0 {
                if multiline && rng.below(2) == 0 {
                    "\n    "
                } else {
                    " "
                }
            } else if multiline && rng.below(2) == 0 {
                ",\n    "
            } else {
                ", "
            };
            let eq = if wide_eq && rng.below(2) == 0 {
                "  =   "
            } else {
                " = "
            };
            out.push_str(&format!("{sep}{k}{eq}{v}"));
        }
        out.push_str(" }");
        out
    }

    /// Generate one deterministic, replayable, cheap meaning-preserving serialization of `kind`.
    /// Uses ONLY comments, whitespace, independent key/slot/section order, and equivalent exact
    /// quoted/unquoted number spellings.
    fn generate_presentation_variant(
        kind: RecipeKind,
        base_entries: &[Entry],
        seed: u64,
        case_index: usize,
    ) -> (String, Vec<String>) {
        let mut rng = case_rng(seed, kind, case_index);
        // Subfamily cycles so every single allowed presentation transform is tested standalone and combined.
        let mode = case_index % 6;
        let permute_slots = matches!(mode, 0 | 5);
        let permute_keys = matches!(mode, 1 | 5);
        let vary_space_comments = matches!(mode, 2 | 5);
        let respell_quoted = matches!(mode, 3 | 5);
        let respell_datasheet = matches!(mode, 4 | 5);

        let eq = if vary_space_comments && rng.below(2) == 0 {
            "  =   "
        } else {
            " = "
        };

        let mut slot_indices: Vec<usize> = (0..base_entries.len()).collect();
        if permute_slots {
            slot_indices = shuffle_vec(slot_indices, &mut rng);
        }
        let slot_order_names: Vec<String> = slot_indices
            .iter()
            .map(|&i| get(&base_entries[i], "name").trim_matches('"').to_owned())
            .collect();

        // Build `slot = [ ... ]` value.
        let mut slot_block = String::from("[\n");
        for (pos, &idx) in slot_indices.iter().enumerate() {
            if vary_space_comments && rng.below(2) == 0 {
                slot_block.push_str(&format!(
                    "  # fw60-08 {} case={case_index} slot_pos={pos}\n",
                    kind.name()
                ));
            }
            let mut entry = base_entries[idx].clone();
            if permute_keys {
                entry = shuffle_vec(entry, &mut rng);
            }
            let rendered_pairs: Vec<(String, String)> = entry
                .into_iter()
                .map(|(k, v)| {
                    let v2 = match k.as_str() {
                        "amount" if respell_quoted => {
                            let inner = v.trim_matches('"');
                            if inner == "from_index" {
                                v
                            } else {
                                format!("\"{}\"", spell_quoted_decimal_or_ratio(inner, &mut rng))
                            }
                        }
                        "eq_weight" if respell_quoted => {
                            let inner = v.trim_matches('"');
                            format!("\"{}\"", spell_quoted_decimal_or_ratio(inner, &mut rng))
                        }
                        "oh_number" | "nominal" | "nco_pct" if respell_datasheet => {
                            respell_numbers(&v, &mut rng)
                        }
                        _ => v,
                    };
                    (k, v2)
                })
                .collect();
            slot_block.push_str("  ");
            slot_block.push_str(&render_inline_table(
                &rendered_pairs,
                vary_space_comments,
                vary_space_comments,
                &mut rng,
            ));
            slot_block.push_str(",\n");
        }
        slot_block.push(']');

        // Build `entry_basis` and `target_index` root values.
        let (entry_basis_val, mut ti_pairs) = match kind {
            RecipeKind::Coating => (
                "\"mass_g\"".to_owned(),
                vec![
                    (
                        "value".to_owned(),
                        if respell_quoted {
                            format!("\"{}\"", spell_quoted_decimal_or_ratio("105", &mut rng))
                        } else {
                            "\"105\"".to_owned()
                        },
                    ),
                    ("count_water".to_owned(), "true".to_owned()),
                ],
            ),
            RecipeKind::Foam => {
                let mut refs = ["\"polyol_a\"", "\"polyol_b\""];
                if permute_keys && rng.below(2) == 0 {
                    refs.swap(0, 1);
                }
                let eb = format!("{{ pphp = [{}] }}", refs.join(", "));
                let ti = vec![
                    (
                        "value".to_owned(),
                        if respell_quoted {
                            format!("\"{}\"", spell_quoted_decimal_or_ratio("90", &mut rng))
                        } else {
                            "\"90\"".to_owned()
                        },
                    ),
                    ("count_water".to_owned(), "true".to_owned()),
                    ("count_amines".to_owned(), "true".to_owned()),
                ];
                (eb, ti)
            }
        };
        if permute_keys {
            ti_pairs = shuffle_vec(ti_pairs, &mut rng);
        }
        let target_index_val = render_inline_table(
            &ti_pairs,
            vary_space_comments,
            vary_space_comments,
            &mut rng,
        );

        let mut root_fields = vec![
            ("schema", "\"fchem.recipe.v1\"".to_owned()),
            ("values", "\"illustrative\"".to_owned()),
            ("entry_basis", entry_basis_val),
            ("conversions", "\"PU-CONV-1\"".to_owned()),
            ("target_index", target_index_val),
            ("slot", slot_block),
        ];
        if permute_keys {
            root_fields = shuffle_vec(root_fields, &mut rng);
        }

        // Build sections (`[route]`, plus `[subassembly.mpcm-core-shell]` for foam).
        let mut sections: Vec<String> = Vec::new();
        let route_ops = match kind {
            RecipeKind::Coating => {
                "[\"mix A:B\", \"apply 60 µm wet\", \"flash 10 min 296 K\", \"cure 30 min 353 K\", \"condition 7 d 296 K 0.5 RH\"]"
            }
            RecipeKind::Foam => {
                "[\"premix polyols+water+additives\", \"disperse mpcm\", \"add pmdi\", \"free-rise\", \"cure 24 h 296 K\", \"crush\"]"
            }
        };
        sections.push(format!("[route]\nops{eq}{route_ops}\n"));

        if kind == RecipeKind::Foam {
            let mut shell_pairs = vec![
                ("grade".to_owned(), "\"ILLUSTRATIVE-SHELL\"".to_owned()),
                (
                    "spec".to_owned(),
                    "\"blake3:08a3f6f8fb3b5207a84b87bbeeb0ff571cb05a408f876051e1db6596f55e134d\""
                        .to_owned(),
                ),
                ("spec_revision".to_owned(), "\"illustrative-r1\"".to_owned()),
                ("tier".to_owned(), "\"T-OPEN\"".to_owned()),
            ];
            if permute_keys {
                shell_pairs = shuffle_vec(shell_pairs, &mut rng);
            }
            let cmf = if respell_datasheet {
                respell_numbers("[0.80, 0.90]", &mut rng)
            } else {
                "[0.80, 0.90]".to_owned()
            };
            let cmf_nom = if respell_datasheet {
                respell_numbers("0.85", &mut rng)
            } else {
                "0.85".to_owned()
            };
            let mut sub_fields = vec![
                ("core", "{ smiles = \"CCCCCCCCCCCCCCCCCC\" }".to_owned()),
                (
                    "shell",
                    render_inline_table(
                        &shell_pairs,
                        vary_space_comments,
                        vary_space_comments,
                        &mut rng,
                    ),
                ),
                ("core_mass_fraction", cmf),
                ("core_mass_fraction_nominal", cmf_nom),
            ];
            if permute_keys {
                sub_fields = shuffle_vec(sub_fields, &mut rng);
            }
            let mut sub_sec = String::from("[subassembly.mpcm-core-shell]\n");
            for (k, v) in sub_fields {
                sub_sec.push_str(&format!("{k}{eq}{v}\n"));
            }
            sections.push(sub_sec);
            if permute_keys && rng.below(2) == 0 {
                sections.swap(0, 1);
            }
        }

        // Assemble full TOML with deterministic unique header comment guaranteeing >=1,000 distinct serializations.
        let mut out = format!(
            "# fw60-08 equivalent serialization: recipe={} seed={seed} case={case_index} mode={mode}\n",
            kind.name()
        );
        if vary_space_comments {
            out.push('\n');
        }
        for (k, v) in root_fields {
            out.push_str(&format!("{k}{eq}{v}\n"));
            if vary_space_comments && rng.below(2) == 0 {
                out.push('\n');
            }
        }
        for sec in sections {
            if vary_space_comments {
                out.push('\n');
            }
            out.push_str(&sec);
        }
        (out, slot_order_names)
    }

    fn mismatch(
        kind: RecipeKind,
        case_index: usize,
        seed: u64,
        input_digest: &str,
        field: impl Into<String>,
        expected: impl Into<String>,
        actual: impl Into<String>,
    ) -> Box<CaseMismatch> {
        Box::new(CaseMismatch {
            recipe: kind.name(),
            case_index,
            seed,
            input_digest: input_digest.to_owned(),
            field: field.into(),
            expected: expected.into(),
            actual: actual.into(),
        })
    }

    fn verify_against_independent_ref(
        kind: RecipeKind,
        case_index: usize,
        seed: u64,
        text: &str,
        base_id: FormulationId,
        base_route: &Option<ProcessRoute>,
        expected: &IndependentRef,
    ) -> Result<CompiledRecipe, Box<CaseMismatch>> {
        let in_dig = support::digest(text.as_bytes());
        let decl = RecipeDecl::from_toml(text).map_err(|r| {
            mismatch(
                kind,
                case_index,
                seed,
                &in_dig,
                "parse",
                "Ok(RecipeDecl)",
                format!("Err({}: {})", r.code.as_str(), r.reason),
            )
        })?;
        let compiled = decl.compile().map_err(|r| {
            mismatch(
                kind,
                case_index,
                seed,
                &in_dig,
                "compile",
                "Ok(CompiledRecipe)",
                format!("Err({}: {})", r.code.as_str(), r.reason),
            )
        })?;
        if compiled.admitted() {
            return Err(mismatch(
                kind,
                case_index,
                seed,
                &in_dig,
                "compiled.admitted",
                "false",
                "true",
            ));
        }
        if compiled.spec.id() != base_id {
            return Err(mismatch(
                kind,
                case_index,
                seed,
                &in_dig,
                "formulation_id",
                format!("{base_id:?}"),
                format!("{:?}", compiled.spec.id()),
            ));
        }
        if &compiled.route != base_route {
            return Err(mismatch(
                kind,
                case_index,
                seed,
                &in_dig,
                "route",
                format!("{base_route:?}"),
                format!("{:?}", compiled.route),
            ));
        }
        let got_iso = compiled.spec.amounts().get(expected.iso_slot).copied();
        if got_iso != Some(expected.iso_dose_nom) {
            return Err(mismatch(
                kind,
                case_index,
                seed,
                &in_dig,
                "iso_dose_nom",
                expected.iso_dose_nom.to_string(),
                format!("{got_iso:?}"),
            ));
        }

        let got_nom = balance_numbers(&compiled.balance_nominal);
        let exp_nom = Some((expected.balance_nom, expected.acid_convention));
        if got_nom != exp_nom {
            return Err(mismatch(
                kind,
                case_index,
                seed,
                &in_dig,
                "balance_nominal",
                format!("{exp_nom:?}"),
                format!("{got_nom:?}"),
            ));
        }
        let got_rng = balance_numbers(&compiled.balance_range);
        let exp_rng = Some((expected.balance_range, expected.acid_convention));
        if got_rng != exp_rng {
            return Err(mismatch(
                kind,
                case_index,
                seed,
                &in_dig,
                "balance_range",
                format!("{exp_rng:?}"),
                format!("{got_rng:?}"),
            ));
        }
        for i in 0..8 {
            if !expected.balance_range[i].contains(expected.balance_nom[i].lo()) {
                return Err(mismatch(
                    kind,
                    case_index,
                    seed,
                    &in_dig,
                    format!("balance_bracketing[{i}]"),
                    format!("contains({})", expected.balance_nom[i].lo()),
                    format!("{:?}", expected.balance_range[i]),
                ));
            }
        }

        let got_idx_nom = compiled.achieved_index_nominal.as_ref().map(|c| c.value);
        if got_idx_nom != Some(expected.achieved_index_nom) {
            return Err(mismatch(
                kind,
                case_index,
                seed,
                &in_dig,
                "achieved_index_nominal",
                format!("{:?}", expected.achieved_index_nom),
                format!("{got_idx_nom:?}"),
            ));
        }
        let got_idx_rng = compiled.achieved_index_range.as_ref().map(|c| c.value);
        if got_idx_rng != Some(expected.achieved_index_range) {
            return Err(mismatch(
                kind,
                case_index,
                seed,
                &in_dig,
                "achieved_index_range",
                format!("{:?}", expected.achieved_index_range),
                format!("{got_idx_rng:?}"),
            ));
        }
        if !expected
            .achieved_index_range
            .contains(expected.achieved_index_nom.lo())
        {
            return Err(mismatch(
                kind,
                case_index,
                seed,
                &in_dig,
                "achieved_index_bracketing",
                format!("contains({})", expected.achieved_index_nom.lo()),
                format!("{:?}", expected.achieved_index_range),
            ));
        }

        // Derived bases: exact closure (== 1), exact totals, and exact per-slot fractions.
        let got_keys: BTreeSet<&String> = compiled.spec.derived().keys().collect();
        let exp_keys: BTreeSet<&String> = expected.basis_fractions.keys().collect();
        if got_keys != exp_keys {
            return Err(mismatch(
                kind,
                case_index,
                seed,
                &in_dig,
                "derived_bases",
                format!("{exp_keys:?}"),
                format!("{got_keys:?}"),
            ));
        }
        for (basis, exp_fracs) in &expected.basis_fractions {
            let exp_total = expected.basis_totals[basis];
            let got_total = compiled.spec.basis_total(basis);
            if got_total != Some(exp_total) {
                return Err(mismatch(
                    kind,
                    case_index,
                    seed,
                    &in_dig,
                    format!("basis_total[{basis}]"),
                    exp_total.to_string(),
                    format!("{got_total:?}"),
                ));
            }
            let got_simplex = compiled.spec.basis(basis).unwrap().fractions();
            let sum = got_simplex
                .values()
                .try_fold(R::ZERO, |a, b| a.checked_add(*b))
                .unwrap();
            if sum != R::ONE {
                return Err(mismatch(
                    kind,
                    case_index,
                    seed,
                    &in_dig,
                    format!("basis_closure[{basis}]"),
                    "1",
                    sum.to_string(),
                ));
            }
            if got_simplex != exp_fracs {
                return Err(mismatch(
                    kind,
                    case_index,
                    seed,
                    &in_dig,
                    format!("basis_fractions[{basis}]"),
                    format!("{exp_fracs:?}"),
                    format!("{got_simplex:?}"),
                ));
            }
        }

        // Foam final-after-co2 derivation rows (explicitly derivation-only, never achieved-state).
        if let Some(exp_rows) = &expected.final_after_co2 {
            let rows = compiled.final_after_co2_rows("mpcm").map_err(|r| {
                mismatch(
                    kind,
                    case_index,
                    seed,
                    &in_dig,
                    "final_after_co2_rows",
                    "Ok(FinalAfterCo2Rows)",
                    format!("Err({}: {})", r.code.as_str(), r.reason),
                )
            })?;
            if !rows.derivation_only() || rows.admitted() {
                return Err(mismatch(
                    kind,
                    case_index,
                    seed,
                    &in_dig,
                    "final_after_co2.derivation_status",
                    "derivation_only=true,admitted=false",
                    format!(
                        "derivation_only={},admitted={}",
                        rows.derivation_only(),
                        rows.admitted()
                    ),
                ));
            }
            if rows.co2_loss != exp_rows.co2_loss {
                return Err(mismatch(
                    kind,
                    case_index,
                    seed,
                    &in_dig,
                    "final_after_co2.co2_loss",
                    format!("{:?}", exp_rows.co2_loss),
                    format!("{:?}", rows.co2_loss),
                ));
            }
            if rows.final_mass != exp_rows.final_mass {
                return Err(mismatch(
                    kind,
                    case_index,
                    seed,
                    &in_dig,
                    "final_after_co2.final_mass",
                    format!("{:?}", exp_rows.final_mass),
                    format!("{:?}", rows.final_mass),
                ));
            }
            if rows.capsule_fraction != exp_rows.capsule_fraction {
                return Err(mismatch(
                    kind,
                    case_index,
                    seed,
                    &in_dig,
                    "final_after_co2.capsule_fraction",
                    format!("{:?}", exp_rows.capsule_fraction),
                    format!("{:?}", rows.capsule_fraction),
                ));
            }
            if rows.capsule_fraction_complete_conversion
                != exp_rows.capsule_fraction_complete_conversion
            {
                return Err(mismatch(
                    kind,
                    case_index,
                    seed,
                    &in_dig,
                    "final_after_co2.capsule_fraction_complete_conversion",
                    exp_rows.capsule_fraction_complete_conversion.to_string(),
                    rows.capsule_fraction_complete_conversion.to_string(),
                ));
            }
            if rows.core_fraction != exp_rows.core_fraction {
                return Err(mismatch(
                    kind,
                    case_index,
                    seed,
                    &in_dig,
                    "final_after_co2.core_fraction",
                    format!("{:?}", exp_rows.core_fraction),
                    format!("{:?}", rows.core_fraction),
                ));
            }
            if rows.core_fraction_nominal != exp_rows.core_fraction_nominal {
                return Err(mismatch(
                    kind,
                    case_index,
                    seed,
                    &in_dig,
                    "final_after_co2.core_fraction_nominal",
                    exp_rows.core_fraction_nominal.to_string(),
                    rows.core_fraction_nominal.to_string(),
                ));
            }
            let feed_mpcm = compiled.spec.basis(FEED).unwrap().fractions()["mpcm"];
            if rows.capsule_fraction.contains(feed_mpcm)
                || !rows
                    .capsule_fraction
                    .contains(rows.capsule_fraction_complete_conversion)
                || !rows.core_fraction.contains(rows.core_fraction_nominal)
            {
                return Err(mismatch(
                    kind,
                    case_index,
                    seed,
                    &in_dig,
                    "final_after_co2.bracketing",
                    "nominal bracketed and feed_mpcm outside realized interval",
                    format!("feed_mpcm={feed_mpcm}"),
                ));
            }
        }

        // Counterfactual without water (exact check on case 0 and sampled cases).
        if case_index < 8 || case_index.is_multiple_of(64) {
            let cf = decl
                .counterfactual_without_water()
                .map_err(|r| {
                    mismatch(
                        kind,
                        case_index,
                        seed,
                        &in_dig,
                        "counterfactual_without_water",
                        "Ok",
                        format!("Err({}: {})", r.code.as_str(), r.reason),
                    )
                })?
                .required_isocyanate_mass_g;
            if cf != I::point(expected.counterfactual_without_water) {
                return Err(mismatch(
                    kind,
                    case_index,
                    seed,
                    &in_dig,
                    "counterfactual_without_water",
                    expected.counterfactual_without_water.to_string(),
                    format!("{cf:?}"),
                ));
            }
        }

        Ok(compiled)
    }

    #[test]
    fn fw60_08_unit_independent_reference_and_hand_calculated_subset() {
        // 1. Validate independent references against hand-calculated exact rationals & §31.5/§31.6 digits.
        let coat_ref = coating_reference();
        let foam_ref = foam_reference();

        // Hand-calculated §31.5: diol = 7840/56105 = 1568/11221, triol = 3300/56105 = 660/11221,
        // oh_nom = 2228/11221, water = 0.06/9.0075 = 600/90075 = 8/1201, ew_nco = 42017/218.
        assert_eq!(
            coat_ref.balance_nom[0],
            I::point(R::new(2228, 11221).unwrap())
        );
        assert_eq!(coat_ref.balance_nom[1], I::point(R::new(8, 1201).unwrap()));
        assert_eq!(
            coat_ref.balance_nom[6],
            I::point(R::new(42017, 218).unwrap())
        );
        assert_eq!(support::decimal(coat_ref.iso_dose_nom, 2), "41.53");
        assert_eq!(
            support::decimal(coat_ref.counterfactual_without_water, 2),
            "40.18"
        );
        let nco_c = NcoContent::new(QuantityInput::command(q("21.8"))).unwrap();
        let true_idx = achieved_index(
            coat_ref.counterfactual_without_water,
            &nco_c,
            coat_ref.balance_nom[4],
        )
        .unwrap()
        .value;
        assert_eq!(support::decimal(true_idx.lo(), 1), "101.6");
        assert_eq!(coat_ref.basis_totals["package-A"], q("120.11"));

        // Hand-calculated §31.6: polyol_a = 3920/56105 = 784/11221, polyol_b = 5100/56105 = 1020/11221,
        // oh_nom = 1804/11221, water = 18000/90075 = 240/1201, deoa = 1.5/105.14 = 75/5257,
        // ew_pmdi = 42017/310.
        assert_eq!(
            foam_ref.balance_nom[0],
            I::point(R::new(1804, 11221).unwrap())
        );
        assert_eq!(
            foam_ref.balance_nom[1],
            I::point(R::new(240, 1201).unwrap())
        );
        assert_eq!(foam_ref.balance_nom[2], I::point(R::new(75, 5257).unwrap()));
        assert_eq!(
            foam_ref.balance_nom[6],
            I::point(R::new(42017, 310).unwrap())
        );
        assert_eq!(support::decimal(foam_ref.iso_dose_nom, 4), "45.7285");
        assert_eq!(
            support::decimal(foam_ref.counterfactual_without_water, 2),
            "21.35"
        );
        let fc = foam_ref.final_after_co2.as_ref().unwrap();
        assert_eq!(support::decimal(fc.co2_loss.lo(), 4), "3.5724");
        assert_eq!(support::decimal(fc.co2_loss.hi(), 4), "4.3972");
        assert_eq!(support::decimal(fc.final_mass.lo(), 4), "159.9312");
        assert_eq!(support::decimal(fc.final_mass.hi(), 4), "160.7561");
        assert_eq!(support::decimal(fc.capsule_fraction.lo(), 7), "0.0933090");
        assert_eq!(support::decimal(fc.capsule_fraction.hi(), 7), "0.0937903");
        assert_eq!(support::decimal(fc.core_fraction.lo(), 7), "0.0746472");
        assert_eq!(support::decimal(fc.core_fraction.hi(), 7), "0.0844113");
        assert_eq!(support::decimal(fc.core_fraction_nominal, 4), "0.0797");

        // 2. Base, equivalent (different input digest, same exact projection), and deliberately changed inputs
        //    on BOTH recipes.
        let seed = master_seed(DEFAULT_SEED);
        for (kind, reference) in [
            (RecipeKind::Coating, &coat_ref),
            (RecipeKind::Foam, &foam_ref),
        ] {
            let base_text = fixture(kind.fixture_path());
            let base_digest = support::digest(base_text.as_bytes());
            let base_compiled = compile(&base_text).unwrap();
            let base_id = base_compiled.spec.id();
            let (_, entries, _) = split_slots(&base_text);

            // Base must match independent ref exactly.
            verify_against_independent_ref(
                kind,
                0,
                seed,
                &base_text,
                base_id,
                &base_compiled.route,
                reference,
            )
            .expect("base fixture must match independent reference");

            // Equivalent subset: different raw input digest, identical exact scientific projection.
            for idx in 0..12 {
                let (variant, _) = generate_presentation_variant(kind, &entries, seed, idx);
                let v_digest = support::digest(variant.as_bytes());
                assert_ne!(
                    v_digest,
                    base_digest,
                    "{} case {idx} must have distinct input digest from base",
                    kind.name()
                );
                // Deterministic replay: regenerating produces byte-identical variant.
                let (replay, _) = generate_presentation_variant(kind, &entries, seed, idx);
                assert_eq!(
                    variant, replay,
                    "seed {seed} case {idx} must replay identically"
                );
                verify_against_independent_ref(
                    kind,
                    idx,
                    seed,
                    &variant,
                    base_id,
                    &base_compiled.route,
                    reference,
                )
                .unwrap_or_else(|m| panic!("unexpected mismatch on equivalent case: {m:?}"));
            }

            // Deliberately changed (non-equivalent) inputs MUST be caught.
            // (a) Dropping water via count_water = false -> FCHEM-CLM-UNSTATED-UNCERTAINTY.
            let drop_water = base_text.replacen("count_water = true", "count_water = false", 1);
            assert_ne!(drop_water, base_text);
            let err_water = RecipeDecl::from_toml(&drop_water)
                .and_then(|d| d.compile())
                .unwrap_err();
            assert_eq!(err_water.code.as_str(), "FCHEM-CLM-UNSTATED-UNCERTAINTY");
            assert!(err_water.reason.contains("count_water"));
            assert!(
                verify_against_independent_ref(
                    kind,
                    0,
                    seed,
                    &drop_water,
                    base_id,
                    &base_compiled.route,
                    reference,
                )
                .is_err()
            );

            // (b) Changing one required ingredient identity -> caught by FormulationId mismatch.
            let mut_id = match kind {
                RecipeKind::Coating => {
                    base_text.replacen("ILLUSTRATIVE-TRIOL", "ILLUSTRATIVE-TRIOL-ALT", 1)
                }
                RecipeKind::Foam => {
                    base_text.replacen("ILLUSTRATIVE-SHELL", "ILLUSTRATIVE-SHELL-ALT", 1)
                }
            };
            assert_ne!(mut_id, base_text);
            let m_id = verify_against_independent_ref(
                kind,
                0,
                seed,
                &mut_id,
                base_id,
                &base_compiled.route,
                reference,
            )
            .expect_err("mutated ingredient identity must never count as equivalent");
            assert_eq!(m_id.field, "formulation_id");

            // (c) Changing commanded target index -> caught by exact projection mismatch.
            let mut_cmd = match kind {
                RecipeKind::Coating => base_text.replacen("value = \"105\"", "value = \"106\"", 1),
                RecipeKind::Foam => base_text.replacen("value = \"90\"", "value = \"91\"", 1),
            };
            assert_ne!(mut_cmd, base_text);
            let m_cmd = verify_against_independent_ref(
                kind,
                0,
                seed,
                &mut_cmd,
                base_id,
                &base_compiled.route,
                reference,
            )
            .expect_err("changed command must be detected");
            assert_eq!(m_cmd.field, "formulation_id");
            let mut_compiled = compile(&mut_cmd).expect("changed index still compiles");
            assert_ne!(
                mut_compiled.spec.amounts().get(reference.iso_slot).copied(),
                Some(reference.iso_dose_nom),
                "changed target index must alter exact isocyanate dose"
            );

            // (d) Changing datasheet range precision -> caught by exact range mismatch.
            let mut_rng = match kind {
                RecipeKind::Coating => base_text.replacen("[108, 116]", "[108, 117]", 1),
                RecipeKind::Foam => base_text.replacen("[0.80, 0.90]", "[0.80, 0.91]", 1),
            };
            assert_ne!(mut_rng, base_text);
            let m_rng = verify_against_independent_ref(
                kind,
                0,
                seed,
                &mut_rng,
                base_id,
                &base_compiled.route,
                reference,
            )
            .expect_err("changed datasheet precision/range must be detected");
            assert!(
                m_rng.field == "balance_range"
                    || m_rng.field == "formulation_id"
                    || m_rng.field == "final_after_co2.core_fraction",
                "unexpected mismatch field: {}",
                m_rng.field
            );
        }
    }

    #[test]
    fn fw60_08_g_data_15_null_variants_and_planted_controls() {
        let seed = master_seed(DEFAULT_SEED);
        let coat_ref = coating_reference();
        let foam_ref = foam_reference();

        let mut summary_parts = Vec::new();
        let mut total_false_alarms = 0usize;
        let mut first_mismatch = None;

        for (kind, reference) in [
            (RecipeKind::Coating, &coat_ref),
            (RecipeKind::Foam, &foam_ref),
        ] {
            let base_text = fixture(kind.fixture_path());
            let base_digest = support::digest(base_text.as_bytes());
            let base_compiled = compile(&base_text).unwrap();
            let base_id = base_compiled.spec.id();
            let (_, entries, _) = split_slots(&base_text);
            let base_order: Vec<String> = entries
                .iter()
                .map(|e| get(e, "name").trim_matches('"').to_owned())
                .collect();
            let base_feed = base_compiled.spec.basis(FEED).unwrap().fractions();
            let base_ordered_vec: Vec<(String, R)> = base_order
                .iter()
                .map(|n| (n.clone(), base_feed[n]))
                .collect();

            let mut distinct_digests = BTreeSet::new();
            let mut distinct_from_base = 0usize;
            let mut accepted = 0usize;
            let mut false_alarms = 0usize;
            let mut planted_order_alarms = 0usize;
            let mut first_order_mismatch: Option<(usize, String)> = None;

            for case_index in 0..VARIANTS_PER_RECIPE {
                let (variant, slot_order) =
                    generate_presentation_variant(kind, &entries, seed, case_index);
                let v_digest = support::digest(variant.as_bytes());
                let is_new = distinct_digests.insert(v_digest.clone());
                assert!(
                    is_new,
                    "{} case {case_index}: duplicate serialization digest",
                    kind.name()
                );
                if v_digest != base_digest {
                    distinct_from_base += 1;
                }

                match verify_against_independent_ref(
                    kind,
                    case_index,
                    seed,
                    &variant,
                    base_id,
                    &base_compiled.route,
                    reference,
                ) {
                    Ok(got) => {
                        accepted += 1;
                        // Planted order-sensitive control: compares feed fractions in serialized file order.
                        let got_feed = got.spec.basis(FEED).unwrap().fractions();
                        let got_ordered: Vec<(String, R)> = slot_order
                            .iter()
                            .map(|n| (n.clone(), got_feed[n]))
                            .collect();
                        if got_ordered != base_ordered_vec {
                            planted_order_alarms += 1;
                            if first_order_mismatch.is_none() {
                                first_order_mismatch = Some((case_index, v_digest.clone()));
                            }
                        }
                    }
                    Err(m) => {
                        false_alarms += 1;
                        total_false_alarms += 1;
                        if first_mismatch.is_none() {
                            first_mismatch = Some(m);
                        }
                    }
                }
            }

            assert!(
                distinct_digests.len() >= 1_000,
                "{}: expected >=1000 distinct serializations, got {}",
                kind.name(),
                distinct_digests.len()
            );
            assert_eq!(distinct_digests.len(), VARIANTS_PER_RECIPE);
            assert_eq!(distinct_from_base, VARIANTS_PER_RECIPE);
            assert_eq!(
                false_alarms,
                0,
                "{}: false alarms detected (first={first_mismatch:?})",
                kind.name()
            );
            assert_eq!(accepted, VARIANTS_PER_RECIPE);
            assert!(
                planted_order_alarms > 0,
                "{}: planted order-sensitive control raised 0 alarms",
                kind.name()
            );

            // Verify deterministic replay of the first order-sensitive mismatch.
            let (ord_idx, ord_digest) = first_order_mismatch.expect("order mismatch recorded");
            let (ord_replay, ord_replay_slots) =
                generate_presentation_variant(kind, &entries, seed, ord_idx);
            assert_eq!(support::digest(ord_replay.as_bytes()), ord_digest);
            assert_ne!(ord_replay_slots, base_order);

            // Planted altered-arithmetic control: 1 exact numerator unit error in the reference dose MUST be caught
            // immediately on case 0 and replay identically.
            let mut one_unit_ref = reference.clone();
            let one_unit = R::new(1, one_unit_ref.iso_dose_nom.denominator()).unwrap();
            one_unit_ref.iso_dose_nom = one_unit_ref.iso_dose_nom.checked_add(one_unit).unwrap();
            let (case0_text, _) = generate_presentation_variant(kind, &entries, seed, 0);
            let m1 = verify_against_independent_ref(
                kind,
                0,
                seed,
                &case0_text,
                base_id,
                &base_compiled.route,
                &one_unit_ref,
            )
            .expect_err("1-unit exact arithmetic defect must be caught");
            let m2 = verify_against_independent_ref(
                kind,
                0,
                seed,
                &case0_text,
                base_id,
                &base_compiled.route,
                &one_unit_ref,
            )
            .expect_err("1-unit exact arithmetic defect must replay deterministically");
            assert_eq!(m1, m2);
            assert_eq!(m1.field, "iso_dose_nom");

            summary_parts.push(format!(
                "{{\"recipe\":\"{}\",\"base_b3\":\"b3:{base_digest}\",\"generated\":{},\"distinct\":{},\"distinct_from_base\":{distinct_from_base},\"accepted\":{accepted},\"false_alarms\":{false_alarms},\"planted_order_alarms\":{planted_order_alarms},\"first_order_mismatch_case\":{ord_idx},\"planted_one_unit_caught\":true}}",
                kind.name(),
                VARIANTS_PER_RECIPE,
                distinct_digests.len()
            ));
        }

        // Preserve all three original §31.7 planted recipe refusals with exact codes and reasons.
        let plants = [
            (
                "water-dropped",
                "FCHEM-CLM-UNSTATED-UNCERTAINTY",
                "count_water",
            ),
            (
                "pphp-as-simplex",
                "FCHEM-ID-COMPOSITION-UNCLOSED",
                "never normalized",
            ),
            ("f64-sums", "FCHEM-ID-COMPOSITION-UNCLOSED", "unquoted"),
        ];
        let mut planted_recipes_caught = 0usize;
        for (name, code, reason) in plants {
            let text = fixture(&format!("recipes/planted/{name}.toml"));
            let outcome = RecipeDecl::from_toml(&text).and_then(|d| d.compile());
            let ok =
                matches!(&outcome, Err(r) if r.code.as_str() == code && r.reason.contains(reason));
            assert!(
                ok,
                "planted recipe {name} not caught as expected: {outcome:?}"
            );
            planted_recipes_caught += 1;
        }

        println!(
            "FW60GDATA15 {{\"bead\":\"FW-60.08\",\"stage\":\"FW-60.02/G-DATA-15/null-variants\",\"seed\":{seed},\"variants\":{},\"false_alarms\":{total_false_alarms},\"first_mismatch\":null,\"planted_recipes_caught\":{planted_recipes_caught},\"planted_recipes_total\":{},\"recipes\":[{}]}}",
            VARIANTS_PER_RECIPE * 2,
            plants.len(),
            summary_parts.join(",")
        );
        assert_eq!(total_false_alarms, 0);
    }
}
