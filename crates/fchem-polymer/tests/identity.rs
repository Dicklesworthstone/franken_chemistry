//! BD-038.03: `PolymerSpecId` (kind `polymer`) over the §30.2 hashed content.
//!
//! Unit: each hashed field (repeat units, site typing, architecture and its parameter, end groups and their
//! stated/unstated status, MWD basis, form, family, calibration and moments) changes the id; equal Mn/Mw never
//! collapse two specs. Property: the id is invariant under atom permutation of every repeat unit and end group (1,000
//! seeded permutations per fixture spec, CG3-01's count), under listing order, and under the global `<`/`>` swap.
//!
//! Green does NOT prove the hash is collision-free (a 256-bit BLAKE3 assumption) or that two spellings of one physical
//! polymer outside these transformations share an id (for example, a repeat unit written with a shifted frame).

mod support;

use SiteType::{Dollar, Gt, Lt};
use fchem_elements::RationalInterval;
use fchem_elements::codec;
use fchem_molgraph::{Molecule, read_smiles};
use fchem_polymer::{
    Architecture, CalibrationBasis, Dispersity, EndGroup, EndGroups, FunctionalityDistribution,
    GpcTrace, MolarMass, Moments, Mwd, MwdBasis, MwdForm, ParametricFamily, PolymerSpec,
    PolymerSpecContent, PolymerSpecId, RepeatUnit, SiteType, StarArms,
};
use std::collections::BTreeMap;
use std::time::Instant;
use support::{Log, Rng, end, master_seed, mwd, peo, q, unit};

fn id_of(
    units: Vec<RepeatUnit>,
    architecture: Architecture,
    ends: EndGroups,
    mwd: Mwd,
) -> PolymerSpecId {
    PolymerSpec::new(units, architecture, ends, mwd)
        .unwrap()
        .id()
}

fn peo_unit() -> Vec<RepeatUnit> {
    vec![unit("*CCO*", &[Lt, Gt])]
}

fn peo_ends() -> EndGroups {
    EndGroups::Stated(vec![end("*[H]", Lt), end("*O", Gt)])
}

/// The base PEO spec with one field replaced.
fn peo_mwd(mwd: Mwd) -> PolymerSpecId {
    id_of(peo_unit(), Architecture::Linear, peo_ends(), mwd)
}

fn peo_arch(architecture: Architecture) -> PolymerSpecId {
    id_of(peo_unit(), architecture, peo_ends(), mwd("2000", "2200"))
}

fn peo_ends_as(ends: EndGroups) -> PolymerSpecId {
    id_of(peo_unit(), Architecture::Linear, ends, mwd("2000", "2200"))
}

fn peo_units(units: Vec<RepeatUnit>) -> PolymerSpecId {
    id_of(units, Architecture::Linear, peo_ends(), mwd("2000", "2200"))
}

fn exact(text: &str) -> MolarMass {
    MolarMass::exact(q(text))
}

fn parametric(basis: MwdBasis, family: ParametricFamily, moments: Moments) -> Mwd {
    Mwd::new(basis, MwdForm::Parametric { family, moments }).unwrap()
}

/// Number-basis trace n = 5 at 1600 g/mol and n = 2 at 3000 g/mol: Mn = 14000/7 = 2000 and
/// Mw = (5·1600² + 2·3000²)/14000 = 2200, the base spec's moments exactly.
fn same_moments_trace(calibration: CalibrationBasis) -> Mwd {
    Mwd::new(
        MwdBasis::Number,
        MwdForm::Tabulated {
            trace: GpcTrace::new([(q("1600"), q("5")), (q("3000"), q("2"))]).unwrap(),
            calibration,
        },
    )
    .unwrap()
}

