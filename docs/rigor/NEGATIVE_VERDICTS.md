# What a negative result rules out

Run `python3 -IB planning/tools/check_negative_verdicts.py` from the repository root. It compares these
rows to §29.6, scans Rust source and examples, checks the named functions and Beads, and appends a
[check record](../delivery/FW-57/log.jsonl). A new refusal needs an explicit row. The scanner checks
coverage of literal codes and cited paths. Review new searches for their meaning, including empty
collections, optional fields, budget exits and errors discarded by callers.

| Class | Meaning | Evidence needed |
|---|---|---|
| a | Certificate | A separate checker can reconstruct the contradiction from the submitted inputs. |
| b | Exhaustive within a finite domain | Name the exact set exhausted. An early exit on a positive witness is sufficient for existence only. |
| c | Scope or input refusal | A precondition failed or the calculation is unresolved. No universal conclusion follows. |
| d | Unknown reported as absence | Do not rely on this negative result. Follow the cited bug until the scoped behavior is qualified. |

The catalogue states the required interpretation. A plan entry alone supplies no implementation or proof.
Read the decision rows for the actual search domain and open exceptions. In particular, no match in a
registry says nothing about the existence of a chemical substance. All modeled outcomes remain Estimated.

## Catalogue

| Class | Codes | What the refusal covers |
|---|---|---|
| a | FCHEM-GYM-TASK-UNSATISFIABLE | §38.5 requires certified infeasibility. Unknown feasibility remains exploratory under G-GYM-50. |
| b | FCHEM-CLM-NO-IMPLICATION FCHEM-CLM-PERMISSION-EXCEEDED | Only the held grants, registered implications, policy and requested scope. |
| b | FCHEM-PROT-NO-ADMITTED-RUNG | Only the rungs admitted for this observable in the pinned registry. |
| c | FCHEM-PROT-CONFORMANCE-UNPINNED FCHEM-PROT-EXTRACT-UNDEFINED FCHEM-PROT-FIT-SCOPE FCHEM-PROT-MUTATED FCHEM-PROT-NO-ADHESION-LAW FCHEM-PROT-NO-CONDITIONING FCHEM-PROT-NO-PHYSICS | A binding, protocol field, applicable law or readout is missing or unsuitable. |
| c | FCHEM-PROT-SPECIMEN-FIELD FCHEM-PROT-UNBOUND-READOUT | A binding, protocol field, applicable law or readout is missing or unsuitable. |
| c | FCHEM-PROT-BASELINE-UNSTATED FCHEM-PROT-KK-FAIL FCHEM-PROT-OVERLAP FCHEM-PROT-PRONY-NEGATIVE FCHEM-PROT-RATE-EXTRAPOLATION FCHEM-PROT-THROUGH-TG FCHEM-PROT-TTS-INVALID | Time or temperature transfer prerequisites fail for this particular trace. |
| c | FCHEM-PROT-TWO-TG FCHEM-PROT-WLF-POLE | Time or temperature transfer prerequisites fail for this particular trace. |
| c | FCHEM-PROT-CAPSULE-INTEGRITY FCHEM-PROT-CELLGAS FCHEM-PROT-FH-NO-BRIDGE FCHEM-PROT-KERNEL-CLOSED FCHEM-PROT-MASS-MISSING FCHEM-PROT-MOISTURE-SHIFT FCHEM-PROT-NOT-EQUILIBRATED | The supplied model, specimen state or measurement falls outside the supported regime. |
| c | FCHEM-PROT-OUT-OF-BAND FCHEM-PROT-OUT-OF-BOX FCHEM-PROT-PARTITION-UNMEASURED FCHEM-PROT-SCALE-SEPARATION FCHEM-PROT-SCENARIO-AS-ENVELOPE FCHEM-PROT-STATE-EFFECT FCHEM-PROT-STRAIN-DOMAIN | The supplied model, specimen state or measurement falls outside the supported regime. |
| c | FCHEM-PROT-SUPERCOOL-UNMODELLED FCHEM-PROT-TAIL-UNBOUNDED | The supplied model, specimen state or measurement falls outside the supported regime. |
| c | FCHEM-GYM-ACQUISITION-UNWITNESSED FCHEM-GYM-ALPHA-EXHAUSTED FCHEM-GYM-CLUSTER-REUSE FCHEM-GYM-PRESEAL-INGEST FCHEM-GYM-SEALED-LINEAGE FCHEM-GYM-SEALED-READ FCHEM-GYM-UNCOMMITTED-REQUEST | The acquisition record, holdout use or statistical budget fails the registered policy. |
| c | FCHEM-GYM-UNQUALIFIED-CITE | The acquisition record, holdout use or statistical budget fails the registered policy. |
| c | FCHEM-GYM-BASELINE-INPUT-LEAK FCHEM-GYM-DESIGN-INELIGIBLE FCHEM-GYM-DEVIATION-STRATEGY FCHEM-GYM-EVALUATOR-UNQUALIFIED FCHEM-GYM-FEASIBILITY-UNWITNESSED FCHEM-GYM-FOIL-AS-CANDIDATE FCHEM-GYM-NO-ALLOCATION-PLAN | The submitted design lacks support for this decision. Other designs remain open. |
| c | FCHEM-GYM-NULL-MISSING FCHEM-GYM-PANEL-INCOMPLETE FCHEM-GYM-PSEUDOREPLICATION FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL FCHEM-GYM-THRESHOLD-UNSET FCHEM-GYM-UNAUDITED-TASK FCHEM-GYM-UNOBSERVABLE | The submitted design lacks support for this decision. Other designs remain open. |
| c | FCHEM-GYM-CAPABILITY FCHEM-GYM-CHUNKING FCHEM-GYM-COUPLING-UNDECLARED FCHEM-GYM-ESTIMATE-REQUIRED FCHEM-GYM-EXCEEDS-MACHINE-LAW FCHEM-GYM-EXPLICIT-MISSING FCHEM-GYM-EXTENSION-GAP | A run, replay or request fails execution prerequisites. |
| c | FCHEM-GYM-IDEMPOTENCY-CONFLICT FCHEM-GYM-OPCODE-UNKNOWN FCHEM-GYM-REPLAY-INCOMPLETE FCHEM-GYM-SALVAGE-UNREGISTERED FCHEM-GYM-VOI-GATED | A run, replay or request fails execution prerequisites. |
| c | FCHEM-GYM-ATOM-UNSCALED FCHEM-GYM-C4-CITED FCHEM-GYM-CENSORED-SCOPE FCHEM-GYM-CHAOTIC-TARGET FCHEM-GYM-GRID-INFINITE FCHEM-GYM-GRID-SCOPE FCHEM-GYM-JOINT-UNBUDGETED | The task, grid, comparison or scoring rule is inadmissible as submitted. |
| c | FCHEM-GYM-NO-PREANALYSIS FCHEM-GYM-PAIRING-DETERMINISM FCHEM-GYM-SCORE-REPRESENTATION FCHEM-GYM-SCORING-TARGET FCHEM-GYM-STUDY-MIXED FCHEM-GYM-TASK-MUTATED | The task, grid, comparison or scoring rule is inadmissible as submitted. |
| c | FCHEM-GYM-ACHIEVED-STATE-EDIT FCHEM-GYM-COST-AS-ACCEPTANCE FCHEM-GYM-HYPOTHETICAL-AS-ROUTE FCHEM-GYM-INTERACTION-PARAMS FCHEM-GYM-MIN-FRACTION FCHEM-GYM-MODEL-CONDITIONAL FCHEM-GYM-SOURCING-UNRESOLVED | The proposed state, action or inference exceeds what this evidence permits. |
| c | FCHEM-GYM-SPEC-LOOPHOLE FCHEM-GYM-TACK-BY-FRICTION FCHEM-GYM-TACK-BY-MODULUS FCHEM-GYM-UNANCHORED FCHEM-GYM-VIRTUAL-AS-VALIDATED FCHEM-GYM-WITNESS-SCOPE | The proposed state, action or inference exceeds what this evidence permits. |
| c | FCHEM-DUR-BELOW-TESTED-T FCHEM-DUR-EXTRAPOLATION FCHEM-DUR-INSUFFICIENT-UNITS FCHEM-DUR-OUT-OF-HORIZON FCHEM-DUR-POOLED-SEQUENCE FCHEM-DUR-SERVICE-LIFE FCHEM-DUR-TOO-FEW-T | The proposed horizon, sequence or exposure is unsupported by the tested population. |
| c | FCHEM-DUR-TRANSITION-IN-WINDOW FCHEM-DUR-TRANSITION-UNDECLARED FCHEM-DUR-UNPOWERED-DETECTOR | The proposed horizon, sequence or exposure is unsupported by the tested population. |
| c | FCHEM-DUR-AGING-UNSEPARATED FCHEM-DUR-CHEMICAL-SET FCHEM-DUR-KINETICS-OWNER FCHEM-DUR-MECHANISM-CHANGE FCHEM-DUR-MECHANISM-UNRANKED FCHEM-DUR-NO-DARK-CONTROL FCHEM-DUR-PATH-LAW-UNDECLARED | The requested durability inference lacks a required state, control or mechanism premise. |
| c | FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED FCHEM-DUR-STRUCTURAL-STATE-UNKNOWN FCHEM-DUR-SURFACE-MASS-UNCLOSED | The requested durability inference lacks a required state, control or mechanism premise. |
| c | FCHEM-CLM-BOUND-UNPROVEN FCHEM-CLM-EXPOSED-BENCHMARK FCHEM-CLM-INSUFFICIENT-CLUSTERS FCHEM-CLM-MATURITY FCHEM-CLM-NO-ACQUISITION-COMMITMENT FCHEM-CLM-NO-ADMISSION FCHEM-CLM-NO-RAW | The record fails an evidence or admission requirement. This grants no authority. |
| c | FCHEM-CLM-NONCE-PRESEAL FCHEM-CLM-OBSERVATION-USE FCHEM-CLM-POLICY-MISMATCH FCHEM-CLM-RAW-COLOR FCHEM-CLM-SEAL-AFTER-ACQUISITION FCHEM-CLM-SELECTION-NOT-COVERED FCHEM-CLM-SYNTHETIC-PROVENANCE | The record fails an evidence or admission requirement. This grants no authority. |
| c | FCHEM-CLM-VERIFIER-DENY FCHEM-CLM-VVREG-CAP | The record fails an evidence or admission requirement. This grants no authority. |
| c | FCHEM-CLM-AMBIGUITY-UNDECLARED FCHEM-CLM-COMPILATION-CAP FCHEM-CLM-FLIP-UNCALIBRATED FCHEM-CLM-MISSING-ANCHOR FCHEM-CLM-NO-MONOTONE-MAP FCHEM-CLM-NO-TIME-WITNESS FCHEM-CLM-NO-USEFUL-BOUND | No applicable witness, bound or inference has been supplied within the request's scope. |
| c | FCHEM-CLM-OUT-OF-REGIME FCHEM-CLM-RUN-DERIVED-ANCHOR FCHEM-CLM-UNSTATED-UNCERTAINTY | No applicable witness, bound or inference has been supplied within the request's scope. |
| c | FCHEM-CLM-ANOMALY-OPEN FCHEM-CLM-ENDPOINT-SCOPE FCHEM-CLM-ERROR-TARGET-MISMATCH FCHEM-CLM-GATE-AS-EVIDENCE FCHEM-CLM-MONITOR-UNREGISTERED FCHEM-CLM-PERCEPTION-UNQUALIFIED FCHEM-CLM-PROXY-TRANSFER | A proposed use exceeds its qualified transfer, monitoring or endpoint scope. |
| c | FCHEM-CLM-SOURCE-DOUBLE-COUNT FCHEM-CLM-UNIT-SENSITIVITY | A proposed use exceeds its qualified transfer, monitoring or endpoint scope. |
| c | FCHEM-ID-COMPOSITION-UNCLOSED FCHEM-ID-EQUIVALENCE-TRANSPORT FCHEM-ID-ESTIMAND-MISMATCH FCHEM-ID-FORMULA-SYNTAX FCHEM-ID-HISTORY-MISMATCH FCHEM-ID-ISOTOPE-CONVENTION FCHEM-ID-JOINT-SUPPORT | The submitted identity or composition fails a required convention or consistency check. |
| c | FCHEM-ID-MISSING-AXIS FCHEM-ID-POOLED-METHOD FCHEM-ID-REFERENCE-SCOPE FCHEM-ID-SOURCE-AMBIGUOUS FCHEM-ID-STATE-REQUIRED FCHEM-ID-UNKNOWN-COMPOSITION FCHEM-ID-UNKNOWN-ELEMENT | The submitted identity or composition fails a required convention or consistency check. |
| c | FCHEM-RUNG-BUDGET FCHEM-RUNG-CORRECTION-INCOMPLETE FCHEM-RUNG-COVERAGE-GAP FCHEM-RUNG-ENSEMBLE-UNVERIFIED FCHEM-RUNG-FF-VARIANT-UNADMITTED FCHEM-RUNG-LICENCE FCHEM-RUNG-MLIP-OOD | The provider lacks inputs, budget, coverage or applicable qualification. |
| c | FCHEM-RUNG-OUT-OF-DOMAIN FCHEM-RUNG-SOURCE-UNRESOLVED FCHEM-RUNG-UNKNOWN-GROUP | The provider lacks inputs, budget, coverage or applicable qualification. |
| c | FCHEM-RUNG-BARRIER-STATE-MISMATCH FCHEM-RUNG-CELLULAR-OUT-OF-DOMAIN FCHEM-RUNG-DIFFUSION-KIND FCHEM-RUNG-ENDPOINT FCHEM-RUNG-MULTIPHASE-OUT-OF-HULL FCHEM-RUNG-NON-FICKIAN FCHEM-RUNG-OFF-PLATEAU | The requested physical interpretation lacks a necessary model or state premise. |
| c | FCHEM-RUNG-PLATEAU-PREMISE FCHEM-RUNG-PROCESS-LEDGER FCHEM-RUNG-PROCESS-RATE-FORM FCHEM-RUNG-PROCESS-SPATIAL FCHEM-RUNG-RATE-DYNAMICS-UNDECLARED FCHEM-RUNG-SCALAR-REDUCTION-UNADMITTED FCHEM-RUNG-SLOT-SEMANTICS | The requested physical interpretation lacks a necessary model or state premise. |
| c | FCHEM-RUNG-SPINODAL-UNREGULARIZED FCHEM-RUNG-SWELLING-NO-NETWORK FCHEM-RUNG-TOPOLOGY-ALTERED FCHEM-RUNG-TRANSPORT-KINEMATICS | The requested physical interpretation lacks a necessary model or state premise. |
| c | FCHEM-IO-ANALYTICAL-CONVENTION FCHEM-IO-BIGSMILES-DESC FCHEM-IO-CANTERA-UNSUPPORTED FCHEM-IO-CIF-CELL-INVALID FCHEM-IO-CIF-DISORDER FCHEM-IO-CIF-MISSING-SYMOPS FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED | The input violates a representation, convention or size limit. No material is excluded. |
| c | FCHEM-IO-GRAPH-SIZE-CAP FCHEM-IO-MWD-INVALID FCHEM-IO-OPTIMADE-DISORDER FCHEM-IO-OPTIMADE-LIC FCHEM-IO-SDF-QUERY-FEATURE FCHEM-IO-SDF-SGROUP-UNMAPPED FCHEM-IO-SDF-V2000-OVERFLOW | The input violates a representation, convention or size limit. No material is excluded. |
| c | FCHEM-IO-SMARTS-UNSUPPORTED FCHEM-IO-SMILES-STEREO-AMBIG FCHEM-IO-SMILES-SYNTAX FCHEM-IO-SMILES-VALENCE FCHEM-IO-VIEW-UNBOUND FCHEM-IO-XYZ-COLUMN-MISMATCH FCHEM-IO-XYZ-PBC-MISMATCH | The input violates a representation, convention or size limit. No material is excluded. |
| c | FCHEM-IO-XYZ-UNIT-AMBIG | The input violates a representation, convention or size limit. No material is excluded. |
| c | FCHEM-WK-ATTESTATION FCHEM-WK-BUDGET FCHEM-WK-CRASH-REPEAT FCHEM-WK-DETERMINISM-UNMET FCHEM-WK-FRAME-LIMIT FCHEM-WK-FRAME-MALFORMED FCHEM-WK-NOT-ADMITTED | This worker, response or session cannot serve this request. |
| c | FCHEM-WK-SEAL-MISMATCH FCHEM-WK-SESSION-STALE FCHEM-WK-STACK-MISMATCH FCHEM-WK-UNSUPPORTED-ASSAY FCHEM-WK-VERSION-MISMATCH | This worker, response or session cannot serve this request. |
| c | FCHEM-NUM-NONFINITE FCHEM-NUM-OVERFLOW | The arithmetic failed. Discard partial results. |
| c | FCHEM-SUB-CAMPAIGN-BUDGET FCHEM-SUB-CAMPAIGN-UNAPPROVED FCHEM-SUB-CAPABILITY-STALE FCHEM-SUB-CHECKPOINT-MISMATCH FCHEM-SUB-HOST-UNQUALIFIED FCHEM-SUB-PRINCIPAL-DENIED FCHEM-SUB-RUNTIME-PROFILE | Execution, storage or authorization preconditions failed. |
| c | FCHEM-SUB-STORE-RESTORE-INCOMPLETE FCHEM-SUB-STORE-UNQUALIFIED | Execution, storage or authorization preconditions failed. |
| c | FCHEM-DATA-AXES-MISSING FCHEM-DATA-CIRCULAR-TARGET FCHEM-DATA-COMPOSITION-ENCLOSURE FCHEM-DATA-EMIT-FAMILY-LIMIT FCHEM-DATA-EMIT-GRAMMAR FCHEM-DATA-EXTENSION-MISSING FCHEM-DATA-LAB-PROVENANCE-INCOMPLETE | Record provenance, use rights, uncertainty, population or export requirements fail. |
| c | FCHEM-DATA-LINEAGE-AUDIT-MISSING FCHEM-DATA-MARGINAL-COMPOSITION FCHEM-DATA-POOLING-UNREGISTERED FCHEM-DATA-RIGHTS-PURPOSE FCHEM-DATA-ROLE-DESTINATION FCHEM-DATA-SPLIT-CUTS-GROUP FCHEM-DATA-SPREAD-AS-UNCERTAINTY | Record provenance, use rights, uncertainty, population or export requirements fail. |

