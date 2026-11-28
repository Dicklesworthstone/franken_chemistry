# FrankenChemistry — Deep review and proposed revisions

**Reviewed:** November 28, 2026  
**Input:** COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY(1).md, version 0.6  
**Deliverable:** 71 detailed revision items, plus eight integrated proposals for expanding capability

## Executive assessment

The project should retain its full scientific breadth. Its strongest opportunity is a coupled scientific decision system: recipe and process determine an uncertain achieved state; that state predicts a protocol trace; an observation model connects the trace to measurements; inverse inference identifies compatible explanations; experimental design chooses the next informative intervention; and independent evidence qualifies the resulting decision.

The current plan already contains most of that architecture. The main problem is that some of its local rules do not compose. Several safeguards become false when stated universally; several scientific identities are oversimplified in the executable gate; several schemas cannot represent an operation promised elsewhere. These errors could produce a system that is exceptionally disciplined about provenance while rejecting correct physics, blocking a valuable experiment, or certifying the wrong proposition.

The highest-value revision is therefore a precise reconciliation of equations, types, gates, state transitions and empirical targets. This review supplies concrete amendments and counterexamples. It also proposes stronger physical and experimental capabilities that reuse the existing architecture. It does not recommend deleting molecular simulation, synthesis-aware design, mechanism discovery, manufacturing transfer, the two flagship programs, or the broader platform ambition.

### How to read the findings

- **P0:** correct before the affected foundation is implemented or used to admit scientific claims.
- **P1:** resolve before the affected scientific or operational path is qualified.
- **P2:** improve a narrower contract, delivery efficiency, or capability.
- **Definite error/contradiction:** the supplied rule has a mathematical counterexample or conflicts with another explicit rule.
- **Contract risk:** the necessary general concept exists, but a specific operational condition is missing or ambiguous.
- **Enhancement:** a proposal for a more capable system, not an allegation that an unimplemented feature is broken.

R01–R07, S01–S20, ED-01–ED-24 and E01–E20 are **review-local identifiers**. They are not replacements for similarly named annotations in the original plan. Each item lists the original sections, gates or beads it affects. X01–X08 are synthesis proposals; some intentionally bring several related findings together.

## Review basis and independent checks

The supplied document has **15,206 lines, 313,257 whitespace-delimited words and 2,099,383 bytes**.

- SHA-256: e77a9130a7443aeeb13d5fbc7068c8dd3acd36af49ae24615936ecdfb801b223
- Git blob: 76434f1fffd0bf5097dc402cf24d87568783cbfb
- The attachment matches the plan retrieved from the chemistry repository at commit 6c0e883eb934d7bcbf30220badb2fbff66348d5b.

The review used complementary full-reading passes across the substantive document, cross-section searches for mitigating amendments, mathematical counterexamples and selected primary scientific sources. The repeated index was checked computationally. Apparent omissions were checked against later amendments before being retained as findings.

The dependency table contains **257 unique beads and 667 dependency edges**, with no missing dependency references or cycles. Appendix K contains **1,412 entries across 25 groups**, with no duplicate IDs and no mismatches between group counts and their headings. These checks pass. They establish structural consistency of those extracted tables, not scientific soundness or satisfiability of every conditional implementation branch.

Independent calculations reproduced GF-50's swelling roots and stresses and GF-60's capsule-population values. Other calculations establish counterexamples for nonlinear composition bounds, capped censoring weights, reveal-order monitoring, diagnostic experiment value, noisy-observation scoring, temporal dependence, nonidentifiable relaxation modes, modulus conversion and hazard scaling. A disposable Git fixture reproduced the specified ref-update/worktree inconsistency. The final report includes the important numerical results directly.

Selected ecosystem inspection included the chemistry repository, FrankenSim claim and VOI source/contracts, Asupersync runtime source, DSR quality execution source, and relevant repository documentation including franken_networkx and frankensqlite. At the checked chemistry snapshot, the project is a planning repository rather than an implemented Cargo workspace. No full dependency build, production runtime qualification, cgroup containment test, empirical scientific validation campaign or power-loss storage experiment was performed. Proposed acceptance tests are proposals unless explicitly identified as executed calculations or the disposable Git reproduction.

The plan's observed historical FrankenSim revision fc82b4ab2e could not be resolved through the public connector during this review. Current source at d505dd70f0db36648a1aa12a4acb08b7278a0ccc was inspected as current comparison evidence, not substituted for that historical snapshot. The Asupersync and DSR revisions below are observed drafting/source revisions, not assertions that FrankenChemistry has already selected or qualified them.

## Highest-impact revision map

| Revision area | Review items | Why it matters |
|---|---|---|
| Match proposition types to valid evidence | R01; ED-08 | Graph identity, empirical modulus and conservation require different certificates; measured-only protocols need no dummy kernel |
| Correct constrained thermodynamics | S01, S02, S06, S07 | Pressure contributions, mechanical basis, standard states and ensemble/gauge semantics affect the physical answer |
| Make mathematical enclosures sound | ED-01 | Nonlinear composition expressions can attain extrema inside the feasible polytope |
| Stop rejecting correct constitutive physics | S03, S13, S14, S16 | Passivity, evolving state, spinodal dynamics and MD conventions need exact meanings |
| Distinguish what instruments observe from latent states | S04, S20; ED-09, ED-10, ED-17 | A good fit or calorimetric signal does not automatically identify a physical parameter or mechanism |
| Preserve statistical targets and observation processes | ED-02, ED-03, ED-11, ED-12, ED-20 | Censoring, delayed resolution, selection and temporal dependence change what can be inferred |
| Let experiments inform other candidates | ED-04, ED-24; X02 | A commercially infeasible formulation or calibration reference can be the optimal experiment |
| Permit genuine open discovery | R03 | No known passing material is not a proof that the task is impossible |
| Make scientific withdrawal a successful integrity action | R02; ED-21 | Revoked evidence and a failed investment criterion should not create false scientific claims |
| Qualify both directions of threshold changes | R04; ED-22 | A numerically tighter rule can destroy honest-pass probability or misstate power |
| Preserve identity without freezing interpretations | ED-13, ED-14 | Immutable versioned hashes and stable physical identities need explicit mappings |
| Respect the actual experimental unit and estimand | ED-05, ED-06, ED-07, ED-18, ED-19 | Shared inputs, split plots and finite-noise ambiguity need more precise evidence semantics |
| Make process reductions valid for the observable | S09–S12, S17–S19 | Thermal uniformity does not establish composition uniformity; wet contact and reactive transport can control endpoints |
| Reconcile worker, job and durable-commit lifetimes | E01, E05–E07, E11, E12, E14 | Persistence, cancellation, ACK delivery and recovery must describe one coherent state machine |
| Make resource and integration promises operational | E02–E04, E08–E10, E13, E15 | Compiler jobs do not cap RAM; source hashes do not create a trusted evaluator; updating a ref does not update a checkout |
| Make the planned specification compiler authoritative | R06; E16, E18 | Correct graph counts do not remove conflicting gate definitions or invalid scheduling properties |
| Expand cumulative scientific value | E17, E19, E20; ED-23, ED-24; X01–X08 | Reusable experiments, inverse operators, capacity, assay products and recoverable evidence make the platform grow in usefulness |

## Important architecture to preserve

This review is not a request to replace the current design with a smaller formulation predictor. The following existing commitments should remain central:

1. Recipe/process/achieved-state separation and explicit treatment of history.
2. Method- and estimand-specific property identities.
3. Operation-specific grants, rather than a single scalar “confidence” badge.
4. Independent confirmation, selection-aware guarantees and guarded acquisition modes.
5. Shared uncertainty-source identity, covariance and model discrepancy.
6. Distinction between exact computation, numerical verification, empirical validation and decision utility.
7. Separation of material response, instrument response and subjective perception.
8. Process isolation and capability-scoped extensions.
9. Pure safe Rust boundaries, explicit dependency qualification and the DSR delivery route.
10. The existing A01–A10 ambition lanes, three scorecards, replay capsules, feasibility reasoning and independent discovery challenges.

The revisions below strengthen those commitments where an equation, schema or gate presently undermines them.

## Contents