#[test]
fn each_hashed_field_changes_the_id() {
    let mut log = Log::new("bd038_03_fields.jsonl", "BD-038.03");
    let base = peo();
    assert_eq!(base.id().kind(), "polymer");
    assert!(base.id().display().starts_with("fchem:polymer:"));
    let trace = same_moments_trace(CalibrationBasis::Absolute("MALS".to_owned()));
    assert_eq!((trace.mn(), trace.mw()), (base.mwd().mn(), base.mwd().mw()));
    let variants: Vec<(&str, PolymerSpecId)> = vec![
        (
            "repeat-unit-graph",
            peo_units(vec![unit("*CCCO*", &[Lt, Gt])]),
        ),
        (
            "repeat-unit-typing",
            peo_units(vec![unit("*CCO*", &[Dollar, Dollar])]),
        ),
        (
            "extra-repeat-unit",
            peo_units(vec![unit("*CCO*", &[Lt, Gt]), unit("*CC(C)O*", &[Lt, Gt])]),
        ),
        ("architecture-branched", peo_arch(Architecture::Branched)),
        (
            "architecture-star-3",
            peo_arch(Architecture::Star(StarArms::new(3).unwrap())),
        ),
        (
            "architecture-star-4",
            peo_arch(Architecture::Star(StarArms::new(4).unwrap())),
        ),
        (
            "architecture-network-f3",
            peo_arch(Architecture::NetworkPrecursor(
                FunctionalityDistribution::new([(3, q("1"))]).unwrap(),
            )),
        ),
        (
            // §13.4: a 1:1 diol/tetrol mixture has the all-triol's mean functionality 3; it must not collapse.
            "architecture-network-f2-f4",
            peo_arch(Architecture::NetworkPrecursor(
                FunctionalityDistribution::new([(2, q("1/2")), (4, q("1/2"))]).unwrap(),
            )),
        ),
        ("end-groups-unstated", peo_ends_as(EndGroups::Unstated)),
        (
            "end-group-dropped",
            peo_ends_as(EndGroups::Stated(vec![end("*[H]", Lt)])),
        ),
        (
            "end-group-graph",
            peo_ends_as(EndGroups::Stated(vec![end("*[H]", Lt), end("*OC", Gt)])),
        ),
        ("mwd-mn", peo_mwd(mwd("2001", "2200"))),
        ("mwd-mw", peo_mwd(mwd("2000", "2201"))),
        (
            "mwd-basis",
            peo_mwd(parametric(
                MwdBasis::Weight,
                ParametricFamily::SchulzZimm,
                Moments::MnMw {
                    mn: exact("2000"),
                    mw: exact("2200"),
                },
            )),
        ),
        (
            "mwd-family",
            peo_mwd(parametric(
                MwdBasis::Number,
                ParametricFamily::FlorySchulz,
                Moments::MnMw {
                    mn: exact("2000"),
                    mw: exact("2200"),
                },
            )),
        ),
        (
            // Đ = 11/10 gives the same Mw; the artefact records what was stated, so it is a different artefact.
            "mwd-stated-as-dispersity",
            peo_mwd(parametric(
                MwdBasis::Number,
                ParametricFamily::SchulzZimm,
                Moments::MnDispersity {
                    mn: exact("2000"),
                    dispersity: Dispersity::exact(q("11/10")),
                },
            )),
        ),
        (
            "mwd-interval",
            peo_mwd(parametric(
                MwdBasis::Number,
                ParametricFamily::SchulzZimm,
                Moments::MnMw {
                    mn: MolarMass::interval(RationalInterval::new(q("1990"), q("2010")).unwrap()),
                    mw: exact("2200"),
                },
            )),
        ),
        ("mwd-tabulated-same-moments", peo_mwd(trace)),
        (
            "mwd-calibration-basis",
            peo_mwd(same_moments_trace(CalibrationBasis::Conventional(
                "polystyrene".to_owned(),
            ))),
        ),
    ];
    let mut seen = BTreeMap::new();
    seen.insert(base.id(), "base");
    for (name, id) in &variants {
        let started = Instant::now();
        let fresh = seen.insert(*id, *name).is_none();
        log.case(
            &format!("polymer/id/field-{name}"),
            &id.display(),
            fresh,
            None,
            &format!(
                "expected an id distinct from the base and every other variant; observed {}",
                id.display()
            ),
            started,
        );
        assert!(fresh, "{name} collides with {:?}", seen[id]);
    }
    log.emit();
}

#[test]
fn equal_moments_from_different_distributions_never_collapse() {
    // §13.4: n = 1, 1 at 1000 and 3000 g/mol and the three-point mixture (500, 2500, 4000 at 2/7, 2/3, 1/21) share
    // Mn = 2000 and Mw = 2500; as artefacts they are different specs.
    let trace = |points: &[(&str, &str)]| {
        Mwd::new(
            MwdBasis::Number,
            MwdForm::Tabulated {
                trace: GpcTrace::new(points.iter().map(|(m, n)| (q(m), q(n)))).unwrap(),
                calibration: CalibrationBasis::Absolute("MALS".to_owned()),
            },
        )
        .unwrap()
    };
    let two = trace(&[("1000", "1"), ("3000", "1")]);
    let three = trace(&[("500", "2/7"), ("2500", "2/3"), ("4000", "1/21")]);
    assert_eq!((two.mn(), two.mw()), (three.mn(), three.mw()));
    assert_ne!(peo_mwd(two), peo_mwd(three));
}