## Aliases

Each spelling inherits its target's class. Only the canonical spelling belongs in a response.

| Class | Alias | Canonical |
|---|---|---|
| = | FCHEM-FORM-ACHIEVED-STATE-AS-ACTION | FCHEM-GYM-ACHIEVED-STATE-EDIT |
| = | FCHEM-MLIP-OOD | FCHEM-RUNG-MLIP-OOD |
| = | FCHEM-PROT-METHOD-POOL | FCHEM-ID-POOLED-METHOD |
| = | FCHEM-REF-101 | FCHEM-PROT-NO-PHYSICS |
| = | FCHEM-REF-102 | FCHEM-PROT-OUT-OF-BOX |
| = | FCHEM-REF-103 | FCHEM-PROT-EXTRACT-UNDEFINED |
| = | FCHEM-REF-104 | FCHEM-PROT-CONFORMANCE-UNPINNED |
| = | FCHEM-REF-105 | FCHEM-PROT-MUTATED |
| = | FCHEM-REF-201 | FCHEM-PROT-SPECIMEN-FIELD |
| = | FCHEM-REF-202 | FCHEM-PROT-NO-CONDITIONING |
| = | FCHEM-REF-203 | FCHEM-ID-COMPOSITION-UNCLOSED |
| = | FCHEM-REF-204 | FCHEM-GYM-MIN-FRACTION |
| = | FCHEM-REF-205 | FCHEM-GYM-INTERACTION-PARAMS |
| = | FCHEM-REF-301 | FCHEM-RUNG-OUT-OF-DOMAIN |
| = | FCHEM-REF-302 | FCHEM-RUNG-COVERAGE-GAP |
| = | FCHEM-REF-303 | FCHEM-PROT-RATE-EXTRAPOLATION |
| = | FCHEM-REF-304 | FCHEM-GYM-CHAOTIC-TARGET |
| = | FCHEM-REF-401 | FCHEM-GYM-VIRTUAL-AS-VALIDATED |
| = | FCHEM-REF-402 | FCHEM-DUR-SERVICE-LIFE |
| = | FCHEM-REF-403 | FCHEM-GYM-UNANCHORED |
| = | FCHEM-REF-404 | FCHEM-DUR-MECHANISM-CHANGE |
| = | FCHEM-REF-405 | FCHEM-GYM-C4-CITED |
| = | FCHEM-REF-406 | FCHEM-GYM-MODEL-CONDITIONAL |
| = | FCHEM-REF-501 | FCHEM-GYM-STUDY-MIXED |
| = | FCHEM-REF-502 | FCHEM-GYM-NO-PREANALYSIS |
| = | FCHEM-REF-503 | FCHEM-GYM-PAIRING-DETERMINISM |
| = | FCHEM-REF-505 | FCHEM-GYM-ATOM-UNSCALED |
| = | FCHEM-REF-506 | FCHEM-GYM-GRID-INFINITE |
| = | FCHEM-REF-840 | FCHEM-GYM-SEALED-READ |
| = | FCHEM-REF-841 | FCHEM-GYM-UNCOMMITTED-REQUEST |
| = | FCHEM-REF-842 | FCHEM-GYM-ALPHA-EXHAUSTED |
| = | FCHEM-REF-843 | FCHEM-GYM-SEALED-LINEAGE |
| = | FCHEM-REF-844 | FCHEM-GYM-CLUSTER-REUSE |
| = | FCHEM-REF-845 | FCHEM-GYM-UNQUALIFIED-CITE |
| = | FCHEM-REF-850 | FCHEM-GYM-PRESEAL-INGEST |
| = | FCHEM-RUNG-STATE-REQUIRED | FCHEM-ID-STATE-REQUIRED |
| = | FCHEM-THERMO-UNSUPPORTED | FCHEM-IO-CANTERA-UNSUPPORTED |
| = | FCHEM-WK-UNAVAILABLE | FCHEM-WK-NOT-ADMITTED |

