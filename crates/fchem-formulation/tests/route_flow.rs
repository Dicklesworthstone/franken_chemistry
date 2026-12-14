//! BD-041.05: complete commanded routes bind candidates without implying achieved material state.

use std::collections::{BTreeMap, BTreeSet};

use fchem_elements::codec::{self, Canonical, Decoder, Encoder, Field, Id};
use fchem_formulation::route::{
    EnvironmentKnot, EnvironmentProfile, FilmState, Interpolation, MAX_FLOW_OPS, Operation,
    ProcessRoute, RouteInputs, RouteKind, StreamAction,
};
use fchem_formulation::{AmountDecl, CandidateDesign, FormulationId, Rational, RecipeDecl, Slot};

#[test]
fn declaration_tokens_keep_the_original_annex_domain_and_byte_framing() {
    use fchem_formulation::route::{TRANSCRIPT_DOMAIN, declaration_transcript_hash};

    let mut commands = [
        ("--mix".into(), vec!["A+B".into(), "é".into(), "20".into()]),
        ("--hold".into(), vec!["10 min".into(), String::new()]),
    ];
    assert_eq!(
        TRANSCRIPT_DOMAIN,
        "org.franken-chemistry.annex-declared-route.v1"
    );
    // Independent little-endian framing (104 bytes) and b3sum --derive-key.
    let expected = "c946ff38017ea6e4b8612c7d306392fafd5d036ea5655fad195ea457d28b6007";
    assert_eq!(declaration_transcript_hash(&commands), expected);
    commands[1].1 = vec!["10 ".into(), "min".into()];
    assert_ne!(declaration_transcript_hash(&commands), expected);
}

fn q(text: &str) -> Rational {
    text.parse().unwrap()
}
fn feed() -> RouteInputs {
    RouteInputs::WholeFeed {
        stream: "feed".into(),
    }
}
fn mix(stream: &str, seconds: &str, rpm: &str) -> Operation {
    Operation::OnStream {
        stream: stream.into(),
        action: StreamAction::Mix {
            label: "mix".into(),
            duration_s: q(seconds),
            speed_rpm: q(rpm),
        },
    }
}
fn split(fraction: &str) -> Operation {
    let fraction = q(fraction);
    Operation::Split {
        label: "split".into(),
        input: "feed".into(),
        output_mass_fractions: BTreeMap::from([
            ("a".into(), fraction),
            ("b".into(), Rational::ONE.checked_sub(fraction).unwrap()),
        ]),
    }
}
fn merge() -> Operation {
    Operation::Merge {
        label: "merge".into(),
        inputs: vec!["a".into(), "b".into()],
        output: "product".into(),
    }
}
fn route(action: StreamAction) -> ProcessRoute {
    ProcessRoute::with_inputs(
        feed(),
        vec![Operation::OnStream {
            stream: "feed".into(),
            action,
        }],
    )
    .unwrap()
}
fn environment(interpolation: Interpolation, final_temperature: &str) -> EnvironmentProfile {
    EnvironmentProfile::new(
        interpolation,
        vec![
            EnvironmentKnot {
                time_s: q("0"),
                temperature_k: q("300"),
                relative_humidity: q("0.5"),
            },
            EnvironmentKnot {
                time_s: q("60"),
                temperature_k: q(final_temperature),
                relative_humidity: q("0.6"),
            },
        ],
    )
    .unwrap()
}

// Independently write the original v1 free-rise record. Neither encoder below uses Operation's implementation.
struct LegacyFoam;
impl Field for LegacyFoam {
    fn encode_payload(&self, e: &mut Encoder) {
        e.field(&4u8);
        e.str_field("free-rise");
    }
    fn decode_payload(_: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        unreachable!()
    }
}
struct LegacyRoute;
impl Canonical for LegacyRoute {
    type Kind = RouteKind;
    const VERSION: u32 = 1;
    fn encode_fields(&self, e: &mut Encoder) {
        e.field(&vec![LegacyFoam]);
    }
    fn decode_fields(_: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        unreachable!()
    }
}