/// Relabel a typed graph by `perm` (`perm[old] = new`), carrying the site types.
fn permuted(
    molecule: &Molecule,
    sites: &BTreeMap<usize, SiteType>,
    perm: &[usize],
) -> (Molecule, Vec<(usize, SiteType)>) {
    let graph = molecule.graph().relabeled(perm).expect("a permutation");
    let molecule = Molecule::perceive(graph).expect("a relabeled perceived graph perceives");
    (
        molecule,
        sites.iter().map(|(&v, &t)| (perm[v], t)).collect(),
    )
}

/// The spec with every unit and end group atom-permuted and both lists reversed; returns the orderings used.
fn permute_spec(spec: &PolymerSpec, rng: &mut Rng) -> (PolymerSpec, String) {
    let mut orderings = String::new();
    let mut units: Vec<RepeatUnit> = spec
        .repeat_units()
        .iter()
        .map(|u| {
            let perm = rng.permutation(u.molecule().graph().vertex_count());
            orderings.push_str(&format!("{perm:?};"));
            let (m, s) = permuted(u.molecule(), u.sites(), &perm);
            RepeatUnit::new(m, s).unwrap()
        })
        .collect();
    units.reverse();
    let ends = match spec.end_groups() {
        EndGroups::Unstated => EndGroups::Unstated,
        EndGroups::Stated(groups) => EndGroups::Stated(
            groups
                .iter()
                .rev()
                .map(|g| {
                    let perm = rng.permutation(g.molecule().graph().vertex_count());
                    orderings.push_str(&format!("{perm:?};"));
                    let sites = BTreeMap::from([g.site()]);
                    let (m, s) = permuted(g.molecule(), &sites, &perm);
                    EndGroup::new(m, s).unwrap()
                })
                .collect(),
        ),
    };
    let out =
        PolymerSpec::new(units, spec.architecture().clone(), ends, spec.mwd().clone()).unwrap();
    (out, orderings)
}

fn fixture_specs() -> Vec<(&'static str, PolymerSpec)> {
    vec![
        ("peo", peo()),
        (
            "polyester-diol",
            PolymerSpec::new(
                vec![
                    unit("*OCCCCO*", &[Lt, Lt]),
                    unit("*C(=O)CCCCC(=O)*", &[Gt, Gt]),
                ],
                Architecture::Linear,
                EndGroups::Stated(vec![end("*[H]", Gt)]),
                mwd("2000", "3900"),
            )
            .unwrap(),
        ),
        (
            "polyether-triol",
            PolymerSpec::new(
                vec![
                    unit("*CC(C)O*", &[Lt, Gt]),
                    unit("*OCC(O*)CO*", &[Gt, Gt, Gt]),
                ],
                Architecture::NetworkPrecursor(
                    FunctionalityDistribution::new([(3, q("1"))]).unwrap(),
                ),
                EndGroups::Stated(vec![end("*[H]", Lt)]),
                same_moments_trace(CalibrationBasis::Conventional("polystyrene".to_owned())),
            )
            .unwrap(),
        ),
        (
            "branched-pe",
            PolymerSpec::new(
                vec![
                    unit("*CC*", &[Dollar, Dollar]),
                    unit("*CC(*)*", &[Dollar, Dollar, Dollar]),
                ],
                Architecture::Branched,
                EndGroups::Unstated,
                mwd("50000", "150000"),
            )
            .unwrap(),
        ),
        (
            "star-polystyrene",
            PolymerSpec::new(
                vec![unit("*CC(c1ccccc1)*", &[Dollar, Dollar])],
                Architecture::Star(StarArms::new(4).unwrap()),
                EndGroups::Unstated,
                mwd("100000", "105000"),
            )
            .unwrap(),
        ),
    ]
}

