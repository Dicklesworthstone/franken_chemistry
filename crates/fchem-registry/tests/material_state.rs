//! BD-043.04: the `MaterialStateId` mapping per §30.3, the `unstated` refusal and INV-ID-12 distinctness.
//!
//! Green proves: the four fs-matdb fields are filled per §30.3 with full 64-hex ids and revision 0; the xtask path and
//! the read-back refuse any other revision; a state-sensitive consumer fixture refuses `unstated` with
//! `FCHEM-ID-STATE-REQUIRED`; an unknown or misspelt tag refuses at construction with the same code; two recipes under
//! one route and one recipe under two routes give distinct states; reordering a route's operations changes `process`
//! and swapping recipes under one route changes `chemistry` (seeded); attaching specimens or exposures to a card never
//! changes its state (the INV-ID-11 form available at M0).
//! Green does NOT prove BD-041's `FormulationId`/`ProcessRouteId` hashing: the recipe and route here are test-local
//! canonical stand-ins hashed under the interim kinds. G-ID-06's full permutation test is BD-045's.

mod support;

use fchem_elements::Rational;
use fchem_elements::codec::{Canonical, Decoder, Encoder, Id, IdKind};
use fchem_molgraph::{MoleculeId, read_smiles};
use fchem_registry::structure::{FormulationKind, RouteKind};
use fchem_registry::{
    Chemistry, Error, FormulationId, MaterialState, PhaseTag, ProcessRouteId, RefusalCode, UNSTATED,
};
use std::collections::BTreeMap;
use std::time::Instant;
use support::{LogLine, Rng, b3, case_seed, master_seed};

const BEAD: &str = "BD-043.04";

/// Test-local recipe stand-in hashed as a formulation (slot -> exact mass fraction).
#[derive(Clone, Debug, PartialEq)]
struct Recipe(BTreeMap<String, Rational>);

impl Canonical for Recipe {
    type Kind = FormulationKind;
    const VERSION: u32 = 1;
    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.0);
    }
    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self(decoder.field()?))
    }
}

/// Test-local route stand-in: ordered operations (order is significant).
#[derive(Clone, Debug, PartialEq)]
struct Route(Vec<String>);

impl Canonical for Route {
    type Kind = RouteKind;
    const VERSION: u32 = 1;
    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.0);
    }
    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self(decoder.field()?))
    }
}

fn recipe(pairs: &[(&str, i128, i128)]) -> FormulationId {
    Id::of(&Recipe(
        pairs
            .iter()
            .map(|(k, n, d)| ((*k).to_owned(), Rational::new(*n, *d).unwrap()))
            .collect(),
    ))
}

fn route(ops: &[&str]) -> ProcessRouteId {
    Id::of(&Route(ops.iter().map(|s| (*s).to_owned()).collect()))
}

fn tag(text: &str) -> PhaseTag {
    PhaseTag::parse(text).unwrap()
}

/// A state-sensitive consumer fixture: a law whose readout depends on the achieved state.
fn state_sensitive_law(state: &MaterialState) -> Result<&'static str, Error> {
    state.require_stated_phase()?;
    Ok("evaluated")
}

