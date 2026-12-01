//! BD-038.01: `PolymerSpec` construction for linear, branched, star and network-precursor architectures, with repeat
//! units carrying typed `*` attachment sites, and the construction refusals. PD-14 (integer Mn) is the `compile_fail`
//! doctest in `src/mwd.rs`.
//!
//! Green does NOT prove that a spec describes a real material, that its MWD is measured, or anything about sequence
//! architecture or tacticity (BD-552): it proves the types hold what they are given and refuse malformed shapes.

mod support;

use SiteType::{Dollar, Gt, Lt};
use fchem_molgraph::read_smiles;
use fchem_polymer::{
    Architecture, EndGroup, EndGroups, FunctionalityDistribution, PolymerSpec, RepeatUnit,
    SiteType, SpecError, StarArms,
};
use std::time::Instant;
use support::{Log, end, mwd, q, typed, unit};

fn arch_name(spec: &PolymerSpec) -> &'static str {
    spec.architecture().name()
}

#[test]
fn every_architecture_builds_with_typed_sites() {
    let mut log = Log::new("bd038_01_spec.jsonl", "BD-038.01");
    let cases: Vec<(&str, PolymerSpec)> = vec![
        (
            "linear-polyester",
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
            "branched-polyethylene",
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
            "star-peo",
            PolymerSpec::new(
                vec![unit("*CCO*", &[Lt, Gt]), unit("*OCC(O*)CO*", &[Gt, Gt, Gt])],
                Architecture::Star(StarArms::new(3).unwrap()),
                EndGroups::Stated(vec![end("*[H]", Lt)]),
                mwd("3000", "3300"),
            )
            .unwrap(),
        ),
        (
            "network-precursor-triol",
            PolymerSpec::new(
                vec![
                    unit("*CC(C)O*", &[Lt, Gt]),
                    unit("*OCC(O*)CO*", &[Gt, Gt, Gt]),
                ],
                Architecture::NetworkPrecursor(
                    FunctionalityDistribution::new([(3, q("1"))]).unwrap(),
                ),
                EndGroups::Stated(vec![end("*[H]", Lt)]),
                mwd("3000", "3150"),
            )
            .unwrap(),
        ),
    ];
    for (name, spec) in &cases {
        let started = Instant::now();
        let sites: usize = spec.repeat_units().iter().map(|u| u.sites().len()).sum();
        let ok = sites >= 2
            && spec.repeat_units().iter().all(|u| {
                u.sites()
                    .keys()
                    .all(|&v| u.molecule().graph().vertices()[v].is_site())
            });
        // Mn and Mw are rational enclosures from the artefact, never integers.
        let mn = spec.mwd().mn();
        log.case(
            &format!("polymer/spec/{name}"),
            &format!("{name};{}", spec.id()),
            ok,
            None,
            &format!(
                "architecture {}; {sites} typed sites; Mn {mn}",
                arch_name(spec)
            ),
            started,
        );
        assert!(ok, "{name}: sites are not typed * vertices");
    }
    let names: Vec<&str> = cases.iter().map(|(_, s)| arch_name(s)).collect();
    assert_eq!(names, ["linear", "branched", "star", "network-precursor"]);
    log.emit();
}

#[test]
fn malformed_specs_are_refused() {
    let mut log = Log::new("bd038_01_spec_refusals.jsonl", "BD-038.01");
    let molecule = |s: &str| read_smiles(s).unwrap();
    let cases: Vec<(&str, SpecError)> = vec![
        (
            "one-site-unit",
            RepeatUnit::new(molecule("*CC"), [(0, Dollar)]).unwrap_err(),
        ),
        (
            "untyped-site",
            RepeatUnit::new(molecule("*CC*"), [(0, Dollar)]).unwrap_err(),
        ),
        (
            "type-on-atom",
            RepeatUnit::new(molecule("*CC*"), [(0, Dollar), (1, Dollar), (3, Dollar)]).unwrap_err(),
        ),
        (
            "double-bonded-site",
            RepeatUnit::new(molecule("*=CC*"), [(0, Dollar), (3, Dollar)]).unwrap_err(),
        ),
        (
            "two-site-end-group",
            EndGroup::new(molecule("*CC*"), [(0, Dollar), (3, Dollar)]).unwrap_err(),
        ),
        (
            "no-repeat-units",
            PolymerSpec::new(
                vec![],
                Architecture::Linear,
                EndGroups::Unstated,
                mwd("1000", "1100"),
            )
            .unwrap_err(),
        ),
        (
            "duplicate-unit",
            PolymerSpec::new(
                vec![
                    unit("*CC*", &[Dollar, Dollar]),
                    unit("C(*)C*", &[Dollar, Dollar]),
                ],
                Architecture::Linear,
                EndGroups::Unstated,
                mwd("1000", "1100"),
            )
            .unwrap_err(),
        ),
        (
            "empty-stated-end-groups",
            PolymerSpec::new(
                vec![unit("*CC*", &[Dollar, Dollar])],
                Architecture::Linear,
                EndGroups::Stated(vec![]),
                mwd("1000", "1100"),
            )
            .unwrap_err(),
        ),
        (
            "linear-with-branch-unit",
            PolymerSpec::new(
                vec![unit("*CC(*)*", &[Dollar, Dollar, Dollar])],
                Architecture::Linear,
                EndGroups::Unstated,
                mwd("1000", "1100"),
            )
            .unwrap_err(),
        ),
        ("two-arm-star", StarArms::new(2).unwrap_err()),
        (
            "fractions-not-one",
            FunctionalityDistribution::new([(2, q("1/2")), (3, q("1/3"))]).unwrap_err(),
        ),
        (
            "zero-functionality",
            FunctionalityDistribution::new([(0, q("1"))]).unwrap_err(),
        ),
    ];
    for (name, error) in &cases {
        let started = Instant::now();
        // An API-built malformed spec is a crate-local error with no minted FCHEM code.
        let ok = error.code().is_none();
        log.case(
            &format!("polymer/spec/refuse-{name}"),
            name,
            ok,
            None,
            &format!("expected a SpecError; observed {error}"),
            started,
        );
        assert!(ok, "{name}: {error:?}");
    }
    // The typed-site check names the site, and a duplicate is reported as such.
    assert!(matches!(cases[3].1, SpecError::SiteBond { vertex: 0 }));
    assert!(matches!(cases[6].1, SpecError::Duplicate("repeat unit")));
    log.emit();
}

#[test]
fn repeat_unit_keys_depend_on_site_types_and_graph() {
    let base = unit("*CCO*", &[Lt, Gt]).key();
    assert_ne!(
        base,
        unit("*CCO*", &[Gt, Lt]).key(),
        "head/tail typing is hashed"
    );
    assert_ne!(
        base,
        unit("*CCO*", &[Dollar, Dollar]).key(),
        "$ vs <> typing is hashed"
    );
    assert_ne!(base, unit("*CCCO*", &[Lt, Gt]).key(), "the graph is hashed");
    // A symmetric unit: swapping its two site types is a graph automorphism, so the key is unchanged.
    assert_eq!(unit("*CC*", &[Lt, Gt]).key(), unit("*CC*", &[Gt, Lt]).key());
    let (molecule, sites) = typed("*CCO*", &[Lt, Gt]);
    assert_eq!(RepeatUnit::new(molecule, sites).unwrap().key(), base);
}
