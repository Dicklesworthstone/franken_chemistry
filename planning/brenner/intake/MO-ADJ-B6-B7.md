# Marching order: Phase 5b adjudication and gap passes B6 and B7

Session `RS-20261127-how-should-frankenchemistry-be`. Workspace
`/Users/jemanuel/projects/franken_chemistry/planning/brenner`. Coordination: ntm-inbox. All sibling repos and
FrankenSim are read-only. Never delete files. Builds use plain `cargo` (rch shim) with
`CARGO_TARGET_DIR="${BUILD_SSD:-$TMPDIR}/fchem-brenner-target"` and `timeout -k 10 900`.

| Pane | Task | Output |
|---|---|---|
| cc_2 | **Adjudicate** X1 (on B4), X4 (on B3) and X5 (on B1). You authored neither those passes nor those attacks. | `analyses/ADJ_cc2_X1_X4_X5.md` |
| cc_3 | **Adjudicate** X2 (on B5). | `analyses/ADJ_cc3_X2.md` |
| cod_1 | **Adjudicate** X3 (on B2). | `analyses/ADJ_cod1_X3.md` |
| cc_1 | **Gap pass B6: Verification gauntlet and chemistry invariants.** | `analyses/B6_verification_gauntlet.md` |
| agy_1 | **Gap pass B7: Prior-art survey (adopt / adapt / reject).** | `analyses/B7_prior_art_adopt_adapt_reject.md` |

## Adjudication procedure (cc_2, cc_3, cod_1)

For each assigned X file:

1. Take its "decisive premises the adjudicator must check" list. Run each cheap check yourself: open the
   `path:line`, re-run the command, recompute the number, or fetch the source.
2. Decide every disputed disposition:
   - **RESOLVED-for-attacker**, **RESOLVED-for-target** or **BOTH-NARROWED**, with the decisive evidence;
   - **OPEN**, if no cheap check decides it, with the cheapest decisive test and a fail-closed default for the plan.
3. Write a register table with columns: DR id (DR-<X>-<n>) | topic | positions (cite section ids) | decisive premise
   | status and settlement | plan effect.
4. Update the affected H beads: set `state:` to the adjudicated value (`killed`, `downgraded` or `survived`) and
   append `adjudication: <one line>`.
5. Print exactly: `PASS ADJ DONE analyses/<file>`.

## B6 (cc_1): Verification gauntlet and chemistry invariants

Pivotal question: what must FrankenChemistry's equivalent of FrankenSim's Gauntlet G0–G5
(`COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md` §13) contain, so that chemistry code is trustworthy before any
measurement-based validation? Cover:

- **Exact invariants:** element and charge conservation (fs-qty `verify_conservation`); mass balance; positivity of
  amounts; detailed balance and thermodynamic consistency of reversible kinetics; Gibbs–Duhem; second-law entropy
  production ≥ 0; Onsager reciprocity where it applies.
- **Order verification:** MMS for reaction–diffusion and moving fronts.
- **Metamorphic relations:**
  - atom and species relabelling or permutation invariance;
  - rigid-motion invariance of molecular energies;
  - unit-system invariance;
  - time–temperature superposition consistency;
  - mixing-rule limits (pure-component recovery);
  - Arrhenius-consistency checks;
  - foam relative-density limits (ρ* → 1 recovers the solid).
- **Oracle strategy:** frankenscipy as a dev-only oracle; reference datasets; external tools only as offline oracles
  in tests, never as runtime dependencies.
- **Chaos and cancellation:** asupersync lab runtime.
- **Determinism classes** per rung.
- **Anti-reward-hacking checks** for the gym: agents exploiting integrator, cutoff or force-field artefacts.
- **The chemistry claims registry** (modelled on frankensim's `kitchen-claims.json` and `instrument-claims.json`;
  read them).

Use the B1–B5 and X files for the crate and rung names, and stay consistent with them. Deliver a gate register with
IDs, the crate that owns each gate, and a pass or fail criterion. Same output rules as the B passes: header, verdict
table first, FACT/DESIGN/HYPOTHESIS/TARGET/OPEN labels, 30–60 KB. Print `PASS B6 DONE analyses/<file>`.

## B7 (agy_1): Prior-art survey, adopt / adapt / reject

Pivotal question: what should FrankenChemistry adopt (algorithms, file formats, conventions), adapt, or reject
from existing chemistry and materials software and data infrastructure, given that it must be pure Rust on the
Franken suite?

Cover these tool families:

- cheminformatics: RDKit, Open Babel, the OpenSMILES spec, InChI, SELFIES;
- MD: OpenMM, LAMMPS, GROMACS, HOOMD;
- force fields: GAFF, OPLS-AA, TraPPE, MARTINI, COMPASS, ReaxFF;
- electronic structure: xtb/GFN2-xTB, DFTB+, PySCF, Psi4, ORCA;
- ML potentials: MACE, NequIP, ANI;
- thermochemistry and kinetics: Cantera, RMG;
- CALPHAD: OpenCalphad, pycalphad;
- materials data: pymatgen, ASE, Materials Project, OPTIMADE, CIF, matminer;
- polymer informatics: Polymer Genome, PolyInfo, BigSMILES;
- formulation and DOE tools.

For each family give:

- what to adopt as a spec or format;
- what to reimplement natively;
- what to use only as an offline test oracle;
- what to reject;
- the licence class, where you can verify it.

Mark anything you cannot verify **[U]**. Do not invent version numbers, benchmarks or licence terms.

Also give:

- the **interop formats** FrankenChemistry must read and write: SMILES and BigSMILES, mol/SDF, CIF, XYZ/extXYZ,
  OPTIMADE JSON;
- the minimum native implementations needed for each flagship.

Keep consistent with B1–B5 crate names. Target 30–60 KB. Print `PASS B7 DONE analyses/<file>`.