#[test]
fn legacy_route_bytes_and_ids_are_preserved_without_inventing_streams() {
    let expected = codec::encode(&LegacyRoute);
    let historical = ProcessRoute::parse(&["free-rise"]).unwrap();
    assert_eq!(codec::encode(&historical), expected);
    assert_eq!(historical.id(), Id::of(&LegacyRoute));
    assert_eq!(
        codec::decode::<ProcessRoute>(&expected).unwrap(),
        historical
    );
    assert_eq!(historical.schema_version(), 1);
    assert!(historical.inputs().is_none());
    assert!(historical.final_streams().is_none());
    let recipe = RecipeDecl::from_toml(include_str!("data/recipes/illustrative-2k-pu-a.toml"))
        .unwrap()
        .compile()
        .unwrap();
    assert!(historical.validate_recipe_binding(&recipe.spec).is_err());
}

#[test]
fn detailed_commands_round_trip_and_each_setpoint_changes_candidate_identity() {
    let base = ProcessRoute::with_inputs(feed(), vec![mix("feed", "60", "300")]).unwrap();
    let duration = ProcessRoute::with_inputs(feed(), vec![mix("feed", "61", "300")]).unwrap();
    let speed = ProcessRoute::with_inputs(feed(), vec![mix("feed", "60", "301")]).unwrap();
    let actions = vec![
        StreamAction::Apply {
            label: "apply".into(),
            thickness_um: q("60"),
            film: FilmState::Wet,
        },
        StreamAction::Apply {
            label: "apply".into(),
            thickness_um: q("61"),
            film: FilmState::Wet,
        },
        StreamAction::Apply {
            label: "apply".into(),
            thickness_um: q("60"),
            film: FilmState::Dry,
        },
        StreamAction::Cure {
            label: "cure".into(),
            environment: environment(Interpolation::Linear, "320"),
        },
        StreamAction::Cure {
            label: "cure".into(),
            environment: environment(Interpolation::Previous, "320"),
        },
        StreamAction::Cure {
            label: "cure".into(),
            environment: environment(Interpolation::Previous, "321"),
        },
        StreamAction::PostCure {
            label: "post-cure".into(),
            environment: environment(Interpolation::Linear, "320"),
        },
        StreamAction::Foam {
            label: "foam".into(),
            duration_s: q("60"),
            pressure_pa: q("101325"),
        },
        StreamAction::Foam {
            label: "foam".into(),
            duration_s: q("61"),
            pressure_pa: q("101325"),
        },
        StreamAction::Foam {
            label: "foam".into(),
            duration_s: q("60"),
            pressure_pa: q("101326"),
        },
        StreamAction::Cut {
            label: "cut".into(),
            dimensions_mm: [q("1"), q("2"), q("3")],
        },
        StreamAction::Cut {
            label: "cut".into(),
            dimensions_mm: [q("2"), q("1"), q("3")],
        },
    ];
    let routes = [base, duration, speed]
        .into_iter()
        .chain(actions.into_iter().map(route));
    let formulation = FormulationId::from_full_bytes([7; 32]);
    let mut ids = BTreeSet::new();
    for value in routes {
        assert_eq!(value.schema_version(), 2);
        let bytes = codec::encode(&value);
        let decoded = codec::decode::<ProcessRoute>(&bytes).unwrap();
        assert_eq!(decoded, value);
        assert_eq!(codec::encode(&decoded), bytes);
        let candidate = CandidateDesign::new(formulation, value.id());
        assert_eq!(candidate.formulation(), formulation);
        assert_eq!(candidate.architecture(), None);
        assert!(
            ids.insert(candidate.id()),
            "command setpoints must affect candidate identity"
        );
    }
    assert_eq!(ids.len(), 15);
}