## Probe-only

These literal spellings occur outside the approved catalogue. Listing them here does not register them
for use by a workspace crate.

| Class | Codes | What the refusal covers |
|---|---|---|
| c | FCHEM-CLM-INVALID-AMOUNT FCHEM-DATA-COMPUTED-IN-CORPUS FCHEM-ID-UNKNOWN-SPECIES FCHEM-IO-INVALID-SPEC FCHEM-IO-SCHEMA-INVALID FCHEM-IO-XYZ-SYNTAX | Input shape, species identity or evidence source is unsuitable. |
| c | FCHEM-GEOM-BOUNDS-INCONSISTENT FCHEM-GEOM-EIGH FCHEM-GEOM-INVALID-CONFIG FCHEM-GEOM-KABSCH FCHEM-GEOM-OPT | A geometry, bound or optimization attempt failed. |
| c | FCHEM-NUM-BALANCE FCHEM-NUM-CONVERGENCE FCHEM-NUM-CROSS-SOLVER FCHEM-NUM-INVALID FCHEM-NUM-SINGULAR FCHEM-NUM-SINGULAR-GEOMETRY FCHEM-NUM-SOLVER-FAILURE | An arithmetic check or numerical solve failed. |
| c | FCHEM-PHASE-AZEOTROPE-UNRESOLVED FCHEM-PHASE-NEAR-CRITICAL-UNRESOLVED FCHEM-PHASE-NONISOLATED-AZEOTROPE FCHEM-PHASE-PT-UNDERDETERMINED FCHEM-PHASE-UNRESOLVED | A phase, root or degree of freedom is unresolved under this model. |
| c | FCHEM-RUNG-BASIS-CORRUPT FCHEM-RUNG-CAPACITY-EXCEEDED FCHEM-RUNG-INTERNAL FCHEM-RUNG-MLIP-PBC-BOX-TOO-SMALL FCHEM-RUNG-ORACLE-META FCHEM-RUNG-UNCONFIRMED FCHEM-WK-CANCELLED FCHEM-WK-UNSUPPORTED | The engine, resource budget or provider cannot complete this run. |