1. [Cross-cutting revisions](#cross-cutting-revisions)
2. [Scientific and mathematical revisions](#scientific-and-mathematical-revisions)
3. [Evidence, statistics, data and laboratory revisions](#evidence-statistics-data-and-laboratory-revisions)
4. [Engineering and delivery revisions](#engineering-and-delivery-revisions)
5. [Eight extensions and integration order](#eight-extensions-and-integration-order)




## Cross-cutting revisions

These findings concern interactions among the plan's science, evidence system, governance and execution rules. They supplement the domain audits below. Section numbers refer to the supplied version 0.6.

### R01 — Select evidence obligations from the actual proposition and computation

**Priority: P0 before the claim registry is implemented. Confidence: high. Type: internal contradiction plus verified upstream type mismatch.**  
**Locations:** §§48.12, 49.4, 6–7; KILL-VV-06; the 13 seed rows.

The seven X-Exact seed rows assigned to *conserved-quantity* include standard atomic-weight intervals, canonical molecular-graph identity, heat-capacity/enthalpy/entropy consistency, cycle affinity, network sol fraction and a Prony storage-modulus evaluation. Several are valid mathematical or physical propositions, but they are not conservation over a declared discrete operator and boundary. That is the meaning of FrankenSim's *ConservedQuantity*, whose required evidence is *DiscreteBalanceCertificate*. Separately, a static Gibson–Ashby relative-modulus estimate is assigned to *long-horizon-mean-load*, forcing the MD-oriented battery in §48.12 onto a cellular-solid constitutive relation.

The map is declared total, fail-closed and an irreducible floor. An implementer must therefore either refuse useful, correctly evaluated seed rows forever, supply semantically irrelevant evidence, or silently weaken the map. All three are bad outcomes. The existing local *none* form shows that the architecture already permits chemistry-specific treatment; use that extension deliberately instead of misrepresenting propositions.

**Proposed revision.** Make at least four independent dimensions explicit:

1. Proposition kind: algebraic identity, interval-valued source fact, graph equivalence, constitutive evaluation, conservation law, root enclosure, dynamical observable, predictive population statement.
2. Numerical guarantee: exact rational result, outward-rounded enclosure, convergent approximation, stochastic error guarantee, or heuristic computation.
3. Empirical permission: the existing operation-specific grants, with their scope and evidence.
4. Provider applicability: governing equations, solver family, ensemble, boundary conditions and algorithms that were actually used.

Generate obligations from those dimensions. Map to an upstream FrankenSim class only when its semantics genuinely match. Use a chemistry-local proposition/certificate type where they do not; request an upstream extension only if that extension is generally useful. Do not create a universal “miscellaneous Verified” escape hatch.

**Suggested normative text:** “A proposition shall not adopt an evidence class solely because that class is the closest available enum variant. Certificate requirements apply to the proposition and algorithms actually used. Exact evaluation of an empirical law certifies that evaluation, and does not certify the law's physical adequacy.”

**Decisive tests.** The canonical-graph row requires a sound canonicalization/equivalence witness, not an energy ledger; a Prony value requires a checked evaluation and physical grant separately; the cellular-law row never demands an Ewald test; an MD density row still demands its applicable ensemble and integration evidence. Test all 13 seed rows and every permitted transition, including a deliberately mismatched certificate.

**Why this matters.** A proof system with the wrong proposition types can make false statements look well supported while blocking true ones. Correcting this now strengthens the project's main differentiator.

**Source checked:** [FrankenSim claim_class.rs at observed revision d505dd70](https://github.com/Dicklesworthstone/frankensim/blob/d505dd70f0db36648a1aa12a4acb08b7278a0ccc/crates/fs-evidence/src/claim_class.rs). This is a comparison source, not a claim that the plan has already selected that revision.

### R02 — Make the outcome ratchet compatible with scientific withdrawal

**Priority: P0. Confidence: high. Type: contradictory invariants.**  
**Locations:** §37.2 INV-WEDGE-03; §§7.3–7.4; revocation and stale-evidence gates; §49.4.

INV-WEDGE-03 removes a stage's refusal outcomes permanently after that stage has once returned *Evaluated*. The evidence system elsewhere correctly requires withdrawal when evidence is revoked, scope changes, a source is found defective or a live planted test exposes a bug.

Consider a stage that evaluated successfully with an admitted constitutive fit. The fit's source is later withdrawn. Correct behavior is now a typed refusal, with downstream grants invalidated. Under the current ratchet, that scientifically correct withdrawal makes the journey red precisely because refusal has ceased to be allowed. If that red status prevents the corrective change from merging, the rule creates pressure to preserve an invalid result.

**Proposed revision.** Scope the implementation ratchet to an unchanged evaluation context: input identity, scope, evidence lineage, admission state and relevant provider contract. Preserve nonregression for the same valid context. Add a separate transition for evidence invalidation or domain change that expects withdrawal. Report two independent results: integrity status and useful capability coverage.

**Suggested normative text:** “For an unchanged valid evidence context, a previously evaluated fixture must continue to evaluate. A registered invalidation event changes the expected outcome to the corresponding refusal or downgrade. Such an event decreases coverage but passes integrity when the required withdrawal occurs. Continuing to emit the former grant fails integrity.”

Do not allow arbitrary “evidence changed” labels to waive regressions. The invalidation must cite a signed/versioned event or checked scope delta, and fixture expectations must derive from that event.

**Decisive tests.** Start with a passing admitted result; revoke its source; require withdrawal throughout the dependency graph. The invalidated journey should pass its integrity test and report reduced coverage. An implementation returning the old accepted result should fail. An implementation refusing under unchanged valid inputs should also fail.

**Ambition benefit.** This enables an enduring scientific knowledge system whose conclusions can improve and retract over time, instead of a demonstration whose outputs can only accumulate.

### R03 — Do not require a known successful material before permitting discovery

**Priority: P0 for the discovery workflow. Confidence: high. Type: invalid inference and an innovation blocker.**  
**Locations:** §§23.5, 38.5, 38.7; G-GYM-50; BD-103; ADR-055; refusal catalogue.

The task gate requires a positive-control card satisfying the requirement and all counter-requirements jointly. Absence of that card triggers *FCHEM-GYM-TASK-UNSATISFIABLE* and prevents any campaign. A missing witness is not a proof of infeasibility. A genuinely novel design task may have no known successful material precisely because solving it is valuable.

The separate rule that every counter-requirement must be failed by some requirement-passing card also confuses useful adversarial qualification with logical necessity. A valid but redundant constraint may have no such witness in the current card collection.

Positive and negative controls are excellent for testing the task evaluator. They should not quietly become a requirement that the research problem is already solved.

**Proposed revision.** Separate:

- *EvaluatorQualified*: the requirement implementation is tested using synthetic and known control cases.
- *FeasibilityWitnessed*: a real or mathematically certified admissible candidate satisfies the task.
- *InfeasibilityCertified*: a sound bound establishes that no admissible candidate satisfies it under explicit premises.
- *FeasibilityUnknown*: neither certificate exists.

Allow bounded, explicitly exploratory campaigns on the last state. Reserve *TASK-UNSATISFIABLE* for a genuine infeasibility certificate. A benchmark intended to compare ranking policies can require known feasible controls; an open discovery task should not.

**Suggested normative text:** “Failure to find or supply a positive-control material establishes only that feasibility is unwitnessed. It does not establish infeasibility. Discovery campaigns may proceed after the evaluator is qualified, with feasibility status explicit and no acceptance grant until a candidate supplies the required evidence.”

**Decisive tests.** A synthetic requirement checker with no real material witness must admit an exploratory task; an inconsistent certified specification must refuse; an invalid evaluator must fail qualification. An ambitious but unresolved requirement should preserve its original TaskId and objectives instead of being weakened solely to manufacture a control.

**Relation to existing ambition.** This complements the existing feasibility-witness lane and synthesis-aware creation lane. It makes their intended discoveries reachable.

### R04 — Replace “tightening is free” with statistically qualified threshold changes

**Priority: P0 for stochastic gates; P1 for deterministic tolerance management. Confidence: high. Type: incorrect blanket rule.**  
**Locations:** CGR-05; §48.13; §48.2 stochastic operating-characteristic gates.

The document now correctly recognizes that stochastic gates need operating characteristics, yet the global tolerance policy still says that tightening is free. A smaller acceptance region is not automatically a better test: it can turn a sound procedure into one that almost always fails.

A concrete calculation: let the number of misses be K ~ Binomial(500, 0.01), with 0.01 the honest system's registered miss probability. Accepting K ≤ 11 falsely rejects that system with probability 0.0052080443. “Tightening” to K ≤ 5 raises false rejection to 0.3840378682. Nothing about the implementation changed.

The same general issue appears in numerical gates: reducing a tolerance below justified floating-point, discretization or measurement error does not improve scientific correctness. It destroys the gate's ability to admit honest implementations.

**Proposed revision.** Classify thresholds by semantics. Exact identities can retain zero tolerance. Numerical bounds require a justified error budget and an honest-case margin. Statistical acceptance regions require registered null/alternative operating characteristics, dependence assumptions and multiplicity treatment. Any change to a statistical acceptance region must create a new qualification record, regardless of whether its numeric value increases or decreases.

**Suggested normative text:** “Every change to a gate's acceptance region is versioned. A change is admitted only when the gate's declared honest-pass and defect-detection operating characteristics remain satisfied. Numeric direction alone does not determine whether a change is safe.”

Keep the existing anti-cherry-picking requirement and immutable history. Extend them symmetrically rather than making weaker evidence sufficient for one direction.

**Decisive tests.** Include the binomial counterexample; a tighter residual threshold that remains above a rigorous error enclosure; a proposed threshold below that enclosure; and a statistical test whose threshold changes but power analysis is missing. Only justified changes pass.

### R05 — Allow generic scientific names; prohibit product-specific coupling

**Priority: P2. Confidence: high about the textual restriction; architectural recommendation.**  
**Locations:** INV-WEDGE-01; §37.7; INV-SUB-05.

The naming lint treats *foam* as a flagship name and rejects a foam-prefixed module or public type. Foam is also a broad scientific material class, used across thermal insulation, packaging, acoustics, impact absorption and many other products. A reusable foam morphology, cell-gas or cellular mechanics abstraction is not necessarily flagship-specific.

A lexical ban can reward misleading names while leaving actual hidden coupling untouched. Renaming a hard-coded flagship model to a generic euphemism does not make it reusable.

**Proposed revision.** Reserve the lexical ban for actual product and journey identifiers, confidential labels and flagship-only features. Permit standard scientific concepts such as foam, cellular solid, coating, polymer network, capsule population and contact mechanics. Enforce reuse through dependency direction, explicit parameters, absence of hidden task constants and multiple consumer fixtures.

**Suggested normative text:** “Core crates shall not depend on journey identities or embed journey-specific constants. Scientific material and phenomenon names are permitted. A public model must declare its physical scope and expose every task-dependent input explicitly.”

**Decisive tests.** A general *FoamMorphology* used by two unrelated journeys passes; a nominally generic model that branches on a flagship TaskId fails; a flagship identifier embedded in a feature remains prohibited.

**Why this belongs in an ambitious plan.** Good scientific vocabulary helps the system become an intelligible reusable platform.

### R06 — Adopt the planned specification compiler early enough to resolve current semantic drift

**Priority: P1 before implementation branches multiply. Confidence: high. Type: observed internal inconsistency.**  
**Locations:** §§37.5, 50.4, 53.1, 54.7, 56.7; ADR-117; BD-600.

The plan already proposes a typed specification and generated registers. That is the right solution; it should become the immediate source of truth for this revision, rather than another future feature.

Two current examples show why:

- §37.5's authoritative G-WEDGE-03 exit has five rows, without a ≥3× multi-fidelity compute improvement. §50.4's G-WEDGE-03 summary adds that condition.
- G-WEDGE-05 is defined in §37.5 through sealed and scored forecasts and proper handling of assimilation. §50.4 says the exit criterion is undefined, while §54.7 clarifies that the missing item is a numeric predictive-performance criterion and imposes a no-DUR-above-DUR1 default. These are different concepts that should have different fields.

The second case is not proof that forecast machinery has no definition. It is an ambiguity between an engineering exit, an empirical qualification threshold and an operation permission.

**Proposed revision.** Give each gate separate fields for engineering completion, empirical risk/utility test, allowed claim effects, fallback and status. Choose whether the 3× result is an exit condition or a reported research target, then derive every register from that decision. Split G-WEDGE-05's forecast machinery completion from any DUR admission criterion. No prose summary should add an obligation.

**Decisive tests.** The compiler must reject conflicting definitions of the same gate and a summary-only obligation; regenerate the exact two examples above. A phase can correctly complete engineering while reporting no empirical grant. Counts alone do not establish consistency.

**Independent checks already passed.** The extracted bead graph has 257 unique nodes, 667 dependency edges, no missing references and no cycles. Appendix K contains 1,412 entries with no duplicate IDs. These positive results do not establish that every semantic obligation has a feasible producer in every conditional branch; that remains the compiler's job.

### R07 — Treat source availability as an admission condition

**Priority: P1 before the week-one substrate decision. Confidence: high about observations; conditional integration risk.**  
**Locations:** §0.6; §§41–43; week-one source and compile receipts.

The attachment exactly matches the publicly retrieved plan blob at the checked chemistry revision. At review time the chemistry repository is still a planning repository rather than an implemented Cargo workspace. Current source inspection therefore supports statements about upstream contracts and implementation risks, not claims that FrankenChemistry has passed runtime or scientific tests.

The plan's observed FrankenSim revision *fc82b4ab2e* could not be retrieved through the public connector/API during the review. Current FrankenSim source was retrievable at *d505dd70f0db36648a1aa12a4acb08b7278a0ccc*. Those are not interchangeable evidence. The plan already recognizes the need for a portable evidence bundle in §0.6; the revision should now make the admission consequence explicit.

**Proposed revision.** Before an observed contract becomes a load-bearing dependency assumption, store a resolvable full revision, the exact source paths and content digests, applicable license, relevant local patches and a reproducible probe receipt. If the intended historical revision cannot be resolved, either restore the authorized source bundle or re-baseline the assumption against a selected available revision and rerun its obligations.

Treat a README assertion, a source implementation, a passing unit test and a qualified production integration as distinct evidence levels. Preserve the DSR release route and pure safe Rust boundaries; this finding does not imply moving to GitHub Actions or adding native FFI.

**Decisive tests.** Recreate the minimal dependency checkout from a clean environment; verify exact source digests and compile the intended APIs. A missing revision must produce *Unavailable*, not silently fetch branch HEAD. A later revision must not reuse an older integration receipt unless the complete declared input closure matches.

**Why this is accretive.** It turns the ecosystem of related projects into a reproducible substrate whose evidence can be reused with confidence, rather than a collection of moving promises.


## Scientific and mathematical revisions

Twenty substantive findings follow. “Definite” means an equation, invariant, or universal assertion is demonstrably wrong or internally inconsistent as written. “Structural risk” means a scientifically valid reduced model lacks a sufficiently explicit contract at an important boundary. “Enhancement” raises the capability of the project beyond its current formulation. None requires reducing the ambition. Several require broadening the physical model precisely because the intended endpoints are more ambitious than the current reductions.

The most consequential findings are S01–S07, S11, and S13. S01, S03, S04, S06, S07 and S08 have especially crisp mathematical or physical counterexamples; S05 resolves an ambiguous test identity.

#### What is already well handled

The current document already distinguishes tracer/self diffusion from transport diffusion, equilibrium network elasticity from an entanglement plateau, hypothetical states from manufactured states, friction from normal adhesion, single-phase from two-phase Stefan problems, finite-rate PCM recharge from an equilibrium enthalpy curve, and frozen chemical aging from physical aging. It already has a phase-field owner, rare-event modules, experimental observability machinery, joint uncertainty propagation, and substantial composite endpoint validation.

Consequently, this report does not recommend “adding” those existing concepts. Its focus is contradictions between those concepts and their executable equations/gates, or materially stronger implementations.

#### Numerical crosschecks

Independent calculations give the following results:

- GF-50’s free and constrained swelling ratios and compressive nominal stresses reproduce correctly: 6.442265/3.746813, 3.027930/2.194021, and −2.010300/−3.754358 MPa for the two stated strand densities.
- GF-60’s five equal-latent-mass population recharge values reproduce correctly: 0.320044, 0.440269, 0.538419, 0.690608, 0.982632.
- The errors identified below concern the defining derivative contracts and metamorphic tests, rather than those correct numerical examples.

### S01 — Correct the constrained thermodynamics before using automatic differentiation as a certification gate

**Priority:** P0. **Classification:** Definite constitutive inconsistency.

**Locations:** §16.7, lines 3103–3114; INV-RUNG-51 and G-RUNG-50, lines 3130–3131; Appendix E.21, lines 13109–13122; BD-352, line 12320; UA-50, line 13187.

**Problem.** The plan specifies a dry-reference free energy Ψ(F,C,T), the incompressibility constraint J = det F = 1 + vC, and chemical potential μ = ∂Ψ/∂C at fixed F. Appendix E.21 adds a constraint-pressure term to nominal stress but still omits its counterpart in μ. More fundamentally, its displayed W(F,C) has already substituted every occurrence of C with J = det F. Taken literally as a function of independent arguments, its fixed-F derivative with respect to C is zero. Taken as a constrained function, varying C while holding F fixed violates the constraint. Neither interpretation supports the proposed derivative gate.

**Why this matters.** The omitted constraint term is the route by which mechanical constraint changes the solvent chemical potential. This is precisely the effect the new swelling lane was introduced to represent. A scalar root implementation could reproduce GF-50 while its reusable chemical-potential API, diffusion coupling, and derivative checks are wrong.

**Proposed amendment.** Keep F and the reference species concentrations C_i independent until applying the constraint. Write

\[
\mathcal L(F,\{C_i\},p)
=\Psi(F,\{C_i\},T)-p\left(J-1-\sum_i\Omega_i C_i\right).
\]

Then define the first Piola stress and chemical potentials by

\[
P=\Psi_F-pJF^{-T},\qquad
\mu_i=\Psi_{C_i}+p\Omega_i.
\]

For the single-species Hong model, retain the mixing term explicitly as a function of C; do not replace C by J before differentiating an independent-variable API. Alternatively, eliminate C consistently and derive a reduced or bath-grand-potential formulation, but its derivatives are different objects and must have different semantic types.

Suggested replacement for the normative rule:

> Every stress and chemical potential comes from the same constrained thermodynamic formulation, with independent variables, constraint multipliers, reference configuration, and bath Legendre transform declared. Finite differences test the augmented or consistently reduced potential appropriate to that formulation; they do not differentiate a constraint-substituted expression as though its arguments remained independent.

**Acceptance tests.** Preserve GF-50’s correct roots. Add constrained virtual-work tests; finite differences with independent F,C,p; equality of μ with the bath including pΩ; and checks that free swelling and substrate-constrained swelling yield different uptake from the same mixing law. A planted omission of pΩ must fail even if it hardcodes GF-50’s four correct roots. Test both molecular and molar unit conventions.

**Evidence.** Hong, Zhao, Zhou and Suo (2008), equations 17–19 and 21–22, explicitly provide both pressure terms and separate the network and mixing energies. [S-HONG](https://suo.seas.harvard.edu/sites/g/files/omnuum4271/files/suo/files/200.pdf). This is a direct correction to the cited model, not a preference among competing gel theories.

### S02 — Replace generic “rescale moduli by J” with mechanically correct reference-state transformations

**Priority:** P0/P1. **Classification:** Definite overgeneralization in a typed conversion law.

**Locations:** §12.3 conversion table, line 2455; G-RUNG-53, line 2533; E.21, lines 13109–13122.

**Problem.** The reference/current-volume conversion treats moduli, densities, and energies together as quantities “rescaled by J.” Density and energy densities have simple volume conversions. A mechanical tangent depends additionally on stress measure, strain measure, predeformation, prestress, and the constraint used in the incremental experiment. A modulus is not generally a scalar density conversion.

**Counterexample.** Let the permanent network energy be Gaussian neo-Hookean with dry-reference modulus G₀. Swell isotropically to F₀ = J^(1/3)I and apply an infinitesimal current-configuration shear. For that explicitly stated model,

\[
G_{\mathrm{inc,current}}=G_0J^{-1/3}.
\]

At J = 8 this gives 0.5G₀. Dividing the dry modulus by J gives 0.125G₀, four times too small. The deformation of strands supplies the missing factor. This is not a claim that all swollen polymer moduli obey J^(−1/3); it is one admitted model that disproves the generic conversion.

**Proposed amendment.** Split the conversion into separately typed transformations:

- density and concentration: ρ = ρ₀/J and c_i = C_i/J;
- energy density: ψ_current = Ψ_reference/J;
- stress: σ = J⁻¹PFᵀ;
- tangent: push-forward of the appropriate reference tangent with F and the required prestress/geometric terms;
- scalar modulus: derived from a declared incremental protocol, symmetry, prestrain and constraint.

**Acceptance tests.** Add the J = 8 swollen-network shear fixture; a rotated anisotropic state; a constrained film with nonzero in-plane prestress; work conjugacy; and preservation of mechanical power. The current energy/mass-only G-RUNG-53 fixture cannot establish a correct tangent conversion.

**Evidence.** The stress push-forward is equation 19 of [S-HONG](https://suo.seas.harvard.edu/sites/g/files/omnuum4271/files/suo/files/200.pdf). The J^(−1/3) example follows by differentiating that paper’s Gaussian network energy around an isotropic swelling state.

### S03 — Remove the false universal monotonicity requirement from the debonding gate

**Priority:** P0. **Classification:** Definite false physical assertion.

**Locations:** §16.9, lines 3199 and 3207; G-RUNG-62 summary, line 10625.

**Problem.** The gate requires peak stress and separation work to be monotone in separation rate for a passive bulk. Passivity requires appropriate nonnegative dissipation; it does not require monotonicity of either endpoint over a rate sweep.

**Direct counterexample.** Müser and Persson’s viscoelastic adhesive-contact study finds maximum separation work at intermediate pulling speed, while maximum tensile force increases with pulling speed. Such a model can have ordinary passive viscoelastic bulk behavior. Therefore the current gate can reject correct physics and favor a simpler wrong model that has monotone rate dependence.

**Proposed replacement.**

> Verify the energy balance and nonnegative constitutive dissipation over each complete loading–dwell–detachment history. Verify rate asymptotes and any monotonicity only for the particular reduced model and regime in which they have been established. The reference battery contains both a monotonic-rate case and a passive case with a maximum in work of separation.

Also qualify “v → 0 gives w”: it applies to the declared reversible, fully equilibrated, suitable-area normalization limit. Residual stress release, irreversible surface changes, wet contacts, and different contact/debond area definitions require their own balance. It is not a universal statement about all measured probe work.

**Acceptance tests.** Add the nonmonotonic passive reference case; require energy accounting through dwell and unloading; ensure a model imposing monotonic work fails that case. Preserve the excellent existing equal-G′/different-surface discrimination and measured holdout arms.

**Evidence.** [S-DEBOND](https://arxiv.org/abs/2108.02031), original paper/preprint, explicitly reports the intermediate-speed maximum. The distinction between passivity and monotonicity also follows directly from their definitions.

### S04 — Split capsule integrity from retained and recoverable latent heat

**Priority:** P0. **Classification:** Definite nonidentifiability and contradictory endpoint semantics.

**Locations:** §20A.2 line 3756; §20A.4 line 3798; §38.3 line 7450; BD-303 line 12339; §16.8 lines 3139–3154.

**Problem.** The process emits an “as-made intact fraction” and its admission is tied to excised-foam DSC. The flagship defines capsule_state after foaming as Δh_measured/(w_core·Δh_core). This is a protocol-dependent enthalpy ratio, not an intact-shell fraction.

The later S12 population model correctly distinguishes shell state, nucleant state, and an uncrystallized tail, but the earlier DSC-as-integrity admission still survives. This is an internal contradiction, not an omission of population modeling.

**Proof by observational equivalence.**

- All shells can rupture while the surrounding matrix retains the core. If the retained core melts and crystallizes normally, DSC can return the original latent heat.
- All shells can remain intact while some cores fail to crystallize during the protocol. DSC can return reduced or nearly zero recharge enthalpy.

Consequently, equal DSC ratios do not imply equal integrity, and integrity need not vary monotonically with that ratio.

**Proposed amendment.** Create separate states and observation quantities:

1. intact shell fraction, with number-weighted and core-mass-weighted definitions;
2. retained core mass by reservoir;
3. crystallized fraction and phase distribution under the actual thermal history;
4. thermally accessed or recoverable latent heat under the declared DSC/operating protocol.

The DSC ratio should become recoverable_latent_fraction or retained_enthalpy_ratio, with baseline, normalization, heating/cooling history and uncertainty. Integrity requires an orthogonal admitted observation model, potentially microscopy/tomography, shell-selective labeling or extraction/leakage measurements. DSC contributes joint evidence; it does not independently identify integrity.

**Acceptance tests.** Use synthetic intact-but-uncrystallized and ruptured-but-retained cases with the same DSC observation. The integrity inference must remain underidentified without the added measurement. Check that full remelt/recrystallization, leakage/extraction and microscopy data reconcile without forcing their states equal.

**Evidence.** The counterexample is structural and independent of a particular material. Original PCM studies measure heat retention and leakage as distinct endpoints [S-PCM-ASSAY](https://doi.org/10.1016/j.matlet.2023.135166). The plan’s own S12 noncrystallizing-tail state is already a sufficient internal reason why the ratio cannot uniquely identify shell integrity.

### S05 — Disambiguate the hazard/time metamorphic test and specify its nonisothermal domain

**Priority:** P1. **Classification:** Ambiguous metamorphic-test contract and overbroad domain; no implementation error established.

**Locations:** §16.8 lines 3141–3143 and 3165–3171; BD-400 line 12313.

**Problem.** BD-400 says scaling every hazard by c equals scaling time by 1/c without writing the identity to be tested. This can correctly mean waiting-time quantiles or F_c(t/c)=F_1(t), so the sentence is not demonstrably wrong under every interpretation. It would be wrong if implemented as F_c(t)=F_1(t/c). An executable metamorphic contract should remove that ambiguity.

For a constant hazard λ and instantaneous growth,

\[
F_\lambda(t)=1-e^{-\lambda t},\qquad
F_{c\lambda}(t)=F_\lambda(ct),\qquad
t_q(c\lambda)=t_q(\lambda)/c.
\]

For λ = 1/60 s⁻¹, c = 2 and t = 60 s, F_(cλ)(t) is 0.864665. F_λ(t/c) is 0.393469.

**Further domain issue.** Under an externally prescribed varying temperature history T(t), multiplying hazards by c gives S_c[T](t) = S[T](t)^c. It generally does not give S[T](ct), because λ(T(s)) and λ(T(cs)) are different histories. If nucleation is followed by finite-time growth, scaling hazards alone also does not generally rescale the full crystallization curve.

**Proposed replacement.**

> Under an isothermal, instantaneous-growth fixture, hazard multiplication by c gives F_c(t)=F_1(ct), and waiting-time quantiles divide by c. Under arbitrary prescribed histories test the integrated-hazard identity S_c[T](t)=S[T](t)^c. A full-trajectory time-rescaling test rescales every relevant kinetic process and the imposed history consistently.

**Acceptance tests.** Preserve GF-60, whose numbers are correct. Add explicit response and quantile tests, a varying-temperature counterexample, and a finite-growth counterexample. Keep the class-splitting invariance.

**Evidence.** Direct integration of the survival law already specified by the plan. A mathematical correction needs no empirical assumption.

### S06 — Make rate/thermodynamic consistency per-reaction, dimensionally explicit, and independent of tautological positivity

**Priority:** P0. **Classification:** Definite underspecification in normative thermodynamic gates.

**Locations:** §19.1 line 3541; CG0-05, CG0-06(a), CG0-09, lines 9966–9970; BD-144 line 12275.

**What is already covered.** §19.1 explicitly records the upstream concentration normalization and p₀/(RT) reverse-rate standard. The problem is that the executable gate equations do not carry that distinction.

**Problem.** CG0-09 equates K(ΔG°) with k_f/k_r, and CG0-05 takes logarithms of the rate-constant ratio without declaring the rate convention. For concentration-form elementary mass action, unequal reaction orders give different units to k_f and k_r. The correct relationship includes the standard concentrations.

With ν_i = β_i − α_i,

\[
K_a=e^{-\Delta_rG^\circ/(RT)},\quad
K_c=K_a\prod_i(c_i^\circ)^{\nu_i},\quad
k_f/k_r=K_c.
\]

Activity-based rate coefficients can use the simpler ratio only under a declared common rate convention. Normalizing concentrations numerically by 1 mol/m³ does not eliminate the need to transform a 1 M or gas-pressure standard state.

**Concrete fixture.** For A ⇌ 2B, K_a = 1 at c° = 1000 mol/m³ implies K_c = 1000 mol/m³. k_f = 1 s⁻¹ and k_r = 0.001 m³/(mol·s) obey that relation. The unqualified numerical K_a = k_f/k_r test fails by a factor of 1000.

**A second issue.** Checking cycles is necessary but not sufficient for agreement with the independently declared species thermodynamics. A single A ⇌ B reaction has no nontrivial stoichiometric cycle, so any erroneous equilibrium ratio passes a cycle-only test. Further,

\[
(r_f-r_r)\ln(r_f/r_r)\ge0
\]

holds for all positive r_f,r_r. It cannot by itself verify that these rates dissipate the supplied Gibbs/Helmholtz free energy.

**Proposed amendment.** At each supported state verify the local detailed-balance identity

\[
\ln(r_f/r_r)=-\Delta_rG/(RT)
\]

under the declared activities, including phase/electrochemical conventions where relevant. Separately verify the cycle identities and element/charge conservation. Obtain chemical entropy production from the same thermodynamic affinity and show that it matches the rate-ratio expression. Handle zero-support limits explicitly.

**Acceptance tests.** A ⇌ 2B under mol/L and mol/m³ conventions; ideal-gas pressure and concentration standards; a cycle-consistent but thermodynamically shifted mechanism; a single-reaction wrong-K fixture; a missing catalyst causing zero forward and reverse traffic; and nonideal activities. For the last zero-traffic case, avoid the 0/0 normalization in CG0-06(b), and report the traffic/support condition.

**Evidence.** Cantera’s primary API documentation explicitly includes species standard concentrations in its K_c conversion [S-CANTERA](https://www.cantera.org/dev/cxx/d4/dc4/classCantera_1_1Kinetics.html). The cycle-nullspace and positivity observations are exact algebra.

### S07 — Make free-energy decrease tests independent of energy zero and correct for the controlled ensemble

**Priority:** P0/P1. **Classification:** Definite invariance failure and missing ensemble distinction.

**Locations:** CG0-06(c), line 9967; BD-144, line 12275; condensed-phase bridge §19.

**Problem.** The tolerance G_(n+1) ≤ G_n + 10⁻¹²|G| depends on the arbitrary additive reference of G. Add a sufficiently large constant to an otherwise unchanged potential and the gate tolerates an arbitrarily large positive energy error. An additive constant does not change forces, chemical potentials, rates, equilibrium, or physical dissipation.

For reaction systems, adding any linear combination of conserved elemental amounts to the species reference energies gives the same problem on a conservation class. This is an especially natural gauge transformation, not an artificial numerical trick.

Also, “closed isothermal” alone does not establish that Gibbs G is the Lyapunov potential. At fixed T,V the natural potential is Helmholtz A; at fixed T,p it is G. With imposed chemical potentials the appropriate transformed potential and boundary work are needed. For an ideal gas with a mole-changing reaction, G = A + nRT; near equilibrium at fixed volume, A can decrease while G increases because n increases.

**Proposed replacement.**

> Each free-energy monotonicity test declares its ensemble, external constraints, and conjugate work/flux terms. Its error scale is invariant under admissible energy-reference shifts. At fixed T,V use A; at fixed T,p use G; for open or driven states use the declared availability/exergy or full energy/entropy balance.

Use a physically declared absolute-plus-relative tolerance on free-energy differences, the dissipation residual, or a relative free energy within the same conservation class. For ideal detailed-balanced chemistry, the relative-entropy free energy against an equilibrium state supplies a useful nonnegative reference.

**Acceptance tests.** Repeat every relevant fixture after adding a large energy constant and conserved-element reference shift; the verdict must be unchanged. Add a constant-volume A ⇌ 2B example where A decreases but G increases, and a constant-pressure counterpart. A planted energy increase must fail regardless of energy zero.

**Evidence.** Direct thermodynamic Legendre-transform reasoning and exact gauge invariance. [S-CANTERA](https://www.cantera.org/dev/cxx/d4/dc4/classCantera_1_1Kinetics.html) supplies the species thermodynamic conventions; [S-HONG](https://suo.seas.harvard.edu/sites/g/files/omnuum4271/files/suo/files/200.pdf) illustrates the importance of transformed potentials under chemical/mechanical constraints.

### S08 — Distinguish graph cycle rank, phantom elastic density, and physical embedding topology

**Priority:** P1. **Classification:** Definite graph-theory error plus consequential structural risk.

**Locations:** §17.1 network-builder row, line 3226; G-VV-CG3-61, line 10030; phantom-network discussion §15.2.

**Problem.** The “canonical graph hash and cycle rank ξ = ν − μ” gate is written for known small networks. The exact undirected graph cycle-space dimension is b₁ = E − V + C, where C is the number of connected components. The density difference ν_e − μ_e used in phantom elastic models is a distinct quantity.

For the connected tetrahedral graph, E = 6 and V = 4, so b₁ = 3, not 2. On a finite tree, E − V = −1, while b₁ is zero. This matters precisely because the gate promises exact small-network topology rather than a thermodynamic-limit approximation.

**Proposed amendment.** Use explicitly typed integer graph quantities for E,V,C,b₁, separately from strand/junction densities and the elastic model’s ν_e − μ_e term. Preserve exact graph connectivity under graph-first embedding.

Raise the topology ambition further: define whether a “topology-preserving” geometry operation preserves only adjacency or also periodic winding, knot/link and noncrossing structure. A move can retain every bond and graph hash while allowing strands to pass through each other. For periodic networks, the graph needs edge image-shift labels or an equivalent embedding representation to distinguish a local loop from a load-bearing loop winding around the cell.

**Acceptance tests.** Trees, one cycle, disconnected cycles, and a tetrahedral graph; the same adjacency with different periodic windings; and a planted crossing move. Adjacency-only providers can remain useful, but their output must not silently imply preservation of entanglements or a unique embedded network.

**Evidence.** Exact graph theory; the plan’s own distinction between graph-first and spatial-cure models motivates extending identity to the physical embedding. This is not a request to solve all knot invariants before admitting simple network models.

### S09 — Carry moving-domain kinematics into the film transport contract

**Priority:** P1. **Classification:** Structural risk at a mathematically important interface.

**Locations:** §16.4, approximately lines 3007–3040; Appendix E.13, lines 13041–13054; Appendix E.22, lines 13132–13134; M3 coupled-transport bead, line 12374.

**Problem.** The current-volume concentration c is evolved with a fixed-domain-looking ∂c/∂t = −∇·j. The text says using ∂(ρw)/∂t repairs density changes during uptake. That only closes the balance in a compatible fixed frame/domain with the appropriate total flux. It does not, by itself, represent deformation, moving boundaries, or material advection.

The plan already notes that frame changes add a convective term, and defers full coupled deformation. The required correction is to make that fact operational in the equation and ownership contract.

**Proposed amendment.** State which of these forms is implemented:

\[
\partial_t c_i+\nabla\cdot(c_i v+j_i)=r_i
\]

in the current spatial frame, or

\[
\dot C_i+\operatorname{Div}H_i=R_i,\quad
C_i=Jc_i,\quad H_i=JF^{-1}j_i
\]

in the reference frame, with a declared carrier velocity and transformed source. An ALE implementation can use its own mesh-relative flux, explicitly. Clarify when a fixed-thickness, no-advection approximation is permitted and bound its error.

**Acceptance tests.** A manufactured advected concentration field; a moving-boundary swelling slab; a passive species diluted by a prescribed volume change with conserved total amount; and invariance of reservoir transfer under the reference/spatial representation. A solver that simply changes ρ in a fixed mesh without the required kinematics must fail the moving-domain arm.

**Evidence.** Conservation plus Reynolds transport, and the reference/current formulation in [S-HONG](https://suo.seas.harvard.edu/sites/g/files/omnuum4271/files/suo/files/200.pdf). The correction is conditional: a genuinely fixed-domain transport problem with the proper total flux is not erroneous.

### S10 — Replace “every species is conserved” with a stoichiometric reaction-and-transfer ledger

**Priority:** P1. **Classification:** Definite conflict between invariant and admitted transition type.

**Locations:** §12.3 line 2459; MobileSpecies inventory in §16.4; §39.2 lines 7684–7687 and 7727–7745; MigrantTransition::Reaction at line 7739; INV-DUR-50 and BD-354.

**Problem.** The ledger says every tracked species’ mass across reservoirs sums to its initial inventory. The same ledger explicitly supports reactions that consume or create species. Both cannot be true literally. Hydrolysis consumes water and an ester and creates products; oxidation consumes oxygen and creates chemically distinct species. These are not mere relocations of the same species.

**Proposed replacement.**

\[
n_i(t)-n_i(0)
=\sum_r\nu_{ir}\xi_r(t)
+\text{net transfer}_i(t).
\]

Elemental and charge inventories close through the reaction matrix. Each species has an amount balance including production and consumption, not an unconditional conservation law. Distinguish physical transfer, binding/speciation, and chemical reaction; if bound adducts are explicit species, conversion must be stoichiometric. Persistent damage is a structural event, not a substitute reservoir for unexplained matter.

**Related schema check.** CoatingState has a separate mutable water mass fraction at line 7705, while the mobile inventory and multicomponent transport need water as a species. Define the water field as a view or synchronized projection of one authoritative inventory. Otherwise uptake, hydrolysis consumption, and migrant coupling can each update a different water state while all local modules appear consistent.

**Acceptance tests.** Hydrolysis, oxygen uptake/oxidation, a reversible binding reaction, and wipe transfer after reaction. Require element/charge closure; permit the correct species amounts to change; reject both unexplained species loss and the mutant that keeps water unchanged during water-consuming hydrolysis. Check that two independent water stores cannot diverge.

**Evidence.** Exact stoichiometric accounting, consistent with the plan’s existing CG0-01/02 machinery. This is a correction to ledger semantics, not a request to build a second chemistry engine.

### S11 — Separate thermal lumpability from solvent and cure uniformity

**Priority:** P0/P1. **Classification:** Structural model-domain gap with potentially large effect.

**Locations:** §20A.2, lines 3737–3757; §20A.5 spatial-process path; J-B process prediction.

**Problem.** The 60 μm film’s thermal diffusion time and thermal Biot number plausibly support a nearly uniform film temperature. They do not establish uniform solvent concentration, uniform water activity, or uniform cure conversion. The table nevertheless uses a lumped solvent state with surface evaporation and feeds a lumped achieved state.

**Counterexample.** The stated film has thermal diffusion time 0.036 s at α = 10⁻⁷ m²/s. With an illustrative solvent D = 10⁻¹² m²/s, the same L²/D is 3600 s; at 10⁻¹⁴ it is 100 hours. These D values are illustrative, not asserted measurements for the target coating. They show that the logical inference from thermal uniformity to chemical uniformity fails by orders of magnitude.

**Proposed amendment.** Give each reduction independent admission criteria: thermal Bi/Fourier measures, mass-transfer versus internal diffusion, reaction–diffusion Damköhler measures, and the range of concentration-dependent mobility. Allow the valuable intermediate model “0-D temperature plus 1-D species/conversion,” rather than forcing a choice between wholly lumped and full spatial thermo-mechanics.

A solvent-rich substrate side and a dry surface skin should be representable even while T(t) is uniform. Let the achieved-state artifact carry concentration and conversion profiles or a certified reduction relevant to the subsequent contact/aging protocol.

**Acceptance tests.** A uniformly heated drying film with a developing concentration gradient; a diffusion-controlled case and a surface-transfer-controlled case; residual solvent near the substrate; and a spatially varying cure caused by concentration-dependent kinetics. Show when a lumped mass model converges to the spatial one.

**Evidence.** Punati and Tirumkudulu’s original polymer-coating drying model explicitly treats concentration profiles, surface skin, and a moving boundary [S-DRYING](https://pubs.rsc.org/en/content/articlelanding/2022/sm/d1sm01343b). Its significance here is the existence of these mechanisms, not transfer of its numerical parameters to PU.

### S12 — Derive the reduced process energy balance from a declared open-system first law

**Priority:** P1. **Classification:** Structural risk; some terms can legitimately be negligible.

**Locations:** §20A.2 energy/gas/solvent rows, lines 3750–3757; §20A.6 process-ledger gates; GF-41/G-RUNG-41.

**Problem.** The reduced energy equation lists reaction heat, external heat loss, and latent sinks while the same model changes mass, vents CO₂, evaporates solvent, and expands. An integral balance over only the listed terms can close perfectly while an omitted physical energy flux is significant.

**Proposed amendment.** Start from the declared control volume and potential: internal energy or enthalpy; fixed or moving boundary; species entering/leaving; mechanical work; and the reaction-heat reference convention. Then derive the reduced m c_p dT/dt form and document each neglected term with a quantitative bound.

Important candidate terms include enthalpy carried by escaped gas or solvent, composition-dependent sensible energy, mechanical/mixing work, and expansion work. Do not simply append p dV to an enthalpy formulation: it may already be included, and adding it again would double count. Likewise, well-mixed outlet contributions can cancel parts of a variable-mass derivative; the derivation should show this rather than assuming all variable-mass terms survive.

**Acceptance tests.** A nonreacting vented well-mixed vessel, a prescribed expansion, evaporation with known enthalpy transfer, and an adiabatic reaction under both fixed-volume and fixed-pressure conventions. Verify invariance to species enthalpy-reference shifts. A missing gas/solvent energy flux must fail whenever the declared significance threshold is exceeded.

**Evidence.** First-law derivation; PUFoam is a relevant primary example of reaction, bubble-population and foam-expansion coupling [S-PUFOAM](https://iris.polito.it/handle/11583/2671292). “Adiabatic” excludes heat transfer through the boundary; it does not by itself mean closed mass or zero work.

### S13 — Turn the existing spinodal caveat into an executable dependency and stability gate

**Priority:** P0/P1. **Classification:** Existing concept not consistently enforced by implementation/gates.

**Locations:** §12.3 line 2457; §16.4 and G-RUNG-51; Appendix E.22 lines 13125–13131; §18.4 lines 3481–3494; BD-353.

**What is already covered.** E.22 correctly states that uphill transport inside the spinodal needs gradient-energy regularization, and §18.4 names an upstream phase-field owner. The missing step is an unambiguous executable dependency between the M2 negative-thermodynamic-factor test and that regularized dynamics.

**Problem.** Putting D < 0 into the ordinary Fick PDE gives backward diffusion. A Fourier mode grows as exp(|D|q²t), with arbitrarily fast growth at arbitrarily small scales. Positivity and mass closure alone cannot make that initial-value problem well posed. “Do not clip negative D” is necessary but insufficient.

**Proposed amendment.** Distinguish a thermodynamic spinodal diagnostic from an admitted transient prediction. A negative Hessian may be reported without evolving it. Evolution requires an admitted square-gradient free energy, gradient coefficient, mobility, spatial discretization, and boundary conditions, usually through the existing fs-flux/thermochem owner rather than a duplicate solver.

For a simple conserved scalar,

\[
\mu=f'(c)-\kappa\nabla^2c,\qquad
\partial_tc=\nabla\cdot(M\nabla\mu).
\]

Linear growth then has a stabilizing −Mκq⁴ term. The gradient coefficient and interfacial length cannot be invented by setting them to numerical mesh scales.

**Acceptance tests.** Mass and free-energy balance; a finite fastest-growing wavelength; convergence under mesh refinement at fixed physical κ; and correct no-flux/natural boundary conditions. The unregularized negative-D mutant must fail even if a short, coarse run looks plausible.

**Evidence.** Direct Fourier analysis. The physical regularization is already named in E.22 and §18.4, so this is an owner/gate reconciliation rather than new scope.

### S14 — Extend passivity from frozen spectra to the state-evolution path

**Priority:** P1. **Classification:** Structural gap with a strong high-ambition extension.

**Locations:** §20.4 lines 3655–3682, especially 3675–3676; G-RUNG-60 line 10623; CG0-80; CoatingState lines 7702–7718; conditional dual-network law, line 3613.

**Problem.** Nonnegative Prony weights and passive phase laws establish passivity at a fixed state. They do not by themselves establish thermodynamic consistency when water, solvent, cure, phase fraction, structural state or reference configuration changes during a mechanical history.

**Exact example.** For Ψ = ½E(z)ε², changing z at fixed strain changes stored energy by ½E_z ε² dz. A model that only swaps E(z) cards without accounting for this energy can load a spring at E = 1, double E at fixed strain, and unload at E = 2, extracting more mechanical work than was supplied. The energy can legitimately come from chemistry, heat, or an external field—but it must be accounted for.

**Proposed amendment.** Add a state-evolution energy/dissipation contract alongside frozen-frequency passivity. Record the generalized driving forces conjugate to evolving states and their source/sink terms. A one-state-at-a-time evaluation can remain valid, but a history involving state transitions needs this stronger contract.

Make network reference evolution explicit for postcure, bond exchange or new-network formation under deformation. The existing conditional dual-network seam is the right starting point; a scalar changing ν_e does not encode when and in which configuration new constraints were formed.

**Acceptance tests.** The modulated-spring cycle; wetting/drying under load; cure at nonzero strain followed by unloading; and a closed state cycle. Mechanical work, stored energy, chemical/thermal input and dissipation must close. Preserve the existing frozen Prony and Kramers–Kronig checks.

**Evidence.** Direct differentiation of state-dependent free energy. [S-HONG](https://suo.seas.harvard.edu/sites/g/files/omnuum4271/files/suo/files/200.pdf) provides a coupled chemical/mechanical formulation illustrating why pointwise mechanical constitutive validity is not the full history balance.

### S15 — Give rare-event rate claims an explicit physical clock and dynamic reference problem

**Priority:** P1. **Classification:** Structural gate underspecification; existing module should become more precise.

**Locations:** §18.5 lines 3498–3527; G-RUNG-66; activation barrier and hopping-rate slots.

**What is already covered.** The plan distinguishes barrier descriptors from activation free energies, requires prefactor assumptions, and adds committor and umbrella-overlap checks. These are valuable.

**Problem.** The known-answer gate refers to the “rate” of a one-dimensional double well and Müller–Brown surface without specifying the dynamics. A potential/free-energy surface has no unique transition rate. Friction, diffusivity, inertia, thermostat/dynamic convention, basin boundaries and time units matter. Reweighting equilibrium distributions does not automatically restore the physical clock of a biased trajectory.

**Proposed amendment.** Attach a KineticDynamicsSpec to every RateClaim: underlying stochastic/deterministic dynamics, mass/friction or diffusion, thermostat convention, source/sink basins, lag-time/coarse-graining conditions, rate estimator, and acceleration/time-recovery assumptions. Keep equilibrium free-energy claims separately typed.

Use a backward-Kolmogorov/MFPT or otherwise independently solved rate reference for the exact declared model. Permit method-specific known-answer gates: an umbrella/MBAR module need not falsely pretend its equilibrium output directly supplies a rate.

**Acceptance tests.** Two overdamped systems with identical equilibrium free energy but diffusivities differing by 10×: identical barriers, 10× rates. Test low/high friction where supported, alternate basin definitions, and a biased trajectory whose clock is incorrectly reused. Retain existing overlap and reaction-coordinate tests.

**Evidence.** An original infrequent-metadynamics study specifies time step, friction, temperature and mass in its Müller–Brown experiments [S-RARE](https://pubs.aip.org/aip/jcp/article/146/1/014108/280467/Determining-energy-barriers-and-selectivities-of-a). The diffusion/time-scaling example follows directly from the generator of overdamped dynamics.

### S16 — Distinguish invalid molecular-dynamics simulations from declared model conventions and quantified finite-size error

**Priority:** P1. **Classification:** Overbroad defect taxonomy in an otherwise useful adversarial suite; the gate requires flags, not universal refusal.

**Locations:** §28/arena lines 5200–5205; G-VV-CGX-03, line 10078; sampler gates around §17 and CG2-61/CG3-60.

**Problem.** CGX-03 universally flags a thermostat that injects energy, a net-charged Ewald cell, and a box smaller than the chain end-to-end distance. Each can warrant investigation, but none is an unconditional invalidity criterion.

A thermostat normally exchanges heat in both directions; reheating a cold initial state is correct behavior. A charged periodic system can be defined with a neutralizing background and explicit finite-size/reference corrections. Periodic polymer networks and bulk chains are not governed by one universal isolated-macromolecule box-size criterion. Observable-dependent size convergence matters.

Plain truncation similarly defines a different potential unless the target Hamiltonian specifies an untruncated potential; an undeclared mismatch is the defect. The plan already has force-field variant identity, which is a better home for this distinction.

**Proposed amendment.** Separate outcomes: invalid algorithm/conservation violation; undeclared model convention; unsupported correction/domain; and quantified discretization/finite-size sensitivity. Keep hard failure for unit swaps, invalid negative concentrations and thermodynamically inconsistent mechanisms. Make the thermostat mutant violate the intended stationary ensemble or effective-energy/heat ledger, not merely exchange heat.

**Acceptance tests.** A valid canonical thermostat warming a cold state; a biased energy-pumping thermostat with wrong stationary statistics; a neutralized charged-cell reference plus an undeclared-background mutant; and at least two box sizes for the target observable. Require a declared electrostatic boundary convention, rather than teaching the model that every net charge is physically impossible.

**Evidence.** Bussi–Donadio–Parrinello’s canonical thermostat [S-BUSSI](https://arxiv.org/abs/0803.4060); LAMMPS’s official discussion of net charge and uniform-background corrections [S-LAMMPS](https://docs.lammps.org/latest/compute_group_group.html). This does not imply charged-cell artifacts are negligible or that a small polymer box is generally adequate.

### S17 — Couple capsule nucleation to actual local temperature, with an explicit thermal-equilibrium reduction

**Priority:** P1/P2. **Classification:** High-value structural extension to an existing PCM population model.

**Locations:** §16.8 lines 3135–3163; PcmComposite validity at lines 13031–13038; existing architecture/interface-resistance ADR-043; UA-62.

**Problem.** The survival law is conditioned on a temperature history, but the wording calls capsule events independent without specifying that conditioning. Crystallization releases heat; local recalescence and finite shell/core heat transfer can alter the temperature that drives the hazards of neighboring capsules. Independence conditional on a common prescribed T(t) is not unconditional independence in a self-heating specimen.

The plan already declares local thermal equilibrium for PcmComposite and already includes interface resistance elsewhere. The extension should enforce the reduction with timescale evidence and couple the population to those existing capabilities.

**Proposed amendment.** Declare whether T is furnace, pan, matrix, shell or core temperature. Admit one-temperature populations only when internal/core–matrix relaxation times are sufficiently short relative to induction, growth and forcing. Otherwise allow a core/shell/matrix thermal state, or a calibrated transfer model, with latent release feeding back into temperature.

An indicative timescale combines core diffusion R²/α_core with thermal-resistance charging time, approximately ρc_pR/(3h_eff) for a lumped sphere. The precise criterion depends on geometry and shell resistance and should be measured/admitted, not a universal constant.

**Acceptance tests.** Low-loading/isothermal reduction; an adiabatic small-population recalescence case; a high-thermal-resistance capsule; and conservation of sensible plus latent energy with joint temperature/nucleation histories. The scalar reduction must be checked at the actual operating thermal boundary, not only an ideal imposed hold.

**Evidence.** Original PCM recalescence modeling exists [S-RECALESCENCE](https://doi.org/10.1016/j.applthermaleng.2021.116751). The conditional-independence and energy-feedback argument follows from the plan’s own latent-heat and hazard equations.

### S18 — Make diffusion–reaction regime changes a first-class durability mechanism

**Priority:** P1/P2. **Classification:** Ambitious extension needed for robust accelerated-aging transfer.

**Locations:** §39.2 lines 7747–7757; §39.3 lines 7764–7770; exposure boundary includes oxygen; hydrolysis/oxidation asks UA-07/08/50; competing mechanisms and accelerated-life machinery elsewhere.

**What is already covered.** The plan has water transport, oxygen boundary axes, multiple aging mechanisms, markers, thickness data and mechanism-switch sensitivity. It does not ignore transport or competition.

**Gap.** It does not make a change from reaction-limited to diffusion-limited degradation an explicit regime in the model/admission path. Increasing temperature can change reaction rates and penetration depths differently. A specimen can then degrade in a thin surface layer while the measured bulk-average marker appears to follow a simple rate law. Accelerated and service conditions may share the same chemistry but differ in spatial rate control.

**Proposed extension.** Add reaction–diffusion regime maps for oxygen, water and mobile acidic/oxidized products, with thickness and boundary transport. Use Damköhler/Thiele-style ratios as diagnostics, then solve the admitted reactive transport where needed. Acid autocatalysis should use the appropriate free activity/speciation and buffering assumptions, rather than total acid concentration by default.

Add explicit competing crosslinking and scission channels where the family’s marker evidence requires them. Oxidative aging can change stiffness and sol fraction in ways that a universal “oxidation means scission” tag cannot represent; the extension is conditional on evidence, not a new assertion that every PU oxidatively crosslinks.

**Acceptance tests.** Matched thickness series; spatially resolved markers; air versus low-oxygen exposure; higher-temperature runs that cross the transport regime; and long-duration lower-temperature controls. A homogeneous Arrhenius fit must fail when it predicts the wrong depth profile despite fitting the average.

**Evidence.** Linde, Giron and Celina’s original study models diffusion-limited hydrolysis, including residual isocyanate hydrolysis in pMDI-based PU foam, and explicitly compares it with diffusion-limited oxidation [S-DLH](https://www.sandia.gov/research/publications/details/diffusion-limited-hydrolysis-in-polymeric-materials-2022-08-05/). This is especially relevant to the chosen chemistry.

### S19 — Add wet-contact mechanics as a separate contributor to the flagship tack endpoint

**Priority:** P1/P2. **Classification:** High-ambition physical extension.

**Locations:** §16.9 lines 3178–3207; CoatingState surface liquid inventory, lines 7710–7713; §39.2 and PROT-TACK-60.

**Problem.** The new normal-adhesion lane consumes surface liquid state, but its described mechanics center on viscoelastic solid debonding, interfacial adhesion, confinement, cavitation and fibrillation. Oil/sebum/cleaner exposure is central to J-B. A mobile surface liquid can create viscous suction, drainage, capillary bridges, wetting and slip effects that are not generally reducible to changing a scalar dry work of adhesion.

**Proposed extension.** Add a regime-specific wet-contact branch with liquid inventory/thickness, viscosity or rheology, surface tension, contact angle/hysteresis, roughness, probe radius and drainage condition. A first implementation can use thin-film lubrication/Stefan-type separation plus capillary and solid contributions, with domain limits. It can graduate to coupled soft lubrication when warranted.

Distinguish liquid-bridge rupture, dry interfacial separation, solid cavitation and mixed modes in the imaging/readout contract. This would let the system explain why two similarly softened films feel or test differently after oil exposure, a more compelling capability than fitting tack to a single bulk modulus.

**Acceptance tests.** Equal bulk rheology with controlled liquid layer thickness/viscosity; a drained and undrained condition; dry-versus-wet probe-radius scaling; removal by a measured wipe; and rate/dwell sweeps. A provider that maps all liquid effects into w must fail a viscous-dominated reference case.

**Evidence.** Houze and Damman’s original probe-tack-based study demonstrates viscous adhesion as a distinct mechanism [S-WET](https://pubs.rsc.org/en/content/articlelanding/2017/sm/c7sm00134g/unauth). Its biological application is not a direct PU calibration; the underlying mechanical separation is the relevant evidence.

### S20 — Upgrade PCM phase and nucleation inference from “DSC resolves it” to multimodal identifiable state estimation

**Priority:** P2. **Classification:** High-ambition refinement with a concrete semantic correction.

**Locations:** §16.8 lines 3139–3154, especially “intermediate phase states … separate states only where DSC resolves them”; PROT-DSC-60 at line 4258.

**Problem.** DSC measures heat flow. Peaks alone do not uniquely label crystal structures, and two physical phase transitions can overlap in DSC. Conversely, an independently established intermediate phase should not be prohibited merely because a particular DSC protocol does not resolve its peak.

There is a second related inverse problem: a bulk crystallization curve convolves nucleation, growth, population weights and instrument/thermal response. Two size fractions are a useful start, but they do not by themselves establish separate volume and surface nucleation laws if shell properties, nucleant loading, growth times and mass fractions also change with size. This is a conditional identifiability concern, not a claim that two known homogeneous classes can never identify two coefficients.

**Proposed replacement and extension.**

> Phase states are admitted from a declared joint structural/thermal observation model. DSC supplies heat-flow constraints; diffraction, spectroscopy or imaging supplies phase/geometry constraints where needed. An unresolved state remains a latent alternative with its predictive envelope rather than being relabeled as a resolved DSC peak.

Use the already designed observability framework for the specific population model. Add matched-size populations with independently perturbed nucleant/shell treatment; selected single-capsule or small-population induction measurements; growth imaging; and joint fitting of raw thermal/structural observations. This extends the existing quenched/annealed ambiguity treatment to other unresolved population mechanisms.

**Acceptance tests.** Two phase-state paths producing the same DSC trace; the joint structural assay separates them. Nucleation-limited and growth-limited synthetic populations with similar bulk curves should remain underidentified without the added protocol. Verify that claimed J_v/J_s discrimination follows the design’s sensitivity/rank analysis rather than the number of conditions alone.

**Evidence.** Xie et al.’s original n-octadecane microcapsule study combines DSC, temperature-dependent FTIR and XRD to establish a metastable rotator phase [S-PHASE](https://pubmed.ncbi.nlm.nih.gov/18816090/). This is directly aligned with the plan’s example and supplies a concrete multimodal route.

### Suggested amendment sequence

1. Repair S01–S08 in normative equations, schemas and gates before implementation hardens around them. These are concentrated edits with disproportionately large value.
2. Reconcile S09–S15 across owner boundaries and delivery beads so the mathematics appendix, SlotSpec semantics, local kernels and validation criteria describe the same physical model.
3. Promote S17–S20 into explicit research modules or additional arms of the already planned modules. They expand the scientific frontier while reusing the existing evidence, observability, state and worker architecture.
4. Keep both positive controls and adversarial controls. Correct physics with nonmonotone tack, charged-background conventions, heat-injecting canonical thermostats, or unresolved DSC states must not be treated as “mutants” solely because it violates an overbroad verbal rule.

The distinctive opportunity is to make the platform a system that can articulate why two models are observationally equivalent, choose the intervention that separates them, and then carry the resulting physical state consistently across processing, mechanics, transport and aging. Much of that infrastructure already exists in the plan. The revisions above connect it more tightly to the actual scientific ambiguities of the two flagship materials.

### Primary-source evidence register

These primary sources support the specific model forms or mechanisms identified above. The algebraic counterexamples are independent derivations; sources support model forms or demonstrate physical mechanisms, rather than substituting authority for the argument.

- **S-HONG:** Wei Hong, Xuanhe Zhao, Jinxiong Zhou, Zhigang Suo, “A theory of coupled diffusion and large deformation in polymeric gels,” Journal of the Mechanics and Physics of Solids 56 (2008), DOI 10.1016/j.jmps.2007.11.010. Author-hosted full text: [https://suo.seas.harvard.edu/sites/g/files/omnuum4271/files/suo/files/200.pdf](https://suo.seas.harvard.edu/sites/g/files/omnuum4271/files/suo/files/200.pdf) . See equations 17–19 and 21–22; PDF page 5 has both constraint-pressure terms.
- **S-DEBOND:** Martin H. Müser and Bo N. J. Persson, “Crack and pull-off dynamics of adhesive, viscoelastic solids,” original preprint [https://arxiv.org/abs/2108.02031](https://arxiv.org/abs/2108.02031) ; published DOI 10.1209/0295-5075/ac535c. The abstract explicitly states the intermediate-speed maximum of separation work.
- **S-DRYING:** S. V. Punati and M. S. Tirumkudulu, “Modeling the drying of polymer coatings,” Soft Matter 18 (2022), 214–227, DOI 10.1039/D1SM01343B. [https://pubs.rsc.org/en/content/articlehtml/2022/sm/d1sm01343b](https://pubs.rsc.org/en/content/articlehtml/2022/sm/d1sm01343b) ; [https://pubs.rsc.org/en/content/articlelanding/2022/sm/d1sm01343b](https://pubs.rsc.org/en/content/articlelanding/2022/sm/d1sm01343b) . Search retrieval exposes the primary text; direct HTML access intermittently returned 403.
- **S-CANTERA:** Official Cantera Kinetics API documentation, with K_c expressed using standard Gibbs energies and species standard concentrations: [https://www.cantera.org/dev/cxx/d4/dc4/classCantera_1_1Kinetics.html](https://www.cantera.org/dev/cxx/d4/dc4/classCantera_1_1Kinetics.html) . Related official interface documentation: [https://cantera.org/stable/cxx/d1/d72/classCantera_1_1InterfaceKinetics.html](https://cantera.org/stable/cxx/d1/d72/classCantera_1_1InterfaceKinetics.html) .
- **S-PCM-ASSAY:** “Form-stable microencapsulated phase change materials for efficient solar thermal energy storage,” Materials Letters 352 (1 December 2023), article 135166, DOI 10.1016/j.matlet.2023.135166. [https://www.sciencedirect.com/science/article/pii/S0167577X23013514](https://www.sciencedirect.com/science/article/pii/S0167577X23013514) . Title, journal, volume, date and DOI reverified through primary-page search retrieval. The abstract reports DSC latent-heat retention and leakage tests separately. Author-posted preprint: [https://papers.ssrn.com/sol3/papers.cfm?abstract_id=4532453](https://papers.ssrn.com/sol3/papers.cfm?abstract_id=4532453) (Heng Hu, Haili Zhang, Shuliang Hong). The central integrity/enthalpy nonidentifiability in S04 is an independent counterexample and does not require this citation.
- **S-PUFOAM:** Karimi, Droghetti and Marchisio, PUFoam original computational study (2017), [https://www.sciencedirect.com/science/article/pii/S0010465517300978](https://www.sciencedirect.com/science/article/pii/S0010465517300978) ; institutional record [https://iris.polito.it/handle/11583/2671292](https://iris.polito.it/handle/11583/2671292) ; archived program/data [https://data.mendeley.com/datasets/62ggzx623g/1](https://data.mendeley.com/datasets/62ggzx623g/1) .
- **S-RARE:** “Determining energy barriers and selectivities of a multi-pathway system with infrequent metadynamics,” Journal of Chemical Physics 146, 014108 (2017), [https://pubs.aip.org/aip/jcp/article/146/1/014108/280467/Determining-energy-barriers-and-selectivities-of-a](https://pubs.aip.org/aip/jcp/article/146/1/014108/280467/Determining-energy-barriers-and-selectivities-of-a) . Its Müller–Brown dynamic experiment explicitly specifies friction, mass, temperature and step size.
- **S-BUSSI:** Giovanni Bussi, Davide Donadio, Michele Parrinello, “Canonical sampling through velocity rescaling,” J. Chem. Phys. 126, 014101 (2007), DOI 10.1063/1.2408420. [https://arxiv.org/abs/0803.4060](https://arxiv.org/abs/0803.4060) ; institutional full text [https://iris.sissa.it/bitstream/20.500.11767/12943/1/JChemPhys_126_014101.pdf](https://iris.sissa.it/bitstream/20.500.11767/12943/1/JChemPhys_126_014101.pdf) .
- **S-LAMMPS:** Official LAMMPS errors/warnings discussion, [https://docs.lammps.org/Errors_details.html](https://docs.lammps.org/Errors_details.html) ; official background-charge correction discussion, [https://docs.lammps.org/latest/compute_group_group.html](https://docs.lammps.org/latest/compute_group_group.html) ; electrostatic boundary conventions [https://docs.lammps.org/kspace_style.html](https://docs.lammps.org/kspace_style.html) .
- **S-RECALESCENCE:** Maxime Thonon, Gilles Fraisse, Laurent Zalewski and Mickael Pailha, “Analytical modelling of PCM supercooling including recalescence for complete and partial heating/cooling cycles,” Applied Thermal Engineering 190 (25 May 2021), article 116751, DOI 10.1016/j.applthermaleng.2021.116751. [https://www.sciencedirect.com/science/article/pii/S1359431121002064](https://www.sciencedirect.com/science/article/pii/S1359431121002064) . Bibliographic details reverified through primary-page and author-institution retrieval. The PEG6000 study validates complete cycles and partial cooling in its tested domain, but explicitly reports failure for cooling after partial melting; it is evidence for the mechanism and modeling requirement, not a universally validated PCM model.
- **S-DLH:** Erik Linde, Nicholas H. Giron and Mathew C. Celina, “Diffusion-limited hydrolysis in polymeric materials,” Polymer Degradation and Stability 204 (2022), 110095, DOI 10.1016/j.polymdegradstab.2022.110095. [https://www.sciencedirect.com/science/article/pii/S0141391022002737](https://www.sciencedirect.com/science/article/pii/S0141391022002737) ; author institution [https://www.sandia.gov/research/publications/details/diffusion-limited-hydrolysis-in-polymeric-materials-2022-08-05/](https://www.sandia.gov/research/publications/details/diffusion-limited-hydrolysis-in-polymeric-materials-2022-08-05/) ; full manuscript [https://www.osti.gov/pages/servlets/purl/1887389](https://www.osti.gov/pages/servlets/purl/1887389) .
- **S-WET:** Maurine Houze and Pascal Damman, “Predation with the tongue through viscous adhesion, a scaling approach,” Soft Matter 13 (2017), 2120–2124, DOI 10.1039/C7SM00134G. [https://pubs.rsc.org/en/content/articlelanding/2017/sm/c7sm00134g/unauth](https://pubs.rsc.org/en/content/articlelanding/2017/sm/c7sm00134g/unauth) ; institutional full text [https://orbi.umons.ac.be/bitstream/20.500.12907/10578/1/2017_Soft_Matter_Viscous_Adhesionc7sm00134g%20copie.pdf](https://orbi.umons.ac.be/bitstream/20.500.12907/10578/1/2017_Soft_Matter_Viscous_Adhesionc7sm00134g%20copie.pdf) .
- **S-PHASE:** Baoquan Xie, Guoming Liu, Shichun Jiang, Ying Zhao and Dujin Wang, “Crystallization Behaviors of n-Octadecane in Confined Space: Crossover of Rotator Phase from Transient to Metastable Induced by Surface Freezing,” J. Phys. Chem. B 112 (2008), 13310–13315, DOI 10.1021/jp712160k. [https://pubs.acs.org/doi/10.1021/jp712160k](https://pubs.acs.org/doi/10.1021/jp712160k) ; [https://pubmed.ncbi.nlm.nih.gov/18816090/](https://pubmed.ncbi.nlm.nih.gov/18816090/) .


## Evidence, statistics, data and laboratory revisions

### Assessment

The plan already addresses unusually difficult problems: selection-aware guarantees; separate rights and evidence authority; proper score selection by forecast representation; method-specific measurands; measured versus commanded composition; uncertainty source identity and covariance; specimen versus record identity; historical and prospective acquisition modes; clustered and hierarchical inference; censoring; α spending and monitor restarts; joint endpoint qualification; explicit observational operators; mechanism ambiguity; inventory-aware sequential experimental design; and positive scientific utility alongside refusal safety. Those are substantial strengths. This review does not propose adding them again.

The remaining defects mostly occur where these individually good rules meet. Several broad invariants are mathematically false, several schemas cannot express capabilities promised elsewhere, and a few well-intended anti-laundering rules reject legitimate science. Correcting them increases ambition: the system can exploit cross-candidate information, preserve useful archived experiments, qualify real measurement workflows and distinguish learning about a material from learning about an instrument.

#### Classification

- **Definite:** a direct contradiction, invalid mathematical statement, or a counterexample to an explicitly universal rule.
- **Contract risk:** the plan contains the necessary general concept but lacks a particular condition or operational rule needed to make the promised guarantee sound. This is not an assertion that an unimplemented algorithm already has the bug.
- **Enhancement:** an additional capability that extends the current architecture and scientific value.

#### Revision map

| ID | Priority | Type | Proposed revision |
|---|---|---|---|
| ED-01 | P0 | Definite | Restrict exact vertex optimization to proven linear-fractional composition expressions |
| ED-02 | P0 | Definite | Preserve the target estimand when censoring weights are capped |
| ED-03 | P0 | Definite | Make calibration monitoring valid for outcome-dependent reveal times |
| ED-04 | P1 | Definite | Permit diagnostic assays of infeasible or dominated candidates |
| ED-05 | P1 | Definite | Represent factor-specific experimental units in split plots |
| ED-06 | P1 | Contract risk | Bind deviation handling to the estimand, retaining assigned and realized views |
| ED-07 | P1 | Definite | Distinguish target leakage from shared exogenous inputs |
| ED-08 | P1 | Definite | Separate protocol identity from optional simulator binding |
| ED-09 | P1 | Definite | Test identifiable Maxwell response recovery, not unrestricted parameter recovery |
| ED-10 | P1 | Contract risk | Score latent-property forecasts through an explicit observation model |
| ED-11 | P1 | Contract risk | Replace a coarse calibration badge with a scoped assessment and acceptance rule |
| ED-12 | P1 | Contract risk | Require joint temporal laws for threshold-crossing forecasts |
| ED-13 | P1 | Definite | Resolve the versioned equivalence-hash migration contradiction |
| ED-14 | P1 | Contract risk | Make chemical equivalence transport purpose- and property-specific |
| ED-15 | P1 | Definite | Remove the unsupported noncommercial rights default |
| ED-16 | P1 | Definite | Qualify evidence by its properties rather than possession of a new lab |
| ED-17 | P1 | Contract risk | Expose parameter–discrepancy nonidentifiability in coupled inverse inference |
| ED-18 | P1 | Contract risk | Separate discriminating markers from statistically independent evidence |
| ED-19 | P1 | Contract risk | Do not treat finite-precision indistinguishability as an equivalence relation |
| ED-20 | P1 | Contract risk | Make selection episodes and batch-level guarantees explicit |
| ED-21 | P1 | Definite | Separate a failed continuation criterion from scientific disproof |
| ED-22 | P2 | Definite | Scope the claim that an added batch constraint cannot improve power |
| ED-23 | P2 | Enhancement | Preserve assay products and residual specimens as material-flow objects |
| ED-24 | P2 | Enhancement | Let experiment design choose calibration and reference actions jointly with material assays |

### ED-01 — The general composition vertex claim is false

**Location:** §31.8, lines 6043–6069, especially 6059–6060; G-DATA-90 in §31.7.

**What is already right:** joint composition is represented as a feasible set rather than independent marginal intervals; measured inputs remain uncertain; the simple §31.6 foam calculation shares its denominator correctly; common balance-scale error cancels.

**Problem:** the schema permits uncertain weighed masses, uncertain ingredient composition, uncertain reaction extents and uncertain retained fractions. Products such as capsule mass times core fraction or generated mass times retained fraction are generally nonlinear. They do not become affine because all input bounds are rational. The text nevertheless says every fraction is linear-fractional and therefore has extrema at polytope vertices.

**Counterexample:** normalize total mass to one. Let capsule mass be `x`, capsule core fraction be `c`, and the feasible linear constraint be `x+c=1`, with both in `[0,1]`. Core fraction is `xc=x(1−x)`. Both vertices give zero; the true maximum is `1/4` at `x=c=1/2`. A vertex-only implementation would produce a false enclosure. The same algebra arises from uncertain conversion and retention. This counterexample uses the expressly allowed polytope support; it does not dispute the narrower worked calculation whose numerator and denominator really are affine.

**Proposed replacement:**

> Each normalization map carries an expression-class certificate and a strictly positive lower bound for its denominator. Exact vertex or linear-fractional optimization is permitted only when the numerator and denominator are affine on the declared support. Products of uncertain masses, composition, conversion or retention use a validated nonlinear enclosure method. The receipt states the method, residual optimization gap and whether the bound is exact or conservative. A probability law is never inferred from an enclosure.

For compact polytopes, the linear-fractional case can use its proper transformation to linear programming rather than enumerating an exponentially large vertex set. General cases can use interval branch-and-bound, verified relaxations or another enclosure method with a proof obligation. The important contract is soundness, not one mandated solver.

**Acceptance:** add the interior-maximum fixture above; a denominator that approaches zero must not receive a finite fraction certificate; splitting a support must not exclude any valid realization; §31.6 retains its known bounds; random draws supplement but never replace enclosure proofs.

**Why confident:** this is a complete algebraic counterexample to the universal statement. No empirical chemical assumption is required.

### ED-02 — Capped IPCW does not, by itself, estimate the original population score

**Location:** §10.2, lines 1975–1987; OPEN-DATA-04, line 2146.

**What is already right:** early failures resolve the horizon event; withdrawals remain in the population; complete-case scoring is labelled conditional on ascertainment; partial-identification bounds exist when censoring assumptions cannot be justified.

**Problem:** the text says an IPCW estimator “with diagnostics and weight caps” estimates the population score. Even with correctly specified conditional independent censoring, capping the weights changes the expectation.

Let `R` indicate ascertainment, `G(X)=P(R=1|X)` and `s` be a score. With a cap `C`,

`E[R min(1/G(X), C) s] = E[min(1, C G(X)) s]`,

which is generally not `E[s]`. Normalizing the weights changes the target into a tilted population; it does not restore the original one.

**Numerical fixture:** two equally prevalent covariate groups have event outcomes zero and one, respectively. Their ascertainment probabilities are 1 and 0.1; censoring is independent of the outcome conditional on group. For constant probability forecasts of the population event, the correct forecast is 0.5. With cap 2 the weighted target is 1/6. Population Brier scores are 0.25 for 0.5 and 0.361111 for 1/6; normalized capped scores reverse the ranking, 0.25 versus 0.138889. This does not assert that positive covariate weighting always destroys pointwise conditional propriety; it shows that the advertised population target and aggregate comparison change.

**Proposed replacement:**

> Population IPCW scoring requires a registered ascertainment model, its positivity conditions and uncertainty treatment. Uncapped identification, weight truncation and restricted-population scoring are separate modes. A capped estimator reports its altered target or a justified bias bound relative to the original target; without such a bound it cannot establish original-population calibration. Weight-model fitting and score inference use a registered scheme that accounts for nuisance estimation, with cross-fitting where needed.

**Acceptance:** retain the existing independent-censoring recovery fixture, add the two-group counterexample, and require the capped result either to carry the correct changed target or to cover the true population score with a valid bound. A zero-ascertainment subgroup must be reported as unidentified rather than repaired by a cap.

**Primary support:** Cole and Hernán, *Constructing Inverse Probability Weights for Marginal Structural Models* (2008), [https://pmc.ncbi.nlm.nih.gov/articles/PMC2732954/](https://pmc.ncbi.nlm.nih.gov/articles/PMC2732954/) , DOI [https://doi.org/10.1093/aje/kwn164.](https://doi.org/10.1093/aje/kwn164.) Their treatment of truncation explicitly concerns a bias–precision tradeoff. The displayed expectation and numerical fixture are independent derivations.

### ED-03 — Resolution-order monitoring needs an outcome-delay contract

**Location:** §10.3, lines 1994–2024, especially the unconditional resolution-order rule at 2011–2013; interaction with early failure resolution in §10.2.

**What is already right:** the plan distinguishes confidence sequences from e-process wealth, states a conditional miss-rate null, uses the betting variant under drift, and allocates restart and family error budgets. Those repairs do not solve selection induced by reveal time.

**Problem:** calibration in the enrolled forecasting population does not imply calibration in the order outcomes become known. Failures or extreme responses can be observed much earlier than survivors. Registering the inclusion rule before seeing data does not make that rule independent of the outcome.

**Counterexample:** let every forecast distribution be `Uniform(0,1)`, with independent outcomes drawn from that law; the registered 80% interval is `[0.1,0.9]`. Let outside-interval outcomes resolve first and inside-interval outcomes later. The enrolled-population miss probability is exactly 0.2, but early resolutions are all misses. In a cohort of 100, the probability of at least nine misses is 0.9991446. Whenever there are nine, the first nine resolutions trigger the plan's advertised α=0.05 betting-monitor all-miss fixture. Thus an enrolled-population interpretation of the alarm can fail with near certainty. Other fixed thresholds have the same pathology with a sufficiently large cohort.

The monitor is not violating its theorem: its conditional null in the reveal-time filtration is false. The plan is applying the theorem to a different population than the one whose calibration is being summarized.

**Proposed addition:**

> A monitor registers both the forecast population and its observation filtration, including enrollment, outcome delay, censoring and revelation. It may process completed units in resolution order only under a guarantee valid for that filtration. Otherwise it uses frozen maturity cohorts, an enrollment-order process that waits for unresolved predecessors, or a delayed-outcome procedure with its own proof and operating-characteristic tests. Fast failures still update operational risk immediately, but that update is not silently labelled an enrolled-population calibration test.

**Acceptance:** under the perfectly calibrated delayed-revelation world, the chosen population-calibration monitor respects its allocated false-alarm bound. Under actual miss-rate drift it retains useful power. The implementation distinguishes “many early failures are occurring” from “the original forecast law is miscalibrated.”

**Primary support:** Choe and Ramdas, *Combining Evidence Across Filtrations*, [https://arxiv.org/abs/2402.09698.](https://arxiv.org/abs/2402.09698.) This establishes why validity in one filtration is not automatically validity in a larger one. The specific delay counterexample above is our derivation, not a claim that that paper implements the exact required remedy.

### ED-04 — An infeasible material can be the best diagnostic experiment

**Location:** §27.4, lines 5063–5083; G-GYM-08 arm (b).

**Problem:** “a candidate already dominated on a resolved hard constraint has decision value zero” is false when observations share information across candidates. The associated no-further-assay-spend acceptance rule would reject a rational, cost-optimal policy.

**Counterexample:** feasible candidates B and C exchange which is preferable according to a shared binary mechanism θ. Prior probabilities are 1/2 and choosing the wrong one costs 100. Candidate A is certainly infeasible as a final product but its assay reveals θ for cost 1. Before the assay, minimum expected decision loss is 50; after it, the loss is zero. A has net information value 49. Its final-product infeasibility is unchanged. Assaying a failed formulation, a deliberately simplified surrogate, a reference material or a control coupon is common precisely because it isolates a shared mechanism.

**Proposed replacement:**

> Hard infeasibility removes an item from the feasible terminal decision set, not from the experiment set. An assay's value is computed from its effect on the joint belief over all remaining decision-relevant states, parameters and alternatives. An assay of an infeasible item has zero decision value only when it cannot change any feasible decision or its expected loss, conditional on current information. Controls and diagnostic materials retain their explicit experimental roles.

Keep the original zero-information dominated-candidate fixture, but restrict it to independent candidate-specific properties. Add the correlated diagnostic fixture and require the optimal policy to spend the single unit on A while never selecting A as the product.

**Why this raises ambition:** it turns the existing joint uncertainty graph into an actual experimental advantage and supports mechanism probes that would never be useful product formulations. Source inspection confirms current `fs-voi::finite::evsi` already supports general hypotheses, actions and outcomes; this is a FrankenChemistry restriction to remove, not a limitation that requires replacing fs-voi.

**Primary support:** Frazier, Powell and Dayanik, *The Knowledge-Gradient Policy for Correlated Normal Beliefs*, [https://people.orie.cornell.edu/pfrazier/pub/CorrelatedKG.pdf](https://people.orie.cornell.edu/pfrazier/pub/CorrelatedKG.pdf) , DOI [https://doi.org/10.1287/ijoc.1080.0314.](https://doi.org/10.1287/ijoc.1080.0314.) Its key premise is learning about other alternatives by measuring one. The exact binary example here requires no normality assumption.

### ED-05 — Split plots require factor-specific randomization units

**Location:** §25.7, lines 4588–4612; INV-GYM-80 and G-GYM-80; BD-501, line 12290.

**Problem:** `DesignKind` supports split plots and the analysis model mentions error strata, but `ExperimentalUnitHierarchy` has one global `randomization_unit` and one `inference_unit`; the universal lint refuses inference below that randomization unit. A split plot has multiple experimental units, assigned by factor. The stated schema cannot express its own comment “which level each factor is applied at” without an unstated external mapping.

For example, temperature is randomized among chambers, while formulation is randomized among coupons within each chamber. Temperature inference needs chamber replication; within-chamber formulation contrasts can legitimately use the coupon randomization. A global chamber unit either falsely refuses the latter or tempts implementation to choose coupons and invalidate temperature inference.

**Proposed replacement:**

> `ExperimentalUnitHierarchy` contains factor-to-assignment-stratum mappings, the nesting or crossing of units, and estimand-specific contrast/error strata. Pseudoreplication is checked for each tested contrast against the randomization supporting that contrast. Whole-plot, subplot and interaction analyses retain their registered covariance structure and degrees of freedom.

An implementable shape is `FactorAssignment { factor, assignment_unit, randomization_scheme, restrictions }` plus `ContrastAnalysis { estimand, factor_terms, error_strata, target_population }`. The existing `AnalysisModelRef` should resolve these records rather than supply an informal escape from the single-unit lint.

**Acceptance:** in one mixed whole/subplot fixture, temperature cannot gain artificial degrees of freedom by adding scans or coupons, while a genuinely randomized formulation effect within chambers is estimable at its correct stratum. Include the relevant interaction; simply passing two separate one-factor examples would not catch the schema defect.

**Primary support:** NIST/SEMATECH handbook, [https://www.itl.nist.gov/div898/handbook/pri/section5/pri55.htm](https://www.itl.nist.gov/div898/handbook/pri/section5/pri55.htm) . It explicitly describes multiple sizes of experimental unit and corresponding whole-plot and subplot error terms.

### ED-06 — “Analyze as assigned” must be an estimand choice

**Location:** §25.7, lines 4603–4604 and 4622–4632; §35.1, lines 6751–6754; BD-501.

**What is already right:** deviations are immutable, original assignments survive, outcomes are not quietly dropped or relabelled, and planned versus actual execution is checked.

**Problem:** always analysing deviations as assigned is appropriate for an assignment-policy effect, but it is not a universal answer to chemistry model validation. The plan also predicts the response of the actual realized material. Confounding those questions can reject a correct law or admit a wrong execution model.

**Counterexample:** a true material law is `y=x`. Two commanded preparations are `x=1` and `x=2`, but the operator swaps them and actual amounts are independently recorded. Scoring the law against assigned x gives two errors of magnitude one even though its predictions for the realized materials are exact. Scoring a policy that promises correct preparation should still penalize the swap. These are different questions and both are useful.

**Proposed addition:**

> Every comparison declares a deviation strategy as part of its estimand. Assignment-policy analyses retain the original assignment as primary. Realized-material prediction analyses bind inputs to the independently recorded achieved state and preserve assignment and deviation links. Per-protocol or as-realized causal effects require their own identification assumptions; post hoc exclusion or reassignment cannot create those assumptions. All enrolled units remain visible in accounting.

**Acceptance:** the swapped-runs fixture produces (i) an execution failure for the assignment policy and (ii) a correct conditional material-law score if realized inputs were measured and the scoring mode was registered. An unmeasured swap remains unresolved; it cannot be “corrected” by choosing whichever input makes the prediction fit.

**Primary support:** ICH E9(R1), [https://database.ich.org/sites/default/files/E9-R1_Step4_Guideline_2019_1203.pdf](https://database.ich.org/sites/default/files/E9-R1_Step4_Guideline_2019_1203.pdf) , is a clear primary statement of aligning intercurrent-event handling with the estimand. This is a statistical design principle, not an assertion that pharmaceutical trial regulation governs these materials experiments.

### ED-07 — Shared inputs do not imply a circular validation target

**Location:** §34.7, lines 6674–6687; INV-DATA-96 at 6701.

**Problem:** the table permits an indirect target only for a provider that shares neither the measurement equation nor its inputs; the invariant similarly refuses shared measurement equations **or inputs**. That is too broad. Temperature, geometry, mass, boundary conditions and calibration references often must be shared to compare like with like. Shared nuisance inputs create covariance; they do not necessarily leak the target.

The plan's actual circular example is correct: infer ν from E using `E=3νRT` and then validate that same law by reconstructing E. That is a tautology. But the same observed E and a recipe-to-network model both using the independently measured T is not that tautology. Indeed lines 6685–6687 already allow the recipe-to-topology check conditionally, contradicting the blanket shared-input rule if T is shared.

**Proposed replacement:**

> `TargetAudit` records the dependency graph. A target cannot independently validate a relationship that was assumed to derive that target, or a predictor that consumed that same target through fitting or inversion. Shared exogenous conditions and shared nuisance measurements are permitted with their covariance and conditional scope. The audit distinguishes tautology, train/test leakage, common measurement error and ordinary shared experimental conditions.

**Acceptance:** keep the E→ν→E tautology refusal. Add a legitimate prediction and independent measurement conditioned on the same T and geometry; it must be accepted at the proper scope and use the shared uncertainty source once. A second case where the prediction actually consumes the target must refuse. Merely intersecting dependency sets is insufficient for this distinction.

**Why confident:** a common cause of two quantities is not a directed path from one target into the prediction. This is an elementary dependency-graph distinction, and the plan already contains the source-aware covariance machinery needed to implement it.

### ED-08 — Protocol cards cannot require a kernel for measured-only protocols

**Location:** §23.1, line 4193; spectroscopy and surface-state rows, lines 4278–4279; measured-only BD-191, line 12319.

**Problem:** every `ProtocolCard` requires `family: Kernel`, a closed enum of seven. The protocol table promises IR and surface assays with **no kernel**, and later acceptance requires those measured-only cards to pass `protocol.check`. The closed execution-driver vocabulary and the universe of empirical procedures have been conflated.

**Proposed revision:**

> A protocol defines procedure, specimen requirements, observables and extraction semantics independently of execution. It carries zero or more `ExecutionBinding`s. A measured-only card needs no simulation kernel. Virtual execution requires an admitted binding naming the driver and constitutive providers; absence of that binding produces the appropriate virtual-run refusal. Adding a measured instrument or observable does not change the kernel count.

The semantic `ProtocolId` should remain an identity of the procedure. Backend registration can reference it without changing the procedure merely because a simulator becomes available. If a simulated approximation changes the operational procedure, that change receives its own explicit protocol relation.

**Acceptance:** an honest witnessed IR/surface trace ingests through its measured-only card; the same card's virtual run refuses for missing capability. Registering a newly qualified simulator changes the execution catalogue, not the original physical observation's identity. Existing extraction parity applies when the channels and extraction rule are genuinely shared.

**Why this raises ambition:** it makes the protocol layer a general experimental interface able to absorb imaging, spectroscopy, human panels and new sensors without inventing dummy physics kernels or weakening the closed-kernel rule.

### ED-09 — Maxwell spectra need identifiable recovery criteria

**Location:** §36.2, lines 6889–6893; G-DATA-12 at 6949 and again at 10510.

**Problem:** the algorithm fixes a log-spaced τ grid and estimates nonnegative weights, while the gate demands recovery of both `E_i` and `τ_i` from synthetic spectra. The fixed-grid algorithm does not estimate arbitrary generating τ values. More fundamentally, response agreement does not establish unique mode decomposition.

**Exact counterexample:** two modes at the same τ=1 with weights `(1,2)` produce exactly the same storage, loss and relaxation functions as weights `(1.5,1.5)`. Only their sum is identified. Nearby modes, weak modes and modes outside the informative measurement band can be poorly distinguished with finite precision. This does not mean a separated finite-mode model can never be identifiable; it means that conditions must be specified.

**Proposed replacement:**

> The mandatory Prony gate checks recovery of the complex modulus and time response on a registered support, passivity and predictive uncertainty. Individual generating parameters are tested only on fixtures with an explicit identifiable parameterization, sufficient design and conditioning bounds. A fixed-grid fit is judged as a representation of the response, including regularization bias; τ recovery is tested only for a fitter that actually estimates τ. Nonidentifiable modes are reported through equivalent spectra or identifiable combinations.

**Acceptance:** separate well-conditioned on-grid fixtures, off-grid generating modes, duplicate/near-duplicate modes and limited-band fixtures. An accurate response fit must not fail because it distributes mass differently among observationally equivalent modes. Conversely, exact interpolation of a narrow noisy band must not pass an unrestricted parameter-recovery claim. Use parameter-set coverage and held-out response accuracy where point identification is unavailable.

**Primary support:** J. Ross Macdonald, *On relaxation-spectrum estimation for decades of data: accuracy and sampling-localization considerations* (2000), author PDF [https://jrossmacdonald.com/jrm/wp-content/uploads/222relaxspectrum.pdf](https://jrossmacdonald.com/jrm/wp-content/uploads/222relaxspectrum.pdf) , DOI [https://doi.org/10.1088/0266-5611/16/5/324.](https://doi.org/10.1088/0266-5611/16/5/324.) It distinguishes discrete fitting from continuous-spectrum inversion and analyzes finite-band limitations. Renardy (2008), DOI [https://doi.org/10.1016/j.jnnfm.2008.02.004,](https://doi.org/10.1016/j.jnnfm.2008.02.004,) provides further primary discussion of regularized inversion. The duplicate-mode proof above is exact and does not depend on any particular inversion method.

### ED-10 — A latent forecast cannot simply be scored against a noisy observation

**Location:** §8.4 measurement models; §10.1–10.2, particularly lines 1970–1973; §34.7 and §36.8.

**What is already right:** latent-property and next-observation measurands are named separately; reference uncertainty and discrepancy are not double counted; fitted parameters do not become observations.

**Contract gap:** the score table and propriety tests concern forecast representation but do not specify the scoring transformation when the registered target is latent and the actual reference is noisy. A type tag alone cannot make a score proper for the latent law.

**Counterexample:** latent θ is `N(0,1)`; the instrument gives `Y=θ+ε`, `ε~N(0,9)`. Directly applying the log score to Y rewards the forecast `N(0,10)` rather than the correct latent forecast `N(0,1)`. Expected negative log scores are 2.57023 and 5.91894 respectively. An optimizer can appear to improve by absorbing instrument noise into its latent uncertainty.

**Proposed addition:**

> A `ScoringTarget` declares the latent quantity, the observation law and which distribution the score evaluates. Next-observation scoring applies the registered measurement operator to the latent forecast and scores the resulting observable distribution. Direct latent scoring requires an independent sufficiently accurate reference or an error-corrected scoring rule with stated assumptions and uncertainty. A fitted or deconvolved point estimate is not silently treated as error-free truth.

For quantile-only latent forecasts, convolution is generally not determined by a finite quantile grid; use a registered full-distribution model or valid bounds, rather than inventing a CDF. For non-injective measurement operators, distinguish observable predictive skill from identification of the latent law.

**Acceptance:** the Gaussian fixture prefers the honest latent forecast under the chosen valid scoring contract, and next-observation forecasts are evaluated against variance 10. Changing instrument precision cannot masquerade as improvement in latent-model quality. Shared calibration errors remain shared in comparisons.

**Primary support:** Ferro (2017), [https://rmets.onlinelibrary.wiley.com/doi/10.1002/qj.3115](https://rmets.onlinelibrary.wiley.com/doi/10.1002/qj.3115) ; Bessac and Naveau (2021), [https://ascmo.copernicus.org/articles/7/53/2021/](https://ascmo.copernicus.org/articles/7/53/2021/) . Both directly study scoring with imperfect observations. The numerical example above is our calculation.

### ED-11 — `Calibrated{n, coverage}` needs a narrower meaning

**Location:** §10.3, lines 1990–2009; §10.2 diagnostics table.

**Contract risk:** the plan correctly states that monitors do not promote. Nevertheless, the computed calibration status is underspecified: its schema contains only n and coverage, while the default monitor tests only excessive misses of one 80% interval. Neither absence of an alarm nor acceptable coverage at one level establishes full distribution calibration, conditional calibration, useful sharpness or calibration of crossing probabilities.

An arbitrarily wide interval can avoid an undercoverage alarm forever. A distribution can have correct 80% central coverage while having wrong tails, median, asymmetry or pairwise order probabilities. Those other diagnostics appear in §10.2, but their role in assigning this status is not operationally defined.

**Proposed revision:**

> Replace the unqualified family-level badge with a `CalibrationAssessment` naming the target, forecast representation, regime and population, selection policy, resolution/censoring contract, diagnostics, uncertainty intervals, material tolerances and sample adequacy. Statuses distinguish unassessed, compatible with the registered tolerances, contradicted and insufficiently informative. A one-sided interval monitor reports only that monitored property. Full-distribution, event and ranking calibration are separate claims.

This can coexist with ER promotion and remain a computed view rather than another authority system. The assessment should explicitly point to the admission or holdout record that established its positive state.

**Acceptance:** an overdispersed forecast, a forecast with accurate central coverage but wrong tails, and a forecast calibrated marginally but wrong in a declared subgroup receive different, correctly scoped assessments. A family with no alarm and two observations cannot acquire a positive status through default logic.

**Primary support:** Gneiting, Balabdaoui and Raftery (2007), [https://academic.oup.com/jrsssb/article/69/2/243/7109375](https://academic.oup.com/jrsssb/article/69/2/243/7109375) , DOI [https://doi.org/10.1111/j.1467-9868.2007.00587.x,](https://doi.org/10.1111/j.1467-9868.2007.00587.x,) distinguishes calibration and sharpness. The same distinction is explicitly stated in the accessed author PDF of Gneiting and Raftery (2007), [https://sites.stat.washington.edu/raftery/Research/PDF/Gneiting2007jasa.pdf](https://sites.stat.washington.edu/raftery/Research/PDF/Gneiting2007jasa.pdf) . This finding concerns completing the plan's existing diagnostics contract, not replacing proper scoring with coverage tests.

### ED-12 — Checkpoint marginals do not determine crossing-by-time probabilities

**Location:** §9.7 conditional prognosis and checkpoints; §10.2 threshold-crossing scores; related state-history infrastructure in §24 and §39.

**Contract risk:** the plan has ordered physical histories, checkpoint distributions, uncertainty graphs and crossing probabilities. It needs an explicit stochastic-path contract connecting them. Marginal uncertainty at each checkpoint alone does not determine the probability of ever crossing a threshold.

**Counterexample:** failure probability at each of two times is 0.1. The probability of a crossing by the second time is 0.1 with perfectly correlated failures, 0.19 with independent failures and 0.2 with mutually exclusive failures. All three have the same checkpoint marginals. For reversible properties such as water uptake or temporary tack, being unacceptable at time H differs from having crossed the threshold at any earlier time.

**Proposed addition:**

> A crossing-by-time forecast names the event: first crossing, persistent failure for a specified dwell, terminal failure, or another registered path functional. It derives from a joint path law or a separately qualified direct event model. The record states temporal dependence, observation cadence, interpolation or between-checkpoint crossing assumptions and whether failure is absorbing. Horizon events are nested where their definitions require it, and their predicted probabilities are coherent.

Permit set-valued crossing bounds when only marginals are known; this is a useful answer and avoids silently imposing independence. A path model can include shared lot effects, load histories, recovery and competing mechanisms already present in the architecture.

**Acceptance:** the three two-time worlds yield different crossing probabilities; a reversible excursion is distinguished from terminal failure; increasing the horizon cannot reduce first-crossing probability; refining checkpoint resolution must not invent or erase unmodelled crossings. Validate path-functional predictions directly, rather than infer their validity solely from per-checkpoint coverage.

**Why this raises ambition:** credible duty-cycle optimization, recovery schedules and maintenance actions need a law for trajectories, not merely isolated future values. The counterexample is elementary probability and supplies its own justification.

### ED-13 — Versioned equivalence IDs cannot both change and stay identical

**Location:** §30.8, lines 5743 and 5751–5757; G-ID-90 at 5720; §30.2 formulation identity inputs.

**Definite contradiction:** `EquivalenceClassId` hashes normalization identifier, normalization version and normalized form. The table says it changes with normalization version. Subsequent prose and G-ID-90 demand that old and new `MoleculeId`s remain under one `EquivalenceClassId` after an aromaticity-model version bump. They also require unchanged `FormulationId` while formulation records refer to ingredient molecule IDs that are re-derived.

The scientific intent is right: a software interpretation update must not mint a new physical specimen or duplicate an experiment. But immutable content identity and stable real-world identity cannot be made identical by a migration rule.

**Proposed replacement:**

> Record and normalization identities are immutable and version-specific. A normalization upgrade creates new record/class IDs where their hashed content changes and a signed `EquivalenceMapping` between old and new representations. It preserves physical specimen and measurement-event identity. A formulation record that is re-encoded with new ingredient record IDs receives a new record ID; a stable formulation concept or explicit interpretation lineage links the versions. Existing receipts continue to reference their original bytes.

Mappings must support one-to-one, split, merge and unresolved cases. A corrected normalizer can discover that a previously merged class actually contained distinct structures. Requiring every upgrade to preserve one class would make such a bug impossible to repair honestly.

**Acceptance:** test a harmless serialization migration, a corrected normalizer that splits a false equivalence, and one that merges duplicate records. Evidence counts remain constant for the same physical events; historical hashes verify; new semantic claims do not borrow old authority merely through a migration alias. Queries may resolve a stable concept to current interpretations without rewriting the past.

**Why confident:** hashing the version and requiring the same hash after changing it are incompatible absent a collision or deliberately unchanged encoded version. The proposed change preserves the plan's four-identity separation instead of undermining it.

### ED-14 — Equivalence for retrieval is not automatically equivalence for property transport

**Location:** §30.8, lines 5751–5757; §13.3 normalization policy; §30.2 ingredient resolution.

**What is already right:** the initial canonicalizer keeps uncertain stereo, tautomer and protonation explicit and does not silently strip them. This is a future-proofing risk in the general equivalence API, not an accusation that v1 already collapses these distinctions.

**Contract risk:** the generalized normalization list includes salt stripping and tautomer policies, while queries and ingredient resolution resolve through the class. A broad record normalization can be useful for finding related chemistry without preserving every property, stoichiometric balance, counterion, physical phase or material state. “Chemically the same under a normalization” is too broad to authorize all scientific uses.

**Proposed addition:**

> Every equivalence relation declares its purpose and preserved semantics: byte/canonical-graph identity, parent-structure retrieval, tautomer-family retrieval, ingredient substitution or a named property-transfer relation. Retrieval equivalence cannot merge physical evidence or authorize property transport. A property query crossing a relation requires a preservation proof or registered transfer model valid for that property, condition and material state.

For example, a parent-structure search may deliberately group a free acid and its salts; formulation mass balance still includes the actual counterions and hydration. Tautomer-family retrieval can broaden candidate search while the thermodynamic state model carries populations explicitly.

**Acceptance:** a benign atom-order/aromatic representation change preserves an exact graph property; a parent-structure grouping retrieves both a salt and parent yet refuses unconditional transfer of molar mass or phase-sensitive properties. Formula and composition IDs retain the actual species. A query should show both the retrieval relation and the scientific transport rule if one is used.

**Why this raises ambition:** it permits richer chemical search and cross-representation learning without forcing all normalizations into one dangerously universal equality.

### ED-15 — The provisional noncommercial rights grant lacks its own required basis

**Location:** §33.7, lines 6517–6541; OPEN-DATA-90 at 6552.

**Definite policy contradiction:** the record says an absent grant is denied, each release must be evaluated on its own terms and no right is inferred from its hostname. The next bullet grants compute and validate for noncommercial research pending the very ruling that is supposed to establish those grants. Noncommercial purpose alone is not the missing release-specific authorization record.

This finding does **not** decide the legal status of any NIST or ThermoML release, and does not claim that those activities are prohibited. It points out that the plan supplies no basis for its own default. Some releases may support much broader uses, which should be recorded rather than unnecessarily restricted by a generic institutional label.

**Proposed replacement:**

> Before a use is scheduled, its release-specific record cites the terms or independent basis authorizing it. Pending a final ruling, a provisional grant is allowed only when its scope, evidence, expiry and responsible reviewers are explicitly recorded. Otherwise the affected purpose remains unresolved. Noncommercial status neither supplies a missing grant nor overrides a broader grant already established by the release's terms.

Keep metadata discovery and acquisition planning available wherever their own permission basis allows it; this should not become a broad stop on scientific planning. A known unrestricted release should immediately receive its actual permissions.

**Acceptance:** `RightsBasis::Unknown` plus a noncommercial request cannot manufacture an allowed grant. A documented public-domain or permissively licensed release is not accidentally confined to noncommercial research. Different releases from the same organization may receive different records. A provisional grant expires or is superseded deterministically.

**Why confident:** this is an internal authorization-logic contradiction, established by the supplied schema and text. No external legal conclusion is necessary.

### ED-16 — A qualified archive can support evidence without a newly commissioned lab

**Location:** §34.6, lines 6634–6641; §35.4, line 6783; “only route” language at 1466 and 4894; compare §7.2 acquisition modes and §27.3, lines 4995–4999.

**Definite contradiction:** the plan explicitly permits authenticated historical observations and `BlindedArchive` scoring. Yet it states that any `Validated` claim is unreachable without a lab and calls the lab round-trip kit the only route. A qualified, independently held archive with complete raw data and measurement records can meet the stated scientific requirements without a new wet-lab campaign. An archive does not automatically qualify, but possession or commissioning of a new lab is not the logical criterion.

**Proposed replacement:**

> Positive admission requires a qualified experimental evidence source and the appropriate mode-specific independence contract. Prospective commissioning, a custodian-held archive and eligible authenticated historical observations are distinct acquisition modes with distinct permitted uses. No currently identified archive is presumed to satisfy those requirements. The lab round-trip kit implements the prospective path; archive ingestion implements the corresponding historical path.

DUR4 remains restricted by its own frozen design, ascertainment horizon and statistical assumptions. This revision does not permit retrospectively inventing a preregistered experiment. It simply avoids rejecting existing evidence that actually satisfies an allowed mode.

**Acceptance:** an honest custodian-precommitted raw archive passes the appropriate blind-scoring route without a new lab spend; public or predictor-exposed labels fail blind novelty; an old cohort lacking required design or ascertainment remains ineligible for the stronger durability claim. The report calls retrospective confirmation retrospective.

**Why this raises ambition:** it opens lower-cost and faster scientific routes already contemplated by the plan, rather than accidentally making every positive result depend on one operational acquisition channel.

### ED-17 — Coupled inference must distinguish physical parameters from discrepancy compensation

**Location:** A01 at §28A, line 5260; shared discrepancy graph at §6.7; observability in §26.6 and §27.4; A09 at 5268.

**What is already right:** A01 is a real coupled inverse-and-design graph with conservation, units and observation factors. A05 addresses mechanism ambiguity; §26.6 considers identifiable parameter combinations; §6.7 tracks discrepancy as a named uncertainty source.

**Contract gap:** adding a flexible discrepancy function to the same inverse problem can make physical parameters unidentifiable even when the simulator-only Jacobian has full rank. In `y(x)=f(x,θ)+δ(x)`, any θ can be compensated by `δθ(x)=y(x)−f(x,θ)` if the discrepancy class is unrestricted. A narrow posterior can then reflect prior constraints on δ rather than information identifying θ.

**Proposed addition:**

> Identifiability analysis includes the discrepancy family and measurement operator, not just the simulator parameters. Every inverse output distinguishes a physical parameter claim, a predictive effective parameter and an identified combination. It reports sensitivity to scientifically credible discrepancy restrictions and priors. Where parameter and discrepancy trade off, the output is a set or distribution of compatible explanations and recommends an intervention that can break the confounding.

A method may impose orthogonality or other regularization to make a numerical calibration well defined, but that assumption must be visible and cannot itself establish the physical interpretation. Predictive usefulness can still be demonstrated at the endpoint even when θ is not physically identified.

**Acceptance:** plant a simulator with an omitted mechanism that a flexible δ can absorb; the inverse engine must not report confident recovery of the wrong physical θ. Then add an orthogonal measurement or intervention that identifies θ and verify genuine contraction. Compare decision quality under several credible discrepancy models, not solely under a truth generated from the fitted discrepancy prior.

**Primary support:** Kennedy and O'Hagan's original calibration framework explicitly includes parameter uncertainty and model inadequacy: [https://mail.tonyohagan.co.uk/academic/abs/calib.html](https://mail.tonyohagan.co.uk/academic/abs/calib.html) , DOI [https://doi.org/10.1111/1467-9868.00294.](https://doi.org/10.1111/1467-9868.00294.) The nonidentifiability equation here is a direct derivation and should be the principal justification for the revision.

### ED-18 — A discriminating marker is not necessarily independent evidence

**Location:** §9.5, line 1757; §27.4, lines 5055–5060; G-GYM-82(d), lines 5112–5113; BD-506.

**Contract risk:** robust separability against nuisance parameters is a sensible requirement for a useful mechanism marker. It is not a test of statistical independence. Two channels can each separate hypotheses and still be identical measurements, transformations of one raw trace or dominated by a common calibration error.

The current statement is phrased as a necessary condition (“only after”), so it is not formally asserting that separability is sufficient. The danger is that the named acceptance fixture and badge provide no second condition, allowing implementations to treat the separability test as the independence decision.

**Proposed revision:**

> Call a marker “discriminating under the registered nuisance range” when the separability test passes. Evidence independence is a separate assertion supported by the joint measurement model, source graph and experimental design. Combined evidence uses the joint likelihood or a dependence-valid alternative. Conditional incremental information, not the number of marker labels, determines the benefit of an additional channel.

**Acceptance:** duplicate an existing spectral channel under a new property name. Each copy has identical separability, but the combined likelihood ratio, effective evidence and power must remain unchanged. Add a genuinely independent orthogonal assay and show the expected gain. Add correlated channels and verify the intermediate gain under the declared covariance.

**Why this raises ambition:** the mechanism-selection engine can rank entire assay panels by information beyond what has already been observed, instead of merely counting individually impressive markers. This reuses the plan's existing uncertainty and dependence graph.

### ED-19 — Finite-precision indistinguishability is not transitive

**Location:** `ObservabilityReport.unresolved`, line 5047; explanation and examples at 5055–5060; G-GYM-82(a–b), lines 5108–5111.

**Contract risk:** exact equality of predicted observation laws defines an equivalence relation. “Indistinguishable at stated precision” generally does not. If it is implemented as a threshold on distance or power, quotienting hypotheses into equivalence classes requires additional choices.

**Counterexample:** predicted means are 0, 1 and 2 with a distinguishability threshold of 1.5 units. The first is close to the second; the second is close to the third; the first is distinguishable from the third. Transitive closure collapses a distinguishable pair. Requiring every pair in a class to be close gives a different, potentially nonunique partition. Neither operation follows automatically from pairwise testing.

**Proposed replacement:**

> `StructuralEquivalenceClass` is reserved for equality of observation laws under the declared experiment family. Finite-sample distinguishability is represented by a pairwise confusion graph or a set of hypotheses compatible with a registered observation/decision rule. If a coarse partition is useful for display or planning, its clustering criterion and conservative guarantees are explicit; it never silently replaces the underlying pairwise relations.

The engine can compute set contraction and intervention value on this graph, with global error control for actual multi-hypothesis claims. This is more faithful than forcing all finite-precision ambiguity into a mathematical quotient.

**Acceptance:** the three-mean fixture retains the distinguishable endpoints despite the intermediate bridge. An exact structural alias remains merged under all available actions until an intervention actually changes the forward operator. Changing the reporting precision updates the confusion relation without creating false statements of physical equivalence.

**Why confident:** the failure of transitivity is elementary and independent of the chosen chemical mechanism. This is a design-contract issue because the plan has not specified the clustering algorithm.

### ED-20 — Selected-candidate qualification needs the selection episode as a sampling unit

**Location:** §6.4 selection-aware `PredictiveGuarantee`; §10.4 hierarchy; §27.3 shortlist confirmation; G-GYM-08 selection arm, lines 5085–5095.

**What is already right:** marginal validation cannot authorize optimizer-selected candidates, policies are frozen, selected picks are sealed and scored as their own population, and shared dependence is modeled. This is a refinement of that strong design.

**Contract risk:** a policy's top K picks from one candidate frame are not automatically K independent draws from a reusable “policy's picks” population. They share the pool, latent fit errors, candidate-generation choices and sometimes the physical lot. Rank, batch composition and the law that generated candidate frames matter. Later selections from a different pool size or stopping policy may have a different error distribution even if the scoring model is unchanged.

**Proposed addition:**

> A selection-scoped guarantee names `SelectionEpisodeId`, the candidate-frame generation law and size, ranking/batch policy, selected rank or whole-batch event, downstream information revealed during selection and the independent replication level. Qualification distinguishes a random selected item, the top-ranked item, every item in a batch and success of the batch decision. Episode-level dependence enters `DependenceDesign` explicitly.

**Acceptance:** generate repeated independent candidate frames and score the same frozen selector. A guarantee from 20 top picks in one highly correlated episode cannot claim the binomial information of 20 independent episodes. Increasing the pool from 20 to 10,000 does not silently reuse the old top-pick guarantee. A properly registered hierarchical or finite-population analysis remains allowed.

**Why this matters:** it prevents a subtle return of optimizer's curse through the sample-unit definition after the plan has correctly fixed the broader selection problem. It also enables honest batch-design guarantees, which are more useful to a lab than a generic marginal success fraction.

### ED-21 — A measured criterion miss is not scientific disproof

**Location:** KILL-RUNG-01, line 10727; §54.0 rule 7, lines 11204–11206; BD-610, line 12168; comparison design at §15.4 and §25.7.

**Definite semantic error:** the generic status maps every measured miss to `Disproven`. For a superiority criterion, a well-powered test can miss even when the beneficial effect exists. If power is 0.8 at the specified alternative, the continuation criterion fails with probability 0.2 under that alternative. That cannot be translated into proof that the effect is absent.

The existing distinction between scientific validity and investment utility is good. The status vocabulary should respect it rather than reintroducing a scientific overclaim in the dependency ledger.

**Proposed replacement:**

> Separate test disposition, scientific conclusion and portfolio action. `CriterionNotMet` records a measured failure to meet the registered continuation criterion; `EvidenceOfNoMaterialBenefit` requires a registered equivalence test, upper-effect/futility bound or other explicit rule supporting that conclusion; `CounterexampleFound` records a witnessed violation of a universal or deterministic assertion. Any of these may justify stopping investment under the registered decision policy without being relabelled as another.

Use `Disproven` only where the scoped hypothesis and evidence actually justify it; even then its conditions should be explicit. A power calculation before the experiment is not a substitute for an observed upper bound on the effect.

**Acceptance:** a true material benefit that happens to miss a powered superiority test yields `CriterionNotMet` and the prescribed stop decision, not a claim of absence. A confidence interval wholly below the minimum useful effect can yield the corresponding bounded no-material-benefit conclusion. A deterministic mass-closure counterexample can be classified separately.

**Why this raises ambition:** the knowledge base retains scientifically useful uncertainty and re-entry options while the portfolio still stops spending when its continuation rule fails.

### ED-22 — The batch-constraint power monotonicity test needs qualifications

**Location:** BD-501, line 12290: “a batch constraint never raises reported power”; compare §25.7, lines 4607–4619.

**Definite overgeneralization:** adding a constraint to a fixed optimization problem cannot improve the optimum if the objective, data-generating law, budget and nesting of feasible sets are unchanged. But the plan's property test is stated for arbitrary random experimental designs and their reported power. Blocking or changing batching can reduce nuisance variation, change estimability, or replace a poor allocation with a better one. Reported power can then legitimately rise.

For a simple paired block model `Y_Aj=μ_A+b_j+ε_Aj`, `Y_Bj=μ_B+b_j+ε_Bj`, the shared block effect cancels in the contrast. Compared with an unpaired design using different noisy blocks, pairing within a capacity-constrained batch can improve precision. Calling both cases “adding a batch constraint” does not make them the same nested optimization problem.

**Proposed replacement:**

> Under a fixed response/covariance model and budget, restricting a nested feasible-design set cannot increase its globally optimized design value. For individual allocations or changes that introduce blocking, pairing or a different execution covariance, power is recomputed and may rise or fall. Tests verify correct contrast strata and sampling laws, not an unconditional monotonicity assertion.

**Acceptance:** keep the chamber pseudoreplication fixture where the corrected analysis lowers overstated power. Add a paired-block example where legitimate power rises. Separately test monotonicity of the optimized value under a genuinely nested set restriction with the model and objective fixed.

**Primary support:** the NIST split-plot and nested-variation source cited for ED-05 explains why execution design changes the error structure. The paired-block cancellation is a direct derivation.

### ED-23 — Preserve useful assay products instead of ending all lineage

**Location:** §24.3, line 4393, where `Destructive` includes compression set, extraction and TGA; `StateEffect` at 4198; inventory/campaign state in §26.5; existing wipe-extract reservoir in PROT-SURF-60 at 4280.

**Enhancement with an overbroad current rule:** the plan correctly prohibits reusing a consumed or altered specimen as fresh and already models migrant reservoirs and wipe extracts. But “destructive ends lineage” cannot express scientifically useful descendants such as an extraction residue plus extract, a sectioned specimen, a transferred surface film or a compression-tested specimen that remains available for a later measurement at its changed state.

**Proposed extension:**

> An assay has a material-flow effect: consumed inputs, surviving transformed specimens, subsamples, extracts/residues and unretained losses. Produced objects receive new specimen identities or state checkpoints, linked to the input event and mass/species accounting where applicable. A destructive readout can terminate the input's eligibility for some protocols while creating valid outputs for others. No descendant is treated as an independent replicate of its parent.

This extends the existing inventory and transition ledger; it should not introduce a separate specimen database. Physical survival and scientific reusability are separate fields: a specimen can still exist while being invalid for the original fresh-state endpoint.

**Acceptance:** an extraction consumes the original state, produces a residue and liquid extract, and permits an eligible follow-up assay on each. Mass closes within the registered loss model. The scheduler rejects use of the residue as a fresh sample and retains parent-level dependence. A fully vaporized or discarded sample produces no reusable physical output.

**Scientific payoff:** the agent can plan information-dense assay sequences and reuse material intelligently without inventing independent samples. This is particularly useful when specimens, rare formulations or long aging histories are expensive.

### ED-24 — Jointly optimize material experiments and instrument calibration

**Location:** realistic instrument cards in §23.1, lines 4221–4227; measurement uncertainty in §8.4 and §34.7; sequential designs in §26.5–§27.4; A01 and A05.

**Enhancement:** instrument models, calibration receipts and error budgets already exist. The next ambitious step is to let the campaign planner choose instrument-reference, blank, recovery and calibration actions as first-class competitors to material assays. Otherwise every disagreement tends to recommend another material measurement even when the largest decision uncertainty lies in the observation chain.

**Proposed addition:**

> The action set includes reference standards, blanks, drift checks, sensor recalibration, geometry checks and repeated measurements designed to separate observation error from material dynamics. Their outcomes update shared instrument and calibration states in the same joint graph. Their costs, setup effects and temporary loss of instrument availability enter `CampaignState`. A calibration action can have value across many candidates and tasks, with the same permission and provenance rules as any other acquisition.

This should measure decision value, not reward endless calibration. A campaign with adequate metrology should spend on materials. A campaign with a shared unbounded bias may rationally choose one reference run that improves every candidate comparison.

**Acceptance:** create two initially observationally similar worlds: one with instrument lag and one with altered PCM kinetics. Material scans at one rate cannot distinguish them. A reference standard or designed scan-rate intervention can. The planner selects that action when its expected reduction in decision loss exceeds its cost, and a no-drift control confirms that it does not always calibrate. Compare at equal assay and setup budgets with the existing gap ladder and material-only VOI.

**Scientific payoff:** this closes the loop between metrology and discovery. It is a concrete way for the system to be more capable than a formulation optimizer that treats instrument outputs as fixed ground truth.

### Suggested implementation grouping

The revisions are connected and should be integrated as a few coherent changes rather than twenty-four unrelated modules.

1. **Sound statistical evaluation:** ED-02, ED-03, ED-10, ED-11, ED-12 and ED-20 complete the target-population, observation and selection contracts. Keep the existing typed error-control budget; extend the registered estimand and observation process rather than building another ledger.
2. **Experimental design and scientific decisions:** ED-04, ED-05, ED-06, ED-18, ED-19, ED-21, ED-22 and ED-24 strengthen the existing gym. Their key positive fixtures prevent overly restrictive rules from becoming barriers to good experiments.
3. **Identity and acquisition:** ED-08, ED-13, ED-14, ED-15, ED-16 and ED-23 clarify what is a procedure, representation, physical object, permission and evidence source. They unlock more acquisition routes while retaining immutable provenance.
4. **Inverse and numerical soundness:** ED-01, ED-07, ED-09 and ED-17 distinguish provable arithmetic, empirical measurement, identifiable physics and useful predictive fits.

The decisive integration requirement is consistency across prose, schema, gate table, bead, glossary and emitted status. Most of the definite errors above have at least two contradictory manifestations. Fixing only the explanatory paragraph would leave the implementation gate enforcing the old error.

### Source register and access notes

The following are primary papers, author-hosted papers or official technical documentation. Each supports the limited claim identified above; the report's counterexamples are independent derivations.

| Source | URL | Use |
|---|---|---|
| Cole & Hernán (2008), inverse probability weighting | [https://pmc.ncbi.nlm.nih.gov/articles/PMC2732954/](https://pmc.ncbi.nlm.nih.gov/articles/PMC2732954/) | Truncation bias, positivity and model assumptions; full page accessed |
| NIST/SEMATECH, nested variation and split plots | [https://www.itl.nist.gov/div898/handbook/pri/section5/pri55.htm](https://www.itl.nist.gov/div898/handbook/pri/section5/pri55.htm) | Factor-specific experimental units and error strata; full page accessed |
| Frazier, Powell & Dayanik (2009), correlated knowledge gradient | [https://people.orie.cornell.edu/pfrazier/pub/CorrelatedKG.pdf](https://people.orie.cornell.edu/pfrazier/pub/CorrelatedKG.pdf) | Cross-alternative information value; author PDF accessed |
| Choe & Ramdas, combining evidence across filtrations | [https://arxiv.org/abs/2402.09698](https://arxiv.org/abs/2402.09698) | Filtration-specific validity of e-processes; primary abstract accessed |
| Ferro (2017), forecast evaluation with observation error | [https://rmets.onlinelibrary.wiley.com/doi/10.1002/qj.3115](https://rmets.onlinelibrary.wiley.com/doi/10.1002/qj.3115) | Ordinary proper scores target noisy observations; primary abstract accessed |
| Bessac & Naveau (2021), imperfect verification observations | [https://ascmo.copernicus.org/articles/7/53/2021/](https://ascmo.copernicus.org/articles/7/53/2021/) | Latent observation-error scoring framework; primary article accessed |
| ICH E9(R1) (2019) | [https://database.ich.org/sites/default/files/E9-R1_Step4_Guideline_2019_1203.pdf](https://database.ich.org/sites/default/files/E9-R1_Step4_Guideline_2019_1203.pdf) | Estimand-dependent handling of deviations/intercurrent events; official PDF accessed |
| Gneiting, Balabdaoui & Raftery (2007), calibration and sharpness | [https://doi.org/10.1111/j.1467-9868.2007.00587.x](https://doi.org/10.1111/j.1467-9868.2007.00587.x) | Distinguishing calibration from predictive concentration; primary search record, publisher full fetch unavailable |
| Gneiting & Raftery (2007), proper scoring rules | [https://sites.stat.washington.edu/raftery/Research/PDF/Gneiting2007jasa.pdf](https://sites.stat.washington.edu/raftery/Research/PDF/Gneiting2007jasa.pdf) | General scoring background and calibration/sharpness; author-hosted PDF accessed |
| Macdonald (2000), relaxation-spectrum estimation | [https://jrossmacdonald.com/jrm/wp-content/uploads/222relaxspectrum.pdf](https://jrossmacdonald.com/jrm/wp-content/uploads/222relaxspectrum.pdf) | Finite-band inversion and discrete versus continuous recovery; author PDF accessed |
| Renardy (2008), Laplace transform inversion | [https://doi.org/10.1016/j.jnnfm.2008.02.004](https://doi.org/10.1016/j.jnnfm.2008.02.004) | Regularized relaxation-spectrum recovery; primary search abstract accessed, full publisher fetch denied |
| Kennedy & O'Hagan (2001), Bayesian calibration | [https://mail.tonyohagan.co.uk/academic/abs/calib.html](https://mail.tonyohagan.co.uk/academic/abs/calib.html) | Calibration with parameter uncertainty and discrepancy; author abstract accessed |

No external source was used to assert that a particular data release is legally prohibited or that a specific unimplemented FrankenChemistry behavior already exists. Source observations are distinguished from qualified integration results. Mechanical counterexamples were executed locally; empirical false-positive rates from the plan were not all independently rerun.


## Engineering and delivery revisions

### E01 — Give persistent workers a resource owner that outlives an attempt

**P0; definite contract conflict.** References: §43.3, lines 8811–8837; §43.6, lines 8950–8955; §46.2, lines 9393–9406; §46.6, line 9498 and lines 9518–9520; §46.8, lines 9567–9573; BD-606, line 12087.

The worker remains warm across batches and is keyed by `(stack_lock, corpus_seal)`. The boundary is nevertheless specified as **one cgroup per `ExecutionAttempt`**, with termination and `populated 0` before the terminal receipt. These lifetimes cannot both describe the same worker. Killing and emptying its attempt cgroup ends reuse; moving the process between attempt cgroups leaves previously charged memory behind and does not give the new attempt a fresh, truthful memory boundary. The plan already recognizes the latter Linux behavior, which makes the inconsistency particularly concrete.

**Revision.** Introduce an `ExecutionGroupId` or `WorkerSessionId` as the lifetime owner of the OS boundary. For the straightforward implementation, a lineage owns one execution group; its worker may serve multiple attempts/batches within that lineage's cumulative envelope, and group teardown occurs at lineage closure. Attempt receipts record deltas, lease periods, input/cache occupancy, and their group identity. Reconciliation fences and terminates the group before retrying its unfinished attempts. If cross-lineage reuse is desired, specify it as a distinct worker service with an explicitly authorized service envelope and per-job leases; do not silently charge all resident state and startup to the first lineage.

**Acceptance.** Run A, retain a large warmed cache, then run B. Demonstrate which still-existing boundary owns every cached page, that concurrent charged memory obeys the enclosing contract, that A's terminalization does not accidentally kill B, and that crash recovery neither double-charges nor silently abandons the service's resources. Kill during a batch and prove every affected lease is finalized or marked unknown.

**Evidence.** Linux explicitly recommends assigning workloads to a suitable cgroup at startup rather than repeatedly migrating them, because stateful resource charges do not follow migration. [Linux cgroup v2 documentation](https://docs.kernel.org/admin-guide/cgroup-v2.html), “Organize Once and Control.” The contradiction itself is between the cited plan provisions.

### E02 — The bootstrap exception does not enforce the stated build/test rule

**P0; definite contract conflict.** References: §46.1, lines 9368–9390; §46.3, lines 9412–9425; §46.6 and OPEN-SUB-100/170; BD-008, line 11955.

The plan correctly argues that an estimate or cooperative limit cannot establish a hard cap, then says builds and tests “keep the rule” before any host is qualified by using Cargo jobs, test-thread caps, and a timeout. Those settings do not bound aggregate compiler/linker memory, arbitrary build scripts, or all descendant thread pools. Eight compiler jobs are not a proof of ≤16 GiB; Cargo's job count is not a complete eight-core execution boundary either. Marking the receipt “cooperative” makes the limitation visible but does not satisfy the policy as stated. This affects the earliest dependency probes and builds, not just later science kernels.

**Revision.** Qualify a minimal build runner boundary before the first substantial dependency build, independently of the full science launcher. Reuse that qualification in BD-606 later. Until then, permit only workloads with an explicit construction bound or an owner-authorized, separately labelled bootstrap exception. Keep inexpensive metadata/read-only inspection and bounded harnesses moving. The proposed change is to **move a small infrastructure-enabling qualification earlier**, not to reduce scientific scope or abandon dependency admission.

**Acceptance.** A build-script fixture that attempts excess allocation, process fan-out, or CPU fan-out is contained and charged on the build path itself. The same build request on an unqualified host refuses before executing the script. A bounded honest build succeeds. A compile completed under a cooperative exception cannot masquerade as hard-envelope qualification.

**Evidence.** [Cargo build-script documentation](https://doc.rust-lang.org/cargo/reference/build-scripts.html) establishes that Cargo compiles and executes package build programs. The mismatch between this execution model and jobs-only memory enforcement is direct reasoning; no assumption that a particular dependency currently misbehaves is necessary.

### E03 — Qualify an explicit runtime profile instead of inheriting Asupersync defaults

**P1; source-confirmed integration risk.** References: §42.2, lines 8474–8487; §42.7, lines 8595–8603; §46.3, line 9417; §46.7, lines 9538–9554; BD-029/030/602.

Restricting `RuntimeBuilder` construction to `fchem-runtime` is good encapsulation, but the plan never states the actual profile that factory must enforce. At the observed Asupersync revision, `RuntimeBuilder::blocking_threads` documents a native default of `(0, 512)`, while blocking admission is unbounded by default. Disabling the pool with `(0, 0)` is not an automatic solution: blocking work then runs inline on the calling worker. Cancelled queued work can also retain captures until a blocking worker retires it. Thus “use `cx.spawn_blocking`” plus arena limits on scientific kernels is not by itself a bounded runtime.

**Revision.** Add a versioned `RuntimeProfile` to the attested execution contract. It must explicitly bind scheduler workers, blocking workers, total runnable grants, pending-job count and bytes, caller-side waiting-submission bounds, task/timer/trace storage, per-request input caps, and shutdown policy. Reserve a progress lane for control/terminalization rather than letting general blocking work occupy every resource needed to record cancellation. Validate the concrete builder configuration at runtime entry and prohibit direct consumers from using ambient defaults.

**Acceptance.** Thousands of simultaneous blocking submissions are admitted, backpressured, or refused within the declared memory and runnable-work bounds; no hidden 512-thread pool appears. Saturating ordinary work must not prevent cancellation processing and terminal intent handoff. Check the effective configuration in a production runtime, not only a lab model.

**Evidence.** [Asupersync builder at the observed revision](https://github.com/Dicklesworthstone/asupersync/blob/9c64d5d890577de8d5ae414adf8250c14bc196bd/src/runtime/builder.rs), lines 3192–3234. This is a risk in the unspecified future factory, not an assertion that FrankenChemistry already instantiates this default.

### E04 — Separate CPU bandwidth, instantaneous parallelism, and kernel task limits

**P1; definite measurement/enforcement mismatch.** References: §46.6, line 9498; §46.7, lines 9539–9544; G-SUB-100/101.

The plan defines cores as the largest simultaneously runnable CPU share, but permits qualification with `cpu.max = 800000 100000` and an eight-CPU cpuset only “where the host allows one.” Quota is a time-window bandwidth cap. On a larger host it can allow more than eight cores to run simultaneously for part of the period, then throttle the group. Also, the “Processes” currency maps to `pids.max`, although that controller counts kernel tasks, including threads. A worker with few processes and many control/I/O threads can therefore hit the purported process cap unexpectedly.

**Revision.** Make the required quantity explicit: either require a verified cpuset/affinity boundary of at most eight eligible CPUs for the existing instantaneous interpretation, or change the authorized contract to eight CPUs of averaged bandwidth and report the averaging period. Do not present those as interchangeable. Add a `kernel_tasks` limit distinct from process count and execution-thread grants; budget control threads and blocking-pool threads against it.

**Acceptance.** On a host with more than eight CPUs, a broad fan-out fixture cannot exceed the declared instantaneous CPU set when that is the claimed contract. A one-process/many-thread fixture exercises the task limit without being misreported as a fork bomb. Receipts report bandwidth, affinity, thread counts, and task limits separately.

**Evidence.** [Linux cgroup v2](https://docs.kernel.org/admin-guide/cgroup-v2.html), `cpu.max` and PID-controller definitions. The documentation defines quota per period and explicitly distinguishes the controller's TIDs from a userspace process count.

### E05 — Recover durable commits, not an unknowable delivered-ACK prefix

**P0; definite state-machine error.** References: §42.8, lines 8621–8632 and 8659–8665; G-GYM-100, lines 8672–8675. G-SUB-104's table at line 10495 already contains the more correct “unACKed absent or complete” rule.

After step 4 synchronizes the head log but before the caller receives its ACK, a crash can leave a fully committed result that the caller believes was unacknowledged. The disk cannot reveal whether an ACK was delivered. Calling the log the “authoritative acknowledged prefix,” and unconditionally redispatching every unacknowledged result, conflates durable commitment with message delivery. This can execute the same item again despite a valid terminal result, and unnecessarily consume scarce compute or lab budget.

**Concrete replacement.** “Recovery reads the head log as the authoritative **durably committed prefix**. A retry first resolves its idempotency key against committed state. A committed terminal outcome is returned with its original identity, regardless of whether the prior ACK was delivered. Only an intent with no committed authoritative terminal outcome may create another attempt, under the reconciliation and accounting policy. ACK delivery is transport history, not the commit criterion.” Preserve all attempt receipts and the existing statistical-salvage rules.

**Acceptance.** Drop the ACK after successful log synchronization, crash, and retry concurrently through two clients. Both clients obtain the same authoritative result; no second scientific evaluation or alpha/lab charge is initiated. Also test the earlier crash where only the blob exists: it remains an orphan until recovery decides whether to collect it or finish a registered commit.

**Evidence.** This follows directly from the plan's own ordered commit steps. It does not require a distributed consensus service; a single authoritative local writer can implement the corrected semantics.

### E06 — Specify the head log's crash-recoverable record format and linearization point

**P1; consequential omission in the authoritative storage protocol.** References: §42.8, lines 8621–8638; BD-084, line 12096; G-SUB-104.

The blob installation procedure is unusually careful, but the equally authoritative head log is only described as appended digests followed by sync. No record framing, sequence/epoch, torn-tail rule, checksum, batch commit boundary, or recovery truncation policy is specified. A crash partway through a log append, or garbage in an extended tail, must not be confused with loss/corruption of a previously committed prefix. “Fault injection after each boundary” also misses interruptions *within* the append and synchronization.

**Revision.** Specify an append record containing format version, sequence, store epoch, command/idempotency identity, previous-record linkage where useful, payload length, digest(s), and integrity check. Define the exact committed-prefix parser, what an incomplete final record means, how valid suffixes after an invalid interior record are treated, and how group commit acknowledges individual commands. If using immutable log segments instead, state the segment installation and head-pointer protocol explicitly. Bind authority consumption and terminal-outcome selection to the same writer's atomic command record, rather than separate best-effort writes.

**Acceptance.** Truncate every possible byte of a small multi-record fixture, inject short writes and a torn final sector, restart after each variant, and verify: every acknowledged record survives; an incomplete tail is safely classified; committed interior corruption is a genuine integrity failure; a retry cannot create two authoritative outcomes or spend one nonce twice. Include a full store restore and index rebuild test.

**Evidence.** [SQLite's atomic-commit discussion](https://www.sqlite.org/atomiccommit.html), §6.2, explains the relevant possibility of an extended journal containing incomplete/garbage appended content. This is evidence for the failure model, not a recommendation to move authoritative state into SQLite.

### E07 — Distinguish bounded response/cleanup from guaranteed durable finalization

**P1; contract needs an explicit failure branch.** References: §42.3, lines 8496–8522; §42.5, lines 8529–8544; §42.8, lines 8650–8658; §46.4, line 9454.

A reserved ledger permit and drain budget cannot make a filesystem synchronization complete within a bounded time. The finalizer can be cancellation-shielded, yet block on storage or a saturated blocking pool. Similarly, issuing a kill is not proof that every kernel-held resource has already disappeared. The plan's desired guarantee—run closure only after a terminal receipt, with bounded finalization—needs a defined unavailable-storage/unfinished-reaping state, not just a timeout around a future.

**Revision.** Separate (a) bounded client response and cessation of new work, (b) OS job termination/reaping status, and (c) durable terminal commitment. If (b) or (c) cannot complete, return a typed `FinalizationPending`/`Unknown` with the already-durable intent identity, quarantine the associated grants, and let a durable supervisor reconcile it. Reserve control/ledger progress separately from general compute. Do not emit a successful terminal state merely because the caller's waiting budget ended; do not silently free a grant while its job may remain live.

**Acceptance.** Stall the real store's sync path and saturate the general blocking queue while cancelling a run. The caller gets the bounded typed response, no new attempt races the unresolved old one, and later recovery produces one authoritative terminal result with conservative charges. Test the pending state through process restart.

**Evidence.** The observed Asupersync builder's `shutdown_timeout` documentation, around lines 5090–5137, explicitly distinguishes bounded caller waiting from full completion of noncooperative work: [source](https://github.com/Dicklesworthstone/asupersync/blob/9c64d5d890577de8d5ae414adf8250c14bc196bd/src/runtime/builder.rs). The plan already recognizes advisory budgets; this revision carries that recognition into the terminalization protocol.

### E08 — Hash attestation needs a hermetic build boundary, not only endpoint snapshots

**P1; source-confirmed assurance gap.** References: §41.7, lines 8346–8430; §47.6, lines 9733–9751; BD-079, BD-603; G-WK-101.

The revised full-closure attestation is much better than hashing only `fs-la`. However, a before/after digest does not prove that the compiler read those exact bytes at every point in the build. A source can change and return to its prior bytes; an undeclared ambient file can influence a build script; an old generated file can influence an incremental build. DSR's actual implementation hashes source before and after, deliberately excludes ignored build outputs, and does not claim to sandbox all reads. Cargo deliberately preserves `OUT_DIR` across rebuilds. Hashing resulting outputs identifies what was observed; it does not by itself prove declared-input completeness.

**Revision.** Build the attested artifact from an immutable snapshot of the entire resolved source closure, including `.deps`, with a fresh qualification output directory or a separately attested cache. Deny undeclared filesystem/network reads to build programs, or trace and include all such reads under a versioned build policy. Pin tool binaries and the environment allowlist. Record hermeticity separately from reproducibility: two matching builds are useful evidence, not proof of having enumerated every possible hidden input.

**Acceptance.** Mutating a source during compilation is impossible or fails qualification even if restored before the final hash. A build script reading an undeclared sibling file is denied or makes that file an explicit hashed input. A poisoned prior `OUT_DIR` cannot alter an otherwise identical qualification unnoticed. Perform two clean builds and compare the declared reproducibility products.

**Evidence.** [Cargo build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html), retained `OUT_DIR` semantics; [DSR quality_gates.sh at the observed revision](https://github.com/Dicklesworthstone/doodlestein_self_releaser/blob/e58169f330499c1e3c9240386780268ce8204107/src/quality_gates.sh), lines 152–204 and 761–775. No allegation that DSR promises hermeticity is intended.

### E09 — A candidate must not be its own integration trust root

**P1; strong-separation architecture gap, also useful against accidental gate bypass.** References: §47.6, lines 9733–9766; §47.7, lines 9782–9804; BD-603, line 11986.

The static DSR command invokes the candidate's `cargo xtask dsr-qualify`; that code invokes its own CI and creates the qualification. `xtask integrate` then verifies digests and pass receipts. Without a separate trust root, a candidate can accidentally or deliberately replace its evaluator with “success,” regenerate internally consistent receipts, and certify itself. Hashes prove the receipt's internal binding, not that the authorized evaluator actually executed the promised policy. Strong separation limits who can move `main`, but it also needs to say which verifier that principal trusts and who can author accepted execution receipts.

**Revision.** Use a previously qualified verifier/policy version, or a small separately installed integration verifier, as the authority for a candidate. Let the candidate supply new test implementations, but require the trusted policy to enumerate mandatory independent controls and interpret their receipts. Qualification receipts must come from a protected runner identity or protected writer location the run principal cannot forge. A policy/verifier upgrade is an explicit transition evaluated under the old trust root plus its migration tests. A prebuilt qualified verifier also avoids compiling candidate-owned orchestration under integration privileges.

**Acceptance.** A candidate that makes `xtask ci` unconditionally exit zero, removes a mandatory test, or fabricates matching logs cannot advance `main`. A legitimate verifier upgrade has a recorded authority transition and remains reproducible. Run the negative control under the actual strong-principal arrangement, not only mocked socket permissions.

**Evidence.** [DSR quality implementation](https://github.com/Dicklesworthstone/doodlestein_self_releaser/blob/e58169f330499c1e3c9240386780268ce8204107/src/quality_gates.sh) executes configured check programs and records their outcomes; it cannot independently establish what candidate-owned programs ought to have checked. This finding concerns FrankenChemistry's composition of the tools, not a DSR defect.

### E10 — CAS integration needs a worktree invariant

**P1; directly reproduced bug in the specified operation.** References: §47.6, lines 9753–9760; BD-603, line 11986; G-SUB-103.

`git update-ref refs/heads/main <candidate> <expected-base>` atomically advances the ref, but it does not update an existing checkout's index or files. In a disposable repository with clean `main` checked out, I performed exactly this operation. Afterwards HEAD contained `candidate`, the worktree still contained `base`, and `git status --porcelain` reported `M  file.txt`: a staged reverse change. Subsequent work can unknowingly operate on or commit the old contents.

**Revision.** Make the integration repository bare, or make it an invariant that the integration ref is never checked out in any worktree. Use detached worktrees for candidate execution and user review. Verify this invariant before the CAS, and publish the qualification/ref association in the same ref transaction where appropriate. Do not repair a dirty checkout with an unconditional reset: it could destroy user work.

**Acceptance.** Extend G-SUB-103 with `main` checked out clean, checked out dirty, and checked out in another linked worktree. The integration either refuses safely or follows the supported bare/detached model; no user's index or files silently diverge from the accepted state. Preserve the existing stale-base test.

**Evidence.** [Git update-ref documentation](https://git-scm.com/docs/git-update-ref) specifies object-ref updates and old-value verification. The worktree consequence was tested locally in a temporary fixture; no user repository was touched.

### E11 — A dedicated stdin reader is not an independent cancellation channel

**P1; protocol liveness risk.** References: §43.2, lines 8743–8750; §43.6, lines 8950–8961; G-WK-100, lines 8968–8973; §46.4 cancellation targets.

The protocol puts data and cancellation in one length-prefixed byte stream and permits a frame as large as 64 MiB. A reader blocked waiting for the rest of that frame cannot parse the later Cancel frame; a sender blocked finishing its data write cannot necessarily send Cancel promptly. A dedicated reader avoids compute/output starvation only if it is not itself blocked by data framing or queue admission. The existing hard-kill backstop limits eventual damage, but it does not make the claimed control path independent.

**Revision.** Use a separately bounded control pipe/socket, or a framed transport with small chunks and explicit interleaving/priority guarantees. Put finite read and frame-completion deadlines on the data path, and reserve control-queue capacity. Document how cancellation interrupts a partially transmitted request and which side owns disposal of its incomplete bytes. Keep the seven semantic control verbs; this change need not grow the operation vocabulary.

**Acceptance.** Start a large Ingest/Evaluate frame, stop its producer mid-body, fill the output side, then issue Cancel. The control request is observed within the declared control-latency contract or the session takes a precise timeout/kill branch. Also test a full data queue with a waiting decoder, not only a blocked stdout consumer.

**Evidence.** This is a consequence of the specified single sequential stream and frame parser. Partial-write tests already exist; the requested addition is a **control-progress assertion during an incomplete data frame**, not merely malformed-frame rejection.

### E12 — Timing invariance needs a completion condition

**P1; definite overbroad replay predicate.** References: §43.2, `ScientificResult`, lines 8787–8795; §43.3, lines 8827–8837; §43.6, lines 8963–8973.

`ScientificResult` includes `Cancelled`/`Failed` outcomes and potentially partial traces, while G-WK-100 says timing, CPU contention, and cold-start changes leave its scientific digest unchanged. With a wall-clock deadline, the same deterministic request can complete on one execution and be cancelled on another. The result or amount of partial output then necessarily changes even though the numerical algorithm is deterministic. Merely moving timing numbers into `ExecutionReceipt` does not remove this timing-dependent branch.

**Concrete replacement.** “For executions that complete the same declared scientific work without resource-triggered truncation, environmental timing changes preserve the scientific digest within its replay scope. Cancellation, timeout, and resource exhaustion are execution outcomes; an incomplete execution is compared against its termination contract, not against the completed result's digest. If partial-result replay is promised, the interruption point is a declared logical checkpoint, not an uncontrolled wall-clock instant.”

**Acceptance.** Deliberately slow one of two runs past its deadline. One can succeed and the other be cancelled without misclassifying the solver as numerically nondeterministic. A completed run with a one-bit scientific corruption still fails. A logical-checkpoint cancellation replay reproduces exactly the promised prefix and never grants an unregistered aggregate claim.

**Evidence.** The counterexample uses only the plan's own wall budgets, result schema, and replay predicate. §42.8's completed-item versus unfinished-ensemble distinction should remain intact.

### E13 — Qualify the real production runtime against the selected Asupersync revision

**P1; evidence-specific qualification requirement.** References: §41.5, line 8235; §§42.1, 42.6–42.7; BD-029, BD-183; G-SUB-09.

The observed Asupersync commit is specifically a shutdown fix for a root waiting on parked child joins. Its commit message says the final change and integration tests were not compiled or run **in that development session** because its RCH fleet was unavailable. This does not prove that nobody has since tested it, and the plan has not yet chosen its production pin. It does identify a concrete high-value qualification target. Lab replay of main-side logic cannot exercise every real scheduler teardown path or OS thread interaction.

**Revision.** Add a retained production-runtime admission receipt for the eventual selected revision: run the upstream parked-child regression plus the actual FrankenChemistry region/ledger/control pattern on the qualified host. Exercise current-thread/caller-driven and multithread configurations only where the application intends to support them, and every enabled sharding/storage mode. Bind the exact runtime profile from E03. Treat a source change to those paths as a relevant requalification dependency.

**Acceptance.** A root waiting on parked children can shut down with no hidden live descendant work, or returns the declared pending state without falsely claiming completion; the ledger finalizer and control channel still behave correctly. The observed regression test would fail against its planted pre-fix behavior. Retain compiler/test logs for the actual application-selected revision.

**Evidence.** [Observed Asupersync commit](https://github.com/Dicklesworthstone/asupersync/commit/9c64d5d890577de8d5ae414adf8250c14bc196bd); [runtime builder](https://github.com/Dicklesworthstone/asupersync/blob/9c64d5d890577de8d5ae414adf8250c14bc196bd/src/runtime/builder.rs). This is not a recommendation to abandon Asupersync; it makes its strongest relevant guarantees concrete for this application.

### E14 — Persist an OS job identity that survives restart without PID-reuse ambiguity

**P1/P2; unresolved recovery detail, most relevant to process-group fallback.** References: §46.6, lines 9518–9520; §42.8 restart reconciliation; BD-183/606.

The text says restart finds a surviving cgroup or macOS process group “by the attempt id.” A business identifier is not an OS process identity. A reused PID/PGID after the original process exits can refer to unrelated work, and a stored PID plus a later lookup has a race. Linux's nonce-named cgroup can supply a better persistent job boundary, but its naming/ownership/reuse discipline also needs to be explicit. The narrower macOS path is still used for fixtures and watchdog testing.

**Revision.** Persist the runner/service instance, host boot identity, never-reused group namespace/nonce, and authoritative runner job handle. A surviving supervisor should hold the actual child/process identity and expose reconciliation by nonce. For Linux, pin the protected cgroup directory to that job lifecycle and never reuse its name while any receipt can still refer to it. For a fallback where identity cannot be re-established safely, report unresolved residue and refuse redispatch; do not kill a naked historical PGID.

**Acceptance.** Simulate daemon crash, original job exit, and replacement of the historical numeric PID/group identifier. Recovery never signals the replacement. A genuine survivor is killed and charged exactly once. A host reboot invalidates stale process identities while preserving the durable intent's reconciliation history.

**Evidence.** [Linux pidfd documentation](https://man7.org/linux/man-pages/man2/pidfd_open.2.html) explains stable task references and the conditions under which a numeric PID has not been recycled. This is a design requirement for the permitted launcher/supervisor boundary, not a demand to add first-party unsafe FFI.

### E15 — Fix the resource-accounting property so that zero charging cannot pass

**P2; definite invalid acceptance predicate.** Reference: BD-602, line 11994, versus §46.7, lines 9539–9540.

The acceptance property says charged wall “never exceeds” the union of live intervals. A broken allocator that always charges zero satisfies it. The normative definition requires the measure of the union, while unknown accounting after a crash may deliberately overcharge at the full reservation. These are two different cases and should be tested as such.

**Concrete replacement.** “For fully observed schedules, charged elapsed wall equals the measure of the union of live intervals under the declared clock precision. For missing accounting, charge the unknown portion conservatively against its full reservation, mark that estimate explicitly, and never understate observed consumption. Any observed reservation overrun remains an explicit breach rather than being clipped away.” Preserve the CPU-sum equality and sequential-split metamorphic test.

**Acceptance.** The zero-charging, sum-of-concurrent-walls, dropped-last-interval, overlapping-interval-double-charge, and restart-gap mutants all fail. Exact fixtures include touching endpoints, nested intervals, simultaneous retries, and zero-duration attempts.

**Evidence.** Internal mathematical inconsistency; no external source is necessary.

### E16 — Test capacity monotonicity of feasibility/objectives, not every chosen task's start time

**P2; definite overconstrained scheduler property.** Reference: BD-601, line 12072; §54.16, lines 11589–11665.

“Adding capacity never delays any bead” is not a general property of a resource-constrained schedule recomputed for a global objective. Additional capacity can make a different order optimal, and that order can start one bead later while improving the decisive-information date or total completion time. The old schedule remains feasible, but every individual start time need not weakly improve. Demanding the stronger property can lock the scheduler into an inferior order or create false failures for a correct optimization.

**Concrete counterexample.** Resources A and B each initially have capacity one. A chain has operations `a(A,2) → b(B,2) → c(A,5)`; independent operations are `e(A,3)` and `d(B,3)`. An optimal ten-unit schedule runs a at 0–2, e at 2–5, c at 5–10, d at 0–3, and b at 3–5; ten is optimal because A has ten units of work. Increase only A's capacity to two. The optimum becomes nine: a at 0–2, b at 2–4, c at 4–9, e at 0–3, and d at 4–7. Any nine-unit schedule must run b at 2–4 to meet the chain's nine-unit lower bound, so it cannot keep d's original start at zero. The optimum improves while d must start later.

**Concrete replacement.** “Increasing capacity preserves feasibility of the prior schedule. For an exact optimizer, the optimum of the unchanged objective cannot worsen. A heuristic retains the previous feasible incumbent and never reports a worse incumbent as an improvement. Per-bead start times are required not to regress only under an explicitly selected stable-schedule policy.” Define resource conflicts as disjunctive capacity constraints; do not silently turn shared-resource relationships into permanent scientific precedence edges.

**Acceptance.** Small exhaustively enumerable instances verify objective monotonicity and validate any changed task ordering. Include an instance where a higher-capacity optimal schedule legitimately delays an individual noncritical bead. Preserve the existing unavailable-runner and delayed-lab scenarios.

**Evidence.** This is a mathematical distinction between feasible-set expansion and a selected optimizer solution; it does not depend on a particular scheduling library.

### E17 — Raise throughput by separating per-job limits from permitted host capacity

**P2; ambition-increasing design proposal, not a policy bypass.** References: §46.2; §46.5; §46.7, lines 9541–9553; §54.16 capacity model.

The policy quoted in the plan caps each run, but the allocator is specified to keep **all live host grants** at ≤8. That is a stronger global restriction and can serialize independent studies on a larger authorized runner even when each study obeys its own eight-core limit. It also blurs resource scarcity in the capacity schedule: one physical host and one permitted job slot are not necessarily equivalent.

**Revision.** Represent two separate objects: a per-lineage `ResourceContract` retaining every existing run cap, and an operator-approved `HostCapacity`/fleet capacity defining how many independent grants may coexist. Sum grants against the approved host capacity, and validate every lineage against its own limits. Preserve anti-evasion checks: fragments of one scientific job retain one lineage and cannot masquerade as independent studies. Add a separately metered service budget for daemon/worker-service overhead if E01's cross-lineage service is adopted.

**Acceptance.** Two genuinely independent eight-core studies can use sixteen authorized host cores while neither exceeds its own grant; two fragments of one capped lineage cannot obtain the same aggregate. The schedule's runner-slot accounting matches the actual allocator. No policy expansion takes effect until the recorded owner/operator authority permits it.

**Why this increases value.** It turns the resource design into a scalable scientific execution fabric instead of unnecessarily applying a single-job cap to the whole host. It preserves the project's conservative execution guarantees while allowing portfolio throughput to grow with authorized hardware.

### E18 — Make review and human-action capacity measurable operations

**P2; delivery-model enhancement.** References: §54.16, lines 11596–11653; BD-601, line 12072.

The model labels coding-agent capacity elastic “bounded by review,” but the per-bead schema has only agent-day effort, a primary resource, and scarce resources held while the bead runs. It can overreserve an owner for a long bead that needs one brief ruling, or underreserve review when many parallel agents finish together. External lead time, active labor, review/repair cycles, and instrument occupancy are different demands. Three broad effort scenarios do not expose this queueing structure by themselves.

**Revision.** Give a bead a small sequence of operations: active implementation, independent review, revision, authority action, external wait, instrument/runner occupancy. Each operation has a demand vector, duration/range, calendar, preemption rule, and output information value. Calibrate from actual receipts and keep rework rates visible. Optimize both time to decisive scientific information and completion of the minimum usable path; report bottleneck shadow prices and which additional review/lab/runner hour would change the critical date.

**Acceptance.** Flood the plan with ready code beads and finite reviewer capacity: the schedule must exhibit the review queue. Replace a three-week owner-held bead with a one-hour ruling plus external wait: owner availability for unrelated work must improve without violating scientific precedence. Compare predicted and observed lead times at phase review.

**Why this increases value.** The plan becomes an operational portfolio controller that directs effort toward information and removes real bottlenecks. It supports greater parallel ambition while exposing the scarce non-agent work that parallel coding cannot eliminate.

### E19 — Turn the reserved sensitivity interface into a qualified cross-scale capability

**Ambition proposal; already reserved, not an omission claim.** References: §37.6, lines 7305–7308; §43.5, lines 8890–8897; §43.6 capability manifests.

The plan already reserves `fchem.cap.sens.*` JVP/VJP contracts, so proposing “add gradients” as if absent would be unfair. The higher-value revision is to specify the first concrete scientific consumer and its acceptance criteria. A process boundary prevents in-process Rust object coupling; it does not prevent a discrete tangent/adjoint calculation expressed through typed operations and checkpoint identities.

**Revision.** Define an optional operator product carrying primal state/checkpoint identity, parameter coordinates, units, validity neighborhood, JVP or VJP operation, differentiability status, and uncertainty/error semantics. Start with a smooth reduced-process → thermal/contact chain. Discontinuous phase switches, clipping, irreversible transitions, and active-set changes must return a declared generalized/one-sided/unsupported derivative status rather than a misleading smooth derivative. Bind backward computations to the same law/version/checkpoint closure as the forward pass.

**Acceptance.** Validate an adjoint against directional finite differences over a range of perturbation sizes, a dot-product duality test, and an analytic fixture. Demonstrate that the resulting sensitivity changes an experimental or formulation decision at fixed budget compared with derivative-free baselines. Replay the primal/backward pair across the worker boundary with correct units and scope checks.

**Why this increases value.** The joined chemistry/process/property chain becomes useful for inverse design, experiment placement, and explaining which manufacturing perturbation matters most. It makes the existing extension promise concrete without sacrificing worker isolation or requiring an early RECONV.

### E20 — Make durable-store restoration a first-class scientific operation

**P1/P2; resilience enhancement beyond per-write crash tests.** References: §42.8; §29.7, lines 5464–5503; BD-084, line 12096; M3 replay capsules, line 12398.

The plan has strong per-write crash tests and later replay capsules, but these answer different questions from restoring a whole scientific program after loss of a local store. A consistent backup must join the committed head, immutable blobs, active intents, campaign expenditure, authority nonces/revocations, and custody/rights restrictions. Copying files at arbitrary times can preserve every blob yet miss the authoritative checkpoint or permit a replayed capability after restore.

**Revision.** Add an early `store checkpoint`/`store restore --verify` contract. A checkpoint identifies a committed log position and its complete reachable closure, includes authority and accounting state, and declares which unfinalized intents require reconciliation. Export payloads according to the existing rights rules; a recovery archive may be access-controlled and distinct from a redistributable replay capsule. Retain at least one independent recovery copy according to an explicit local/offline storage policy.

**Acceptance.** Restore on a clean host from a checkpoint taken during active runs. Rebuild the SQLite index, reproduce committed query results and scientific digests, preserve all campaign expenditure and consumed nonces, and reconcile unfinished attempts without duplicate authority or hidden free retries. Delete a required blob and require a precise incomplete-recovery result. A withdrawn admission stays withdrawn after restore.

**Why this increases value.** The product's accumulated evidence is the asset. Recovery of a single decision is excellent; recovery of the evolving research program, with its authority and spending history intact, is the next necessary capability. This complements rather than duplicates ADR-119's decision-level capsule design.

### Suggested implementation order

1. Resolve E01–E07 in the execution/receipt state machine before committing to OS job ownership and durable storage formats.
2. Resolve E08–E10 in qualification/integration before granting automated code promotion authority.
3. Resolve E11–E14 during the first real worker/runtime admission; retain both lab and production evidence.
4. Correct E15–E16 directly in bead acceptance text; extend the capacity model with E17–E18 as runner/review actuals arrive.
5. Give E19 a named scientific consumer and E20 an early store-resilience bead. Neither requires reducing the planned scientific breadth.


## Eight extensions and integration order

The plan already contains A01–A10, SRP, synthesis-aware generation, feasibility certificates, mechanism discrimination, transfer learning, a visual workbench and a discovery benchmark. The proposals here extend those commitments; they are not claims that those subjects are absent. Their common objective is to make a successful experiment improve future decisions across the platform.

### X01 — Compile one scientific model into forward, inverse, experimental and certification operators

**Builds on:** A01, the ConstitutiveGraph, Study IR, SlotSpec, ConversionLaw and the proposed claim-obligation correction R01.

A typed graph is a strong beginning. Raise its role from a container for independently authored functions to a compiler for a consistent set of operations. A model declaration should contain its state variables, conserved quantities, thermodynamic potential, algebraic constraints, kinetics, transport frame, boundary exchanges, observation operator, discrepancy and parameter domains. From this declaration derive, where mathematically justified, the forward residuals, equilibrium constraints, observation likelihood, tangent/adjoint operators and certificate obligations.

This is particularly valuable for constrained swelling: the compiler should derive both the pressure contribution to stress and the corresponding chemical potential term, so those two equations cannot drift apart. For an evolving viscoelastic material, it should require the energy exchanged by changes in internal state or parameters instead of treating every instantaneous passive law as a passive complete process.

**First concrete demonstration.** Use one coupled cure–sorption–mechanics model for forward DMA/mass predictions, inverse identification of admissible network states, choice of a discriminating humidity protocol and a constrained design edit. Compare it with separately wired copies of the same equations. The gain should be fewer semantic inconsistencies and better decisions under equal evidence, not merely fewer lines of code.

**Success criteria.** Correct units and conjugate variables; independent derivatives; constraint-preserving limits; justified likelihood; explicit unsupported cases; one exact model identity shared by all operations. Empirical adequacy still requires independent evidence. The compiler verifies consistency, not truth about an unmeasured material.

### X02 — Create an experiment economy that values calibration, negative controls and shared knowledge

**Builds on:** A01, A05, A09, fs-voi and the existing decision-economics lane.

Expand the action space beyond “measure one candidate's property.” Actions should include calibration standards, deliberately extreme formulations, stressor-order reversals, method comparisons, destructive analyses, replication, no experiment, and acquisition of a reusable datum. Some of the best experimental subjects will be commercially unacceptable.

Each action should describe which latent variables and decision families it can inform, how its noise and costs couple to other actions, and what downstream grants it could unlock. Update all affected decisions through the shared posterior or identified set. Maintain a firewall between epistemic information gained and permission to accept a product.

**First concrete demonstration.** A poor coating formulation that strongly reveals a common migration or cure parameter is worth assaying because it changes the ranking of several viable coatings. Compare a candidate-only policy with the broader policy at equal total assay cost. Include the explicit net-positive counterexample in the evidence audit as a mandatory fixture.

**Success criteria.** Higher out-of-sample decision utility per assay across multiple tasks; no double-counting of shared evidence; unchanged requirements; calibration effects traced through their observation models. This produces compounding value from each experiment.

### X03 — Progress from identifying missing mechanisms to proposing falsifiable model expansions

**Builds on:** A05's challenge bank and “other mechanism” response.

The current catch-all prevents false certainty when every model is wrong. The next step is a constrained model-revision workbench. Given a residual signature, propose a small number of candidate additions—such as a mobile reservoir, a spatial gradient, a second kinetic channel, an evolving structural state or a surface/bulk distinction. Every proposed addition must satisfy conservation and dimensional constraints and predict at least one intervention that separates it from existing explanations.

The output is a falsifiable model amendment plus its cheapest discriminating experiment, with complexity, identifiability and evidence status explicit. The system must retain observationally equivalent explanations instead of selecting a story because its fit is marginally better.

**First concrete demonstration.** An apparent coating-aging failure that scalar cure and modulus models cannot explain. Candidate additions include reversible sorption, irreversible scission and migrating surface residue. Choose an exposure-order, washout or depth-sensitive measurement that separates them, then test on a newly held-out challenge.

**Success criteria.** Recovery of useful predictive structure in hidden worlds with a mechanism omitted from the original bank; low false-discovery rate; prospective improvement under the intervention chosen before observing its outcome. Discovering a new equation form is a hypothesis-generation achievement until that test succeeds.

### X04 — Make manufacturing transfer a problem of fields, regimes and controlled interventions

**Builds on:** A03, SRP, the 1-D path and the existing closed-loop annex.

Moving from a thin laboratory film to a thick part changes diffusion times, heat removal, reaction–transport competition, local conversion and stress. A transfer engine should represent these changes through dimensionless groups and state fields, with explicit regime boundaries. Matching final average conversion or density is insufficient when the product depends on a skin layer, cell distribution or residual gradient.

Extend the existing process-control annex with a physically constrained feedback path: in-line observations update uncertain state; a qualified controller chooses temperature, ventilation or dwell adjustments within the admitted process envelope. The controller should handle uncertainty in both state and model and distinguish adaptation of a process from claiming that an untested material is accepted.

**First concrete demonstration.** Transfer one route across held-out thicknesses and heat/mass-transfer conditions. Compare open-loop schedule optimization, robust control with no state update, and observation-informed control. Use the same sensing, compute and material budget.

**Success criteria.** Improved yield or requirement margin on held-out manufacturing regimes; credible field predictions; explicit transfer failures; no inference that thermal uniformity establishes composition uniformity. This gives SRP an operational role beyond offline prediction.

### X05 — Make the identifiable result a first-class output

**Builds on:** A01/A05 partial identification, constitutive fitting and the measurement-model architecture.

A fit should return an identified functional, set or distribution whenever parameters themselves are not recoverable. For a relaxation spectrum, the useful result may be a band-limited modulus, a bounded recovery response or an integral over a relaxation-time interval, not a unique list of modes. For capsules it may be recoverable latent capacity, not intact-shell fraction.

Let the design engine consume these sets directly. It can ask whether every compatible state yields the same decision and, if not, which experiment reduces the decision-relevant ambiguity. This avoids paying for parameter certainty that the decision does not need.

**First concrete demonstration.** Fit distinct Prony spectra that are experimentally indistinguishable in the observed frequency range. Propagate both into a new recovery protocol. If the decision is stable, proceed with the identified prediction; otherwise select a targeted longer-time or different-temperature measurement.

**Success criteria.** Coverage of the physical functional, correct uncertainty propagation, explicit extrapolation status and better decisions per measurement than a forced point-parameter pipeline.

### X06 — Turn the evidence graph into an executable map of experimental options

**Builds on:** operation grants, revocation, provenance, next actions and A07's workbench.

For each blocked decision, produce a concrete sequence of admissible actions that would resolve it: repair a missing input, qualify a measurement operator, identify a parameter combination, obtain an independent holdout, or run a model-discriminating experiment. Costs and likelihood of resolution should be conditional on the current evidence, not just static checklist estimates.

When a source is corrected or revoked, propagate both the lost conclusions and the changed action values. Preserve historical snapshots for reproducibility while making current permissions unambiguous. The outcome-ratchet correction R02 is a prerequisite.

**First concrete demonstration.** Withdraw one shared calibration or constitutive source, show exactly which product decisions change, and compute the smallest credible recovery study for those decisions. Compare with rerunning the entire pipeline or manually rebuilding the evidence chain.

**Success criteria.** No stale grants; complete affected-decision enumeration; accurate cost accounting; meaningful reuse of unaffected evidence. The product should explain what is known, why, what became uncertain and what to do next.

### X07 — Extend the discovery benchmark to reward accumulated knowledge across episodes

**Builds on:** A09 transfer learning, A10's multi-episode hidden challenges and the three existing scorecards.

Keep the existing engineering, scientific and decision-value separation. Add a longitudinal question: after solving one problem, how much easier does the next related problem become, and does that transfer remain calibrated?

A useful benchmark campaign should contain supplier substitutions, shifted geometries, changed protocols, new surface states, a partially wrong mechanism and a revoked data source. Some episodes should reward a reusable calibration experiment. Some should have no known feasible solution. Others should be infeasible under a provable bound. The system must distinguish all three.

**First concrete demonstration.** A sequence of blinded formulation/process tasks using shared but partially changing physics. Compare the full accumulated system with reset-between-episodes, independent-property and candidate-only experiment policies.

**Success criteria.** Measured improvement in cumulative decision regret and experimental cost; honest withdrawals; correct infeasibility certificates; maintained calibration; no advantage from leaked hidden outcomes. This tests whether the platform becomes more useful as it works.

### X08 — Make independent re-execution and extension a scientific contribution pathway

**Builds on:** replay capsules, qualified kernels, DSR, capability manifests and the “third flagship as data” goal.

Allow another contributor to submit a new law, observation operator, material family or protocol as a bounded extension with a precise contract and independent replay package. It should declare what evidence it consumes, which existing decisions it can change, which limits it reproduces, and how its uncertainty is exposed.

Use a genuinely different third domain to test the abstraction: for example, a swelling network with transport and contact behavior that cannot be represented by merely renaming the foam journey. The objective is to reuse the scientific and evidence operators while exposing where a new operator is genuinely necessary.

**First concrete demonstration.** An independent contributor reproduces a flagship decision on a clean environment, adds one qualified observation operator, and improves a previously unresolved decision without changing the core admission logic.

**Success criteria.** Reproducibility from explicit dependencies; isolated capability scope; meaningful scientific contribution; no authority minted by visualization or plugin installation. Together with whole-store restoration, this makes the accumulated research portable and durable.

## Integration order that preserves the full ambition

1. **Repair the mathematical and semantic foundations:** constrained thermodynamics, basis transformations, observation identities, standard states, claim classes, exactness and uncertainty semantics.
2. **Repair statistical decisions:** scoring targets, delayed outcomes, informative experiments, estimands, partial identification, gate operating characteristics and honest stopping labels.
3. **Make the planned specification compiler authoritative:** one definition of every gate, conditional obligation and claim effect; generate the repeated registers.
4. **Close the execution state machine:** job/session ownership, durable commitment, idempotency, cancellation, resource accounting, attested builds and integration authority.
5. **Run one joined scientific demonstration through the complete path:** recipe and route → achieved state → protocol trace → noisy measurement → identified explanation → experiment choice → independent confirmation. Preserve the full ladder as parallel research lanes with explicit evidence states.
6. **Expand reuse and discovery:** apply X01–X08 through the existing A01–A10 structure and the additional concrete consumers described here.

This ordering changes dependencies and acceptance semantics. It does not discard molecular simulation, synthesis-aware design, mechanism discovery, manufacturing transfer, sensory studies or platform extension.