#[test]
fn branch_fractions_input_binding_and_step_order_are_hashed() {
    let base_ops = vec![
        split("0.4"),
        mix("a", "60", "300"),
        mix("b", "60", "400"),
        merge(),
    ];
    let base = ProcessRoute::with_inputs(feed(), base_ops.clone()).unwrap();
    assert_eq!(
        base.final_streams().unwrap(),
        &BTreeSet::from(["product".into()])
    );
    let mut changed = base_ops.clone();
    changed.swap(1, 2);
    let swapped = ProcessRoute::with_inputs(feed(), changed).unwrap();
    let mut changed = base_ops;
    changed[0] = split("0.5");
    let split_changed = ProcessRoute::with_inputs(feed(), changed).unwrap();
    assert_ne!(base.id(), swapped.id());
    assert_ne!(base.id(), split_changed.id());
    let inputs = RouteInputs::Packages {
        streams: BTreeMap::from([("feed".into(), "A".into())]),
    };
    let package = ProcessRoute::with_inputs(inputs, vec![mix("feed", "60", "300")]).unwrap();
    let whole = ProcessRoute::with_inputs(feed(), vec![mix("feed", "60", "300")]).unwrap();
    assert_ne!(whole.id(), package.id());
    assert_eq!(
        codec::decode::<ProcessRoute>(&codec::encode(&base)).unwrap(),
        base
    );
}

#[test]
fn unknown_consumed_reused_duplicate_and_unclosed_streams_refuse() {
    let invalid = vec![
        vec![mix("unknown", "60", "300")],
        vec![split("0.4"), mix("feed", "60", "300")],
        vec![split("0.4"), merge(), mix("a", "60", "300")],
        vec![
            split("0.4"),
            Operation::Merge {
                label: "merge".into(),
                inputs: vec!["a".into(), "a".into()],
                output: "x".into(),
            },
        ],
        vec![
            split("0.4"),
            Operation::Merge {
                label: "merge".into(),
                inputs: vec!["a".into(), "b".into()],
                output: "feed".into(),
            },
        ],
        vec![Operation::Split {
            label: "split".into(),
            input: "feed".into(),
            output_mass_fractions: BTreeMap::from([("a".into(), q("0.4")), ("b".into(), q("0.5"))]),
        }],
        vec![split("0")],
        vec![mix("feed", "0", "300")],
        vec![mix("feed", "60", "-1")],
        vec![Operation::Foam {
            label: "free-rise".into(),
        }],
        vec![mix("feed", "60", "300"); MAX_FLOW_OPS + 1],
    ];
    for ops in invalid {
        assert!(ProcessRoute::with_inputs(feed(), ops).is_err());
    }
    assert!(ProcessRoute::new(vec![mix("feed", "60", "300")]).is_err());
    let duplicated_package = RouteInputs::Packages {
        streams: BTreeMap::from([("a".into(), "same".into()), ("b".into(), "same".into())]),
    };
    assert!(ProcessRoute::with_inputs(duplicated_package, vec![mix("a", "60", "300")]).is_err());
}

#[test]
fn environment_knots_keep_endpoint_commands_and_reject_invalid_axes() {
    let previous = environment(Interpolation::Previous, "320");
    assert_eq!(previous.duration_s(), q("60"));
    assert_eq!(previous.knots()[1].temperature_k, q("320"));
    let seed = previous.knots().to_vec();
    let mut invalid = vec![vec![], vec![seed[0]]];
    for (index, field, value) in [(0, 0, "1"), (1, 0, "0"), (1, 1, "0"), (1, 2, "1.01")] {
        let mut knots = seed.clone();
        match field {
            0 => knots[index].time_s = q(value),
            1 => knots[index].temperature_k = q(value),
            _ => knots[index].relative_humidity = q(value),
        }
        invalid.push(knots);
    }
    for knots in invalid {
        assert!(EnvironmentProfile::new(Interpolation::Linear, knots).is_err());
    }
}

