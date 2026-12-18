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