## Decisions

A function can reject unsupported inputs before a finite search. The rows below distinguish those exits.
The d rows retain the original failure modes while their fixes await qualification. None of the bounds
on work establishes an experimental fact.

| Class | Source and function | Scope of the result |
|---|---|---|
| c | crates/fchem-formulation/src/simplex.rs#validate_amounts crates/fchem-formulation/src/route.rs#validate_recipe_binding | Nonempty positive amounts, normalized fractions and bindings are predicates on the specified recipe. No alternate recipe or route was searched. |
| a | crates/fchem-formulation/src/basis/weighed/command.rs#match_command crates/fchem-formulation/src/basis/weighed/check.rs#check_command | One common scale and offset. Recheck the supplied witness or the at-most-four conflicting input constraints. Search and checker share rational arithmetic. Overflow is inconclusive. |
| c | crates/fchem-formula/src/stoichiometry.rs#balance_reaction | Rank and strict positivity for the supplied species and sides. A multidimensional kernel is outside the primitive single-ray contract. Work limits and overflow exclude no reaction. |
| b | crates/fchem-polymer/src/ambiguity/linear.rs#vertices | All full-rank choices of active inequalities after exact equality reduction on the declared finite population support. Normalization and nonnegativity bound this polytope. A nonempty one must have a vertex. |
| c | crates/fchem-polymer/src/ambiguity/mod.rs#from_parts crates/fchem-polymer/src/ambiguity/linear.rs#budget | Invalid exclusions, excess active sets or failed arithmetic give no distribution or moment verdict. |
| b | crates/fchem-claim/src/permission/grant.rs#authorize crates/fchem-claim/src/permission/compose.rs#compose_grants | Enumerate only supplied grant kinds and scope restrictions for the requested operation. An empty intersection grants no permission. |
| c | crates/fchem-claim/src/permission/implication.rs#disjoint_order crates/fchem-claim/src/refusal/mr47.rs#screen | Overlapping intervals give no strict order. Passing the field-time screen says nothing about actual service life. |
| b | crates/fchem-claim/src/refusal/resolvable.rs#get crates/fchem-claim/src/slot/registry.rs#admission crates/fchem-claim/src/slot/registry.rs#get | Only the installed protocol entries and the given slot registry and provider. An absent entry cannot establish that no experiment can discriminate. |
| d | crates/fchem-claim/src/refusal/resolvable.rs#check | fc-bd-001-w4q9d An absent sum could be reported as a mismatch. Require a completed sum in common units before comparing it to the supplied total. |
| c | crates/fchem-claim/src/budget/units.rs#lookup_atom crates/fchem-claim/src/refusal/plan_assembly.rs#total | Unknown unit grammar, mixed units, missing ranges and failed arithmetic leave the requested quantity unresolved. |
| b | crates/fchem-registry/src/record/keys.rs#check_query crates/fchem-registry/src/estimand.rs#matches crates/fchem-vv/src/journey/no_stub.rs#check | Only registered keys, specified estimand fields or the finite set of input and output observables provided for this journey stage. |
| b | crates/fchem-registry/src/estimand/comparable.rs#select_card crates/fchem-registry/src/estimand/comparable.rs#check_joint_support | All supplied eligible cards with this estimand and records satisfying every requested axis together. Disjoint marginals cannot witness joint support. |
| b | crates/fchem-admit/src/verifier/mod.rs#resolve crates/fchem-packs/src/licence/map.rs#resolve crates/fchem-packs/src/rights/eval.rs#evaluate_use | Only this issuer's active receipts or the pinned licence mapping and rights presented for the requested use. Missing authorization says nothing about rights in other records. |
| c | crates/fchem-claim/src/budget/compile.rs#compile_budget crates/fchem-formulation/src/basis/weighed/joint.rs#realize crates/fchem-formulation/src/basis/weighed/normalization.rs#project | A failed propagation, realization or projection does not disprove the existence of another admissible graph or weighing. |
| c | crates/fchem-registry/src/transport.rs#check_transport | No property transfer is authorized by the current model registry. |
| b | crates/fchem-registry/src/record.rs#lookup_text crates/fchem-registry/src/formulation_concept.rs#recipe crates/fchem-packs/src/rights/join.rs#meet_grants | Keys in this record store or lineage, and the intersection of supplied rights for this purpose only. |
| b | crates/fchem-molgraph/src/matching.rs#maximum crates/fchem-molgraph/src/aromaticity.rs#kekulize crates/fchem-molgraph/src/smarts/matcher.rs#search_pattern | Maximum matching on the participating graph decides whether all atoms requiring a π bond can be paired. SMARTS exhausts injective assignments to target vertices under the declared conventions, with recursive subqueries anchored at atom zero. |
| d | crates/fchem-molgraph/src/smarts/matcher.rs#match_smarts | fc-bd-001-pxl1r Skipping stereo classification above 200 heavy atoms could invert a negation. Require the size-cap refusal before matching any stereo predicate. |
| c | crates/fchem-molgraph/src/smarts/matcher.rs#build | Failed Kekulé assignment leaves the valence query unresolved. Propagate the refusal instead of counting an unresolved aromatic bond as a single bond. |
| c | crates/fchem-molgraph/src/id.rs#check_size_cap | Canonical identity and stereo beyond the cap are unavailable. This says nothing about the underlying graph's existence. |
| c | probes/r002-tierb/examples/ja_cyclic_hysteresis_experiment.rs#eval_cyclic_bo | Diagnostics on selected controller inputs and cycles. A failed run grants no material-level exclusion. |
| c | probes/r003-thermochem/examples/support/liquid_mix.rs#binary_curvature probes/r003-thermochem/examples/support/liquid_equilibrium.rs#homogeneous_stability_at | A nonbinary composition has no binary curvature field. Local curvature and tangent screens cannot establish a global minimum. |
| c | probes/r003-thermochem/examples/support/liquid_vle.rs#root_candidates | Finite composition intervals and bounded root refinement. Excluding unstable points leaves open heterogeneous phases and missed roots. |
| c | probes/r003-thermochem/examples/support/phase_path.rs#refine probes/r003-thermochem/examples/support/phase_flash.rs#evaluate | Finite two-start fluid screen, up to two phases, sampled pressure or temperature paths. A missing fraction is unassigned. Hidden transitions remain possible. |
| d | probes/r003-thermochem/src/bin/r003-lab-fw52.rs#scan_mix | fc-bd-001-saq8a Missing pressure laws and failed bubble brackets could be read as no azeotrope. Distinguish skipped, incomplete, no crossing at 79 interior samples and a checked candidate. Require 99 finite stability samples. |
| d | probes/r003-thermochem/examples/phase_equilibria_lab.rs#solve_binary_lle | fc-bd-001-9gdau A negative sample without a resolved enclosing pair was labeled no demixing. Require a pair enclosing the sampled minimum or report unresolved after 499 samples. |
| c | probes/r003-thermochem/examples/phase_equilibria_lab.rs#find_binary_azeotrope | First fixed-pressure crossing in 200 intervals over x from 0.005 to 0.995. No claim of uniqueness or absence between samples. |
| b | probes/r003-thermochem/crates/fchem-oed-probe/src/eig.rs#select_discrete_experiment probes/r003-thermochem/crates/fchem-oed-probe/src/eig.rs#completion_cost | Only the supplied protocols and their prices. For additive positive costs, the cheapest unused entries minimize completion cost for a fixed prefix. The numerical budget uses ascending binary64 sums. |
| d | probes/r003-thermochem/crates/fchem-oed-probe/src/eig.rs#check_observability probes/r003-thermochem/crates/fchem-oed-probe/src/eig.rs#select_continuous_experiment_bo probes/r003-thermochem/crates/fchem-oed-probe/src/eig.rs#select_greedy_batch | fc-bd-001-r3wqn Finite mean comparisons were generalized to every design. Report the affordable count or the selected batch, bound the baseline attempts and reserve the cheapest remaining slots before choosing. Mean agreement alone cannot establish indistinguishability. |
| c | probes/r003-thermochem/crates/fchem-oed-probe/src/lib.rs#cholesky_lower probes/r003-thermochem/crates/fchem-oed-probe/src/lib.rs#update_posterior_grid probes/r003-thermochem/crates/fchem-oed-probe/src/lib.rs#compare_mechanisms | A rejected factorization, inadequate quadrature or poorly supported model leaves the inference unresolved. Conclusions are conditional on the proposed mechanisms and observation model. |
| c | probes/r004-abinitio/src/scf.rs#run_scf probes/r004-abinitio/src/dft.rs#run_dft probes/r004-abinitio/src/grad.rs#optimize_with_eval | A finite electronic or geometry iteration can fail or return an unconverged iterate. A failed acceleration step can also fall back internally. Neither rules out a state. |
| c | probes/r004-abinitio/src/neb.rs#confirm_transition_state_with_eval probes/r004-abinitio/src/geom3d.rs#embed_expanded_conformers | Only the attempted path and candidate embeddings. An unconfirmed saddle or rejected seed leaves alternatives open. |
| c | probes/r005-mlip-scout/src/nanoreactor.rs#try_neutral_molgraph_id probes/r005-mlip-scout/src/nanoreactor.rs#observe probes/r005-mlip-scout/src/nanoreactor.rs#quench_bfgs_ang | A failed neutral assignment, unobserved event or failed quench has no authority beyond these frames, charge choices and numerical attempts. |
| d | probes/r005-mlip-scout/src/discovery.rs#compile_and_run_dft_pathway probes/r005-mlip-scout/src/discovery.rs#run_soup_discovery | fc-bd-001-qsvkj An unavailable rate could appear below threshold. Require a confirmed state and finite positive rate. Count attempts separately from compiled pathways. The latter is a list of successes only. |
| c | probes/w7-md-pilot/src/mc_barostat.rs#log_hastings_ratio probes/w7-md-pilot/src/mc_barostat.rs#check_detailed_balance_pair | Invalid volumes or unsupported proposal densities leave the pair check undefined. |
| c | probes/w7-md-pilot/timing/src/lib.rs#checked_n_atoms | The requested cell count overflows an index type. No timing can be inferred. |