fn is_hex64(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[test]
fn material_state_unit_fields_revision_and_refusals() {
    let started = Instant::now();
    let a = recipe(&[("polyol", 7, 10), ("isocyanate", 3, 10)]);
    let r = route(&["mix", "cure-80C-2h"]);
    let state = MaterialState::new(Chemistry::Formulation(a), tag("cured-network"), r);
    let fs = state.to_fs_matdb();
    assert!(
        fs.chemistry
            .strip_prefix("fchem:formulation:")
            .is_some_and(is_hex64),
        "{}",
        fs.chemistry
    );
    assert_eq!(fs.phase, "cured-network");
    assert!(
        fs.process
            .strip_prefix("fchem:route:")
            .is_some_and(is_hex64),
        "{}",
        fs.process
    );
    assert_eq!(fs.revision, 0);
    assert_eq!(MaterialState::from_fs_matdb(&fs), Ok(state.clone()));

    let ethanol = MoleculeId::of(&read_smiles("CCO").unwrap()).unwrap();
    let molecular = MaterialState::new(Chemistry::Molecule(ethanol), tag("unstated"), r);
    let mfs = molecular.to_fs_matdb();
    assert!(
        mfs.chemistry
            .strip_prefix("fchem:molecule:")
            .is_some_and(is_hex64),
        "{}",
        mfs.chemistry
    );
    assert_eq!(MaterialState::from_fs_matdb(&mfs), Ok(molecular.clone()));

    // xtask path: revision 0 only; later revisions are MaterialCard::supersede's.
    assert_eq!(state.xtask_args(0).unwrap()[3], "0");
    assert_eq!(
        state.xtask_args(1),
        Err(Error::RevisionNotZero { revision: 1 })
    );
    let mut superseded = fs.clone();
    superseded.revision = 2;
    assert_eq!(
        MaterialState::from_fs_matdb(&superseded),
        Err(Error::RevisionNotZero { revision: 2 })
    );

    // A truncated id in a field refuses on read-back (INV-ID-09).
    let mut short = fs.clone();
    short.process.truncate(short.process.len() - 1);
    assert!(MaterialState::from_fs_matdb(&short).is_err());

    // The state-sensitive fixture: unstated refuses, a stated phase evaluates.
    let refused = state_sensitive_law(&molecular).expect_err("unstated accepted");
    assert_eq!(refused.code(), Some(RefusalCode::StateRequired));
    assert_eq!(state_sensitive_law(&state), Ok("evaluated"));

    // Unknown tags refuse at construction.
    for unknown in ["cured", "Cured-Network", "cured-network ", "", "liquid"] {
        let refusal = PhaseTag::parse(unknown).expect_err(unknown);
        assert_eq!(refusal.code, RefusalCode::StateRequired, "{unknown:?}");
    }
    let mut unknown_card = fs.clone();
    unknown_card.phase = "foam".to_owned();
    assert_eq!(
        MaterialState::from_fs_matdb(&unknown_card)
            .unwrap_err()
            .code(),
        Some(RefusalCode::StateRequired)
    );
    assert!(tag(UNSTATED).is_unstated());

    let lines = vec![
        LogLine::check(BEAD, "material-state/fields", started)
            .input(
                "state",
                b3(fchem_elements::codec::encode(&state).as_slice()),
            )
            .extra("material_state", support::json_str(&format!("{fs}")))
            .render(),
        LogLine::check(BEAD, "material-state/unstated-refused", started)
            .input(
                "state",
                b3(fchem_elements::codec::encode(&molecular).as_slice()),
            )
            .extra(
                "expected_refusal",
                support::json_str(refused.code().unwrap().as_str()),
            )
            .render(),
    ];
    support::emit("bd-043-04-material-state-unit.jsonl", &lines);
}

#[test]
fn material_state_unit_distinct_recipes_and_routes_give_distinct_states() {
    let started = Instant::now();
    let a = recipe(&[("polyol", 7, 10), ("isocyanate", 3, 10)]);
    let b = recipe(&[("polyol", 3, 5), ("isocyanate", 2, 5)]);
    let r1 = route(&["mix", "cure-80C-2h"]);
    let r2 = route(&["mix", "cure-120C-30min"]);
    let cured = tag("cured-network");
    let state = |f: FormulationId, r: ProcessRouteId| {
        MaterialState::new(Chemistry::Formulation(f), cured.clone(), r)
    };
    // Two formulations under one route.
    assert_ne!(state(a, r1).to_fs_matdb(), state(b, r1).to_fs_matdb());
    assert_ne!(state(a, r1).id(), state(b, r1).id());
    // One formulation under two routes: same recipe, different cure.
    assert_ne!(state(a, r1).to_fs_matdb(), state(a, r2).to_fs_matdb());
    assert_ne!(state(a, r1).id(), state(a, r2).id());
    let line = LogLine::check(BEAD, "material-state/distinctness", started)
        .input("recipe_a", b3(a.as_bytes()))
        .input("recipe_b", b3(b.as_bytes()))
        .input("route_1", b3(r1.as_bytes()))
        .input("route_2", b3(r2.as_bytes()))
        .render();
    support::emit("bd-043-04-material-state-distinct.jsonl", &[line]);
}

/// Test-local card: a state plus the specimens and exposures attached to it. Only the state is the identity.
enum SpecimenKind {}
impl IdKind for SpecimenKind {
    const KIND: &'static str = "specimen";
}

struct Card {
    state: MaterialState,
    specimens: Vec<Id<SpecimenKind>>,
    exposures: Vec<String>,
}

#[test]
fn material_state_metamorphic_route_order_recipe_swap_and_attachments() {
    let master = master_seed(0x5eed_0043_0004);
    let started = Instant::now();
    let cases = 1_000;
    let tags = [
        "cured-network",
        "flexible-foam-open-cell",
        "pcm-capsule-dispersion",
    ];
    for index in 0..cases {
        let seed = case_seed(master, index);
        let mut rng = Rng::new(seed);
        let ops: Vec<String> = (0..2 + rng.below(5))
            .map(|i| format!("op{i}-{}", rng.ident(8)))
            .collect();
        let mut reordered = ops.clone();
        let (i, j) = (
            rng.below(ops.len() as u64) as usize,
            rng.below(ops.len() as u64) as usize,
        );
        let j = if i == j { (j + 1) % ops.len() } else { j };
        reordered.swap(i, j);
        let route_a = Id::<RouteKind>::of(&Route(ops.clone()));
        let route_b = Id::<RouteKind>::of(&Route(reordered.clone()));
        let recipe_x = Id::<FormulationKind>::of(&Recipe(
            [(
                "slot-a".to_owned(),
                Rational::new(1 + rng.below(9) as i128, 10).unwrap(),
            )]
            .into(),
        ));
        let recipe_y = Id::<FormulationKind>::of(&Recipe(
            [(
                "slot-b".to_owned(),
                Rational::new(1 + rng.below(9) as i128, 10).unwrap(),
            )]
            .into(),
        ));
        let phase = tag(tags[rng.below(3) as usize]);
        let state = |f, r| MaterialState::new(Chemistry::Formulation(f), phase.clone(), r);
        // Reordering a route changes ProcessRouteId and hence `process` (INV-ID-12).
        assert_ne!(
            route_a, route_b,
            "seed {seed}: {ops:?} reordered to {reordered:?} kept the route id"
        );
        assert_ne!(
            state(recipe_x, route_a).process_field(),
            state(recipe_x, route_b).process_field(),
            "seed {seed}"
        );
        // Swapping recipes under one route changes `chemistry`.
        assert_ne!(
            state(recipe_x, route_a).chemistry_field(),
            state(recipe_y, route_a).chemistry_field(),
            "seed {seed}"
        );
        // Attaching specimens or exposures never changes the state (INV-ID-11).
        let base = state(recipe_x, route_a);
        let mut card = Card {
            state: base.clone(),
            specimens: Vec::new(),
            exposures: Vec::new(),
        };
        for _ in 0..1 + rng.below(4) {
            card.specimens.push(Id::from_full_bytes(rng.bytes32()));
            card.exposures.push(format!(
                "{}C-{}RH-{}h",
                rng.below(90),
                rng.below(100),
                rng.below(1000)
            ));
        }
        assert!(!card.specimens.is_empty() && !card.exposures.is_empty());
        assert_eq!(card.state.id(), base.id(), "seed {seed}");
        assert_eq!(card.state.to_fs_matdb(), base.to_fs_matdb(), "seed {seed}");
    }
    let line = LogLine::check(BEAD, "material-state/metamorphic", started)
        .input("seed", format!("seed:{master}"))
        .extra("cases", cases.to_string())
        .render();
    support::emit("bd-043-04-material-state-metamorphic.jsonl", &[line]);
}
