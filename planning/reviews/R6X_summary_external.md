# R6X external deep review: the reviewer's summary (verbatim)

The owner supplied this summary together with the full review `R6X_deep_review_external.md` (copied byte-for-byte from
the owner's download). Both reviewed PLAN_R5 (v0.6, SHA-256 `e77a9130a7443aee…`). The text below is the reviewer's
summary as the owner pasted it, unedited; the "complete review" it links is `R6X_deep_review_external.md`.

---

**The ambition should stay high. The most important revision is to make the scientific equations, evidence rules, experimental decisions and execution contracts agree with one another.** I found several definite mathematical errors and internal contradictions, alongside substantial opportunities to make the system more capable.

The complete review is here:

### :chatgpt-content-reference{index="12"}[FRANKEN_CHEMISTRY_DEEP_REVIEW.md](sandbox:/workspace/scratch/3e847642816c/FRANKEN_CHEMISTRY_DEEP_REVIEW.md)

It contains **71 detailed revision items and eight integrated expansion proposals**, approximately **26,600 words**. Each item identifies the affected sections, explains the problem, gives a proposed amendment, and specifies a test or counterexample that would establish whether the revision is correct. It distinguishes demonstrated errors from underspecified contracts and optional extensions.

I reviewed the document across its scientific, statistical, data, architectural and delivery sections, checked later amendments before retaining apparent omissions, and inspected relevant GitHub source and contracts. I also independently checked several mathematical examples and the dependency/index structure:

- **257 implementation beads, 667 dependency edges:** no missing references or cycles.
- **1,412 index entries:** no duplicate IDs or discrepancies in the group counts.
- **GF-50 swelling and GF-60 capsule-population numbers:** reproduced correctly.
- **The proposed Git integration operation:** reproduced a real worktree inconsistency in a disposable repository.

Those positive checks matter. The problems below are predominantly about what the equations and gates **mean**, rather than broken arithmetic or an obviously disorganized dependency graph.

## 1. Central assessment

The plan already contains much of the right architecture: recipe/process/achieved-state separation, measurement-specific properties, operation-specific grants, correlated uncertainty, independent confirmation, selection-aware validation, mechanism discrimination, process transfer, replay capsules and a coupled inference/design graph.

I would preserve those commitments.

The recurring failure is that a sound local principle becomes an unsound universal rule:

- Conservation evidence gets assigned to propositions that are not conservation laws.
- Passivity becomes a requirement for monotone behavior across experiments.
- A missing feasible example becomes proof of impossibility.
- Product infeasibility becomes zero experimental information value.
- Shared experimental inputs become evidence of circular validation.
- A failed continuation test becomes scientific disproof.
- A tighter threshold becomes automatically acceptable.
- A durable commit becomes an “acknowledged” commit, although acknowledgment delivery is unknowable after a crash.

These are important because the system’s enforcement mechanisms could make the mistakes persistent. An incorrect equation in explanatory prose is repairable; an incorrect equation embedded in a mandatory gate can reject every correct implementation.

The following are the revisions I would prioritize.

# 2. The most consequential scientific and mathematical corrections

## 2.1 Give each proposition the evidence type it actually needs

**Report: R01. Plan: §§48.12 and 49.4.**

Several seed rows are assigned to `conserved-quantity`, including:

- Standard atomic-weight intervals.
- Canonical molecular structure identity.
- Network sol fraction.
- A Prony storage-modulus evaluation.

These are different kinds of propositions. FrankenSim’s `ConservedQuantity` specifically concerns a balance over a declared discrete operator and boundary, with a `DiscreteBalanceCertificate`. A canonical graph identity cannot meaningfully satisfy that contract.

A similar mismatch assigns a static Gibson–Ashby relative-modulus estimate to `long-horizon-mean-load`, thereby imposing an MD-oriented battery on a cellular-solid constitutive law. I checked the upstream [claim-class implementation at the observed FrankenSim revision](https://github.com/Dicklesworthstone/frankensim/blob/d505dd70f0db36648a1aa12a4acb08b7278a0ccc/crates/fs-evidence/src/claim_class.rs).

**Proposed revision:** separate four dimensions:

1. **Proposition:** identity, conservation, constitutive evaluation, root, statistical observable, empirical prediction.
2. **Numerical guarantee:** exact arithmetic, enclosure, convergence, stochastic error control.
3. **Empirical permission:** the existing operation-specific grants.
4. **Provider obligations:** the algorithms, ensemble and physical assumptions actually used.

Then generate the required evidence from those dimensions.

This preserves a crucial distinction: **exactly evaluating an empirical law establishes the evaluation’s correctness; it does not establish the law’s physical adequacy.**

## 2.2 Correct the constrained swelling derivatives

**Report: S01. Plan: §16.7, Appendix E.21, G-RUNG-50.**

This is one of the clearest scientific errors.

The plan combines a free energy \(\Psi(F,C)\) with the constraint

\[
J=\det F=1+\Omega C,
\]

but omits the constraint-pressure contribution to chemical potential. Appendix E.21 also substitutes concentration through \(J\), then asks for a fixed-\(F\) derivative with respect to \(C\). That mixes independent-variable and constrained formulations.

A coherent formulation is

\[
\mathcal L=\Psi(F,C)-p(J-1-\Omega C),
\]

giving

\[
P=\Psi_F-pJF^{-T},
\qquad
\mu=\Psi_C+p\Omega.
\]

The pressure term in \(\mu\) is how mechanical constraint changes solvent uptake. The cited Hong–Zhao–Zhou–Suo model explicitly contains both pressure contributions. [suo.seas.harvard.edu](https://suo.seas.harvard.edu/sites/g/files/omnuum4271/files/suo/files/200.pdf?utm_source=chatgpt.com)

**Proposed revision:** retain independent \(F,C,p\) until enforcing the constraint, or derive a consistently reduced potential with a separately typed derivative API.

**Decisive test:** omit \(p\Omega\) deliberately and require the derivative/virtual-work test to fail—even if the implementation hardcodes the correct scalar swelling roots.

The existing GF-50 numbers are correct. The reusable constitutive contract around them is the problem.

## 2.3 Replace generic modulus “rescaling by \(J\)” with proper mechanical transformations

**Report: S02. Plan: §12.3 and G-RUNG-53.**

Density transforms simply as \(\rho=\rho_0/J\). A mechanical tangent does not generally transform by the same scalar rule.

For a Gaussian network with dry-reference modulus \(G_0\), isotropic swelling followed by infinitesimal shear in the current configuration gives

\[
G_{\mathrm{current}}=G_0J^{-1/3}.
\]

At \(J=8\):

| Transformation | Result |
|---|---:|
| Correct incremental shear for this model | \(0.5G_0\) |
| Divide the dry modulus by volume ratio | \(0.125G_0\) |

That is a **factor-of-four error** in an explicitly stated counterexample.

**Proposed revision:** give density, energy density, stress, tangent and protocol-specific scalar modulus separate conversions. Mechanical transformations must name stress/strain measures, predeformation, prestress and constraints.

This becomes especially important when swelling, curing and mechanical loading occur together.

## 2.4 The general composition-enclosure claim is false

**Report: ED-01. Plan: §31.8.**

The plan says realized composition fractions are linear-fractional and attain extrema at vertices of the feasible polytope. That holds for affine numerator and denominator with a positive denominator. The schema also permits products of uncertain masses, compositions, conversions and retention fractions, which need not have that form.

A complete counterexample is:

\[
x+c=1,\qquad x,c\in[0,1],
\qquad f=xc=x(1-x).
\]

Both vertices give \(f=0\). The actual maximum is

\[
f(1/2)=1/4.
\]

A vertex-only solver would issue a false upper bound.

**Proposed revision:** require an expression-class certificate before using exact linear-fractional optimization. General expressions need validated nonlinear enclosures, with the remaining optimization gap stated explicitly.

This is a foundational correction because an unsound composition enclosure can contaminate mass fractions, latent capacity, stoichiometry and robust-feasibility certificates downstream.

## 2.5 DSC enthalpy cannot identify capsule-shell integrity by itself

**Report: S04. Plan: §§20A.2, 20A.4 and 38.3.**

The quantity

\[
\frac{\Delta h_{\mathrm{measured}}}
{w_{\mathrm{core}}\Delta h_{\mathrm{core}}}
\]

is a protocol-dependent enthalpy ratio. It is not generally an intact-shell fraction.

Two counterexamples establish this:

- Shells rupture, but the matrix retains the PCM core. Latent heat can remain almost unchanged.
- Shells remain intact, but some cores fail to crystallize during the protocol. Recoverable latent heat can fall sharply.

The richer population model elsewhere in the plan already recognizes some of these distinctions, but the conflicting admission rule survives.

**Proposed revision:** separate:

- Shell integrity.
- Retained core mass and its reservoir.
- Crystallized fraction and phase state.
- Thermally accessible latent capacity under the actual protocol.

Use DSC jointly with an admitted structural, leakage, extraction or imaging observation model when claiming integrity.

This is a major opportunity for stronger inference: the system should explain which physical states remain compatible with the measurements, then choose the assay that separates them.

## 2.6 Passivity does not imply monotone separation work versus rate

**Report: S03. Plan: §16.9 and G-RUNG-62.**

The gate requires peak stress and separation work to increase monotonically with separation rate for passive bulk rheology. Passivity constrains energy and dissipation; it does not establish that universal experimental trend.

A published passive viscoelastic contact calculation exhibits **maximum separation work at an intermediate pulling speed**, while maximum tensile force rises with speed. That directly defeats the proposed universal work-monotonicity requirement. [arxiv.org](https://arxiv.org/abs/2108.02031?utm_source=chatgpt.com)

**Proposed revision:** require energy closure, constitutive dissipation and model-specific asymptotes. Require monotonicity only where established for the particular model and regime. Include a correct nonmonotone case in the positive-control battery.

There is a related extension in **S14**: passive Prony spectra at each frozen state do not establish a thermodynamically consistent evolving material. Changing modulus during loading changes stored energy. Cure, water uptake and phase changes need their own conjugate work and energy accounting.

## 2.7 Repair standard-state, detailed-balance and free-energy gates

**Report: S06–S07. Plan: CG0-05, CG0-06 and CG0-09.**

Three distinct corrections are needed.

**First, concentration-form rate constants require standard-state factors.**

For elementary mass action,

\[
K_a=e^{-\Delta_rG^\circ/(RT)},
\qquad
K_c=K_a\prod_i(c_i^\circ)^{\nu_i},
\qquad
k_f/k_r=K_c.
\]

The distinction matters whenever reaction orders differ. Cantera’s official implementation explicitly includes standard concentrations. [cantera.org](https://www.cantera.org/dev/cxx/d4/dc4/classCantera_1_1Kinetics.html?utm_source=chatgpt.com)

**Second, cycle consistency does not establish agreement with independently declared thermodynamics.** A single reversible reaction has no nontrivial cycle; a wrong equilibrium constant can pass a cycle-only check. Require per-reaction thermodynamic consistency as well.

**Third, the tolerance \(10^{-12}|G|\) is dependent on the arbitrary energy zero.** Adding a large constant can change pass/fail without changing the physics. Also, fixed-\(T,V\) chemistry and fixed-\(T,p\) chemistry require different thermodynamic potentials.

**Proposed revision:** declare the ensemble and boundary exchanges, use gauge-invariant residual scales, and test admissible energy-reference shifts explicitly.

## 2.8 Thermal uniformity does not establish chemical uniformity

**Report: S11, with S09–S12. Plan: §20A.2.**

A small thermal Biot number can justify a nearly uniform temperature. It says nothing by itself about solvent concentration, water activity or conversion profiles.

For a \(60\,\mu\mathrm m\) film:

- At thermal diffusivity \(10^{-7}\,\mathrm{m^2/s}\), \(L^2/\alpha=0.036\) seconds.
- At illustrative molecular diffusivity \(10^{-12}\,\mathrm{m^2/s}\), \(L^2/D=3{,}600\) seconds.

Those are illustrative transport values, not claimed measurements for your formulation. They demonstrate that a thermally uniform film can remain compositionally nonuniform for a long time. Primary polymer-coating drying models explicitly represent concentration gradients and surface skins. [pubs.rsc.org](https://pubs.rsc.org/en/content/articlehtml/2022/sm/d1sm01343b?utm_source=chatgpt.com)

**Proposed revision:** admit reductions separately for heat transfer, mass transfer and reaction–diffusion. Support the useful intermediate model **uniform temperature plus spatially resolved species and conversion**.

That increases practical capability without requiring full spatial thermo-mechanics for every problem.

# 3. Evidence and experimental-design rules that need correction

## 3.1 An infeasible product can be the best experiment

**Report: ED-04. Plan: §27.4 and G-GYM-08.**

The zero-VOI rule for a candidate already failing a resolved hard constraint is wrong when information is shared across candidates.

Consider two feasible candidates whose ranking depends on a shared binary mechanism. Before measuring, the minimum expected loss is 50. A third candidate is certainly infeasible as a product, but a one-unit assay of it reveals the mechanism and reduces the decision loss to zero.

Its net experimental value is **49**, even though it must never be selected as the product.

**Proposed revision:** remove infeasible materials from the terminal product-choice set, while allowing them in the experimental action set. Zero VOI requires conditional irrelevance to **all remaining decision-relevant alternatives**, not just failure of the assayed candidate’s own requirements.

This is exactly where the shared uncertainty graph should produce value. Correlated-alternative experimental design provides the relevant general foundation. [people.orie.cornell.edu](https://people.orie.cornell.edu/pfrazier/pub/CorrelatedKG.pdf?utm_source=chatgpt.com)

The current FrankenSim finite EVSI contract already supports general hypotheses, actions and outcomes. The restriction is in this plan’s policy.

## 3.2 Missing a positive-control material does not prove impossibility

**Report: R03. Plan: G-GYM-50 and §38.5.**

The plan prohibits a campaign unless a positive-control card already satisfies the requirement and every counter-requirement jointly.

That can block precisely the discovery tasks worth attempting.

**Proposed revision:** distinguish:

| State | Meaning |
|---|---|
| Evaluator qualified | The requirement checker passes its own positive and negative tests |
| Feasibility witnessed | A known candidate demonstrably satisfies the task |
| Infeasibility certified | A sound bound proves impossibility under stated premises |
| Feasibility unknown | Neither certificate exists |

Allow exploratory campaigns in the last state after qualifying the evaluator.

A benchmark for comparing ranking policies can require a known feasible control. A novel-material discovery problem should be allowed to begin without one.

## 3.3 Capping censoring weights changes the target being estimated

**Report: ED-02. Plan: §10.2.**

With ascertainment indicator \(R\), probability \(G(X)\), score \(s\) and cap \(C\),

\[
E\!\left[R\min\{1/G(X),C\}s\right]
=
E[\min\{1,CG(X)\}s],
\]

which generally differs from \(E[s]\).

In the report’s two-group example, the correct population forecast is 0.5. Capped weighting instead favors \(1/6\), reversing the comparison:

| Forecast | Population Brier score | Normalized capped score |
|---|---:|---:|
| 0.5 | 0.250000 | 0.250000 |
| \(1/6\) | 0.361111 | 0.138889 |

Weight truncation is a bias–precision tradeoff, not a free stabilization that preserves the original target. [pmc.ncbi.nlm.nih.gov](https://pmc.ncbi.nlm.nih.gov/articles/PMC2732954/?utm_source=chatgpt.com)

**Proposed revision:** identify uncapped population estimation, restricted-population estimation and capped estimation separately. A capped result must carry its changed target or a justified bias bound.

## 3.4 Resolution-order calibration monitoring can falsely condemn a calibrated model

**Report: ED-03. Plan: §10.3.**

Suppose each forecast distribution is uniform on \([0,1]\), and outcomes are drawn from that distribution. The central 80% interval is correctly calibrated.

Now let misses resolve quickly and covered outcomes resolve slowly. Early resolved observations are all misses.

The forecast remains calibrated in the enrolled population. The monitor’s conditional null in reveal order does not hold.

In the report’s 100-unit example, the probability of having at least nine misses is approximately **0.999145**. Revealing those first triggers the plan’s nine-miss alarm fixture with near certainty.

**Proposed revision:** register the observation filtration—enrollment, delay, censoring and reveal process. Use maturity cohorts, justified enrollment ordering or a delayed-outcome procedure whose guarantee covers that process. Filtration-specific validity is a real mathematical requirement. [arxiv.org](https://arxiv.org/abs/2402.09698?utm_source=chatgpt.com)

Fast failures can still trigger operational attention. That signal must not silently become a different population-calibration claim.

## 3.5 Score latent forecasts through the measurement model

**Report: ED-10.**

The plan correctly distinguishes latent properties from next observations, but needs an operational scoring rule connecting them.

Let

\[
\theta\sim N(0,1),\qquad
Y=\theta+\epsilon,\qquad
\epsilon\sim N(0,9).
\]

Direct log scoring against \(Y\) rewards a forecast variance of 10. A correct latent forecast with variance 1 is penalized.

**Proposed revision:** define a `ScoringTarget` that names the latent quantity, observation law and scored distribution. For next-observation scoring, pass the latent forecast through the measurement operator. Direct latent scoring requires an appropriate reference or justified error-corrected score.

Otherwise, the optimizer can appear to improve by absorbing instrument noise into material uncertainty. Research on forecast verification with imperfect observations addresses this exact distinction. [ascmo.copernicus.org](https://ascmo.copernicus.org/articles/7/53/2021/?utm_source=chatgpt.com)

## 3.6 Several anti-laundering rules need narrower meanings

The full report develops these individually:

| Finding | Current problem | Proposed correction |
|---|---|---|
| **ED-05: split plots** | One global randomization unit cannot represent chamber-level temperature and coupon-level formulation randomization | Factor- and contrast-specific assignment/error strata |
| **ED-06: deviations** | “Analyze as assigned” conflates preparation-policy performance with realized-material prediction | Register the estimand and retain both assigned and independently measured realized inputs |
| **ED-07: shared inputs** | Shared temperature or geometry is treated like circular target reuse | Distinguish target leakage, tautology, common causes and correlated measurement error |
| **ED-09: Prony fitting** | A fixed-\(\tau\) grid fitter must recover arbitrary generating \(\tau_i\) | Test response recovery and identifiable combinations; reserve parameter recovery for identifiable fixtures |
| **ED-18: markers** | Discriminating markers risk being treated as independent evidence | Use the joint measurement model and incremental information |
| **ED-19: indistinguishability** | Approximate pairwise indistinguishability is treated as an equivalence relation | Use a confusion graph or compatible hypothesis set |

For split plots specifically, multiple experimental-unit sizes and corresponding error terms are fundamental, as the NIST treatment makes explicit. [itl.nist.gov](https://www.itl.nist.gov/div898/handbook/pri/section5/pri55.htm?utm_source=chatgpt.com)

# 4. Governance rules that could obstruct honest progress

## 4.1 The outcome ratchet conflicts with evidence withdrawal

**Report: R02. Plan: INV-WEDGE-03.**

Once a stage has evaluated successfully, the ratchet removes its refusal outcomes from the allowed set.

But suppose its evidence is revoked. Correct behavior is now refusal or downgrade. The current ratchet makes that correction a regression.

**Proposed revision:** require continued evaluation only under an unchanged valid evidence context. A registered invalidation event changes the expected outcome.

Report **integrity** and **capability coverage** separately:

- Correct withdrawal: integrity passes; coverage falls.
- Continued use of revoked evidence: integrity fails.
- New refusal under unchanged valid evidence: regression fails.

A durable scientific system must be able to retract conclusions without treating truth maintenance as an implementation failure.

## 4.2 “Tightening is free” is statistically wrong

**Report: R04. Plan: CGR-05 and §48.13.**

For an honest system with

\[
K\sim\operatorname{Binomial}(500,0.01),
\]

accepting \(K\le11\) produces a false-rejection probability of approximately **0.52%**.

“Tightening” to \(K\le5\) raises that to approximately **38.4%**.

**Proposed revision:** every change to a statistical acceptance region requires requalification of its honest-pass and defect-detection operating characteristics. Numerical direction alone does not establish safety.

The same principle applies to deterministic tolerances: lowering a bound below justified numerical error makes a test less useful.

## 4.3 A measured miss is not scientific disproof

**Report: ED-21. Plan: §54.0 and KILL-RUNG-01.**

A superiority test with 80% power fails its continuation criterion 20% of the time under the specified beneficial alternative.

That failure may justify stopping investment. It does not establish that the benefit is absent.

**Proposed revision:** separate:

- Test disposition: `CriterionNotMet`.
- Scientific conclusion: inconclusive, bounded no-material-benefit evidence, or a witnessed counterexample.
- Portfolio action: continue, stop, shelve or reopen under specified conditions.

The existing distinction between scientific validity and investment utility should survive into the status vocabulary.

## 4.4 Immutable hashes need explicit interpretation migrations

**Report: ED-13. Plan: §30.8 and G-ID-90.**

The equivalence-class ID hashes the normalization version, then later rules require that same ID to remain unchanged after the version changes.

That is incompatible with ordinary content-addressed identity.

**Proposed revision:** retain immutable representation IDs and add explicit mappings between interpretations. Preserve specimen and measurement-event identities independently.

Mappings must allow **splits and merges**, because a corrected normalizer may discover that an old class wrongly merged different structures. A requirement that every upgrade preserve the class would make that repair impossible to represent honestly.

# 5. The most important engineering corrections

## 5.1 Persistent workers need persistent resource ownership

**Report: E01.**

The plan keeps workers warm across batches, but also assigns a cgroup per execution attempt and empties that group before the terminal receipt.

Those lifetimes conflict. Killing the attempt group destroys the warm worker; moving the worker between groups does not transfer previously allocated memory charges. Linux documents that memory ownership remains with the group that instantiated it. [The Linux Kernel documentation](https://docs.kernel.org/admin-guide/cgroup-v2.html?utm_source=chatgpt.com)

**Proposed revision:** introduce a worker-session or execution-group owner that outlives individual attempts. Attempts acquire explicit leases and record their resource deltas. Cross-lineage reuse, if supported, needs its own authorized service envelope.

## 5.2 Explicitly qualify the runtime profile

**Report: E03 and E13.**

At the observed drafting revision, Asupersync documents a native blocking-pool maximum of **512 threads** and **unbounded blocking admission by default**. This is visible in the [pinned builder source](https://github.com/Dicklesworthstone/asupersync/blob/9c64d5d890577de8d5ae414adf8250c14bc196bd/src/runtime/builder.rs).

That is not evidence that FrankenChemistry already uses those defaults. It is evidence that the factory’s unspecified configuration matters.

**Proposed revision:** attest a concrete runtime profile covering workers, blocking threads, queue counts and bytes, waiting submissions, timers, traces and shutdown behavior. Reserve control and terminalization capacity.

Also qualify the actual production scheduler and teardown paths. Lab replay alone cannot establish every OS-thread and shutdown property.

## 5.3 Recover committed results, regardless of whether an ACK arrived

**Report: E05–E07.**

A crash can occur after the head log is synchronized but before the caller receives acknowledgment.

The result is durably committed. The caller believes it was unacknowledged. Disk state cannot establish whether the ACK was delivered.

**Proposed revision:** call the log the **durably committed prefix**. A retry first resolves its idempotency key and returns an already committed authoritative result. It must not automatically re-execute every apparently unacknowledged job.

The log also needs explicit framing, torn-tail handling and recovery semantics. Bounded caller response must be distinguished from eventual durable finalization when storage stalls.

## 5.4 The specified Git CAS operation needs a worktree invariant

**Report: E10.**

The operation

`git update-ref refs/heads/main <candidate> <expected-base>`

updates the ref. It does not update a checked-out branch’s index and files. The disposable reproduction advanced HEAD while leaving the old worktree and a staged reverse change.

Git’s documented operation is a reference update with old-value verification. [git-update-ref Documentation](https://git-scm.com/docs/git-update-ref?utm_source=chatgpt.com)

**Proposed revision:** use a bare integration repository or require that the integration ref is never checked out in any worktree. Review and execution worktrees should be detached. Do not “repair” this with an unconditional reset that could destroy user work.

## 5.5 Correct the remaining execution and delivery predicates

The report includes concrete changes for all of these:

- **E02:** Cargo jobs, test-thread caps and timeouts do not enforce a hard aggregate RAM bound for builds.
- **E04:** CPU bandwidth quotas, instantaneous parallelism and kernel-task limits are different quantities.
- **E08:** Before/after source hashes do not establish a hermetic build.
- **E09:** Candidate-owned qualification code cannot be the sole authority certifying its own integration.
- **E11:** Cancel cannot pass an unfinished large frame on the same sequential input stream.
- **E12:** Timing invariance must be conditioned on completing the same scientific work; deadlines can legitimately change termination outcomes.
- **E14:** Restart reconciliation needs stable job identity, not a remembered numeric PID/PGID.
- **E15:** “Charged wall never exceeds the interval union” lets an always-zero accountant pass.
- **E16:** Added capacity preserves feasibility and can improve the optimum; it need not make every individual task start earlier.

These are focused repairs to the promised execution model. They preserve the safe Rust and DSR architecture.

# 6. Additional corrections retained in the full report

Several deserve attention even though they are less central to this summary:

| Area | Revision |
|---|---|
| Network topology | Exact cycle rank is \(E-V+C\), distinct from phantom-network elastic density; embedded periodic topology also needs more than adjacency |
| Reaction inventories | Species amounts change through reactions; element/charge closure and stoichiometric production replace unconditional species conservation |
| Spinodal evolution | A negative thermodynamic factor cannot simply become unregularized negative-\(D\) Fick evolution |
| Rare-event rates | A free-energy surface has no unique rate without dynamics, friction/diffusion, basin definitions and a physical clock |
| Hazard scaling | State exact response, survival and quantile identities, with nonisothermal and finite-growth limits |
| Temporal prognosis | Checkpoint marginals do not determine first-crossing probabilities; a joint path law or qualified direct event model is needed |
| Calibration status | No undercoverage alarm is not full distribution calibration; positive assessments need explicit scope and adequacy |
| Selected candidates | Qualification must identify selection episodes, candidate-frame laws, pool size and batch/rank estimands |
| Protocol schema | Measured-only protocols need optional execution bindings, not mandatory dummy kernels |
| Archive evidence | Qualify the evidence and acquisition mode; blanket “no new lab means no validation” language conflicts with the admitted archive route |
| Data rights | A noncommercial label cannot manufacture the release-specific authorization basis the plan itself requires |
| Assay lineage | Destructive assays can create useful extracts, residues and transformed specimens; they do not always end all material lineage |
| Gate registers | The planned specification compiler should resolve current differences among authoritative exits and summary tables |

The specification compiler is already in the plan. I am recommending that it become authoritative early enough to eliminate these contradictions, rather than adding another prose layer.

# 7. How I would raise the ambition

The full report develops eight extensions. The strongest direction is to make the system accumulate reusable scientific knowledge and choose interventions that change decisions.

## A. Compile a model into forward, inverse, experimental and certification operators

Extend A01 so a model declaration supplies its state variables, conserved quantities, potential, constraints, kinetics, transport frame, observation operator and discrepancy.

Derive the compatible forward residuals, likelihood, sensitivities and certificate obligations where possible.

The swelling error is a perfect demonstration case: stress and chemical potential should come from one constrained formulation, making it difficult for their pressure terms to drift apart.

This would turn the typed graph into an active consistency mechanism.

## B. Broaden the experiment action space

Let the planner choose among:

- Candidate assays.
- Deliberately unsuitable diagnostic formulations.
- Calibration standards and blanks.
- Repeated measurements.
- Exposure-order reversals.
- Destructive analyses with useful descendants.
- Additional structural measurements.
- No experiment.

An action’s value comes from its effect on all relevant decisions. A reference run that resolves a shared instrument bias may outperform ten more material assays.

This is one of the clearest ways to make the platform more useful with each experiment.

## C. Propose falsifiable model expansions

A05 already handles disagreement and missing mechanisms. Extend it from reporting “other mechanism” to proposing constrained model amendments.

For example: an added mobile reservoir, a surface/bulk distinction, a spatial gradient, a second kinetic channel or an evolving structural state.

Each amendment should:

1. Preserve conservation and dimensional consistency.
2. Explain a specific residual signature.
3. Predict an intervention that separates it from existing explanations.
4. Survive a newly held-out test.

That is a credible route toward automated scientific discovery without confusing a better fit with a discovered mechanism.

## D. Make manufacturing transfer operate on fields and regimes

Extend SRP/A03 so transfer across thickness, geometry, mixing and boundary conditions uses state fields and reaction–transport regimes.

Then connect the existing control annex to observations: update uncertain achieved state during processing and choose admissible temperature, ventilation or dwell adjustments.

The meaningful comparison is against schedule optimization and robust control under the same sensing, compute and material budgets.

This could make the system useful for manufacturing yield and process adaptation, beyond offline formulation ranking.

## E. Make identifiable sets and functionals first-class outputs

A unique parameter vector is often unnecessary and sometimes impossible.

The useful output may be:

- A band-limited modulus.
- A bounded recovery response.
- An admissible family of relaxation spectra.
- Recoverable latent capacity.
- A set of mechanisms consistent with the data.

Let the decision engine ask whether all compatible explanations lead to the same choice. If they do, further parameter identification may have little value. If they do not, choose the experiment that resolves the decision-relevant ambiguity.

This makes partial identification productive.

## F. Benchmark accumulated knowledge across episodes

A09 and A10 already provide the foundation. Add a longitudinal test: **after solving one task, does the system solve the next related task better, with fewer experiments, while remaining calibrated?**

Include:

- Supplier substitutions.
- New geometries.
- Changed measurement protocols.
- A missing mechanism.
- A revoked calibration.
- An informative but infeasible material.
- An unresolved feasibility problem.
- A genuinely certified impossible specification.

Compare accumulated learning with reset-between-episodes and independent-property baselines.

That would test the project’s intended compounding value directly.

# 8. Recommended revision order

I would organize the next revision into five coherent changes rather than 71 unrelated additions:

1. **Scientific semantics:** repair constrained thermodynamics, reference-state transformations, standard states, composition bounds, observation identities and claim types.
2. **Statistical and experimental semantics:** repair scoring targets, delayed outcomes, censoring, experimental units, diagnostic VOI, partial identification and stopping labels.
3. **Executable specification:** reconcile every affected prose rule, schema, gate, bead, glossary entry and emitted status through the planned compiler.
4. **Execution integrity:** close the worker/session, durable-commit, cancellation, resource-accounting, qualification and integration state machines.
5. **A complete discovery demonstration:** recipe and route → achieved state → protocol trace → noisy observation → compatible explanations → chosen intervention → independent confirmation.

The full scale ladder and research lanes can remain. The decisive milestone should be a joined scientific decision that demonstrates why the combined system is more useful than its components operated separately.

**The strongest version of FrankenChemistry is a system that can explain what remains unknown, identify the experiment that would matter most, revise its own conclusions when evidence changes, and carry each successful result into future design problems.** The current plan has much of that structure; the proposed revisions make its rules support that ambition consistently.