The following rows cover the off-graph BD-554 calculations. Their owners retain the numerical methods.
For melt-window uncertainty in particular, a surviving feasible branch cannot justify dropping another
branch that failed numerically.

| Class | Source and function | Scope of the result |
|---|---|---|
| c | docs/delivery/BD-554/melt_window.py#equilibrium | An ambiguous endpoint, a failed balance or exhaustion of the species passes leaves the partition unresolved. |
| b | docs/delivery/BD-554/melt_window.py#optimize | All nested crystal sets at both temperatures for the fixed ideal model. A strictly positive lower bound on a phase residual excludes that region. An unresolved solve withholds both extrema. |
| a | docs/delivery/BD-554/melt_window.py#region_extrema docs/delivery/BD-554/melt_window.py#check_certificate | For the rationalized model inequalities Ax ≤ b with x ≥ 0, check λ ≥ 0, λA ≥ 0 and λb < 0 before declaring infeasibility. A feasible optimum needs a matching dual bound. |
| c | docs/delivery/BD-554/liquidus.py#liquidus docs/delivery/BD-554/exposure.py#first_melt docs/delivery/BD-554/regular.py#transitions | Bracketed model crossings within the given temperature window. Endpoint ambiguity, failed monotonicity premises or unresolved residuals cannot establish absence. |
| c | docs/delivery/BD-554/thermal_activity.py#liquidus_from_gibbs docs/delivery/BD-554/thermal_activity.py#group_phase_curve docs/delivery/BD-554/thermal_estimates.py#invariant | Only the chosen branch, supplied phases and supported temperature interval. Check the boundary residual. A failed bracket does not identify a new phase. |
| c | docs/delivery/BD-554/thermal_equilibrium.py#eutectic docs/delivery/BD-554/thermal_equilibrium.py#mixed_liquidus docs/delivery/BD-554/thermal_equilibrium.py#mixing_shift | Finite bisection bounds conditional on the declared thermodynamic inequalities. An absent component has no finite log shift. |
| b | docs/delivery/BD-554/thermal_equilibrium.py#activity_contrast | Contrasts among strictly temperature-separated pairs of the submitted observation intervals. No witness rules out only this particular inequality on those pairs. |
| c | docs/delivery/BD-554/thermal_witness.py#component docs/delivery/BD-554/thermal_witness.py#blocking_lattice | Only a connected interval containing the selected anchor or a sufficient blocking lattice in the supplied list. Failure of a sufficient condition is inconclusive. |
| c | docs/delivery/BD-554/coexist.py#hull docs/delivery/BD-554/coexist.py#liquid_split | Sampled hull and finite refinements of trial compositions. Agreement across meshes is a diagnostic. |
| c | docs/delivery/BD-554/reversible.py#solve docs/delivery/BD-554/slab.py#step | Crossings bracketed by sampled state changes, subject to integration and energy checks. Two changes inside a step may go unobserved. |
| c | docs/delivery/BD-554/heat_meter.py#least_board_storage docs/delivery/BD-554/foam_contact.py#compression_model | Unmatched bounds at the work limit or an omitted compression model provide no exclusion of physical storage or deformation. |