#[test]
fn compiling_a_candidate_requires_the_complete_declared_recipe_binding() {
    let mut declaration =
        RecipeDecl::from_toml(include_str!("data/recipes/illustrative-2k-pu-a.toml")).unwrap();
    let formulation = declaration.compile().unwrap().spec.id();
    let inputs = RouteInputs::Packages {
        streams: BTreeMap::from([("left".into(), "A".into()), ("right".into(), "B".into())]),
    };
    declaration.route = Some(
        ProcessRoute::with_inputs(
            inputs,
            vec![
                Operation::Merge {
                    label: "merge".into(),
                    inputs: vec!["left".into(), "right".into()],
                    output: "batch".into(),
                },
                mix("batch", "60", "300"),
            ],
        )
        .unwrap(),
    );
    let compiled = declaration.compile().unwrap();
    assert_eq!(compiled.spec.id(), formulation);
    assert_eq!(
        compiled.candidate().unwrap().route(),
        declaration.route.as_ref().unwrap().id()
    );

    let mut omitted = declaration.clone();
    omitted.route = Some(
        ProcessRoute::with_inputs(
            RouteInputs::Packages {
                streams: BTreeMap::from([("left".into(), "A".into())]),
            },
            vec![mix("left", "60", "300")],
        )
        .unwrap(),
    );
    assert!(omitted.compile().is_err());

    // A zero-only package still fails the existing positive-basis invariant.
    let mut zero_slot = declaration
        .slots
        .iter()
        .find(|slot| slot.name == "water")
        .unwrap()
        .clone();
    zero_slot.name = "zero_control".into();
    zero_slot.amount = AmountDecl::Exact(Rational::ZERO);
    zero_slot.slot = Slot::new(
        zero_slot.slot.ingredient().clone(),
        zero_slot.slot.role(),
        Some("zero".into()),
        None,
    )
    .unwrap();
    declaration.slots.push(zero_slot);
    let zero_basis = declaration.compile().unwrap_err();
    assert_eq!(zero_basis.code.as_str(), "FCHEM-ID-COMPOSITION-UNCLOSED");
    assert!(
        zero_basis
            .reason
            .contains("basis package-zero has total zero")
    );

    // Retain the exact-zero slot while supplying a positive carrier in its package.
    // Repackaging the existing solvent changes no commanded amount or stoichiometry.
    let solvent = declaration
        .slots
        .iter_mut()
        .find(|slot| slot.name == "solvent")
        .unwrap();
    solvent.slot = Slot::new(
        solvent.slot.ingredient().clone(),
        solvent.slot.role(),
        Some("zero".into()),
        None,
    )
    .unwrap();
    let missing_package = declaration.compile().unwrap_err();
    assert_eq!(
        missing_package.code.as_str(),
        "FCHEM-ID-COMPOSITION-UNCLOSED"
    );
    assert!(
        missing_package
            .reason
            .contains("route inputs must cover every recipe package exactly once")
    );
    let route = declaration.route.as_ref().unwrap();
    let RouteInputs::Packages { streams } = route.inputs().unwrap() else {
        unreachable!()
    };
    let mut streams = streams.clone();
    streams.insert("zero_input".into(), "zero".into());
    declaration.route = Some(
        ProcessRoute::with_inputs(RouteInputs::Packages { streams }, route.ops().to_vec()).unwrap(),
    );
    let compiled = declaration.compile().unwrap();
    assert_eq!(compiled.spec.amounts()["zero_control"], Rational::ZERO);
    assert_eq!(compiled.spec.basis_total("package-zero"), Some(q("40")));
    assert_eq!(
        compiled.candidate().unwrap().route(),
        declaration.route.as_ref().unwrap().id()
    );
}

struct ForgedRoute {
    version: u32,
    inputs: Option<RouteInputs>,
    ops: Vec<Operation>,
}
impl Canonical for ForgedRoute {
    type Kind = RouteKind;
    const VERSION: u32 = 2;
    fn schema_version(&self) -> u32 {
        self.version
    }
    fn encode_fields(&self, e: &mut Encoder) {
        if let Some(inputs) = &self.inputs {
            e.field(inputs);
        }
        e.field(&self.ops);
    }
    fn decode_fields(_: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        unreachable!()
    }
}

#[test]
fn decoding_rechecks_flow_and_never_silently_upgrades_a_route() {
    for forged in [
        ForgedRoute {
            version: 1,
            inputs: None,
            ops: vec![mix("feed", "60", "300")],
        },
        ForgedRoute {
            version: 2,
            inputs: Some(feed()),
            ops: vec![Operation::Foam {
                label: "free-rise".into(),
            }],
        },
        ForgedRoute {
            version: 2,
            inputs: Some(feed()),
            ops: vec![mix("unknown", "60", "300")],
        },
        ForgedRoute {
            version: 3,
            inputs: Some(feed()),
            ops: vec![mix("feed", "60", "300")],
        },
    ] {
        assert!(codec::decode::<ProcessRoute>(&codec::encode(&forged)).is_err());
    }
}