#[test]
fn id_is_invariant_under_atom_permutation_and_listing_order() {
    let seed = master_seed(0x5eed_0383);
    let per_spec = 1_000;
    let mut log = Log::new("bd038_03_permutation.jsonl", "BD-038.03");
    let started = Instant::now();
    let mut rng = Rng::new(seed);
    let mut cases = 0;
    for (name, spec) in fixture_specs() {
        for _ in 0..per_spec {
            let (moved, orderings) = permute_spec(&spec, &mut rng);
            assert_eq!(
                moved.id(),
                spec.id(),
                "{name}: master seed {seed} (replay with FCHEM_TEST_SEED={seed}); failing orderings {orderings}"
            );
            cases += 1;
        }
    }
    assert_eq!(cases, 5 * per_spec);
    log.property("polymer/id/atom-permutation", seed, cases, true, started);
    log.emit();
}

#[test]
fn swapping_every_lt_and_gt_names_the_same_polymer() {
    let mut log = Log::new("bd038_03_conjugation.jsonl", "BD-038.03");
    let started = Instant::now();
    // BigSMILES pairs < only with >, so the global swap is the same polymer.
    let swapped = PolymerSpec::new(
        vec![unit("*CCO*", &[Gt, Lt])],
        Architecture::Linear,
        EndGroups::Stated(vec![end("*[H]", Gt), end("*O", Lt)]),
        mwd("2000", "2200"),
    )
    .unwrap();
    // A partial swap (the unit only) puts H on the oxygen end: a different spec.
    let partial = peo_units(vec![unit("*CCO*", &[Gt, Lt])]);
    let ok = swapped.id() == peo().id() && partial != peo().id();
    log.case(
        "polymer/id/conjugation",
        &peo().id().display(),
        ok,
        None,
        "expected the global swap to keep the id and a partial swap to change it",
        started,
    );
    assert_eq!(swapped.id(), peo().id());
    assert_ne!(partial, peo().id());
    log.emit();
}

#[test]
fn content_round_trips_through_the_codec_and_decode_refuses_tampering() {
    for (name, spec) in fixture_specs() {
        let content = spec.content();
        assert_eq!(content.id(), spec.id(), "{name}");
        let bytes = codec::encode(&content);
        let back: PolymerSpecContent = codec::decode(&bytes).unwrap();
        assert_eq!(back, content, "{name}");
        assert_eq!(
            codec::encode(&back),
            bytes,
            "{name}: re-encoding is byte-identical"
        );
        // Every truncation and a trailing byte refuse.
        for cut in 0..bytes.len() {
            assert!(
                codec::decode::<PolymerSpecContent>(&bytes[..cut]).is_err(),
                "{name}: prefix {cut} decoded"
            );
        }
        let mut longer = bytes.clone();
        longer.push(0);
        assert!(
            codec::decode::<PolymerSpecContent>(&longer).is_err(),
            "{name}: trailing byte decoded"
        );
        // A flipped bit either refuses or decodes to other content; it never decodes to the same id.
        for index in 0..bytes.len() {
            let mut flipped = bytes.clone();
            flipped[index] ^= 0x01;
            if let Ok(other) = codec::decode::<PolymerSpecContent>(&flipped) {
                assert_ne!(
                    other.id(),
                    spec.id(),
                    "{name}: bit flip at {index} kept the id"
                );
            }
        }
    }
}

#[test]
fn decode_refuses_unsorted_unit_keys() {
    // Unit keys are stored sorted. Swapping the two 32-byte key payloads gives an unsorted list, which the strict
    // decoder refuses instead of re-sorting (one content, one byte string).
    let spec = fixture_specs().remove(1).1;
    let content = spec.content();
    let [a, b] = [content.repeat_units()[0], content.repeat_units()[1]];
    assert!(a < b);
    let bytes = codec::encode(&content);
    let pos_a = bytes.windows(32).position(|w| w == a).unwrap();
    let pos_b = bytes.windows(32).position(|w| w == b).unwrap();
    let mut swapped = bytes.clone();
    swapped[pos_a..pos_a + 32].copy_from_slice(&b);
    swapped[pos_b..pos_b + 32].copy_from_slice(&a);
    assert!(codec::decode::<PolymerSpecContent>(&swapped).is_err());
}

#[test]
fn two_spellings_of_one_unit_give_one_key() {
    // *CCO* and O(*)CC*: the < site sits on carbon in both.
    let a = RepeatUnit::new(read_smiles("*CCO*").unwrap(), [(0, Lt), (4, Gt)]).unwrap();
    let b = RepeatUnit::new(read_smiles("O(*)CC*").unwrap(), [(4, Lt), (1, Gt)]).unwrap();
    assert_eq!(a.key(), b.key());
}
