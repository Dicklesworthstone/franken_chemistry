# FrankenChemistry: deep review and proposed revisions

**Reviewed:** the supplied v0.3 plan dated November 27, 2026. **Review date:** November 28, 2026.

**Source document:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, 10,456 lines and approximately 187,000 words. SHA-256: `c3a40944b50cdc26891a4d1e17106b62c2804dfada658cbaa54eb620d8edef1c`.

This is a proposed revision package. The original plan and the GitHub repositories were not changed.

The detailed register contains **99 proposed revisions and research extensions**: 23 scientific, 27 statistical/experimental, 14 data/identity, 25 architectural, and 10 larger product programs. This count includes policy choices and new capabilities; it is not a claim of 99 factual errors.

### Navigation

- [Executive judgment](#executive-judgment)
- [Scientific models and physical interpretation](#part-i--scientific-models-and-physical-interpretation)
- [Evidence, inference, and experimental design](#part-ii--evidence-inference-and-experimental-design)
- [Data, identity, and scientific interoperability](#part-iii--data-identity-and-scientific-interoperability)
- [Architecture, execution, and delivery](#part-iv--architecture-execution-and-delivery)
- [Ambitious product and research extensions](#part-v--ambitious-product-and-research-extensions)
- [Revision program](#part-vi--a-revision-program-that-increases-capability)
- [Concrete data leads](#part-vii--concrete-data-leads-and-acquisition-checks)
- [Recomputed examples and evidence limits](#part-viii--recomputed-examples-exact-corrections-and-source-limits)

## Executive judgment

The project's ambition is justified. Its strongest idea is the composition of materials models, experiment protocols, provenance, uncertainty, and explicit decision authority into one usable system. That can become substantially more valuable than another property predictor or simulator. The plan already understands many failure modes that ordinary scientific software leaves implicit.

The central revision is to make that composition scientifically complete. At present, the specification is stronger at describing what may be claimed than at supplying the joined causal models that turn a recipe and manufacturing process into the material whose behavior matters. Meanwhile, several restrictions meant to protect scientific integrity would reject valid endpoint evidence or permanently exclude future successful methods. Other safeguards confuse distinct mathematical guarantees. These are opportunities to raise the ambition and improve the foundations simultaneously.

I recommend treating the following as the central product promise:

> Given a material objective, controllable chemistry and processing choices, partial knowledge of the resulting material, and an experimental budget, FrankenChemistry constructs defensible candidate designs, predicts what specified tests will observe, identifies which uncertainties can change the decision, chooses informative experiments, and updates the design while preserving the provenance and actual scope of every claim.

That promise requires a causal process model, explicit measurement operators, selection-aware validation, and a route for independently validated whole pipelines to earn useful authority. Faster atomistic calculations and more elaborate refusal machinery alone cannot provide it.

## Scope, evidence, and confidence

The review used parallel full-text reads of the scientific, statistical, architecture, data, identity, governance, roadmap, and appendix sections, followed by crosschecks of interactions between them. It also inspected relevant GitHub manifests and implementation files, checked primary scientific and statistical sources, and independently recalculated selected numerical examples. The source-inspection table later in this report distinguishes the exact revisions inspected from historical revisions that were unavailable through the connector.

This is not a claim that every cited paper, local MOR artifact, proprietary standard, or repository implementation has been independently reproduced. The underlying MOR case files and many local evidence scripts were not attached. No complete Franken suite build or benchmark was executed for this review. Unavailable commits are reported as unavailable; they are not treated as fabricated or replaced silently with current HEAD. Proposed research capabilities are hypotheses with acceptance experiments, not claims of achieved accuracy.

Each detailed proposal supplies plan anchors, an explanation, a proposed revision, and a way to decide whether the revision works. Findings use four distinctions:

| Classification | Meaning |
|---|---|
| Defect or contradiction | A statement, calculation, invariant, or pair of requirements is demonstrably wrong or inconsistent. |
| Contract gap | An implementation can satisfy the written interface while computing, validating, or transmitting the wrong scientific object. |
| Policy revision | The current rule is possible and intentional, but unnecessarily excludes useful, honest work. |
| Ambitious extension | A capability worth building; its absence is not itself an error. |

The IDs are stable within this review: **S** for scientific models, **EP** for evidence/statistics, **AR** for architecture, **D** for data/identity, and **A** for larger product extensions. Related IDs identify different obligations in the same implementation workstream; they should not become duplicate systems or parallel ledgers.

## What should be preserved

The plan already contains important fixes. Reintroducing them as new criticisms would be misleading. Preserve:

- Method- and history-qualified properties, immutable specimen provenance, raw-data retention, and the distinction between physical and virtual experiments.
- The separation of PCM core and shell mass, feed and post-CO₂ composition, latent capacity and heat-transfer rate, surface flux and moving-front flux.
- The refusal of universal time–temperature superposition across multiphase/first-order-transition behavior, and retention of valid isothermal cards when a master curve fails.
- The distinction between instrumental tack, a modulus screen, and perceived feel.
- Fixed-sample versus sequential inference, retired holdouts after repairs, abstention denominators, dependence-aware counting, and joint grid multiplicity.
- Custodian-held blinded historical archives, which are already allowed. Diagnostic measurements of model-conditional candidates are also already allowed in §28.3; the conflicting broad summary restriction needs alignment.
- The existing exact-binomial power calculations and 59-unit zero-failure example, which reproduce. Their sampling interpretation needs refinement; their arithmetic does not need replacement.
- Native Rust ownership, explicit law consumers, source/version pinning, typed refusals, and ordinary positive controls as well as planted defects.

The goal is to make these foundations support more valid science and more powerful decisions.

## Highest-priority revision map

| Workstream | Principal IDs | Why it matters | First concrete result |
|---|---|---|---|
| Complete recipe/process → material state | S01, A01, A03 | The permitted optimizer actions currently stop at missing achieved-state edges. | A reduced cure/blow/heat/mass model joined to the foam observables. |
| Correct empirical authority | EP-01–03, S22 | A population score is not an optimizer-selected-point guarantee; endpoint validation can be stronger than its intermediate parameters. | Operation-specific grants and a frozen-pipeline endpoint admission path. |
| Correct physical handoffs | S02–04, S08, S20 | Equal units do not make shear/Young moduli, tracer/chemical diffusivity, or reference/kinetic barriers interchangeable. | Semantic slot contracts with explicit conversion laws. |
| Repair thermal flagship claims | S06–07 | The remaining Stefan interpretation and recharge inequality can lead to wrong product conclusions. | Correct initial/boundary-conditioned thermal scenarios and operating-window tasks. |
| Model real material memory | S05, S09–12, S15 | Transport, physical aging, finite strain, multiple phases, and stochastic crystallization determine the actual histories. | State owners and declared domains, with progressively richer providers. |
| Correct evidence gates | EP-05–10, EP-20 | A gate can be perfectly implemented and still test a false theorem or the wrong error event. | Typed gate kinds, correct controls, and operating-characteristic tests. |
| Preserve joint uncertainty | EP-04, EP-11, D01, D03 | Shared sources, denominators, and metadata losses change inference. | A joint uncertainty graph and sealed composite scientific artifacts. |
| Make laboratory evidence usable | EP-07, EP-21–22, EP-27, D09, D11–14 | Authentication does not replace metrology, experimental design, observability, or real import semantics. | Randomized/block-aware study schema and measurement-model lineage. |
| Make runtime guarantees true | AR section | Sampling RSS, hashing timing, and relying on pre-push hooks do not implement their advertised contracts. | OS-contained jobs, separate result/attempt identities, durable ACK, and DSR-controlled promotion. |
| Unlock discovery beyond fixed ceilings | EP-16–19, EP-23–25, A02, A04–10 | Closed vocabularies and permanent prohibitions can make successful new science unusable. | Governed extension paths, decision-focused experiments, synthesis/architecture design, and whole-system discovery benchmarks. |

## The central contract change

The current design overloads a few fields with several meanings. Preserve the existing content-addressed infrastructure, but make the following questions independently answerable:

| Question | Contract that should answer it |
|---|---|
| What encoded record, chemical interpretation, and physical specimen are involved? | Separate record/equivalence/specimen/knowledge-revision identities. |
| What mathematical object was computed, under which assumptions? | Quantity semantics, model and reference-state identity, domain, numerical enclosure/error, and assumption set. |
| What physical observation supports it? | Acquisition origin, measurement operator, corrections, calibration, uncertainty, and specimen history. |
| What empirical behavior has been demonstrated? | Frozen pipeline, endpoint/loss, population and sampling design, selection policy, confidence, and validation evidence. |
| What decision may use it? | A particular operation grant: ranking at a supported separation, contrast for an allowed edit, or threshold at a specified margin and risk. |
| What uncertainty is shared with other claims? | Named error sources, joint samples/covariance/ambiguity sets, and transformations. |
| How can it be replayed or executed? | Scientific result identity, numerical/reproducibility profile, execution attempt, resource envelope, and dependency closure. |
| How may its evidence be used or shared? | Purpose-specific access/use/redistribution rights, independent of scientific quality. |

This is a normalization of the plan's existing ideas. It does not require a second provenance database or an all-purpose theorem prover. The value is in preventing one field—such as `Verified`, `AbsoluteThreshold`, `Measured`, or a deterministic class—from silently doing several incompatible jobs.

### Proposed normative replacement for the evidence rule

> **Compositional use:** Without independent endpoint evidence, a derived claim inherits only the uses justified by its load-bearing inputs, transformations, and joint uncertainty. No composition may manufacture a physical observation or empirical validation.
>
> **Endpoint use:** A frozen complete pipeline may independently earn an operation-scoped grant for a declared endpoint, population, selection policy, protocol, and risk target. This grant applies only to that endpoint and pipeline. It does not upgrade intermediate quantities, change their origins, establish mechanism truth, or make an estimated result exact.
>
> **Selection scope:** A marginal empirical score authorizes only the scope actually established. Geometric containment in a regime is necessary where declared, but does not establish conditional or optimizer-selected-point validity. Stronger use requires its own evidence or explicit assumptions.
>
> **Future methods:** Current permission ceilings describe current evidence and policy. A documented policy amendment and independent admission route may authorize a stronger future provider. No method family is permanently excluded solely by its name.

### Proposed normative replacement for the measurement-origin rule

> An operation involving computation does not erase the physical origin of its raw measurements. Acquisition, instrument correction, observable extraction, constitutive fitting, latent-state inference, and forward prediction have distinct transformation roles and immutable provenance. Measured-derived observations may be curated when their measurement model and uncertainty are retained. Fitted laws remain calibrated models; their predictions are never relabeled observations. The existence of a run or fit receipt is not itself a prohibition on storing a scientifically legitimate derived measurement.

### Proposed normative replacement for campaign stopping

> A campaign declares whether it seeks complete characterization or a particular decision. A decision campaign may stop with unresolved cells when further evidence has insufficient expected or robustly bounded decision value. Every refusal returns a truthful evidence-action plan or an explicit absence of a known identifying action; it need not invent a single guaranteed deciding measurement.

These three replacements remove major logical bottlenecks while retaining the plan's strict provenance and anti-laundering requirements.

---


## Part I — Scientific models and physical interpretation

### S01 — Make process-to-structure prediction a first-class scientific program

**Type / priority / confidence:** contract gap and ambitious extension; highest scientific priority; high confidence.

**Anchors:** §15.1 (conversion declared, no cure kinetics); §19.2–19.3 (UA-07 and no local rate algebra); §31.3 (achieved conversion, density, open-cell fraction and cell size are outputs, never optimizer actions); §38.2 stage 2 (explicitly no foaming-process model); §§39.4–39.5 (causal middle absent).

**Problem:** The plan correctly forbids an optimizer from setting achieved morphology, but the proposed default forward model cannot predict it from the permitted actions. A recipe change therefore reaches a missing process→state edge. Measured morphology and conversion can support retrospective analysis; they do not support prospective optimization of water level, catalyst, surfactant, mold, venting, or cure history. This is the central capability gap, more consequential than whether an all-atom trajectory is faster.

**Scope qualification:** Existing partial hooks must be acknowledged: §23.3's rheometer can use expressible integer-order cure kinetics through the bridge; §26.3–26.4 includes route cards, process knobs and a control annex; SRM-CG predicts microphase morphology; UA-07 explicitly requests broader cure forms. The omission is a specified, executable *joined process→achieved-state model* covering the permitted foam/manufacturing actions, not an absence of all process modeling or an absence of intent to add cure kinetics.

**Proposed revision:** Add an explicit `ProcessModel` family whose first implementation is a reduced reactor/film/foam model and whose later implementation consumes continuum owners. Its outputs should include conversion fields, temperature/exotherm, evolving viscosity, gas generation, gas fraction, cell-number/size moments, gel/vitrification events, residual solvent, and morphology uncertainty. Inputs must be executable process actions with boundary conditions. Start with zero- or one-dimensional cure/blow/heat/mass balances; add population balance and then mold geometry. Distinguish a model-conditioned hypothetical morphology query from a manufacturable recipe prediction. Route constitutive ownership upstream as intended, but add a bounded integration path and measurable deadline for unblocking the core equations.

**Rationale:** There is primary proof of concept for coupling PU polymerization/blowing kinetics, energy balance and bubble population balances; the proposed native implementation need not reproduce a large CFD code to gain useful causal structure. Such a model also makes synthesis failures and achievable-process regions observable rather than allowing them to disappear before the optimizer sees them.

**Acceptance:** Hold out manufacturing routes as well as formulations; predict rise/exotherm/conversion and measured cell/density summaries; compare with a formulation-only baseline. Require conservation across CO₂ loss, solvent removal and shrinkage. A process action must change achieved state through this model, with uncertainty, or explicitly remain hypothetical.

**Primary sources:** Karimi and Marchisio, 2015, DOI [source](https://doi.org/10.1002/mats.201500014); PUFoam, 2017, DOI [source](https://doi.org/10.1016/j.cpc.2017.03.010). These establish modeling feasibility, not that their performance transfers to these formulations.

### S02 — Crosslinked-network uptake needs elastic swelling thermodynamics

**Type / priority / confidence:** substantive contract gap; highest; high.

**Anchors:** §16.4, §19.3 (Flory–Huggins with chain-length asymmetry proposed for swelling/miscibility), §36.5 (GAB or FH isotherm), §39.5 item 4 (small-molecule uptake in a crosslinked network).

**Problem:** Adding Flory–Huggins mixing entropy does not complete a crosslinked coating's uptake model. The network's elastic free energy opposes swelling; a substrate constrains deformation and alters chemical potential. Equal composition and solvent affinity with different crosslink density or mechanical constraint can give different uptake and stress. The plan names no Flory–Rehner or equivalent elastic swelling free-energy coupling anywhere.

**Proposed revision:** Extend UA-08 to a family of coupled mixing–network free energies, with an explicit deformation/reference-volume convention. Use `psi = psi_mix(c,T) + psi_network(F,c,T) + psi_interface` as the extensible contract; chemical potential and stress are derivatives of the same potential. First offer homogeneous free swelling and later a substrate-constrained film with spatial transport. Keep empirical measured sorption as an admitted provider, but do not label a pure FH liquid mixture as a crosslinked-network swelling model.

**Rationale:** The relevant equilibrium is equality of solvent chemical potentials including elastic work, not only a partition coefficient derived from a solubility parameter. This is especially valuable for the coating flagship because the same coupling predicts swelling stress, thickness change, adhesion risk and mobility changes.

**Acceptance:** Recover the uncrosslinked mixture limit and the elastic dry-network limit; compare free versus laterally constrained swelling on the same chemistry; check energy dissipation and total mass; predict a held-out crosslink-density series.

**Primary sources:** Hong et al., *A theory of coupled diffusion and large deformation in polymeric gels*, 2008, [source](https://doi.org/10.1016/j.jmps.2007.11.010); multicomponent Flory–Rehner derivation, [source](https://doi.org/10.1021/acs.jpcb.7b02194). Transfer from gels to a particular PU coating remains a model hypothesis.

### S03 — Do not wire MD self-diffusion directly into a Fick transport coefficient

**Type / priority / confidence:** contract gap with potential order-of-magnitude consequences; highest; high.

**Anchors:** §12.2 W3, §16.4, §17.1 Analysis, §17.5, Appendix E.13.

**Problem:** MSD gives a tracer/self-diffusion coefficient. The Fick coefficient governing uptake or migration in a nonideal mixture is a collective/chemical transport coefficient, generally involving a thermodynamic factor and cross correlations. The plan's single `diffusivity` slot permits these different objects to be interchanged because they share units. The distinction becomes more important at finite migrant loading and near demixing, precisely the conditions relevant to softening and exudation.

**Proposed revision:** Introduce `DiffusionKind` (self/tracer, Maxwell–Stefan, Onsager, Fick/mutual), composition and frame/basis metadata, and a registered conversion/closure. A self-D provider may fill a dilute transport slot only under an explicit dilute-limit approximation with its own discrepancy. Finite-concentration transfer needs the thermodynamic factor or a calibrated collective model. Keep D(T,c,state), not only D(T), available in the schema.

**Rationale:** Matching dimensions does not establish physical interchangeability. In the simple scalar setting one encounters `D_Fick = mobility × thermodynamic_factor`; the precise factors depend on the chosen flux frame and concentration variables. A nonideal free-energy model can even produce uphill diffusion, which a universally positive constant Fick D cannot express.

**Acceptance:** Ideal dilute limit agrees; a nonideal mixture test distinguishes equal self-D with different transport D; a multicomponent case preserves mass and frame invariance. Admission must compare the actual downstream uptake observable, not solely an MSD slope.

**Primary source:** *Entropy scaling for diffusion coefficients in fluid mixtures*, [source](https://www.nature.com/articles/s41467-025-57780-z). For finite-size correction, Yeh & Hummer, [source](https://doi.org/10.1021/jp0477147). Their correction concerns a specific hydrodynamic periodic-cell setting; require a justified viscosity and geometry rather than treating its percentage as universal in a crosslinked or non-Newtonian matrix.

### S04 — Turn the sol fraction into a species-resolved transport source

**Type / priority / confidence:** contract gap; high; high.

**Anchors:** §12.2 `source_sol_fraction`; §15.2 sol recursion; §16.4 source is `w_sol(p,p_s)`; Appendix E.13.

**Problem:** A scalar total sol fraction does not determine a migration source. Two networks can have identical `w_sol` but very different mobile species, molecular weights, diffusivities, solubility, volatility and surface partitioning. Unreacted polyol, soluble network fragments, intentional plasticizer and slip additive are different source populations. The plan properly gives `PolymerSpec` an MWD artifact, but does not carry the corresponding soluble-fragment distribution into this handoff.

**Proposed revision:** Add a `MobileSpeciesInventory` (explicit species or validated bins over molecular mass/chemistry) with conserved masses, origin tags, D/chemical-potential providers and boundary behavior. Network/scission models emit that inventory or an underidentified set consistent with total `w_sol`; the latter propagates to a range of fluxes. Separate chemical sol fraction from solvent- and protocol-dependent extractables.

**Rationale:** The migration timescale scales as L²/D. A single total mass cannot determine it when D varies strongly across the soluble population. The output can still be useful before full identification: compute extremal accumulation over the admissible composition set and identify which chemical assay most shrinks it.

**Acceptance:** Two equal-`w_sol` fixtures with distinct mobile distributions produce distinct fluxes. Every constituent conserves mass across bulk, surface, wiped material and external reservoirs. In Appendix E.13 define whether c is kg/m³ or mass fraction: if it is mass fraction, J needs the density factor (and changing-density transport must be conservative).

### S05 — Migrant uptake is not intrinsically irreversible or nonvolatile

**Type / priority / confidence:** definite scientific contradiction; high; high.

**Anchors:** §39.2 states network and nonvolatile migrant are irreversible; its `migrant` schema explicitly lists ethanol and IPA; the table labels migrant uptake “No (non-volatile)” under reversibility. §39.6 also includes wiping, extraction and additive depletion.

**Proposed revision:** Replace “irreversible migrant state” with species inventories and transition mechanisms. Reversible sorption/desorption, evaporation, extraction, irreversible reaction, binding and persistent residue must be distinct. Volatility is a property of a species and its boundary conditions; it is not the definition of reversibility. A nonvolatile molecule can desorb into a liquid or be removed by wiping. A volatile solvent can leave an irreversible change after extraction or chemical damage.

**Acceptance:** An ethanol/IPA exposure-and-dry fixture can lose solvent mass without erasing irreversible damage; an oil/wipe fixture transfers mass to a wipe reservoir; a sealed no-reaction fixture conserves and reversibly repartitions its migrant.

**Why right:** This follows directly from the material balances and from the plan's own listed species and protocols. It does not require assuming any specific rate for a PU film.

### S06 — Keep the one-phase Stefan oracle out of universal surface-flux claims

**Type / priority / confidence:** definite physics overstatement; high; high.

**Anchors:** §16.3 (lines approximately 2054–2074), §38.1, Appendix E.12.

**Problem:** R2 correctly separates surface heat flux from flux reaching the moving melt front. However, §16.3 still says sensible heating of foam initially at ambient “lowers the flux further” relative to the one-phase Neumann case initially at Tm, and §38.1 treats a measured session flux outside the Neumann band as a falsifier. Initially colder material can absorb *more total surface heat* while its melt front advances more slowly. It is not bounded above by the initially-at-Tm latent-only case.

**Proposed revision:** Label GF-11 a manufactured one-phase verification case under its exact initial/boundary assumptions. Treat its numbers as a scenario, not a general favorable surface-flux envelope. Report separately total absorbed surface heat, sensible storage, latent uptake, and heat passed through the rear boundary. Derive a model-conditioned product envelope from the actual initial temperature field, finite skin analog, contact resistance, loaded geometry and cooling history.

**Derivation:** In the one-phase similarity solution, surface flux is proportional to `1/erf(lambda)`. A cold solid introduces an additional sensible sink and reduces front advance; the liquid-side flux need not fall. In a two-phase problem the Stefan condition is a flux *difference*: latent front power equals incoming liquid-side power minus power conducted into the colder solid. The plan already writes that correct jump in E.12; the prose should respect it.

**Acceptance:** A two-phase test with initially subcooled solid must simultaneously allow greater total surface absorption and smaller melt depth. Energy closure must reconcile all four ledgers, and changing the extraction point must fail a dedicated fixture.

**Recomputed counterexample:** With the plan's k=0.035 W/(m K), rho cp=75,000 J/(m³ K), cp=1,500 J/(kg K), composite latent heat=60,000 J/kg, and hot boundary 4 K above Tm, assuming equal solid/liquid thermal properties, the two-phase similarity equation is `0.1 exp(-lambda²)/erf(lambda) - Ste_s exp(-lambda²)/erfc(lambda) = sqrt(pi) lambda`. Initially at Tm gives lambda=0.220016, surface flux=473.263/sqrt(t), latent-front power=450.899/sqrt(t) W/m². Starting 8 K below Tm gives lambda=0.164309, surface flux=629.255/sqrt(t), latent-front power=336.734/sqrt(t) W/m². Thus surface absorption increases by about 33% while latent uptake falls by about 25%. This was recomputed with a bisection solve of the displayed equation; it is a controlled mathematical counterexample, not a proposed real-foam measurement.

### S07 — Reverse the recharge counter-requirement's melting inequality

**Type / priority / confidence:** definite defect; high; very high.

**Anchor:** §38.5, `TASK-J-A-02-01 recharge` row, counter-requirement “Melting onset above skin-analog temperature.”

**Problem:** A PCM whose melting onset is above the maximum driving contact temperature cannot deliver the intended skin-driven latent absorption. The counter-requirement eliminates the useful operating window.

**Proposed replacement:** Require a charge/recharge operating window: sufficient melt fraction must become accessible below the maximum *actual interface* temperature with a declared heat-transfer margin, and sufficient crystallization must occur at the return ambient within the allowed rest time. Use the full melting range/enthalpy and induction-time distribution; one onset inequality is insufficient.

**Acceptance:** A 40 °C melting PCM under a 34 °C skin analog fails latent uptake; a suitable lower-melting PCM passes only if the recharge protocol also restores the required capacity. This is a semantic unit test of the task, independent of any solver.

### S08 — Disambiguate shear plateau, tensile modulus, and equilibrium modulus at the slot boundary

**Type / priority / confidence:** serious interface underspecification; high; high.

**Anchors:** §12.2 maps SR1b `G_N bracket` to `GeneralizedMaxwell::e_inf`; §15.2 defines G and explicitly cautions E=3G; §20's consumer takes E_j and E_infinity.

**Problem:** A shear plateau G has the same units as Young's modulus E, but is not E. A finite-frequency entanglement plateau is also not necessarily the infinite-time equilibrium modulus E_infinity. The current consumer-slot row encourages both substitutions. The text's caution about E=3G does not make the slot type safe.

**Proposed revision:** Make mechanical measure, deformation mode, volumetric basis, frequency/time limit, and equilibrium/plateau status part of each slot's semantic type. Register a conversion to E only when its constitutive assumptions and bulk response are specified. Distinguish permanent-network modulus from temporary entanglement contributions; place relaxing contributions in spectral branches unless the trapping model establishes a permanent contribution. For compressible viscoelastic materials prefer K*(omega) and G*(omega), deriving E* consistently.

**Rationale:** Even in an isotropic elastic material E=2G(1+nu). In linear viscoelasticity, frequency-dependent bulk and shear responses can imply a complex, frequency-dependent Poisson ratio. An authored constant real nu is a model assumption, not a unit conversion.

**Acceptance:** A pure elastic incompressible fixture gives E=3G; a compressible fixture gives the declared relation; a melt with finite entanglement plateau and zero equilibrium modulus must not inherit a nonzero `e_inf`; changing reference versus current volume preserves energy and mass.

### S09 — Do not use linear Prony compression recovery as a product model at 25–90% foam strain

**Type / priority / confidence:** domain gap; high; high.

**Anchors:** §38.2 stage 8; §38.6 PROT-CS-04; §38.6 cites D3574's 90% compression; §36.4 rescales GF-03 to strains 0.25, 0.50, 0.90. §20 already lists a finite-strain visco-hyperelastic owner.

**Problem:** The GF-03 standard-linear-solid calculation is a valuable code oracle. At 90% compression, stretch is 0.1; infinitesimal-strain linear viscoelasticity is not a quantitative constitutive model for a cellular foam with buckling, densification, changing contact and possible gas flow. Labeling it “physical-only” distinguishes chemical damage but does not repair the deformation-domain error.

**Scope qualification:** Preserve §36.4's exact reporting identity `CS_orig = CS_defl × epsilon` and its synthetic examples. That algebra is correct at any stated compression and does not itself claim that GF-03 describes real foam. The criticism applies only if the linear model is used as a quantitative *material-response predictor* at high strain. A separately validated empirical surrogate for a fixed high-strain protocol is possible, but its authority would come from that protocol-specific validation rather than linear-continuum validity or the reporting-basis identity.

**Proposed revision:** Keep GF-03 as a small-strain verification fixture. Put a strain-domain gate on all product readouts, and use the finite-strain cellular/viscoelastic adapter for substantial compression. Separate geometric nonlinearity, reversible cell instability, pneumatic response and irreversible damage. Structural damage may remain unmodeled initially, but the admitted reversible model must cover the actual deformation and test geometry.

**Acceptance:** Recover the linear oracle as strain→0; reproduce load–unload and recovery at multiple held-out compression levels; identify the admitted maximum strain. An out-of-range 90% request must never produce an apparently quantitative Prony product estimate.

### S10 — Add physical aging as structural state, separate from chemical scission

**Type / priority / confidence:** omission and ambitious extension; high; high.

**Anchors:** §9 state doctrine; §39.2 water/network/migrant/surface state; §20 temperature shifts; §38 recovery. Whole-document search found no physical-aging/fictive-temperature/structural-relaxation model.

**Problem:** Ordered histories are necessary, but the state transition model also needs memory of nonequilibrium glass structure where relevant. Equal composition, water and scission state can yield different relaxation spectra after different sub-Tg storage histories. The plan currently emphasizes chemical aging, water plasticization and reversible viscoelastic recovery, leaving this mechanism without a state owner.

**Proposed revision:** Add an optional structural state (fictive temperature or an explicitly identified structural-relaxation spectrum) to glass-containing material families. Couple it to mobility and response through a measured model, with rejuvenation/annealing actions. It should be hypothesis-driven and per-family, not imposed on every material. This enables useful deliberate programming of recovery behavior as well as correct attribution of aging.

**Acceptance:** Same recipe and chemical markers, different thermal histories, then a common readout must permit different predictions. Test rejuvenation and a held-out aging time; use chemical markers to separate physical and chemical changes.

**Primary source:** Choi et al., *Effect of physical aging on the shape-memory behavior of amorphous networks*, [source](https://doi.org/10.1016/j.polymer.2012.03.066). This is an experimental and modeling demonstration in a particular network family, not evidence of a numerical effect size in the proposed PU.

### S11 — Preserve an upgrade path beyond single-master-curve rheology

**Type / priority / confidence:** ambition-expanding architecture revision; high; high.

**Anchors:** §15.3 plateau premise; §20.3 through-Tg refusal; §36.1 two-Tg/TTS refusal; §39.1 the actual coating has two transitions.

**Assessment:** The current refusal of a single global master curve for thermorheologically complex material is sound. But a permanent endpoint at refusal leaves the actual soft-touch example outside the central model.

**Proposed revision:** Add a measured multiphase response surface or phase-specific relaxation model: separate soft and hard contributions, distinct shift factors and morphology coupling, with state-dependent interpolation over (frequency, temperature, moisture, composition). A registered two-phase constitutive provider can consume local network predictions without pretending the whole film is one rubbery plateau. Start with admissible interpolation of isothermal measurements, then physics-guided extrapolation after validation.

**Acceptance:** Demonstrate a synthetic two-relaxation-family case that fails global TTS yet is predicted at held-out temperatures by the richer model; preserve causality, passivity and uncertainty. The two-Tg observation is a signal to choose a richer model, not a permanent ceiling on useful computation.

### S12 — Model PCM recharge as a population of stochastic nucleation and growth histories

**Type / priority / confidence:** substantive extension; high; high on mechanism, medium on proposed product benefit.

**Anchors:** §18.4; §20.1 crystal-fraction composite; §38.3 induction-time distribution already requested; §38.6 cooling and hold protocol.

**Problem:** The plan asks for a distribution of induction times but the main handoff is one Nakamura rate and one deterministic crystal fraction. That can fit a bulk curve but may miss capsule-size-dependent recharge, noncrystallizing tails, nucleant heterogeneity, and multiple crystal/rotator transitions. Phase field is useful for spatial growth, but is not automatically a nucleation-population model.

**Proposed revision:** Add capsule populations indexed by size, core composition, shell state and nucleant state; distinguish stochastic nucleation hazard from growth after nucleation. A simple starting law is survival `S(t|R)=exp(-integral lambda(T(s),R,history) ds)`, with volume/surface contributions where justified. Integrate each population's enthalpy and growth. Admit a scalar deterministic reduction when it reproduces the population response for the task. Preserve multiple phase states where the measured core requires them.

**Acceptance:** Held-out size and cooling/rest protocols, induction-time distribution calibration, recovered latent fraction, cycle-to-cycle correlations, and energy conservation. Infer parameters from repeated cooling/hold cycles, not a single DSC onset.

**Primary sources:** Zhang et al., [source](https://doi.org/10.1016/j.jcis.2004.08.046) documents multiple transitions and size/nucleant effects in encapsulated n-alkanes; *Forced convective heat transfer in supercooled phase-change material suspensions with stochastic crystallization*, [source](https://www.sciencedirect.com/science/article/abs/pii/S0140700710000927) supplies a direct PCM stochastic-model precedent. The proposed hazard schema is our design inference.

### S13 — Treat manufacturing geometry and loading as co-design variables

**Type / priority / confidence:** ambitious extension; high; high.

**Anchors:** §16.3 already suggests a thin PCM-rich contact layer; §38.4 already requires loaded properties; §37.6 thermal-interface-pad example.

**Proposed revision:** Extend `CandidateDesign` with a reusable material-architecture graph: layer thicknesses, capsule distributions, graded loading, anisotropic conductive pathways, interfaces and process-compatible geometry. Reuse thermal and mechanical owners and register tensor-valued conductivity/elasticity slots. Optimize geometry jointly with chemistry, with manufacture and mass constraints. Couple deformation to contact area, thickness, apparent density and conductivity rather than evaluating a fixed unloaded coupon.

**Why useful:** For a conduction-limited PCM foam, redistributing the same PCM inventory can dominate changing the molecule. Thin rich layers or graded structures are already suggested in prose; the representation should make them actual optimizer actions. This also strengthens transfer to interface pads, adhesives, insulation and composites.

**Acceptance:** Compare equal-mass/equal-latent-capacity uniform and layered designs; predict both thermal and mechanical tradeoffs; impose common contact/load boundaries and raw-material budget. Validate interface resistance rather than silently absorbing it into bulk k.

### S14 — Add a genuine normal-adhesion and debonding research lane

**Type / priority / confidence:** ambitious extension; high; high on need, model performance unproven.

**Anchors:** §16.5 correctly refuses tack-by-modulus; §39.5 item 6 says JKR excludes rate-dependent adhesion and lists “none filed” for an upstream ask; §39.8 restricts the final product to four outputs.

**Proposed revision:** Retain probe tack as the acceptance endpoint, but add an explicit normal-adhesion consumer and a rate-dependent cohesive/viscoelastic debonding lane. Inputs include work of adhesion or traction law, roughness/contact fraction, film/substrate geometry, bulk response, surface liquid state and debond rate. Develop cavitation/fibrillation or failure-mode branches only where supported. Start by identifying a reduced law from force–displacement curves, then test predictive transfer across thickness, speed, dwell and surface chemistry.

**Rationale:** A modulus screen cannot carry the product objective; a research program that models the force–displacement endpoint can. The plan already collects most necessary axes but permanently leaves the relevant law absent. Surface microscopy or imaging would give discriminating observations beyond a scalar maximum stress/work.

**Acceptance:** Equal-bulk-modulus specimens with different surfaces must produce different tack; held-out speed/thickness/counterface tests; energy and dissipation closure. Never promote instrumental adhesion to perceived haptics without its own endpoint transfer study.

**Primary source:** Lakrout, Sergot & Creton, *Direct Observation of Cavitation and Fibrillation in a Probe Tack Experiment on Model Acrylic Pressure-Sensitive-Adhesives*, [source](https://doi.org/10.1080/00218469908017233). This is mechanism evidence in model acrylic adhesives; PU transfer is explicitly a hypothesis.

### S15 — A measured surface state deserves an evolvable surface model

**Type / priority / confidence:** ambitious extension; medium-high; high.

**Anchors:** §39.2 surface measured-only; §39.6 burnishing/slip-additive depletion/bloom; §39.7 PROT-SURF-01.

**Proposed revision:** Define a surface-state transition interface now, even if its initial provider is empirical: roughness spectrum or validated reduced summary, coverage of specific additives, surface liquid inventory, surface energy and contamination. Add measured transition cards for rub/wipe/aging protocols; later couple them to transport and mechanics. Treat friction and normal adhesion as different observables with shared but nonidentical dependencies. Include trace acquisition on surface area scales relevant to real contact.

**Rationale:** Calling the surface “not a fourth modeled variable” is bookkeeping, not physics. Surface evolution is one of the plan's own leading alternatives to bulk scission. Making it a future model enables useful predictions even if the G′→tack bet fails.

**Acceptance:** Predict held-out wipe/rub counts and their surface measurements before attempting tack transfer. Separate additive migration to the surface from additive removal, and conserve any tracked mass.

### S16 — Broaden the group-contribution interface beyond a heavy-atom partition

**Type / priority / confidence:** method contract gap; medium-high; high.

**Anchors:** §14.1 insists every heavy atom belongs to exactly one group; the same engine is meant to cover Bicerano-type methods, Hansen components and QSPR descriptors.

**Problem:** Exact nonoverlapping atom coverage is appropriate for some first-order additive group schemes. It is not a universal descriptor model. Connectivity indices, ring/backbone effects, second-order interaction corrections and overlapping substructures can be legitimate parts of a published method. A universal partition rule either refuses supported chemistry or silently omits a correction term.

**Proposed revision:** Give each method card a typed descriptor algebra: base atom partition where required, declared correction terms, connectivity/path descriptors, and precedence/overlap rules. Atom coverage checks apply to the base partition, while correction completeness has its own audit. Record descriptor traces so a user can inspect why a prediction changed.

**Acceptance:** Include isomers with equal first-order group counts but different source-prescribed corrections; permutation invariance remains required. Reproduce source examples using all required terms, not merely a fitted test-set aggregate statistic.

**Primary sources:** *A computational molecular design framework for crosslinked polymer networks*, [source](https://pmc.ncbi.nlm.nih.gov/articles/PMC3726313/); *Computer-aided polymer design using group contribution plus property models*, [source](https://www.sciencedirect.com/science/article/pii/S0098135408001944).

### S17 — Bind the charge model and exact conventions to the force-field identity

**Type / priority / confidence:** contract gap plus numerical erratum; high; high.

**Anchors:** §17.1 OpenFF-style 1–4 factor `0.8333`; §17.2 QM-free library/QEq charge alternatives; §18.1 quantum charges/torsion refits.

**Problem:** A force field is an ensemble of jointly selected parameter conventions, not an independent Lennard–Jones table plus arbitrary charges. A generic QEq substitute is a different model from the intended Sage charge assignment. The explicit 0.8333 shorthand also differs from the official Sage 0.8333333333 by about 4×10^-5 relatively, already larger than the plan's 10^-6 energy/force parity target in a system dominated by a 1–4 electrostatic interaction.

**Proposed revision:** ForceFieldRef binds charge-generation method/version, conformer policy, combining rules, exclusions, exact numeric scale values, units, cutoff and long-range conventions. A different charge provider produces a distinct force-field variant requiring its own calibration/admission. Preserve source decimal precision rather than transcribing 0.8333 into executable fixtures.

**Acceptance:** A four-atom charged chain isolates 1–4 scaling; compare on the exact official decimal convention. Charge variants have distinct identities and cannot reuse the parent variant's validation automatically. Test total charge and symmetry without assuming they prove physical transferability.

**Official sources:** OpenFF FAQ [source](https://docs.openforcefield.org/en/latest/faq.html); SMIRNOFF standard [source](https://openforcefield.github.io/standards/standards/smirnoff/); Sage 2.2.1 source [source](https://github.com/openforcefield/openff-forcefields/blob/main/openforcefields/offxml/openff-2.2.1.offxml). The FAQ explicitly describes AM1-BCC toolkit-dependent variants, which should be pinned.

### S18 — Verify NVT/NPT ensemble distributions, not only NVE energy drift

**Type / priority / confidence:** verification gap; high; high.

**Anchor:** §17.1 thermostat/barostat row lists Bussi CSVR, Langevin, MC barostat, stochastic cell rescaling and Parrinello–Rahman, with “NVE drift bound per ns” as verification.

**Problem:** An NVE test cannot validate a thermostat or barostat because those operators are absent from NVE. A deterministic thermostat can produce a stable average temperature but the wrong kinetic-energy distribution. A barostat can sample the wrong volume distribution if its Jacobian or acceptance rule is wrong while energy routines remain exact.

**Proposed revision:** Separate integrator/force verification from ensemble-sampler verification. For each sampler include analytically known harmonic/ideal-gas distributions, kinetic-energy variance, configurational sampling, volume/pressure statistics, detailed balance where appropriate, and timestep bias studies. Use distributional tolerances and powered stochastic tests rather than an exact-seed trajectory comparison as evidence of ensemble correctness.

**Acceptance:** Plant a thermostat that rescales to the exact target temperature every step (wrong fluctuations); plant an MC volume move omitting its Jacobian; both must fail. Keep NVE drift and second-order convergence as valuable independent tests of the Hamiltonian/integrator path.

**Rationale:** The target invariant distribution is the mathematical specification of NVT/NPT. Correct force derivatives and reproducible random streams do not imply it.

### S19 — Avoid bias when realizing abstract network graphs in 3-D

**Type / priority / confidence:** contract gap; medium-high; high.

**Anchor:** §17.1 network builder: integer kMC topology, embedding, bond formation by distance criterion, built-cell `w_sol` and `nu_e` inside the abstract model's kMC confidence interval.

**Problem:** It is unclear whether the topology is fixed before embedding or whether distance-based bonding changes it. Conditioning acceptance on a few summary statistics can yield a biased ensemble even if all builds pass the summary check. It does not ensure correct loop-size distribution, spatial heterogeneity, strand stretch or trapped entanglements.

**Proposed revision:** Specify one generative model for the joint graph/geometry ensemble. Either preserve a realized graph and treat embedding/relaxation as a conditional procedure, or explicitly define spatial reaction kinetics and acknowledge that it is a different provider from well-mixed kMC. Record proposal/rejection statistics and any conditioning/weights. Compare multiple structural summaries rather than requiring apparent agreement of two potentially different models.

**Acceptance:** Known small networks; topology invariant under geometry-only relaxation; loop/strand distributions and residual stresses inspected; independent build histories reveal equilibration failures. Do not claim the abstract and spatial models agree merely because `w_sol` and `nu_e` fall in a broad interval.

### S20 — Make barrier slots environmental and free-energy aware

**Type / priority / confidence:** contract gap; medium-high; high.

**Anchors:** §12.2 marks `relative_barrier` non-state-sensitive; §18.1 discusses gas-phase small fragments, explicit water/conformers, and ORDINAL rates; Appendix E.15 converts barrier error to rate error.

**Problem:** A barrier used to rank a hydrolysis channel depends on protonation, catalyst, local water activity, solvation and reaction mechanism. Marking the slot state-insensitive is defensible only if it means a precisely specified *reference fragment descriptor*, not the barrier of the actual exposed material. Electronic potential-energy differences are also not automatically activation free energies.

**Proposed revision:** Split `ReferenceFragmentBarrierDescriptor` from `ActivationFreeEnergyClaim`. Bind charge/protonation, stoichiometric reaction, solvent/cluster convention, standard states, temperature, conformer weighting and mechanism to either. Rate comparisons additionally require a statement about prefactors/transmission coefficients and pathway identity. Preserve the current ordinal ceiling for uncalibrated fragment descriptors, but give a measured path for richer providers to earn stronger use.

**Acceptance:** A catalyst/protonation change cannot reuse the same state-qualified kinetic slot; reference-descriptor outputs remain reusable only as descriptors. The `exp(delta/RT)` calculation must state whether delta is activation free-energy error and what is held fixed.

### S21 — Correct the tight-binding runtime arithmetic

**Type / priority / confidence:** definite contradiction; medium; very high.

**Anchors:** §18 table, §18.1 costs, §21 cost table, and repeated assertion that a 210–4,550 s TB pathway fits a one-hour run.

**Correction:** 4,550 s is 75 min 50 s, exceeding the 3,600 s cap by 950 s (26.4%). The band therefore *straddles* the budget. Change “fits” to “fits only for the measured subset whose complete workflow, including setup, checking and sampling, is below the cap.” Do not promote a per-gradient benchmark into an end-to-end pathway budget.

**Acceptance:** Cost preflight uses the measured total with budget reserve; an upper-band job refuses or checkpoints under an explicitly authorized campaign envelope. This is arithmetic, not a judgment against a QM lane.

### S22 — Permit validated upgrades instead of permanent method ceilings

**Type / priority / confidence:** ambition-expanding policy revision; high; high.

**Anchors:** §14.4 “Never AbsoluteThreshold”; §17 INV-RUNG-14 absolute MD Tg always NoClaim; §18.3 MLIP “opens no new slot”; §39.8 “four output kinds ... no fifth”.

**Assessment:** The initial ceilings accurately reflect the presently available evidence. Encoding them as permanent prohibitions can make the architecture reject future successful science by definition. A physical property prediction should earn authority from out-of-sample performance, regime and evidence, regardless of whether its provider is group contribution, MD plus calibrated discrepancy, a learned potential, or a new mechanism model.

**Proposed revision:** State the current ceilings as policy version 1 and define an amendment/admission path for stronger use, with independently validated calibration and explicit domains. Preserve `tg_md(q,protocol)` as the raw descriptor while allowing a separate transferred/calibrated estimate of a measured Tg key. Let an MLIP introduce a genuinely new observable or mechanism only through a new consuming-law contract and tests; do not limit it forever to imitating the first two slots.

**Why this raises ambition without weakening truth:** It does not permit self-promotion. It provides a way for demonstrated capability to become usable rather than forcing the plan to deny success. This is implemented by the endpoint-admission rules in EP-02/03.

### S23 — Additional scientific features with strong cross-project value

These are additions, not allegations that the existing plan promised them.

1. **Heat–moisture–airflow comfort mode.** The plan's initial-touch and latent-energy observables are well scoped. Add an explicitly separate system-level mode for perspiration, evaporation, water-vapor permeability and air pumping, since a PCM foam can improve one thermal score while worsening moisture removal. Use the porous/thermal owners; retain the skin-analog versus human-perception distinction.
2. **Parameter identifiability and experimental discriminators.** A coupled process/transport model should expose which combinations of D, partition coefficient, surface transfer, network density and geometry are actually inferable from an experiment. A sensitivity/Fisher or profile-likelihood diagnostic can choose thickness, two-sided exposure and independent swelling measurements that separate them. This is distinct from merely propagating a covariance matrix after a fit.
3. **Mechanism-conditioned rare-event acceleration.** The enormous direct-MD timescale gap is real. Add research slots for free-energy paths, rare-event rate estimation, coarse-grained kinetics and calibrated reduced dynamics where valid. Do not claim these directly simulate a two-year durability test; they supply specific rates/barriers with assumptions and admission tests.
4. **Failure envelopes and Pareto maps.** Use the chemistry/process/geometry causal graph to find robust Pareto regions and *why* candidates fail: latent access, recharge, insufficient network formation, swelling stress, adhesion, cost or process feasibility. This is more actionable than a single scalar candidate score and fits the user's desired broad scientific platform.

### Minor scientific/document defects worth correcting

- **§15.2 gel-point explanation:** correct 0.6388, mass-weighted 0.6832, number-average 0.6584. Both incorrect values lie *above* the correct value; the assertion that they lie on opposite sides is false. The numerical values themselves recompute correctly. Keep both defects because they represent distinct implementation errors, not because of this claimed sign distinction.
- **§36.1 WLF pole:** the re-reference formulas are already present and correct. After `C2' = C2 + T0 - Tr`, the pole is `T0 - C2' = Tr - C2`, not `T0 - C2` using the unprimed coefficient. Fix notation; do not redesign the already-correct re-reference equations.
- **GF-02b tolerance:** “26.5 °C within 1%” needs a unit-invariant definition (absolute kelvin error or relative to a declared ΔT); a relative tolerance on Celsius depends on temperature origin. The evidence review is covering it.
- **§38.4 “semi-infinite formula (exact)”** should say exact *solution of the idealized model*, not exact physical contact temperature. The surrounding evidence framework already supports this distinction; use it consistently.
- **Reference constants:** this review identified that §31.2 water EW 9.008 implies molecular mass 18.016 while §31.6 CO₂ accounting uses 18.015. This is tiny physically but contradicts the single exact-convention promise. Use one pinned mass set and report rounding separately.

### Things reviewed and deliberately NOT criticized as absent

- The plan already separates core versus shell PCM mass, feed versus post-CO₂ bases, and capsule damage during foaming.
- It already uses a correct finite-strain owner elsewhere; S09 concerns applying the linear recovery path outside its domain, not failure to know nonlinear mechanics exists.
- It already corrects the creep/retardation time versus Maxwell relaxation time for GF-03.
- It already disallows universal TTS across first-order transitions, tests thermorheological simplicity, and preserves isothermal cards after refusal.
- It already gives the proper WLF re-reference formulas; only the subsequent pole notation is wrong.
- It already distinguishes the surface and moving-front heat fluxes in GF-11 and includes the two-phase Stefan jump. S06 is the residual contradiction in interpreting that solution as a general upper/favorable flux case.
- It already identifies contact pressure, compressed state, surface roughness, substrate-side migrants, photo-oxidation, thermo-oxidation, and dark controls.
- It already keeps the Dahlquist screen from deciding acceptance and labels instrumental tack separately from perceived skin sensation.
- It already states HS bounds require two isotropic phases without contact resistance; the opportunity is a composite architecture that handles the actual multi-phase loaded material, not re-adding that caveat.


## Part II — Evidence, inference, and experimental design

### EP-01 — An average predictive guarantee does not authorize an arbitrary optimized point

**Location:** §§6.4–6.5, lines 807–844; P-FCHEM-ADMIT-1 A5/A9, lines 941–950; §10.5, lines 1417–1434; §§26–27.

**Existing provision.** ER-V promotion tests whether a method-matched prediction succeeds with probability at least p0, using independent sampling units from a registered frame. A later query receives `AbsoluteThreshold` if its subject falls in the admitted regime and its method/state joins match.

**Issue.** The binomial test certifies a population success rate. An axis-aligned regime is a support description, not a distribution or an individual guarantee. Suppose the model is excellent on 99% of the admitted population but overpredicts utility by 100 units on a 1% subregion. It can legitimately pass an 80%-success gate. An optimizer maximizing its output can systematically select that 1% subregion. Every selected proposal can then be wrong despite excellent average validation and perfect box containment. Virtual confirmation against variants cannot establish a physical guarantee unless those variants adequately represent physical error.

**Proposed revision.** Add an explicit `PredictiveGuarantee` containing target population/frame, sampling distribution, grouping, loss/event, calibration level, scope (`Marginal`, registered group-conditional, or assumption-backed pointwise), permitted query-selection policy and its evidence. An endpoint admission must check both geometric support and the applicable sampling/selection contract. Optimizer-selected candidates need prospective selected-candidate confirmation, a validated selection-aware bound, or a visibly weaker exploratory label. Track local support, extrapolation distance and error concentration as diagnostics, without pretending those alone prove conditional validity.

**Acceptance test.** Plant a predictor with a narrow overprediction island: random holdout passes, optimization selects the island. It must retain its truthful marginal score but fail the stronger selected-candidate decision claim. A well-calibrated selected-candidate validation procedure must pass.

**Confidence:** Very high. The counterexample is elementary. Distribution-free marginal and conditional prediction are formally distinct; exact conditional guarantees require assumptions [S1]. Weighted conformal methods can address specified covariate shift under their assumptions, not arbitrary shift [S2].

### EP-02 — Ranking, contrasts and threshold decisions are not a single ladder

**Location:** §6, especially lines 730, 770 and 807–820; §12.3; glossary.

**Existing provision.** `SeedPrior < Rank < AnchoredDelta < AbsoluteThreshold`, represented as an ordered enum whose minimum is taken through a chain.

**Issue.** These are different inferential operations. A model can be absolutely accurate to 1 K while reversing every pair separated by 0.1 K. Conversely, adding a 100 K offset preserves every rank while ruining absolute predictions. A threshold decision far from its boundary can be easy while a nearby contrast is difficult. The present total order might be harmless if every operation separately checks enough uncertainty, but that essential restriction is not encoded by the permission itself.

**Proposed revision.** Replace the ordinal authority enum with a set of operation-scoped grants: `RankGrant{family, separation, loss, risk}`, `ContrastGrant{edit, anchor, delta-domain, band}`, `ThresholdGrant{endpoint, threshold, margin, population, risk}`, and `PriorUse`. A grant may be derived from another through an explicit, checked implication—for example two simultaneous absolute enclosures imply an ordering only when disjoint. Scope remains claim-bound and unforgeable. Keep a user-facing summary if useful, but do not use its ordinal value as a proof rule.

**Acceptance test.** The 0.1 K pair with ±1 K absolute error must not inherit an unjustified ordering. A common-bias model may receive a valid contrast grant while its absolute grant remains absent. Threshold movement must invalidate the prior decision grant when necessary.

**Confidence:** High; the defect is in inferential semantics rather than arithmetic.

### EP-03 — Allow endpoint validation to supersede conservative compositional status

**Location:** §6.7, lines 853–868; NL-07; §48.12's `X-Est ... never AbsoluteThreshold`; §49.3 rule 8; persistent rung ceilings in §14.

**Existing provision.** Permission and evidence rung cannot exceed the weakest load-bearing input, even when the composite has its own scored record. X-Est rows can never receive `AbsoluteThreshold`.

**Issue.** Conservative propagation is a sound default when no endpoint evidence exists. It is not a universal theorem about empirical predictive validity. Let two intermediate estimators be `a_hat = a + b` and `c_hat = c + b`, with an unknown common bias b. The endpoint `a_hat-c_hat = a-c` can be excellent although neither component is absolutely calibrated. Similarly, effective constitutive parameters can be nonidentifiable while a particular observable is identifiable and predicts well. A whole-pipeline independent validation is precisely what can establish endpoint performance without claiming the intermediate parameters are physically correct.

**Proposed revision.** Distinguish `ComposedEvidence` from an independently earned `EndpointValidation`. The former obeys conservative propagation; the latter is a new receipt for the frozen whole pipeline, population, observable and use. It never upgrades any component or turns an estimated numerical result into an exact one. Replace permanent X-Est/rung prohibitions with “no absolute decision through composition alone; independently scoped endpoint admission may grant it.”

**Acceptance test.** Validate a common-bias-cancelling pipeline prospectively. Permit the validated endpoint, reject attempts to reuse that receipt for either component, another endpoint, another model version, or a broader population.

**Confidence:** Very high. This expands capability while preserving the plan's anti-laundering purpose.

### EP-04 — Upgrade additive uncertainty budgets to a joint dependency model

**Location:** §§6.7–6.8, 8.4, 12.3, 22.2; UA-11 and §36.6 already provide parameter covariance sidecars.

**Existing provision.** The plan recognizes per-parameter covariance and reference-error components, but chain composition uses weakest-link status and additive dispersion; the anchored contrast sums anchor uncertainty, scatter from two runs and contrast discrepancy.

**Issue.** Shared calibration, source cards, lots and numerical approximations induce cross-output dependence. For a contrast, `Var(A-B)=Var(A)+Var(B)-2 Cov(A,B)`. Treating everything independently can understate uncertainty; adding every standard deviation may be safe as a worst-case bound but can make the primary anchored-delta product unnecessarily uninformative. A fitted discrepancy may already include measurement noise, so adding the same reference noise again double-counts it.

**Proposed revision.** Add named uncertainty-source IDs and a joint error graph, with scope and correlation provenance. Support joint samples, covariance blocks, conservative dependence bounds and analytic cancellation. Every result must distinguish deterministic enclosure, standard uncertainty, predictive spread and model-discrepancy set. An error-budget compiler should verify units/sensitivity scaling and prevent repeated counting of the same source. Keep conservative propagation when dependence is unknown.

**Acceptance test.** The same measured anchor reused twice in a difference cancels its shared error where mathematically justified; two independent anchors do not. A covariance omission cannot tighten a bound. A discrepancy trained on noisy references cannot silently add the same noise twice.

**Confidence:** High. JCGM explicitly requires material correlations to be accounted for; the proposed source graph and tests are design extensions [S3].

### EP-05 — FWER and FDR cannot be interchangeable admission policies

**Location:** §6.5, §6.9 `OPEN-CLM-02`, §10.5, Appendix E around line 8905.

**Existing provision.** Joint multiplicity is “Holm over CP p-values, or e-BH over e-values,” with Bonferroni the default. Appendix E reads more definitively as e-BH joint control.

**Issue.** Holm and Bonferroni control the probability of at least one false rejection (FWER); e-BH controls the expected fraction of false discoveries among discoveries (FDR). The latter can be useful for a scientific discovery portfolio, but it is not the same assurance for each admitted endpoint or a portfolio with no false promotion. An implementation swap could silently weaken the product's advertised guarantee.

**Proposed revision.** Add `ErrorControlTarget = FWER | FDR | FDX | PerClaim` to every admission family, with precise event, scope and budget. Use FWER or an explicitly justified per-use risk contract for qualification; allow FDR for exploratory discovery lists clearly labeled as such. Type `test_alpha`, `coverage_miscoverage`, `failure_limit` and `fdr_target` separately. Align the appendix with the normative default.

**Acceptance test.** An FDR-controlled result must not satisfy an FWER-required endpoint, despite equal numerical alpha. A family expansion or policy switch creates a new admission policy and receipt.

**Confidence:** Certain. e-BH's defining guarantee is FDR control [S4].

### EP-06 — Fix the confidence-sequence threshold and monitor-reset semantics

**Location:** §10.3 and §11.3, especially lines 1497–1504; G-CLM-07.

**Existing provision.** “`BernoulliMixtureCs` on interval coverage crosses 1/α”; each alarm opens an AN record, later closed by a human and returned to Armed.

**Issue.** A confidence sequence for a probability is an interval in [0,1]; it cannot cross 20 when alpha=0.05. The reciprocal threshold belongs to an e-process. Moreover, a single monitor's anytime guarantee does not automatically cover arbitrarily many families or repeated monitor resets after false alarms.

**Proposed revision.** Define the monitored event explicitly. For miss-rate tolerance epsilon, demote when an appropriate lower confidence-sequence bound exceeds epsilon, or when the corresponding e-process against `conditional miss probability <= epsilon` exceeds `1/test_alpha`. Register monitoring family, restart policy, clock, outcome inclusion and aggregate error accounting. Preserve false-alarm records when rearming; do not recycle the same alpha for unlimited fresh starts while claiming a global bound.

**Acceptance test.** A low-coverage stream must cause a demotion; a valid stream should meet the registered false-alarm guarantee over the actual number of families and permitted resets. No monitor may promote. Check both API variants against analytically solvable Bernoulli streams.

**Confidence:** Certain for the threshold category error; high for the missing restart contract. Confidence sequences are time-uniform intervals, not wealth processes [S5].

### EP-07 — Sealing is not a substitute for randomized experimental design

**Location:** §§25.7, 26.4, 27.3 and 35; whole-plan search found grids, factorial designs and lineage clustering but no general randomization/blocking/run-order schema.

**Existing provision.** Designs freeze cohorts, outcomes, pairs, sample size and analysis; mixture-simplex and factorial grids are native; acquisition is independently witnessed.

**Issue.** A perfectly preregistered experiment can be confounded. If low-index PU recipes all run on Monday and high-index recipes on Tuesday, instrument drift, operator changes or humidity can masquerade as chemistry. Aging temperature is a hard-to-change factor at the chamber/run level, whereas specimens inside a chamber are not independent temperature replicates. Clustering after acquisition can diagnose the issue but cannot recover a treatment effect that was never identified.

**Proposed revision.** Add first-class `AllocationPlan`, `BlockingPlan`, `RunOrder`, `BlindingPlan`, `ExperimentalUnitHierarchy` and `ProtocolDeviation`. Support randomized blocks, split-plot designs, mixture/process crossed designs and batch-constrained randomization. Distinguish randomization units from measurement units and inference units. Seal the actual allocation schedule and the analysis model together; cryptographically verifiable randomization is a useful extension.

**Acceptance test.** A planted run-order drift should be detected or canceled in a randomized blocked design. Three chambers at one temperature with many coupons must not be counted as many independent temperature assignments. A batch constraint must change the power calculation and appropriate error term.

**Confidence:** High. This is a substantive omission, not a demand to add more generic ceremony. NIST's experimental-design guidance explicitly treats nuisance-factor blocking and randomization [S6].

### EP-08 — Separate second-law checks from equilibrium convergence

**Location:** §48.3 CG0-06, line 6560; all-run CG0 audit doctrine.

**Existing provision.** The second-law gate includes `sigma(t_end)/sigma(0) <= 1e-9` for a closed isothermal system, alongside nonnegative reaction entropy production and finite-step free-energy decrease.

**Issue.** The ratio is not a universal second-law invariant. An honest slow reversible reaction remains far from equilibrium during a short run. If it starts at equilibrium, sigma(0)=0 and the ratio is undefined. A reversible closed reaction's entropy production need not satisfy any specified residual reduction at an arbitrary finite horizon. This gate can reject correct dynamics or motivate artificial acceleration toward equilibrium.

**Proposed revision.** Keep an appropriately derived entropy-production and free-energy balance test on every applicable step. Put “converges to equilibrium” in a separate steady-state/equilibrium benchmark with a declared stopping criterion, timescale, absolute-plus-relative residual, and zero-initial-residual case. For nonisothermal or open systems, use the complete energy/entropy flux balance instead of transplanting the closed isothermal test.

**Acceptance test.** A very slow A⇌B reaction run briefly must pass conservation/second-law gates while remaining visibly unequilibrated. An equilibrium start must pass without division by zero. A fabricated cycle violating thermodynamic consistency must still fail the separate appropriate test.

**Confidence:** Certain by counterexample.

### EP-09 — Make the causality negative control actually noncausal

**Location:** §28.3, line 3417; §48.3 CG0-10, line 6564.

**Existing provision.** A surrogate with “high G′ and low G″ that no causal material has” is the planted Kramers–Kronig violation.

**Issue.** An ideal elastic solid with positive constant G′ and G″=0 is causal and passive. A generalized Maxwell solid near an elastic plateau can have very high storage and very low loss. Their ratio alone proves no causality violation. Finite-band Kramers–Kronig relations also depend on tails and subtraction conventions; the plan correctly mentions tails, but the planted example remains wrong or dangerously underspecified.

**Proposed revision.** Provide a complete analytic noncausal complex modulus, or a response with a demonstrably nonpositive dissipation/forbidden analytic structure, plus its exact convention. Include the elastic solid and a low-loss plateau as positive controls. Separate causality, passivity and thermodynamic admissibility tests rather than treating them as one heuristic ratio.

**Acceptance test.** `G*(omega)=G0>0` passes. A deliberately time-advanced impulse response fails causality under the declared transform convention. A negative dissipation example fails passivity. Finite-band data lacking supported tails produce “unsupported causality test,” not an invented failure.

**Confidence:** Certain.

### EP-10 — Correct the domain of DSC metamorphic checks

**Location:** §48.6 CG3-10; instrument uncertainty provisions in §23.1.

**Existing provision.** “DSC integral invariant under the realistic instrument; PCM onset monotone in scan rate.”

**Issue.** Instrument models can include calibration gain, baseline drift, thermal lag and noise. A finite integration window need not preserve area after convolution; energy can move outside the window. Gain uncertainty changes the area. An onset defined by a threshold/tangent depends on kinetics, baseline, thermal contact, noise and the extraction rule; blanket monotonicity across all PCM/instrument conditions is not established.

**Proposed revision.** State a narrow theorem: a unit-gain normalized linear response preserves total integrated signal over complete support, after the specified baseline operation. For finite windows, carry an explicit lost-tail bound. Test scan-rate effects against named kinetic/instrument model families with their assumptions; treat empirical monotonicity as a model-specific claim, not a universal invariant.

**Acceptance test.** A delayed pulse partly outside the window must change its finite-window integral while passing the correct full-support conservation test. A calibration-gain perturbation must change the measurement budget. A known onset model gets its own expected trend and domain.

**Confidence:** Very high for area conservation; high for the need to restrict onset monotonicity.

### EP-11 — Scope reference uncertainty rather than requiring an interlaboratory sigma everywhere

**Location:** §8.4, lines 1089–1123; INV-ID-05 and G-ID-04; admission A6.

**Existing provision.** Every ER-V reference requires sigma_r and sigma_R/sigma_L sources; absence of a between-lab source excludes promotion. The field `sigma_between` may mean either sigma_R or sigma_L.

**Issue.** Between-laboratory variance is essential for a new-lab transfer claim, but not a universal prerequisite for a carefully calibrated same-lab measurand. Conversely, sigma_R from an old interlaboratory study is not automatically the uncertainty of a new material, instrument and method. Shared reference calibration can survive averaging over labs; the simple sigma_L²/L reduction is conditional on the assumed independent random-effects model. The ambiguous sigma_R-or-sigma_L field also invites double counting because sigma_R² already contains sigma_r².

**Proposed revision.** Replace the fixed requirement with a target-specific `MeasurementModel`/uncertainty budget. Type repeatability, between-lab variance, calibration uncertainty, specimen heterogeneity, systematic corrections and shared effects separately, with transfer conditions and uncertainty in estimated variances. Permit a same-lab admission with no interlaboratory scope. Require actual transfer evidence for cross-lab claims. Treat the displayed formulas as one explicit balanced independent-effects model, not a universal identity.

**Acceptance test.** A traceable same-lab measurement with a complete budget can support a same-lab claim. It cannot support arbitrary-lab transfer. A shared calibration offset must not vanish as L grows. Inputs labeled sigma_R versus sigma_L follow different, correct formulas.

**Confidence:** High; GUM permits uncertainty components from both repeated data and other justified information, and requires covariance when relevant [S3].

### EP-12 — Specify proper scores for the representation actually emitted

**Location:** §10.1–§10.2, lines 1346–1372; G-DATA-04.

**Existing provision.** Finite predictive quantiles are scored with CRPS; ordinal pairs use sign accuracy and Kendall tau under the “Proper score” column, with flip-probability calibration as a diagnostic.

**Issue.** A finite set of quantiles does not uniquely determine a full CDF or its CRPS without interpolation and tail conventions. Sign accuracy and tau do not identify truthful probability forecasts: many different probability statements have the same decisions/order. These metrics remain useful, but cannot establish the accuracy of reported pairwise probabilities.

**Proposed revision.** Use weighted pinball/weighted interval scores for a declared quantile grid, or specify the complete predictive distribution before computing CRPS. Score pairwise probabilities with Brier or log score, retaining sign accuracy/tau as decision/ranking diagnostics. Include quantile-crossing checks and a canonical repair policy fixed before scoring. Register which measurand is predicted: latent property or next noisy observation, already a good distinction in §8.4.

**Acceptance test.** Two forecasts with the same ranking but probabilities 0.51 versus 0.99 must receive different probability scores. Distributions agreeing only at the supplied quantiles cannot silently be treated as the same full CDF. Proper-score tests include asymmetric and discrete distributions, not just normal examples.

**Confidence:** High. Proper-score theory and weighted interval scoring support these distinctions [S7, S8].

### EP-13 — Do not let complete-case Brier scores masquerade as population calibration

**Location:** §10.2 and OPEN-DATA-04, lines 1367 and 1451; §9.6.

**Existing provision.** Brier scoring defaults to units followed through the horizon; withdrawals are counted and reported. DUR4 separately counts unresolved withdrawals as failures in its conservative bound.

**Issue.** Merely reporting withdrawal counts does not remove selection bias in a score calculated on the remaining cases. The models or specimens most likely to fail can also be those lost to follow-up. A failure observed before the horizon already resolves the horizon event and need not be excluded for lack of later follow-up. The conservative reliability bound is a good fallback, but it does not make the complete-case score unbiased.

**Proposed revision.** Give scores a target-population and missingness contract. Resolve early failures immediately; retain all assigned units. Under stated conditional independent-censoring assumptions, use a preregistered IPCW or equivalent estimator with diagnostics and weight restrictions. Without justified assumptions, give partial-identification score bounds or label a score as conditional on ascertainment; do not promote population calibration from it.

**Acceptance test.** Plant outcome-dependent withdrawal. Complete-case scoring should look spuriously good, while the system refuses the population claim or reports honest bounds. Under a known independent-censoring simulation, the admitted estimator recovers the target score.

**Confidence:** Very high. Primary survival-score results state the censoring assumptions required for consistent estimation [S9].

### EP-14 — Replace transitive clustering as the only inference model with an explicit hierarchy

**Location:** §10.4–§10.5; §15.4; §27.2.

**Existing provision.** Rows connected by any declared shared-error relation are collapsed into a transitive dependence block; one bit or one prespecified block event contributes. R1 correctly avoids blocking solely by family or the name of a fixed model.

**Issue.** This is safe as a conservative fallback, but crossed lab/lot/calibration relationships can collapse a useful corpus into a single block. The target inference may instead condition on a frozen model and lab, or use a justified hierarchical design. In particular, §10.4 mentions common fitted data as a dependence source while §27.2 conditions on fixed models: the same dataset could receive incompatible independence treatment depending on the lane.

**Proposed revision.** Record the causal/error hierarchy, which effects are conditioned on, the target population level and the analysis law. Keep connected components when no richer law is justified. Add supported block-randomization, hierarchical/cluster-robust and finite-population paths with their own coverage tests. Never promote naive row-counting, but do not make transitive co-occurrence the sole admissible scientific design.

**Acceptance test.** The same data analyzed for a same-lab conditional estimand and for a new-lab population estimand must get different justified uncertainty and scope. Freezing a fitted model must not by itself collapse otherwise independent future units. Shared random draws still form one conditional world block where appropriate.

**Confidence:** High as an ambition/efficiency improvement; correctness depends on explicit assumptions, not a blanket relaxation.

### EP-15 — Keep prediction quality separate from incremental utility over nulls

**Location:** GR-2/GR-3, §12.5, G-RUNG-06, §§25.5 and 51.

**Existing provision.** A slot cannot earn permission above Prior unless it beats the strongest cheaper null and every cheaper admitted provider on a frozen test.

**Issue.** “Accurate enough for use” and “better than a comparator” are different questions. A valid model can tie the strongest null, offer gradients, cover a previously unsupported region, reduce memory/latency, expose a mechanism or enable a causal intervention without improving one selected metric. Conversely, beating a very poor null does not establish adequate absolute performance. The plan sometimes distinguishes correctness and value kills, but the permission constructor still couples them.

**Proposed revision.** Award scientific validity through the appropriate absolute/ranking risk contract. Maintain a separate `UtilityComparison` for accuracy, cost, coverage, sample efficiency and downstream decision regret. Nulls remain mandatory in reports. Portfolio allocation may prefer a cheaper equal-quality arm, but scientific authority must not depend on beating an arbitrary competitor on every metric.

**Acceptance test.** Two equally valid models retain equal validity status; one can win a cost frontier without a fabricated accuracy advantage. A model that beats a bad null but fails the endpoint's required error rate is not admitted.

**Confidence:** Very high; this is a logical separation that increases useful optionality.

### EP-16 — Add a true experiment-design state rather than treating all discovery as a one-step bandit

**Location:** §22, lines 2581–2609; §26.5; §27.4; KILL-GYM-05.

**Existing provision.** Formulation selection is declared to have no persistent physical state and therefore to be a one-step contextual bandit; evidence purchasing uses a deterministic gap ladder until a VOI gate.

**Issue.** Physical state is not the only state. After each experiment, the posterior over mechanisms, unknown material properties and feasible process windows changes. Assays consume specimen inventory, alter specimens, share setup costs, and change the best next experiment. That is a sequential decision problem even if every final formulation is made afresh. This does not imply that a generic RL stack is the best implementation; it means the architecture should not erase the belief and inventory state.

**Proposed revision.** Define a campaign state comprising evidence, beliefs/ambiguity sets, available specimens, apparatus/setup state, elapsed time and budgets. Support myopic acquisition initially, then lookahead experimental design, batch acquisition and mechanism-discriminating actions. Treat BO and scripted schedules as baseline policies within this framework. Keep any learned policy accountable to the same physics and evidence contracts.

**Acceptance test.** Include a two-step case where a cheap diagnostic changes which expensive experiment is worthwhile; a one-step greedy policy should be outperformed by the correct information policy. Include destructive assays and shared chamber setup cost so selecting order matters.

**Confidence:** Very high by state definition and a simple value-of-information counterexample.

### EP-17 — Make VOI goals and gates measure decision value, not mandatory resolution of every cell

**Location:** §27.4, lines 3336–3353; §26.5 campaign termination.

**Existing provision.** The VOI gate requires resolving all resolvable verdicts at <=0.7 times the cost of two baselines; the default campaign ends when all cells are binary or no action remains.

**Issue.** In decision-focused design, resolving a dominated candidate's unimportant property can have zero value. A good VOI policy may deliberately leave many cells unresolved after identifying a clearly superior feasible design. Requiring every resolvable cell to be settled can reward exhaustive testing over intelligent stopping. The ten-seed planted campaign is an algorithm smoke test, not evidence of calibrated physical utility.

**Proposed revision.** Let the task choose between complete characterization and a decision objective. For decision campaigns, evaluate realized decision regret, constraint violations, opportunity loss, time-to-first-feasible-design, and total assay/compute/setup cost. STOP is correct when expected or robustly bounded improvement cannot justify cost. Keep the current full-matrix experiment as one benchmark, add heterogeneous-cost and dominated-candidate cases, and require prospective calibration before attaching physical VOI numbers to a laboratory deployment.

**Acceptance test.** A candidate dominated on an already resolved hard constraint should receive no further assay spend absent a separate scientific-learning objective. A policy must not improve its score by making a false decision or ignoring a rare high-cost failure.

**Confidence:** High; this increases rather than reduces ambition.

### EP-18 — Make life-prediction restrictions apply to decision authority, not scientific expression

**Location:** §9.1, INV-DUR-01/02, §9.7; forbidden lifetime vocabulary.

**Existing provision.** No claim below the lowest tested temperature or beyond the observed horizon; no `ServiceLife` type; life/lifetime appear only in refusal text.

**Issue.** This is a policy choice much stronger than the cited MR47 sentence, which forbids deriving a service-life claim from one constitutive formula or one accelerated test. It prevents the future system from expressing explicitly conditional extrapolative forecasts, testing them prospectively, or eventually earning a qualified prediction after multi-mechanism and field evidence. It also hides useful scenario information behind a categorical refusal.

**Proposed revision.** Keep extrapolated values inadmissible for qualified service-duty decisions by default. Add a separately typed `ConditionalPrognosis` with model assumptions, stress path, mechanism alternatives, sensitivity/ambiguity range, extrapolation distance and validation status. It is clearly estimated, cannot inherit DUR4, and must be sealed before new data. Add a future mechanism-and-field-supported route to decision-grade lifetime prediction rather than a permanent terminology ban. Do not use generic Arrhenius fits to satisfy it.

**Acceptance test.** The dangerous hot-window example must produce a broad/nonidentifiable conditional scenario and refuse qualification, while still being expressible for research. A strong future evidence package should have a specified route to admission, with no semantic loophole into a generic “years” claim.

**Confidence:** High as an explicit ambition upgrade; the present ban is not a mathematical error.

### EP-19 — Parameterize DUR4 sample size and horizon instead of hard-coding one worked example

**Location:** §9.6, INV-DUR-05, G-DUR-04; §54.8.

**Existing provision.** DUR4 always needs at least 59 independent enrolled units; under a 24-month program cap no DUR4 claim is made.

**Issue.** The exact bound is correctly calculated, but 59 corresponds specifically to zero failures, q_max=0.05 and alpha=0.05. The general decision rule should follow the requested risk and confidence, not a universal sample floor borrowed from that example. Similarly, a valid six-month duty-reliability claim can exist in a 24-month program if its cohort was properly enrolled and followed; inability to establish a 36-month horizon is not inability to establish any DUR4 horizon.

**Proposed revision.** Make the count a computed design consequence of failure limit, confidence, planned failures/power and dependence model. Keep 59/59 as a mandatory regression fixture. State `H <= fully ascertained horizon for the registered duty`, independently of project phase. The calendar may prevent a particular long-horizon flagship claim, but not the capability in general.

**Acceptance test.** Recompute valid bounds for q_max=0.1, 0.05 and 0.01 and several failure counts; never reuse a universal critical count. Accept an adequately supported shorter duty horizon while refusing the unobserved longer one.

**Confidence:** Very high. Recalculation confirms the current 59/59 and one-failure n>=93 examples are numerically correct.

### EP-20 — Separate stochastic correctness tests from deterministic fixture liveness

**Location:** §48.2, CG3-09, CG5-05; G-GYM-03 and G-DUR-02.

**Existing provision.** Every planted defect must fail and every honest control pass; length-doubling gives SE proportional to t^-1/2; C3 checks require at least three seeds whose observable CIs agree.

**Issue.** Fixed-seed liveness proves that the particular fixture takes the intended code path. It does not establish power or convergence in a stochastic family. Finite-sample standard-error ratios need not equal their asymptotic rates. Confidence-interval overlap is neither a general equivalence test nor evidence that chains explored all relevant metastable states. Requiring every random draw to classify correctly is impossible for a nontrivial test with power below one.

**Proposed revision.** Give each gate a kind: deterministic invariant, numerical convergence experiment, stochastic operating-characteristic test, or empirical validation. Keep reproducible seeded fixtures for code-path checks. Add independent-seed operating-characteristic envelopes with controlled gate false-failure rates, time-series ESS/autocorrelation diagnostics, explicit equilibration criteria and multiple starting states. Record which slow observables and metastable transitions remain unsupported. Use expectation or distributional tests for sqrt-time scaling rather than a fixed observed ratio.

**Acceptance test.** A correct stochastic algorithm must pass at its registered false-failure rate. A trapped multi-seed sampler initialized in one basin must not pass an equilibrium-population claim just because its intervals overlap. An honest finite-sample SE-ratio fluctuation must not trigger a universal physical-law failure.

**Confidence:** Very high.

### EP-21 — Add an irreducible ambiguity result instead of promising one deciding measurement for every refusal

**Location:** §7.6–§7.7; INV-CLM-12; §27.4; Claim Passport promotion steps.

**Existing provision.** Every refusal has a `fix` naming the cheapest deciding measurement; three ranked promotion steps are printed.

**Issue.** Some unknowns require several jointly informative experiments. Others are not identifiable under the allowed interventions, have no available assay, depend on an unset owner preference, or require a model/implementation correction rather than measurement. No finite assay guarantees a decisive result when outcomes can remain ambiguous. “Cheapest” also requires a defined cost model and comparison set.

**Proposed revision.** Replace a mandatory deciding measurement with an `EvidenceActionPlan`: one experiment, a sequential/batched design, a software repair, a preference elicitation, or `NoKnownIdentifyingAction`. State expected discrimination or worst-case reduction, contingencies, costs and what may remain unresolved. Keep the concise three-step UI as a summary of a full plan, not a claim that three steps suffice.

**Acceptance test.** A structurally nonidentifiable pair of mechanisms returns a proof/counterexample or a missing intervention, not an invented assay. A two-assay discriminator cannot be reduced to one guaranteed cure. Cost uncertainty remains visible.

**Confidence:** High; this improves the most distinctive user-facing product feature.

### EP-22 — Turn the gap ladder into a constrained experiment planner with sensor and assay observability

**Location:** §§11.2–11.3, 26.5, 27.4; mechanism markers in §9.5.

**Existing provision.** Mechanisms carry markers and the ladder offers actions by dominant error source; a selected pair of assays discriminates planted worlds.

**Issue.** A marker may be correlated with a mechanism without distinguishing it from alternatives. Even the correct assay may have a detection limit too high, a spatial sampling depth too shallow, or an intervention that changes the target mechanism. “FTIR plus extractables” is not an identifiability argument by itself.

**Proposed revision.** Add explicit forward measurement operators for each mechanism hypothesis, measurement noise/detection limits, confounders and intervention effects. Use profile likelihood, posterior predictive separability or bounded model-set distances to identify which experiments distinguish which hypotheses. Expose an `ObservabilityReport`: parameter combinations identified, unresolved equivalence classes, and the experiment that most reduces them. Include nuisance-variable robustness before describing a marker as independent evidence.

**Acceptance test.** Two mechanisms with indistinguishable endpoint/marker distributions at available precision remain indistinguishable. An additional orthogonal assay or reversed exposure order should break the equivalence when physically justified. A surface assay cannot silently identify a bulk state.

**Confidence:** High; this is an ambitious expansion of existing mechanism-discrimination features, not a claim that the plan has no such features.

### EP-23 — Do not let task foils become permanent exclusions of useful hybrid designs

**Location:** §28.1; INV-GYM-15; `foil: true` specimens never candidates.

**Existing provision.** Aluminum, glassy coats, water bags, liquid PCM and similar foils identify loopholes; a foil specimen offered as a candidate is refused.

**Issue.** The audit role and material identity are different. A known metal block can be an excellent foil for a foam task, but an engineered metal/foam/PCM composite, a thin hard surface over a compliant substrate, or a sealed liquid reservoir may be an innovative valid solution. A copied role flag must not make materials intrinsically ineligible. Conversely, dropping a role flag must not evade a task requirement.

**Proposed revision.** Treat a foil as a test role of a specimen/task pair, not an ontological prohibition on the chemistry or geometry. Keep control specimens out of the scored candidate cohort by assignment ID. Evaluate any proposed design, including a hybrid exploiting a foil's useful property, against all real requirements. Distinguish “specification loophole” from “surprising legitimate design.”

**Acceptance test.** The unmodified aluminum block fails compliance; a physically admissible compliant composite can qualify if it meets every requirement. Renaming a control cannot add it to a frozen cohort. A task must not be automatically tightened just because an unexpected valid design succeeds.

**Confidence:** High as a design/innovation improvement; role semantics may be what the authors intended, but should be explicit.

### EP-24 — Treat public-data and model-training contamination as a separate blind-evaluation threat

**Location:** §§6.5, 27.1–27.3, CGO-03; whole-plan search found no specific pretrained-model exposure policy.

**Existing provision.** Access receipts and sealed archives protect holdouts; parameter tables are checked by an agent other than the transcriber.

**Issue.** An agent or pretrained surrogate can have prior exposure to public benchmark values or closely related tables outside the tracked ledger. A second agent sharing model weights/context is an independent actor for workflow purposes, not automatically independent evidence or an independent reasoning mechanism. Hashes prove identity/order of known events, not absence of unknown prior knowledge.

**Proposed revision.** Record evaluation threat model and allowed prior knowledge, pretraining/retrieval provenance where knowable, contamination diagnostics and whether a benchmark is public, private held-out, or prospectively generated. Use new physical measurements and private custodian cohorts for the strongest novelty/generalization claims. Keep two-person transcription checks, but label their purpose correctly and require independent numerical/analytic checks for critical equations and parameter tables.

**Acceptance test.** A public benchmark previously available to a model cannot be labeled pristine blind novelty evidence solely because its first ledger access follows the seal. The system can still report its useful conformance score with the correct limitation.

**Confidence:** High; absence of recorded access is not proof of absence of information.

### EP-25 — Give unknown model discrepancy a robust representation without fabricating probabilities

**Location:** §11.3; §27.4; `ModelConditional` diagnostics.

**Existing provision.** No numeric probability is assigned to unknown unknowns; claims name a catch-all “other mechanism.”

**Issue.** Avoiding invented probabilities is right, but an unquantified catch-all by itself cannot affect an optimizer or a decision. The system needs a way to ask whether the decision survives bounded misspecification without claiming that its bound is empirically known.

**Proposed revision.** Add user- or evidence-specified ambiguity sets: bounded discrepancy functions, epsilon-contamination scenarios, alternative constitutive families and stress-test envelopes. Label scenario parameters as assumptions rather than probabilities learned from data. Optimize worst-case or distributionally robust decision value over the declared set, and report the smallest discrepancy that changes the recommendation. Link that tipping point to the next measurement plan.

**Acceptance test.** A recommendation stable only when unknown discrepancy is zero must be exposed. Increasing the declared ambiguity set cannot increase a guaranteed lower performance bound. Robustness to the stated set must never be printed as robustness to every unknown mechanism.

**Confidence:** High as an ambitious design extension.

### EP-26 — Freeze semantic estimands, not just bytes and boxes

**Location:** §§8, 22–25, 27, 30; protocol identity and `InspiredBy` standards relation.

**Existing provision.** Content hashes bind protocols, extraction rules, specimens and tasks. Method qualification and units are unusually strong.

**Issue.** Byte identity is necessary for reproducibility, but different protocol versions can measure the same estimand, while identical extraction code can act on differently calibrated measurement channels. Conversely, a method can change the estimand without an obvious unit or key change. Every transfer across method versions should not require ad hoc manual reasoning.

**Proposed revision.** Add an explicit estimand object describing quantity, population/specimen scale, intervention/history, measurement operator and target condition. Define separately protocol implementation identity and evidence of equivalence/transfer between protocols. Permit equivalence only through an explicit, uncertain, versioned mapping. This is an opportunity for a materials-metrology “compiler” that can tell whether two results are scientifically comparable before they are pooled.

**Acceptance test.** Equivalent instrument software revisions can transfer through a demonstrated mapping; changing DSC midpoint to onset changes the estimand unless a registered transfer is supplied. Same code applied to an uncalibrated axis cannot inherit metrological equivalence.

**Confidence:** High; this extends the plan's already strong method-key discipline.

### EP-27 — Distinguish evidence quality from authenticity and predictive independence

**Location:** K-OBS and A3–A8, §§7.1–7.2; §27.3.

**Existing provision.** Even an unscored observation needs an independently authenticated acquisition commitment before it can receive K-OBS, alongside raw retention and uncertainty metadata.

**Issue.** Authenticity, metrological quality and independence from a predictor are separate axes. A historical traceable observation can be a high-quality measured input without having been acquired for a prospective sealed prediction. A signed raw file can be authentic but poorly calibrated. A well-calibrated trace can be genuine yet unusable as a model-independent test if the model was fitted to it. Requiring all three before any strong measured use sacrifices much existing metrology, while still not letting one stand in for another.

**Proposed revision.** Keep the strict confirmation policy, but split `ObservationAuthenticity`, `MeasurementQuality` and `EvaluationIndependence`. K-OBS should state exactly which uses its evidence authorizes; K-PROMO independently checks prediction isolation. Add a documented legacy-observation attestation/import path with source authenticity grades and no false prospective label. Preserve the prohibition on synthetic observations.

**Acceptance test.** A historical calibrated observation can serve as an honestly labeled anchor while being forbidden as a holdout for the model that used it. An authenticated but uncertain observation cannot become a high-precision reference. A prospective witness cannot cure an invalid measurement model.

**Confidence:** High as a policy refinement; the current strictness is intentional rather than a factual mistake.

### Independently checked mathematics that should remain

Using exact-binomial survival functions and beta quantiles, I reproduced:

- At p0=0.8, p1=0.95 and alpha=0.05, n=30 requires k>=28 and has power 0.8121788. For n=31–36 power falls from 0.799247 to 0.732078; n=37 requires k>=34 with power 0.888109. The power-valley warning is valid.
- At alpha=0.025, n=30 requires 29 successes (power 0.553542); n=37 requires 35 (0.718311); n=41 requires 38 (0.852595); n=47 dips to 0.792644.
- With one failure in 59, the one-sided 95% upper failure bound is 0.0778979; P[Binomial(59,0.05)<=1]=0.1990828. Zero failures in 59 gives 0.049508, and the one-failure q<=0.05 design first works at n=93.
- G-GYM-07's P[Binomial(2000,0.05)>=124]=0.00953258 and tail at >=123 of 0.01228165 are correct. It is good that the plan explicitly calls this a regression check rather than proof.
- The alpha-spending factor at request 10 is log(1/(0.05/110))/log(1/0.05)=2.56906. The telescoping sum is correct.
- R2's four favorable disjoint paired comparisons have one-sided sign-test tail 1/16=0.0625, so eight specimens do not automatically provide a powered significance test.

### Primary sources and retrieval references

The following support specific distinctions; the proposals and counterexamples above are my analysis, not claims that these sources prescribe this architecture.

- **S1.** Barber, Candès, Ramdas, Tibshirani, *The limits of distribution-free conditional predictive inference*. [source](https://arxiv.org/abs/1903.04684) . Establishes the distinction between marginal and conditional predictive coverage and the need for assumptions for exact conditional guarantees.
- **S2.** Tibshirani, Barber, Candès, Ramdas, *Conformal Prediction Under Covariate Shift*. [source](https://proceedings.neurips.cc/paper_files/paper/2019/hash/8fb21ee7a2207526da55a679f0332de2-Abstract.html) ; [source](https://arxiv.org/abs/1904.06019) .
- **S3.** JCGM 100:2008, *Guide to the expression of uncertainty in measurement*. [source](https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf) . Relevant parts: uncertainty component evaluation, shared influences/covariances, and avoiding double counting; not a demand for an interlaboratory study for every measurement.
- **S4.** Wang and Ramdas, *False discovery rate control with e-values*. [source](https://academic.oup.com/jrsssb/article/84/3/822/7056146) ; author PDF [source](https://sas.uwaterloo.ca/~wang/papers/2021Wang-Ramdas-JRSSB.pdf) .
- **S5.** Howard, Ramdas, McAuliffe, Sekhon, *Time-uniform, nonparametric, nonasymptotic confidence sequences*. [source](https://arxiv.org/abs/1810.08240) .
- **S6.** NIST/SEMATECH e-Handbook, *Randomized block designs*. [source](https://www.itl.nist.gov/div898/handbook/pri/section3/pri332.htm) .
- **S7.** Gneiting and Raftery, *Strictly Proper Scoring Rules, Prediction, and Estimation*. [source](https://sites.stat.washington.edu/raftery/Research/PDF/Gneiting2007jasa.pdf) .
- **S8.** Bracher, Ray, Gneiting, Reich, *Evaluating epidemic forecasts in an interval format*. [source](https://journals.plos.org/ploscompbiol/article?id=10.1371/journal.pcbi.1008618) . Weighted interval scores are proper for interval/quantile forecasts and approximate CRPS under the specified grid/weighting. Correction [source](https://journals.plos.org/ploscompbiol/article?id=10.1371/journal.pcbi.1010592).
- **S9.** Gerds and Schumacher, *Consistent estimation of the expected Brier score in general survival models with right-censored event times*. [source](https://onlinelibrary.wiley.com/doi/10.1002/bimj.200610301) .


## Part III — Data, identity, and scientific interoperability

### D01 — Separate exact recipe specification from uncertain realized composition

**Location:** §§13.4, 30.1, 31.1–31.6. **Class:** architectural defect / underspecification. **Priority:** foundational. **Confidence:** high.

The exact rational input simplex is a good design. The type sketch goes farther: `derived: BTreeMap<BasisName, ExactSimplex>` also covers `final-after-co2`, while the foam example correctly gives an interval of possible CO₂ loss, final masses, and PCM fractions. A single map of rational fractions cannot express that output. Nor is a Cartesian product of marginal fraction intervals a simplex: the fractions share their uncertain denominator and must sum to one in every joint realization.

Retain `ExactRecipe` for commanded amounts and introduce a constrained composition object for achieved amounts: named material streams, reaction extents, retained/escaped species, uncertain masses, and an exact normalization map on their joint support. Distinguish a nominal point, a feasible set, and a probability law when one is justified. Report a conversion as exact *conditional on its inputs and convention*. Measured OH number, moisture, density, yield, and NCO content do not become physically exact because their decimal encodings are rational.

**Acceptance:** propagate the existing foam's CO₂ and capsule-core uncertainties without independently sampling dependent fractions; all admissible realizations conserve mass and close the simplex. Retain separate programmed and actually weighed masses. Shared balance calibration must affect ratios through its covariance, not be added once per ingredient as independent noise. Sources: JCGM 100 and VIM measurement-model definitions.

### D02 — Deduplicate measurement events, group shared provenance

**Location:** §33.5. **Class:** data-loss defect. **Priority:** foundational. **Confidence:** high.

The proposed duplicate key `(PolymerSpecId, LineageKey)` with the primary publication as LineageKey merges all measurements of a polymer from a paper. One paper can contain multiple specimens, scan rates, conditioning histories, methods, and genuinely distinct experiments. They need not be interchangeable even though they must be kept in the same leakage/dependence block.

Separate `SourceWorkId`, `PhysicalMeasurementEventId`, `ExtractionOccurrenceId`, and `DependenceGroupId`. Deduplicate only exact retranscriptions of the same event or adjudicated equivalent records. Split calibration/confirmation by connected provenance groups. Keep discordant measurements as observations with explicit disagreement, rather than deleting one or averaging silently.

**Acceptance:** two compilations of the same table cell count once; two distinct DSC scans from the same paper both survive; the scans stay in one source block for cross-source evaluation. Repeatability, batch, laboratory, and publication groupings remain distinct.

### D03 — Preserve metadata that cannot travel in a legacy upstream pack

**Location:** §§32.6–32.8, 36.6. **Class:** authority/interop defect. **Priority:** foundational. **Confidence:** high.

The plan puts per-parameter covariance, protocol identity, origin, roles, and rights into a sidecar, but says the sidecar travels upstream only if UA-11/UA-26 supplies a home. Byte parity of the main pack does not establish semantic parity if a consumer omits that sidecar. The §32.8 seal tuple also needs an explicit binding to the semantic sidecar or a composite-manifest digest; a covariance or protocol change must not leave the scientific seal unchanged. In particular, dropping covariance while retaining parameter numbers changes what the uncertainty means.

Make the composite artifact—pack plus mandatory semantic extensions plus manifest—one sealed scientific object. An older consumer may explicitly downgrade to a supported view; it cannot silently present the strong claim. Publish a compatibility matrix and migration functions with loss reports. Either give the sidecar a supported authenticated upstream home or delay the affected export only; do not block local use.

**Acceptance:** stripping the covariance/protocol sidecar produces a detectable missing-metadata status, never an unchanged passport or authority. A round trip through an older schema reports precisely which fields and permissions were lost.

### D04 — Separate scientific admissibility, access rights, and redistribution rights

**Location:** §§33.2–33.6, 35.2, 47. **Class:** policy-model defect. **Priority:** foundational. **Confidence:** high on logical distinction; dataset-specific permissions require source review.

The four tiers combine several independent decisions. A privately owned laboratory result can be scientifically excellent and available for authorized internal validation while not redistributable. An openly licensed dataset can be scientifically weak. An NC dataset does not automatically become usable in commercial work because §33.3 consumes it in-process by reference. A count of 32 numerical claims is not a general rights decision; the plan already marks its legal sufficiency unresolved, so it must remain a curation cap rather than the authorization predicate.

Use a rights record with separate rights to obtain, retain, compute, train, validate, publish values, redistribute raw bytes, and redistribute derived artifacts, with purpose/jurisdiction/expiry/attribution and source evidence. Keep the existing tier names as convenient display profiles. The no-laundering controls should track scientific origin independently. Private lab data should reside in an access-controlled evidence store; share only what its rights allow.

Review each NIST release's actual terms; do not infer an entire resource's license solely from the NIST hostname or the word reference. NIST explicitly distinguishes SRD, non-SRD employee works, and third-party data; its ThermoML archive is distributed with publisher cooperation. These observations neither blanket-authorize nor blanket-prohibit the archive.

**Acceptance:** an internal-use-only lab dataset can validate an internal result without leaking raw data; an NC license alone does not authorize a commercial-use request merely because no file is redistributed; any separate permission or applicable independent basis must be recorded; an allowed public-domain numerical fact does not inherit restrictions merely from its delivery container. Sources: NIST licensing statement; CC BY-NC-ND legal terms.

### D05 — Make the evidence package portable and independently inspectable

**Location:** §§0.6, 0.7, Appendix G/H, all `E###` and `C###` citations. **Class:** auditability limitation. **Priority:** early. **Confidence:** high.

The attachment cites MOR_CASE, JSONL claims, benchmark programs, adjudication files, and local repository paths; Appendix G deliberately clips each entry to twelve words. Those references are not the evidence itself. The GitHub route to franken_chemistry was unavailable in this review, and some local historical sibling revisions were not retrievable. This does not disprove the claims; it means they cannot all be independently reproduced from the delivered plan.

Deliver a compact evidence bundle with complete source locators, exact commit/tree/blob identifiers, commands, environment and limits, raw outputs, scripts, source excerpts where permitted, and a disposition separating observed code from inferred or planned capability. Record dirty-worktree patches if they were part of the inspected source. Make the report's novelty and factual claims link to that bundle. Family-diverse reviewer agreement remains process provenance, not an empirical replication.

**Acceptance:** a reviewer with a clean clone can rerun at least one chemistry derivation, one closure probe, one statistical calculation, and one data census without access to the author's home directory. Missing objects remain explicitly unavailable, not silently replaced by HEAD.

### D06 — Refine the novelty claim with actual workflow prior art

**Location:** §§1.1–1.4, Appendix I. **Class:** unsupported global claim and missed design opportunity. **Priority:** early. **Confidence:** high.

The plan responsibly labels several claims about field practice as hypotheses, then states that no system composes the listed properties and that this is possible only in this suite. The prior-art table omits major provenance/workflow precedents. AiiDA already records data/process provenance and automates reproducible workflows; OpenFF Evaluator represents physical properties with state, uncertainty, sources, workflow schemas, and parameter gradients. These do not establish that either implements the whole proposed system. They do invalidate treating provenance and workflow integration as absent across the field without a comparison.

Replace categorical novelty with a falsifiable feature matrix: formulation/process/state identity; coupled physical laws; prospective and archival confirmation; claims with task-specific permissions; model discrepancy and uncertainty; failure mechanism discrimination; native Rust execution; integration with continuum product design. Adopt format and semantic lessons while keeping the Rust implementation and suite integration. The novel research claim should be measurable decision improvement from their composition.

**Acceptance:** reproduce a small shared workflow on an external oracle and on FrankenChemistry, compare its provenance and decision outputs, and document exactly which capabilities are new versus integrated.

### D07 — Strengthen semantic identity without promising complete knowledge of a material

**Location:** §§13, 24, 30, 31. **Class:** specification clarification / expansion. **Priority:** early. **Confidence:** high.

The plan already retains unspecified stereochemistry, polymer architecture, MWD basis, grade revision, lots, and exposure histories. Preserve all of this. Add an explicit distinction between immutable encoded record identity, chemical-equivalence identity under a named normalization, physical specimen identity, and knowledge revision. A BLAKE3 digest establishes record identity, not that the physical material has been completely specified. Canonical graph identity alone cannot capture polymer sequence distributions, tacticity correlations, distributions of branch lengths, chemical heterogeneity, interfaces, and fillers.

Keep ensemble constraints as first-class partial knowledge. Give interpretation changes their own version links without pretending the physical specimen changed. Define normalizations explicitly and keep their preimages/provenance; do not conflate a different canonicalizer with a different material.

**Acceptance:** the same specimen has multiple competing interpretations without duplicate physical evidence; chemically equivalent input serializations map to the same declared equivalence class; polymers with the same composition and Mn/Mw but different sequence architecture remain distinct. BigSMILES is a valuable stochastic notation, not a complete process/microstructure record.

### D08 — Retain partial information about distributions instead of inventing or discarding it

**Location:** §§13.4, 31.4, 15 network rung. **Class:** ambitious addition. **Priority:** high research value. **Confidence:** high in mathematical basis; usefulness is to be measured.

The prohibition on inferring an MWD from moments is correct. It should not force a material with known Mn/Mw and unknown full distribution into a dead end. Represent an ambiguity set of distributions satisfying measured moments, support, functionality correlations and architecture constraints. Bound each demanded functional over that set; only choose a parametric family as a named additional assumption.

This formalizes and strengthens the already proposed opaque-grade ensembles. It gives useful robust statements even when ingredients are proprietary and prevents a convenient Schulz–Zimm fit from silently becoming truth. The same principle applies to unknown pore distributions and heterogeneous cure state.

**Acceptance:** construct two distributions with equal first moments but different network outcomes; the system retains both and returns a range or decision invariant across the ambiguity set. A new SEC/GPC or functionality measurement shrinks that set and updates only its dependent claims.

### D09 — Add a named interoperability contract for real instrument data

**Location:** §§23, 35, Appendix I. **Class:** expansion / integration gap. **Priority:** early if the laboratory loop is central. **Confidence:** high.

The raw-native-file retention and common extractor are strong. The format roadmap emphasizes structures and simulations, while the actual flagship bottleneck is heterogeneous DMA/DSC/tack/sorption acquisition. Specify a normalized analytical record with units, channel calibration, time base, segment transitions, sign conventions, specimen geometry, baseline and thermal-lag corrections, instrument software revision and raw-file hashes. Survey AnIML and ThermoML for reusable interchange semantics; use QCSchema for quantum calculations when that lane is active.

This is import/export and validation, not a new foreign runtime or automatic instrument control. Vendor importers should preserve raw bytes and report semantic loss explicitly. Cross-instrument datasets must not become comparable merely because their CSV headings match.

**Acceptance:** import the same physical test from two native/export representations and recover the same normalized observable within the justified conversion tolerance; a sign, time-base, or geometry mismatch must be caught before fitting.

### D10 — Repair small inconsistencies without overstating their significance

**Location:** §34.3; §31.2/31.6; §0.3; glossary. **Class:** errata. **Confidence:** high.

The requested 12+ normal alkanes C14–C24 comprise only 11 homologues; widen the range or lower that subgroup count. Water uses EW 9.008 g/eq while another row derives CO₂ using M(H₂O)=18.015 g/mol, whose half is 9.0075; use one declared convention or record the deliberate rounding. The foam recipe arithmetic itself reproduces: 45.7271 pphp pMDI, CO₂ 3.5721–4.3972 pphp, capsule fraction 0.0933097–0.0937911, and core fraction 0.0746478–0.0844120. Do not call these correct existing calculations bugs.

The plan's 59-zero-failure threshold also reproduces: upper 95% one-sided failure bound is 0.0495076 for 59 and 0.0503393 for 58. Likewise 14/14 successes gives lower 95% bound 0.807364, and four favorable independent matched pairs have one-sided sign-test p=0.0625. The necessary revisions concern sampling meaning and authorization, not those arithmetic identities.


### D11 — Separate physical provenance from the transformation used to derive a result

**Location:** §§6.1, 32.4, 32.7, 36. **Class:** direct policy contradiction and data-model gap. **Priority:** foundational. **Confidence:** very high.

Section 32.7 rejects `Computed|Calibrated` origin and any provenance resolving to a `RunReceipt` from `Chemdb`. Section 36 requires every analysis to be a first-class study with a `FitReceipt`, and admits measured-derived DSC, DMA, Prony, sorption, and compression-set results. A fit or observable extractor is computation. The broad ancestry ban can therefore reject exactly the evidence the scientific workflow must produce. An immutable origin with only three alternatives cannot adequately distinguish raw measurement, corrected measurement, extracted observable, fitted law, inferred state, and forward prediction.

Introduce transformation roles on a provenance graph. A measured mass corrected for balance calibration retains a physical observation at its root, with the correction and uncertainty explicit. A DSC latent heat is a derived measurement under an integration/baseline measurement model. A fitted Prony spectrum is a calibrated constitutive model constrained by measurements; an extrapolated modulus from that spectrum is a prediction. An inferred crosslink density is not a new independent measurement merely because the input was measured.

Define destination eligibility from those semantics and rights, not from the existence of computation or a run receipt. A reference store may legitimately hold calibrated constitutive cards if their status is unmistakable; alternatively give them a dedicated first-class curated-model store. In either case, all authorized consumers need a durable, usable destination. The default that every pack goes to `data/chemdb` must also respect the computed-store distinction.

**Acceptance:** trace a raw DMA signal through calibration, modulus extraction, Prony fitting, and a new-temperature prediction. Every step retains correct origin and uncertainty; only the appropriate observation steps may serve as physical evidence. Replaying an extraction must not turn it into synthetic data; storing a fitted card must not turn its future predictions into measurements. A fabricated forward trace still cannot enter the observation collection.

**Why right:** Numerical processing is intrinsic to modern measurement; provenance must record that processing. The VIM measurement-model framework explicitly treats measured quantities as functions of inputs and corrections. This does not imply that every fitted model output is a measurement. See the [VIM definitions](https://www.iso.org/sites/JCGM/VIM/JCGM_200e_FILES/MAIN_JCGM_200e/02_e.html).

### D12 — Make verified molar-mass claims explicitly conditional on isotope conventions

**Location:** §§6.8, 7.1, GR-7; the 1,4-butanediol example. **Class:** semantic clarification. **Priority:** early. **Confidence:** high.

The outward-rounded sum over pinned atomic-weight intervals can be mathematically verified. That is a valuable feature. The intervals are empirical summaries for specified classes of normal terrestrial material, however; they are not definitional physical bounds for every material bearing the same formula. Isotopically enriched material and other exclusions can lie outside them. The plan already says the result does not establish the purity or identity of a real lot, so this is a refinement rather than a charge that it promises universal lot certification.

Bind `Verified` to the exact proposition: under the pinned atomic-weight convention and its stated applicability assumptions, interval arithmetic encloses the formula-derived molar mass. Allow isotope-specific composition or measured isotope constraints to create a different claim. Do the same for equivalent ratios derived from measured OH/NCO content: the rational calculation may be exact conditional on inputs, while those inputs remain uncertain.

**Acceptance:** ordinary-material and isotope-enriched versions of the same formula have distinct applicable mass claims. A verified calculation over assumed inputs cannot be displayed as an experimentally verified batch property. Provenance records the atomic-weight table version and applicability predicate.

**Primary sources:** [CIAAW standard atomic weights](https://ciaaw.org/atomic-weights.htm) and [normal-material definition and exclusions](https://www.ciaaw.org/normal-materials.htm).

### D13 — Do not substitute inter-source spread for stated measurement uncertainty

**Location:** §§34.3, 34.5, 8.4. **Class:** evidence-quality contract gap. **Priority:** high. **Confidence:** high.

The data acquisition criteria allow stated uncertainty or a multi-source spread. Across-source spread may combine different material grades, protocols, thermal histories, systematic corrections, and genuine specimen heterogeneity. It can be a useful empirical variability statistic, but is not automatically the uncertainty of any one measurement or a valid reference error budget. Agreement can also conceal a shared bias or copied data.

Retain separate fields for within-observation measurement uncertainty, repeatability, specimen variability, between-source heterogeneity, model residual, and unresolved discrepancy. Estimate any pooled uncertainty through an explicit hierarchical measurement model with dependence and transfer assumptions. If only spread is available, label it precisely and limit its use accordingly. This works with EP-04/11/14, rather than adding another error model.

**Acceptance:** replicated copies of one biased table cannot create a tiny high-quality reference uncertainty. Different DSC scan rates cannot inflate a single well-defined measurand's uncertainty without an explicit method-transfer model. Two genuinely independent lab measurements can inform a cross-lab component when the actual design identifies it.

### D14 — Audit the measurement model behind every candidate validation target

**Location:** §§15.4, 34–36 and the proposed benchmark census. **Class:** evidence-circularity prevention and practical acquisition upgrade. **Priority:** early. **Confidence:** high.

An article column labeled crosslink density may be inferred from a measured storage modulus using rubber-elasticity assumptions, rather than independently measured by an orthogonal method. Reconstructing a modulus from a crosslink-density column derived from that same modulus tests only internal consistency. Comparing an independent recipe- or topology-based network prediction with the derived column can test the coupled network-plus-elasticity model, conditional on the elasticity assumptions; it does not independently establish microscopic network-density truth. Likewise, literature diffusivities may be fitted using the same boundary model the system is trying to validate. This is not an allegation that all such data are invalid; their inferential role must be correct.

For each target, store the source measurement equation, fitted/assumed inputs, raw channels if available, and dependencies shared with the evaluated provider. Classify a datum as an independent endpoint observation, an indirect measurement under a model, a fitted parameter, or a secondary compilation. Validate the directly observed endpoint when the latent quantity has no independent reference. Reserve mechanism claims for independently identifying evidence.

**Acceptance:** a reference `nu_e = E/(3RT)` cannot independently validate the correctness of `E = 3 nu_e RT` on the same E data. It can still be used as a transparent effective parameter or to check a separate topology model under the stated elasticity assumption. Source-derived network density and observed DMA must share their dependence links.

**Concrete source lead:** the Acacia-based PU paper below explicitly obtains crosslink density from DMA through `E′ = 3 V_e R T`. That makes it useful for this audit fixture as well as a possible formulation dataset; it does not supply independent microscopic network-density truth.

### Data and integration primary sources

- JCGM measurement result: [source](https://jcgm.bipm.org/vim/en/2.9.html)
- ISO-hosted VIM measurement definitions and measurement model: [source](https://www.iso.org/sites/JCGM/VIM/JCGM_200e_FILES/MAIN_JCGM_200e/02_e.html)
- JCGM GUM-1: [source](https://www.bipm.org/documents/20126/2071204/JCGM_GUM-1.pdf/74e7aa56-2403-7037-f975-cd6b555b80e6)
- CIAAW normal materials: [source](https://www.ciaaw.org/normal-materials.htm)
- CIAAW standard atomic weights: [source](https://ciaaw.org/atomic-weights.htm)
- NIST license categories: [source](https://www.nist.gov/open/copyright-fair-use-and-licensing-statements-srd-data-software-and-technical-series-publications)
- ThermoML archive: [source](https://www.nist.gov/mml/acmd/trc/thermoml/thermoml-archive) and [source](https://trc.nist.gov/ThermoML/)
- CC BY-NC-ND: [source](https://creativecommons.org/licenses/by-nc-nd/4.0/deed.en)
- AiiDA 1.0 primary publication: [source](https://www.nature.com/articles/s41597-020-00638-4)
- OpenFF Evaluator physical property model: [source](https://docs.openforcefield.org/projects/evaluator/en/thermodynamic-derivatives/datasets/physicalproperties.html)
- BigSMILES original paper: [source](https://pubs.acs.org/doi/10.1021/acscentsci.9b00476)
- AnIML schemas: [source](https://github.com/AnIML/schemas)
- QCSchema: [source](https://github.com/MolSSI/QCSchema)
- franken_manim inspected head: [source](https://github.com/Dicklesworthstone/franken_manim/tree/81001ba65b1885ab5cdc184b334d37fdfceaffb2)
- franken_threed inspected head: [source](https://github.com/Dicklesworthstone/franken_threed/tree/49387e1bee332afc4c6e53dbcdc7d08725a947ea)
- franken_networkx inspected README/head: [source](https://github.com/Dicklesworthstone/franken_networkx/tree/16d42659c99c5dca6112ca64de8dd6a3c0365a6f)


## Part IV — Architecture, execution, and delivery

### AR01 — Replace the sampled RSS watchdog's claimed hard guarantee with a qualified OS execution boundary

**Location:** §42.5, lines 5747–5756; §46.2–46.3, lines 6277–6306; BD-183, line 8145. **Severity:** P0. **Confidence:** high, explicit contradiction.

The plan requires an aggregate ≤16 GiB/≤8-core/≤3600-second envelope across children, retries, and resumes. Its process mechanism samples RSS and kills at a target 14 GiB. The table itself says it cannot catch spikes shorter than the sampling interval. The in-process estimate decides whether a kernel is isolated, so an underestimated small kernel can evade even that boundary. `RAYON_NUM_THREADS` controls participating Rayon pools, not all CPU use. `Child::kill` targets a child, not a documented complete descendant job tree, and does not itself reap it. A test that eventually stops a 20 GiB allocator is evidence of termination, not evidence that 16 GiB was never exceeded.

**Proposed revision:** retain cooperative checkpoints, admission estimates, and early 14 GiB warning/termination as efficiency mechanisms. Add a runner-enforced job containment contract. On Linux, qualify a cgroup v2 execution wrapper with a memory controller, swap policy, CPU bandwidth/cpuset policy, process-count bound, and process-tree termination. The wrapper can be external to first-party Rust and therefore need not add unsafe code. Admit a host class only for the limits it can actually provide. A host without equivalent controls may run only kernels whose allocation and termination are bounded by construction, or submit heavy work to a qualified runner. Make child creation enter containment before untrusted work begins; a post-spawn placement race is not sufficient. Kill and reap the whole job, including children forked during cancellation.

Be precise: even cgroup `memory.max` has documented accounting and temporary-overage semantics; do not merely replace one absolute claim with another. Define whether the promise is charged cgroup memory, RSS, virtual address space, or an application-owned arena, and state the enforcement semantics. Measure accounting and diagnostic peaks separately.

**Why this is justified:** the current guarantee is refuted by the stated limitations of its mechanism. Linux's primary documentation explicitly describes hierarchical process membership, cgroup memory accounting, CPU bandwidth limits, and `cgroup.kill` handling descendants and concurrent forks. Rust's `Child` documentation says dropping the handle does not terminate/reap the child. See sources S1–S3.

**Acceptance:** rapid allocate/touch/free spikes; forked grandchildren; simultaneous workers; a non-checkpointing loop; a kernel underestimated below the child threshold; cancellation during fork; parent crash; job migration attempt; memory and swap exhaustion. Each must leave a terminal receipt, no live descendants, and an honest account of the precise enforced limit. Test supported host classes separately.

### AR02 — Define resource currencies once, including the distinction between cores, threads, and logical partitions

**Location:** §46.2–46.4, lines 6277–6322; CG5-04, line 6641; §56.0 rule 5, lines 7949–7950. **Severity:** P1. **Confidence:** high.

The plan alternates among ≤8 cores, ≤8 threads, per-pool grants, and 16/32-worker determinism tests. CG5-04 explicitly requests 16 and 32 threads on ≤8 cores, while §56.0 requires every test to use ≤8 threads and G-SUB-08 plants a nine-thread pool as a defect. These are different constraints. Wall-time charging is also underdefined: summing elapsed time of concurrent child calls differs from elapsed lineage time and from CPU seconds. An eight-way batch can be charged eight times the wall duration if the bookkeeping uses the wrong interpretation.

**Proposed revision:** a single `ResourceContract` distinguishes elapsed monotonic wall time; CPU/core seconds; maximum simultaneously runnable CPU entitlement; process/thread count; resident/charged memory; persistent storage and output bytes; and total campaign budget. Have pools request shares from one allocator. Run 16/32 *logical partitions* through at most eight execution threads when testing partition invariance, or explicitly permit more blocked threads while bounding CPU entitlement. Specify how parallel intervals are unioned for wall accounting and summed for CPU accounting, and reserve retry budgets atomically before work starts.

**Acceptance:** two concurrent 10-second tasks consume approximately 10 seconds of job wall and their measured CPU seconds, not an arbitrary mixture; nested reservations cannot oversubscribe; the 32-partition test runs within the declared physical envelope; failed attempts remain charged.

### AR03 — Keep the per-run envelope while explicitly admitting larger, resumable scientific campaigns

**Location:** §46.2, lines 6277–6286; §53.2, lines 7495–7504; §54.9, lines 7700–7706; ADR-015/018. **Severity:** P1 strategic architecture. **Confidence:** high that the constraint eliminates many stated molecular objectives; policy choice remains the owner's.

The plan knows its one-hour lifetime lineage cap makes many SR3 quantities unavailable. It then designs restart and campaign machinery while declaring a restart chain the same one-hour run. This is internally honest, but it permanently closes research that the broader project explicitly wants. A resource rule for an individual execution should not silently become a universal ceiling on a scientific question.

**Proposed revision:** make an explicit program decision to distinguish `ExecutionAttempt`, `ResumableStudy`, and `Campaign`. Preserve per-attempt host protections. Give a campaign a finite, visible aggregate budget for CPU-hours, cost, storage, queue occupancy, and lab work; every checkpoint/resume still spends that budget. Require checkpoint identity, a declared scientific stopping criterion, numerical restart-equivalence tests, and no free retries. Expose `study.estimate` as a scientific feasibility report with uncertainty, not a single guessed runtime. Budgeted campaigns can be scheduled through DSR/rch runners without inventing a second hidden compute path.

This is a proposed policy expansion, not permission to evade an existing rule. Record it explicitly in the revised plan and its local instructions. If the owner chooses the lifetime cap, the plan should state the resulting scientific infeasibility as a program constraint, not imply that arbitrary molecular capability remains deliverable.

**Acceptance:** finite aggregate budget cannot be reset by a new attempt, a new job ID, or a resubmission; a legitimate multiday campaign survives a process restart; its scientific result is equivalent within the declared restart criterion; its total expenditure remains auditable.

### AR04 — Fix local merge enforcement and make DSR the direct CI execution path

**Location:** OPEN-SUB-12, line 7355; BD-003, line 8021; BD-027, line 8053. **Severity:** P0. **Confidence:** high, direct Git semantics.

The specified default is no remote, and a merge is a fast-forward of local `main`. A checked-in *pre-push* hook is said to enforce that fast-forward. Git invokes pre-push for `git push`, not local merges or ref updates. With no push, the check never executes. Merely checking in a hook also does not install it in Git's hooks directory/configuration.

**Proposed revision:** define DSR as the direct CI/check/build/release execution path, never GitHub Actions. Have the qualification job run `cargo xtask ci` through the sanctioned rch path against an immutable candidate tree/commit, producing a result bound to the dependency lock, toolchain, features, fixtures, policies, and actual commands. A narrow integration command verifies the receipt, expected base, and ancestry, then advances `main` by compare-and-swap. A protected remote can later enforce the same rule, but cannot be assumed in the local-only configuration. Hooks are useful convenience checks, not the authority boundary. Include explicit installation/configuration if retaining them.

DSR's retrieved README still markets it as an Actions fallback and uses `act`/native/SSH build routes. ACFS separately documents a project-specific permanent DSR-only policy. Adopting direct DSR routing for FrankenChemistry is an explicit recommendation here, consistent with that neighboring project; the ACFS file alone does not establish an existing policy in this new project. The revision must specify and test the direct project adapter; do not invent an existing `dsr ci` command or infer that all required qualification/merge semantics already exist. See S4–S6 and R5.

**Acceptance:** failed qualification prevents the integration command from advancing `main`; a stale receipt cannot qualify a changed candidate; a concurrent change to the base causes a safe retry; receipt-only publication is handled by the existing input-digest rule; no qualification path dispatches or relies on GitHub Actions.

### AR05 — Remove the impossible empty-workspace compile acceptance criterion

**Location:** BD-003, line 8021; first package creation after BD-016/BD-017. **Severity:** P0 bootstrap blocker. **Confidence:** high, Cargo source and regression fixture.

BD-003 requires `cargo check --locked` to pass on an empty workspace and a lock file to be committed. An empty virtual Cargo workspace has no package to compile. Cargo's actual package-selection code errors on that condition, and its workspace test expects `cargo check` to exit 101. This bead is an ancestor of essentially all implementation work, so the specification prevents its own bootstrap.

**Proposed revision:** create the genuine minimal `xtask`/bootstrap package in BD-003 and generate the first lock against it before requiring `--locked`, or let BD-003 validate files/syntax only and move compilation/lock acceptance to the first actual probe package. Update the crate-count and scheduling clauses consistently; do not insert a fake scientific crate just to obtain a green receipt.

**Acceptance:** execute the documented week-one procedure from an empty directory on the pinned toolchain. The first lock is generated intentionally and subsequent locked invocations cannot alter it. S7 is source evidence, not a local run: Cargo was unavailable in this review environment.

### AR06 — Make acknowledged receipt persistence crash-durable

**Location:** §42.5, lines 5758–5761; ADR-016.5, line 6115. **Severity:** P0. **Confidence:** high on Unix persistence semantics.

The writer claims durability after temporary-file write, file `fsync`, and rename. `fsync` of the file does not by itself guarantee that the containing directory entry has reached stable storage. A crash can therefore lose an acknowledged receipt's name even though the file data was flushed. Atomic visibility of rename and persistence across power loss are different properties.

**Proposed revision:** specify the filesystem/storage capabilities required by the receipt store. On the qualified Unix path, flush the complete file, atomically install its content-addressed name, and synchronize the relevant parent directory before acknowledging the commit. Handle directory creation similarly. If the append-only log has a separate sequence/head, define its commit ordering and recovery rule. The later SQLite index remains derived and rebuildable. Existing-content re-commit must verify expected bytes/digest instead of blindly trusting a name.

**Why:** the primary `fsync(2)` documentation explicitly requires a separate directory synchronization for the directory entry. See S2.

**Acceptance:** crash/fault injection after each persistence boundary; an acknowledged prefix survives recovery; unacknowledged or orphaned blobs may be collected safely; disk-full, short-write, permission, and I/O errors never produce an affirmative ACK. Run on supported filesystems, not only an in-memory fake.

### AR07 — Specify cancellation finalization and distinguish item, batch, and study terminal states

**Location:** §42.5, lines 5749–5761; §43.3, lines 5927–5939; CG4-03, line 6630; §27.2 committed idempotency/alpha policy. **Severity:** P1. **Confidence:** high specification gap and semantic inconsistency.

Completed items are said to stand after a batch cancellation, but CG4-03 says a cancelled run never yields a `SlotClaim` above `NoClaim` and records a tombstone rather than a result. The distinction between a completed item and its cancelled enclosing run is missing. A producer dropping a channel permit avoids a half-sent message; it does not by itself guarantee a durable cancellation receipt or reconcile a crash between computation and ledger acknowledgement. Content addressing deduplicates identical blobs, not logically duplicate attempts containing different timing/metadata.

**Proposed revision:** give study, batch, item, and execution attempt separate IDs/states. Persist a run intent with the already planned idempotency key before dispatch. Make terminalization an obligation handled by a bounded cancellation-shielded finalizer; reserve capacity for finalization. An atomic item may have a durable successful result even when its parent batch is cancelled. An unfinished item or ensemble estimator cannot silently use an incomplete sample. Reconcile unfinalized intents after restart and charge uncertain/missing execution accounting conservatively. Define whether a result acknowledged immediately before a crash is replayed or merely rediscovered.

Completed individual results can be retained, while any aggregate or selected subset must carry the original stopping/selection/missingness policy. Do not let engineering salvage of completed work become an unregistered statistical analysis.

**Acceptance:** cancel before dispatch, during evaluation, after result arrival, during receipt commit, and after ACK; crash at each boundary; retry the same intent concurrently; each logical item has one authoritative terminal outcome and all attempts remain visible. No duplicate alpha/lab/compute spend is silently forgiven.

### AR08 — Separate deterministic scientific payloads from nondeterministic execution receipts

**Location:** `ItemResult`, lines 5909–5916; §43.3 replay, lines 5942–5944; G-WK-06, line 5956; JSON execution log, lines 7957–7960. **Severity:** P0 contract contradiction. **Confidence:** high.

The plan requires replayed `ItemResult` bytes to match. That structure includes a `WorkerReceipt` containing charged cost. Receipts/logs also record wall time, memory, cold/warm start, timestamps, and execution identity. Correct repeated runs will generally differ in those fields. Replaying a cold run in a warm session alone changes the cost without changing the science.

**Proposed revision:** define a canonical `ScientificResult` with data, scientific input identity, algorithm/mode identity, deterministic diagnostics, and declared error semantics. Hash that payload for deterministic replay. Keep `ExecutionReceipt` as an append-only record of one actual attempt, including timing, memory, host, scheduling, transport, cancellation, and the scientific digest. A replay produces a new receipt referring to the original, and records whether the payload met the requested equivalence contract. Specify relative budgets versus absolute deadlines so captured frames do not replay an expired wall-clock deadline.

The same split should govern CLI/MCP parity: compare the canonical semantic response, not incidental request IDs or execution timing.

**Acceptance:** inject different timing, CPU contention, timestamp, or cold-start conditions; the scientific digest stays the same under a bitwise mode, execution receipts differ legitimately. A one-bit scientific change must fail bitwise replay. Under a statistical mode, use the defined statistical comparison rather than byte equality.

### AR09 — Complete the worker protocol's state machine, identities, and bounded-stream contract

**Location:** §43.2–43.3, lines 5871–5944. **Severity:** P1. **Confidence:** high underspecification; not a claim of an implemented bug.

The design is currently a set of frame names rather than a complete protocol. `EvaluateBatch` has a batch ID, while `ItemResult` shows only an item integer. The plan does not enforce a single active batch per worker or bind every result to a session epoch, logical request, and execution attempt. A delayed result after cancellation/restart, or future multiplexing, can be misattributed. The 64 MiB cap is described as bounding memory, but many frames, decompressed inputs, resident cache entries, output arrays, or an unbounded queue can exceed it.

**Proposed revision:** define a small explicit session state machine and either guarantee one in-flight batch or carry `(session_epoch, batch_id, item_id, attempt_id, request_digest)` on every response. Specify exactly one terminal outcome per item and one per batch; duplicate/reordered/unknown results; cancellation races; `Shutdown` behavior; EOF; and restart epochs. Define endian encoding, schema limits, nested collection limits, length checking before allocation, cumulative input/output/cache/queue caps, backpressure, and a control path that can read cancellation while compute or output is blocked. Hash-checking proves integrity of bytes, not permission to trust their semantic content.

Keep the compact request-kind set if useful, but express supported scientific operations in versioned, typed capability manifests. Do not make a numeric frame-kind ceiling the criterion for scientific extensibility.

**Acceptance:** randomized valid state-machine traces plus malformed lengths, repeated cancel, cancel/evaluate crossing, stale batch results, partial writes, truncated frames, oversized nested data, cache flooding, a blocked stdout consumer, and version mismatch. Test actual process transport as well as the lab replay transport.

### AR10 — Replace the total order of determinism classes with independent numerical and replay properties

**Location:** §45.1, lines 6192–6215; §45.4, lines 6248–6254; CG5-01/05, lines 6638–6651. **Severity:** P1. **Confidence:** high conceptual error.

`Exact`, cross-ISA reproducibility, fixed-host reproducibility, statistical agreement, and uncontrolled exploration are not successive levels of one property. An outward-rounded interval is a potentially sound enclosure with nonzero width, not an exact real-number answer. A stochastic estimator may be bitwise replayable for a fixed seed and statistically valid across seeds simultaneously. A perfectly deterministic physical model can be badly biased. Assigning one global class to `ledger`, `io`, or an entire mixed-function crate is also too coarse.

**Proposed revision:** compose a product of explicit properties: (1) numerical semantics: exact symbolic/rational value, certified enclosure, bounded numerical approximation, or empirical estimate; (2) replay scope: pinned environment/ISA/partition/seed support; (3) stochastic estimand and convergence/uncertainty evidence; (4) portability; (5) domain and model validity. Declare these per operation/mode with conservative composition functions. Keep upstream class tokens at the adapter boundary, but do not force richer local semantics into a total order.

A scientific paired comparison should not be refused solely because one arm is `OneHost` and the other `DeterministicPerIsa`. Its requirements are comparable estimands, a valid sampling/coupling design, numerical error treatment, and the requested replay contract. Conversely, two arms bearing the same class are not automatically paired.

**Acceptance:** a deterministic biased model does not gain authority; a statistically qualified but non-bitwise estimator can support its permitted claim; interval arithmetic remains a certified enclosure rather than exact-value arithmetic; mixed reproducibility classes can be compared under an explicitly valid design.

### AR11 — Give common-random-number contrasts a real coupling namespace

**Location:** §45.1, line 6195; §45.3, lines 6235–6237; §24.1, lines 2860–2862; paired studies in §26/27. **Severity:** P1. **Confidence:** high gap.

Streams are keyed by `(study seed, run id, kernel id, stream)`. Distinct candidate arms normally have distinct run IDs, so this keying yields different streams even if the study seed is shared. The text nevertheless promises contrasts using common random numbers. Counter-based generation solves schedule dependence, but does not by itself define what random quantity is shared across two differing computations.

**Proposed revision:** distinguish `CouplingId`, `ReplicateId`, logical random-variable address, and `ExecutionAttemptId`. Define a versioned coupling contract that maps homologous latent variables/events across arms and declares which draws are shared versus independent. Key draw addresses by stable scientific identity, not worker number, arrival order, or retry number. Preserve attempt identity for accounting without changing the scientific draw on a replay; create a new independent replicate only intentionally. Where an adaptive algorithm consumes a variable number of draws, use named logical addresses rather than a shared advancing counter.

Also check that the pre-execution run identifier is not defined as the final receipt hash; otherwise keying a seed by that identifier risks a seed/output/receipt cycle. The current text does not establish enough to call that cycle a proven defect, so the revision should simply define the input identity unambiguously.

**Acceptance:** paired arms share the intended latent draws; independent replicas do not; reordering tasks and changing worker count leaves logical samples unchanged; retry preserves draws but incurs fresh cost; a known covariance example demonstrates the expected contrast variance.

### AR12 — Promote the upstream dependency-graph receipt from optional detail to production qualification input

**Location:** §41.5, line 5616; §43.1, lines 5820–5834; worker admission §43.4/§50.1. **Severity:** P1. **Confidence:** high source-backed strengthening; the exact historical snapshot remains unavailable.

The plan correctly calls `FRANKENSIM_DEPGRAPH_SALT` an equivalence-class name rather than evidence, but its worker build/admission is satisfied by that salt. Current fs-la code explicitly distinguishes a strict dependency-graph receipt from a development salt and explains why a feature-unified dependency can change generated code without changing the crate-local feature fingerprint. A source revision plus `Cargo.lock` does not uniquely specify resolved features, target configuration, profile, or generated build inputs.

**Proposed revision:** use the development salt only for exploratory builds. Production qualification emits and verifies the upstream `FRANKENSIM_DEPGRAPH_RECEIPT`, or a compatible versioned whole-build attestation with the same closure semantics, and binds the worker executable digest to it. Include resolved package sources/features, build-script outputs and inputs, compiler/target/profile flags, target CPU features, environment allowlist, and relevant native tool versions. Store the actual qualification artifact, not just a salt string. Keep first-party input manifests small by reusing upstream facilities.

**Evidence:** current fs-la `build.rs` explicitly reads the sibling asupersync source tree, includes non-Rust build inputs, prefers `FRANKENSIM_DEPGRAPH_RECEIPT`, and says the salt is never verified graph evidence. This supports the airlock and pinning design while strengthening its admission implementation. R2 has the immutable source URL.

**Acceptance:** change only a transitive feature, codegen flag, included asset, or generated input: qualification identity must change. Identical qualified builds reproduce the applicable scientific outputs. An executable with a substituted digest cannot use an old admission receipt.

### AR13 — Reconcile pin cadence and split immutable-integrity checks from upstream-change monitoring

**Location:** §41.5, lines 5602/5613; §41.6, lines 5635–5649. **Severity:** P1. **Confidence:** high internal contradiction.

Tier A is scheduled to bump every four weeks, Tier B with the main rev at most quarterly, and all workspaces must use one revision per project. When Tier A and Tier B come from FrankenSim, these cannot all be followed simultaneously. The weekly drift tripwire hashes sources *at the locked revision*, then claims to detect changed upstream public items. A correct immutable pin does not change when upstream HEAD changes. That tripwire detects local tampering/corruption, not upstream evolution.

**Proposed revision:** choose and document either coordinated stack upgrades on a shared cadence or intentionally independent worker/main pins with versioned wire/schema compatibility and both source identities in receipts. Then separate two jobs: immutable input integrity against the pin, and a read-only candidate-upstream audit comparing a newly observed full commit to the pin. The latter classifies API, schema, numerical, license, and performance changes, opens a qualification candidate, and never silently moves production pins.

**Acceptance:** an unrelated upstream commit creates a candidate diff but leaves production results/revisions unchanged; a local file change at the pin fails integrity; shared-revision upgrades cannot land on one workspace alone; independent revisions cannot bypass schema/semantic compatibility.

### AR14 — Fix the runtime singleton gate's MCP version contradiction

**Location:** §42.7, line 5785; G-SUB-02, line 7016; ADR-008, line 9310. **Severity:** P0 for the M2 MCP gate. **Confidence:** high, literal mismatch.

The architecture isolates MCP precisely because fastmcp uses asupersync `=0.6.2`; §42.7 calls that workspace's only ID 0.6.2. G-SUB-02 then requires exactly one asupersync package ID **(0.7.0)** in main, worker, and MCP. If implemented literally, the intended isolation cannot pass the intended gate.

**Proposed revision:** express the invariant as exactly one approved runtime package/source ID *per workspace*, with version/source constraints in a workspace-specific lock manifest: main/worker at the selected 0.7-compatible pin; MCP at its admitted 0.6.2 pin until migrated. Do not require cross-process Rust type identity. Add a real IPC compatibility check for the boundary instead.

**Acceptance:** the approved split passes; two runtime package IDs within any one workspace fail; an unapproved version/source fails; upgrading MCP intentionally revises its lock and compatibility evidence.

### AR15 — Define the authority boundary for owner-only actions and sealed data

**Location:** §29.2–29.3, lines 3483–3497; §27.1, lines 3232–3238; §47.3, lines 6386–6393. **Severity:** P1. **Confidence:** high unresolved contract.

§29.3 specifies session tokens and owner-only capabilities; §47.3 says the system holds no credentials, tokens, or keys. Owner-only socket permissions distinguish Unix users, not a human owner from an agent with shell access under that same Unix user. Excluding admin verbs from MCP does not make the owner CLI or direct socket inaccessible. Similarly, keeping a blind file on an agent-readable filesystem cannot implement a confirmation-only data boundary.

**Proposed revision:** declare the intended threat model. For cooperative agents, explicitly describe capability policy as an accidental-misuse barrier. For strong separation, enforce scoped principals at the daemon and filesystem/process boundaries: a separate confirmation service identity, separate custody of blinded data, and an owner authorization channel that an ordinary run client cannot mint. Keys or credential operations can live in an external OS/DSR/custodian service; the chemistry binary need not store long-lived secrets. Bind authority to action, artifact, campaign, scope, expiration/revocation, and the relevant query. Hash addressing supplies integrity; it does not authenticate a principal or establish independent custody.

**Acceptance:** the same unauthorized ingest/campaign mutation is denied via MCP, CLI, and raw socket; direct filesystem reads of sealed data are unavailable to the run principal; an old or widened capability cannot be replayed; legitimate owner actions still work without an arbitrary prompt on every harmless read.

### AR16 — Separate worker scientific admission from performance targets

**Location:** G-WK-01/07, lines 5951–5957 and 7020; KILL-WK-03, line 7206; BD-082, line 8147. **Severity:** P1. **Confidence:** high policy/semantics defect.

A worker that produces correct, domain-valid results with 1.1 ms median IPC or 6% overhead fails a gate that forbids all continuum-backed claims, scores, and even physical gate PASS records. IPC latency does not invalidate an otherwise qualified thermal calculation. The gate converts a product efficiency target into scientific admissibility and can leave years of continuum functionality as permanently unclaimable diagnostics.

**Proposed revision:** separate (a) scientific/numerical/interface correctness qualification, (b) execution eligibility under the requested resource contract, and (c) efficiency/service-level objectives. A correct result remains usable within its authority/domain even when a performance target misses, provided the actual job stayed within its declared budget. A serious slowdown should trigger batching/vectorization/caching/protocol redesign, cost disclosure, or a restricted workload class. Retain hard refusals for incorrect identity, invalid numerics, unsupported domains, unbounded resources, or unavailable execution.

**Acceptance:** deliberately insert transport delay without changing scientific bytes; the scientific qualification remains valid and performance status degrades. Corrupt an input/output or violate a hard resource contract and admission fails. This yields a stronger product without granting unsupported physical authority.

### AR17 — Add an explicit single-ISA phase branch instead of an impossible cross-ISA acceptance conjunction

**Location:** §45.4, lines 6241–6249; BD-062/063, lines 8113–8114; §54.2 acceptance, line 7599. **Severity:** P1. **Confidence:** high ambiguity/contradiction.

The plan allows work to proceed without an aarch64 host by declaring `DeterministicPerIsa` and leaving CG5-02's cross-ISA arm `PENDING`. BD-062 even says BD-063 records it live for the planted arm only. But BD-063 requires all 29 M0 gates to have both arms at HEAD, and M0 acceptance again demands each pass its honest and planted arms. This is not represented among the named phase branches. The dependency graph can be acyclic while these predicates cannot all be true.

**Proposed revision:** generate required gate obligations from claimed capability/host coverage. A single-ISA release can exit its tooling phase with honest same-ISA claims and an explicitly deferred cross-ISA capability; it cannot claim a cross-ISA pass. Alternatively make acquisition of the second host a real blocking dependency with capacity and date. Avoid counting a dead honest arm as a live complete gate.

**Acceptance:** run the phase evaluator on both a qualified dual-ISA manifest and a single-ISA manifest. Each produces the correct permitted claims, outstanding obligations, and exit status. No `PENDING` value is silently coerced to PASS.

### AR18 — Keep refusal tests green while requiring positive scientific utility for product milestones

**Location:** BD-130/132/186, lines 8226–8231; BD-142/177, lines 8246/8321; §54.3–54.4. **Severity:** P1. **Confidence:** high strategic concern; plan already labels tooling fallbacks honestly.

The plan carefully avoids calling synthetic receipts physical validation. Nevertheless, the public journeys can remain green because every physics query is refused, and phases can exit on tooling fallbacks. That proves a valuable boundary but not that the system helps a scientist make a better decision. A project can satisfy enormous numbers of gates while becoming an elaborate refusal engine.

**Proposed revision:** maintain separate scorecards for engineering correctness, scientific capability, and decision utility. For each target user task report answerable coverage, valid abstention/refusal rate, decision error conditional on answering, cost/time, and improvement over the named cheaper baseline. Product exits need at least one positive, independently scored decision task or a demonstrated experiment-selection gain, alongside all safety/refusal tests. Unavailable data is reported as a coverage deficit and drives the acquisition plan; it does not need to be hidden to keep software qualification green.

Allow a legitimately useful experimental-design product to count even before absolute property prediction succeeds: for example, measurably reduce the number of lab tests needed to distinguish two mechanisms at fixed error control. This raises ambition and brings value forward.

**Acceptance:** an implementation returning `Refused` on every query passes only its refusal-safety suite, fails positive product utility, and shows zero answerable coverage. A scoped useful model with honest abstention can pass its own scientific milestone without pretending to solve the entire flagship.

### AR19 — Scope failure and no-data consequences to the hypothesis actually tested

**Location:** ADR-016.12, line 6122; §54.4 D-003, line 7628; §54.10, lines 7712–7716; §56.5, lines 8250–8275; KILL-RUNG-01. **Severity:** P1. **Confidence:** high scope mismatch.

Absence of a PU network series/lab at month 3 freezes thermo-bridge, mesoscale physics, durability, worker laws, and later MD across the program. Yet a missing PU dataset does not establish that a PCM crystallization/thermal question with usable DSC data, a coating diffusion question, or a molecular liquid descriptor lacks value. Likewise one network-ladder comparison cannot falsify every rung/family/observable. The plan distinguishes `UNMEASURED-KILLED` from a measured miss in records, which is good, but gives them similarly broad investment consequences.

**Proposed revision:** attach each gate/kill to `(hypothesis, operation, material family, observable, domain, intended use)` and propagate only through actual evidence dependencies. Distinguish disproven, underpowered, unavailable, awaiting acquisition, operationally blocked, and superseded. A failed route should produce a next discriminating experiment, alternate model, or new acquisition strategy before a global freeze is considered. Use portfolio budgets to control spend, not blanket refusal to build unrelated physics.

Retain stopped lanes as designs with re-entry criteria, but avoid the fiction that an indefinitely gated, unfunded lane is an active delivered ambition. Give each major research avenue a finite exploration tranche and an explicit continuation decision.

**Acceptance:** remove only the PU-series dataset from a scenario with valid PCM DSC data: PU-network qualification blocks, PCM thermal/crystallization work still schedules. A measured failure of one law changes only dependent claims and automatically identifies the exact downstream requalification set.

### AR20 — Replace universal zero-code extensibility with a two-level extension contract

**Location:** NS-09/§37.6; §43.2 request-kind ratchet; §44.4 crate/charter rules; BD-184, line 8320. **Severity:** P1 for promised generality. **Confidence:** high logical limitation.

A new flagship can be data-only when its entities, observables, kernels, and extraction semantics already exist. A truly new measurement or physical process sometimes requires code. Testing the third flagship on a deliberately chosen existing vocabulary proves composability, not universal zero-code extension. A closed kernel/request vocabulary, fixed crate count, no new charter, and a promise of arbitrary new applications can only be reconciled by returning a refusal for new science.

**Proposed revision:** promise data-only *composition* within admitted vocabulary, plus a rigorous extension path for new semantics. An extension contributes a versioned schema, units and semantic kinds, parameter/domain constraints, executable kernel/adapter, scientific error model, cancellation/resource contract, reference fixtures, and admission evidence. Register capabilities by stable namespaced IDs; keep transport control verbs compact. Unsupported extensions are discoverable gaps with testable contracts, not new flagship-specific crates.

**Ambition increase:** make the system a scientific extension platform in which a new instrument, law, or material family can become available to every future flagship after one qualified integration. Stage cross-scale derivatives/adjoints as an explicit capability when scientific ROI justifies them; §43.5 acknowledges that the process boundary currently excludes in-process cross-scale adjoints, but the long-term architecture should leave a sensitivity/JVP/VJP contract possible.

**Acceptance:** one new flagship uses only data; a second intentionally introduces a genuinely new observable and receives a precise gap contract; after a qualified generic extension, it runs without adding flagship-specific Rust. Compatibility and domain checks remain mandatory.

### AR21 — Convert the verified bead graph into a capacity-aware research schedule

**Location:** §54 milestones; §56.1, lines 7963–8007; §56.7 branch manifests. **Severity:** P2. **Confidence:** high distinction between graph validity and schedule feasibility.

I independently reproduced the base graph facts: 193 beads, 453 edges, no unresolved dependencies, no edge violating the table's topological order, and longest chains of 7, 27, 39, and 47 vertices to BD-016, BD-075, BD-142, and BD-180. These checks are correct and worth retaining. They do not establish that 31.0k–63.5k non-test lines plus 29 live gates, source qualification, and data curation can be completed in eight weeks, or that the scarce owner, maintainer, lab, and dual-ISA resources can serve all dependent work.

**Proposed revision:** attach effort ranges, required skill/resource, earliest scientific information date, external lead time, and uncertainty to work packages. Generate a resource-constrained schedule with optimistic/base/stress scenarios and a critical path that includes owner decisions, instrument availability, acquisition windows, and compiler/toolchain blockers. Separate hard scientific dependencies from phase-order policy dependencies. Pull high-information probes, witness qualification, data acquisition, and solver feasibility forward in parallel; do not wait for every low-level crate to be fully elaborated before learning whether the science can work.

This is a way to move more ambitious work earlier with bounded risk, not a request to shrink it. The program should continuously optimize time to decisive scientific information.

**Acceptance:** introduce a delayed lab or unavailable host and regenerate the consequences automatically; identify work that still proceeds; no date is labeled feasible solely because the graph is acyclic.

### AR22 — Generate repeated gate, phase, dependency, and authority tables from one typed specification

**Location:** §§41–56, Appendices F/J/K; repeated gate and bead definitions. **Severity:** P2. **Confidence:** high, several concrete contradictions demonstrate need.

The plan has 991 indexed IDs plus 193 beads and 39 WPs. My Appendix K count check found no duplicate indexed IDs and confirmed the stated total. The issue is semantic duplication, not broken numbering. The same rule appears in an architecture section, gate row, kill row, phase acceptance table, bead acceptance paragraph, ADR, and index. The runtime-version, cross-ISA, performance-admission, and cancellation inconsistencies illustrate how prose can drift even when all IDs reconcile.

**Proposed revision:** make a compact typed source of truth for operations, gate predicates, branch conditions, dependency edges, outcomes, allowed claim effects, required evidence, and resource constraints. Generate the prose registers and task imports from it. Check satisfiability of phase obligations, missing evidence producers, contradictory version ranges, conflicting resource units, and branch compositions. Keep explanatory scientific prose human-authored, but link it to normative objects.

Model a gate outcome as more than a Boolean: `Passed`, `Failed`, `NotRun`, `Unavailable`, `NotApplicable`, `Superseded`, each with evidence and scope. A fallback has an explicit permitted capability set. This makes exact scientific ceilings machine-checkable without proliferating more hand-maintained bureaucracy.

**Acceptance:** plant each contradiction identified in AR05/AR14/AR17 and a branch with an orphan obligation; the plan compiler rejects it. Regenerating all registers yields no manual count/version/cross-reference edits.

### AR23 — Treat code size and crate count as diagnostics, not barriers to correctness or discovery

**Location:** §44.3–44.5, lines 6092–6168; creation/LOC schedule §54.11. **Severity:** P2. **Confidence:** high policy tradeoff.

The plan has good reasons to avoid breadth without scientific use. It nevertheless makes speculative LOC ranges hard merge barriers, forbids positive-LOC correctness fixes at a ceiling, freezes unexercised crates based on a runtime trace span, and restricts the exact number of packages. A trivial public API call can satisfy the trace criterion without user value. A needed boundary type is put in `fchem-elements` partly to avoid adding a small foundational package, although exposure/checkpoint/run IDs and determinism are not chemical element semantics. These controls can reward metric gaming and make legitimate corrections harder.

**Proposed revision:** keep architecture charters, dependency layering, explicit consumers, dead-code checks, and scientific utility budgets. Permit correctness/security/data-integrity fixes immediately with a tracked complexity debt record. Evaluate package boundaries by semantic ownership and build isolation, not exact package count. A minimal `fchem-core`/identity/wire-foundation package is an acceptable alternative if it prevents a chemical element module becoming a miscellaneous dependency sink; moving that module can also work without a new crate. Count meaningful exercised capabilities and scenarios, not one trace span per crate. Use LOC as an early signal to inspect design, with measured maintenance/build costs, not a physical law.

**Acceptance:** a required positive-LOC correctness fix is possible without a deadlock; a no-op journey call does not satisfy capability coverage; a legitimate semantic extraction can preserve behavior while improving dependency isolation.

### AR24 — Add complete, offline-replayable scientific capsules with incremental requalification

**Location:** §29.2 `replay`/capsules; §42.5 ledger; §43.3 replay; FD-09 fs-package/fs-checker; §56.6 M4 verification bundle. **Severity:** P2 ambition addition. **Confidence:** high fit with existing design.

The plan already has hashes, receipts, package/checker integration, and a future verification bundle. Extend these into a complete scientific capsule rather than another parallel storage system: the transitive artifact closure needed to reconstruct a decision, the exact scientific payload, model/input/schema identities, source/build attestations, random coupling design, experiment registration, raw/processed evidence lineage, claim policy, resource contract, and replay commands. Make failure/refusal traces first-class capsule contents too.

Add an evidence dependency graph that answers: which decisions become stale if a calibration, source value, constitutive card, numerical method, or policy changes? Recompute only the affected nodes while preserving valid independent branches. Separate byte identity, semantic equivalence, and evidence authority so a harmless presentation change does not invalidate all science and a changed scientific input cannot reuse an old qualification.

**Why this is compelling:** it turns the project's accounting infrastructure into a usable scientific artifact: another scientist or agent can inspect, challenge, reproduce, and extend a complete result without reconstructing hidden environment assumptions. It also makes the rapidly changing sibling ecosystem tractable.

**Acceptance:** on a clean qualified host with network disabled, replay a capsule using only its declared contents; deleting any required artifact yields a named missing dependency. Change one calibration and verify exactly the dependent claims are withdrawn/recomputed. Confirm the packaging path respects source/data redistribution rights already modeled by the plan.

### AR25 — Keep numerical proof claims distinct from empirical deterministic-function testing

**Location:** §44.5 transcendental doctrine, lines 6160–6161; §45.1–45.3, lines 6194–6233; fs-math/fs-ivl reuse. **Severity:** P2 preventive hardening. **Confidence:** high distinction; no specific existing FrankenChemistry numerical failure alleged.

Current `fs-math::det` documents deterministic arithmetic construction and ULP budgets measured against platform libm. That is useful reproducibility/accuracy evidence, but a tested maximum error is not automatically a universal enclosure theorem. As the ambitious system expands to interval-valued kinetics, sensitivity, implicit solvers, and inverse design, it must not turn those measured budgets into certified interval bounds without a sound rounding/error argument.

**Proposed revision:** include the provenance of each numerical bound in the operation contract: analytical proof, exhaustive finite-domain result, verified interval algorithm, differential high-precision test, or empirical benchmark. `Verified` numerical enclosures require the appropriate sound bound over the declared input domain. Deterministic empirical approximations remain available for efficient estimation, with an error model and independent high-precision fixtures. Extend qualification at overflow/underflow, cancellation, discontinuities, singularities, and domain boundaries.

This expands the future ability to do certified robust design while retaining fast approximate paths. It should use fs-ivl and upstream proof facilities where admitted, not duplicate numerical owners gratuitously. R2 contains the exact deterministic-math source inspected.

**Acceptance:** an empirical ULP test alone cannot mint a universal enclosure certificate; a certified interval extension encloses independent high-precision references on adversarial domains; deterministic replay and numerical soundness are tested separately.

### Additional consistency corrections

- §49.3's use of string-enum flags because of a known upstream Boolean-parser problem should be recorded as a versioned interop restriction, with parser conformance tests and an upstream repair/retirement path. Do not allow an accidental parser bug to become permanent universal JSON semantics.
- The “one class per crate” and “all ledger/wire/io is Exact” clauses should be updated everywhere after AR10, including admission maps and gate registries; otherwise the new local types will be forced back into the old model.
- `#![deny(unsafe_code)]` plus an allow-ban addresses first-party source only. Prefer `forbid(unsafe_code)` where feasible, and declare the trusted transitive/runtime/launcher boundary explicitly. “Unsafe ledger empty by construction” must not be read as “entire dependency stack has no unsafe code.” The plan already permits transitive registry dependencies; their mere presence is not a violation of its direct-dependency policy.
- A complete locked-source audit should use full commit IDs and include actual fetched blobs/artifact hashes. Source line references at a moving checkout are not portable evidence. Failure to fetch a historical short ref is a reproducibility task, not a license to replace historical measurements with current README claims.
- The OPEN summary count appears off by one relative to Appendix K's 110 total rows; this is minor and is best fixed by AR22 rather than a prominent editorial criticism.

### Source inspection log and primary bibliography

The plan itself is the source for its specified behavior. The following external sources support engineering facts or verify integration assumptions. These are source inspections, not evidence of successful builds or physical correctness. 

#### R1 — asupersync at the plan's resolvable pin

Full commit: `9c64d5d890577de8d5ae414adf8250c14bc196bd` (plan short `9c64d5d89`).

- [Cargo.toml](https://github.com/Dicklesworthstone/asupersync/blob/9c64d5d890577de8d5ae414adf8250c14bc196bd/Cargo.toml): version 0.7.0; edition 2024; runtime/process/service default features; workspace constituents.
- [src/lib.rs](https://github.com/Dicklesworthstone/asupersync/blob/9c64d5d890577de8d5ae414adf8250c14bc196bd/src/lib.rs): inspected lines 430–540; `Cx`/`Scope` exports and `full-runtime`-gated `LabConfig`/`LabRuntime` exports.

These support reuse of the existing runtime boundary, not the claim that a consumer compile already succeeds.

#### R2 — FrankenSim at the current retrievable snapshot

Full commit: `30e9e625ff07b603ecde89999a50d1530dd257b7`, observed 2026-11-28. The plan's `93cb0d8678` returned “No commit found for ref”; no claim about historical build health follows.

- [fs-la/build.rs](https://github.com/Dicklesworthstone/frankensim/blob/30e9e625ff07b603ecde89999a50d1530dd257b7/crates/fs-la/build.rs): inspected lines 1–100 and 190–320; real sibling asupersync reads and dependency receipt versus development salt distinction.
- [fs-qty/Cargo.toml](https://github.com/Dicklesworthstone/frankensim/blob/30e9e625ff07b603ecde89999a50d1530dd257b7/crates/fs-qty/Cargo.toml): direct production dependency fs-blake3; fs-propcheck dev dependency.
- [fs-evidence/Cargo.toml](https://github.com/Dicklesworthstone/frankensim/blob/30e9e625ff07b603ecde89999a50d1530dd257b7/crates/fs-evidence/Cargo.toml): direct production dependencies fs-blake3, fs-obs, fs-qty; supports lightweight leaf strategy.
- [fs-thermochem/Cargo.toml](https://github.com/Dicklesworthstone/frankensim/blob/30e9e625ff07b603ecde89999a50d1530dd257b7/crates/fs-thermochem/Cargo.toml): fs-math, fs-matdb, fs-qty production dependencies, fs-evidence dev dependency.
- [fs-math/src/det.rs](https://github.com/Dicklesworthstone/frankensim/blob/30e9e625ff07b603ecde89999a50d1530dd257b7/crates/fs-math/src/det.rs): inspected first 180 lines, explicitly re-fetched first 65 at immutable ref. Deterministic elementary functions, empirical ULP test budgets.
- [fs-eproc/src/lib.rs](https://github.com/Dicklesworthstone/frankensim/blob/30e9e625ff07b603ecde89999a50d1530dd257b7/crates/fs-eproc/src/lib.rs): inspected first 220 lines; `BettingEProcess::rejects_at` compares log wealth with `-ln(alpha)`. This corroborates the confidence-sequence/e-process distinction in EP-06.

#### R3 — franken_networkx at the plan/current full pin

Full commit: `16d42659c99c5dca6112ca64de8dd6a3c0365a6f`.

- [fnx-algorithms/Cargo.toml](https://github.com/Dicklesworthstone/franken_networkx/blob/16d42659c99c5dca6112ca64de8dd6a3c0365a6f/crates/fnx-algorithms/Cargo.toml): version 0.4.1, default features empty; fnx-runtime and other fnx crates plus unconditional Rayon 1.10.0, serde and supporting registry crates. Confirms the Rayon/concurrency dependency consideration. No claim that default features import a second asupersync.

#### R4 — FrankenSciPy current snapshot

Full commit: `86002a08db00de6490543029aedadf894c739de0`.

- [fsci-integrate/Cargo.toml](https://github.com/Dicklesworthstone/frankenscipy/blob/86002a08db00de6490543029aedadf894c739de0/crates/fsci-integrate/Cargo.toml): fsci-opt, fsci-runtime, fsci-sparse, nalgebra 0.35; explicit optional benchmark features. This is evidence that a suite name alone does not describe dependency closure or feature policy. No runtime singleton or build success is inferred from this manifest alone.

#### R5 — Doodlestein Self-Releaser

Full commit: `e58169f330499c1e3c9240386780268ce8204107`.

- [README.md](https://github.com/Dicklesworthstone/doodlestein_self_releaser/blob/e58169f330499c1e3c9240386780268ce8204107/README.md): inspected first 220 lines, with key feature section re-fetched at immutable ref; local act and native SSH build paths, multi-platform build, signing/SBOM described. The proposed direct FrankenChemistry adapter should be specified and tested independently of this fallback framing.
- [ACFS AGENTS.md at an observed source snapshot](https://github.com/Dicklesworthstone/agentic_coding_flywheel_setup/blob/8221c3b7a78bf159fb7bcbbc90feb06c7a29b2b6/AGENTS.md): The source documents ACFS's project-specific permanent CI/automation policy: DSR directly, no GitHub Actions. I have not treated a README feature assertion as a tested DSR integration.

#### Primary engineering documentation

- **S1:** [Linux cgroup v2](https://docs.kernel.org/admin-guide/cgroup-v2.html). Relevant concepts: hierarchical membership/accounting, memory.max limitations, CPU bandwidth, cgroup.kill process-tree semantics.
- **S2:** [fsync(2)](https://man7.org/linux/man-pages/man2/fsync.2.html).
- **S3:** [Rust std::process::Child](https://doc.rust-lang.org/std/process/struct.Child.html).
- **S4:** [Git githooks](https://git-scm.com/docs/githooks). Hook discovery uses Git's hooks path/configuration, not arbitrary checked-in files.
- **S5:** [Git update-ref](https://git-scm.com/docs/git-update-ref).
- **S6:** DSR source R5 above, not an assumed generic CI service.
- **S7:** [Cargo package selection source](https://github.com/rust-lang/cargo/blob/39eba940bf913a566c4763c836cbe24b9f975200/src/ops/cargo_compile/packages.rs), inspected lines 1–180; empty selection in a virtual workspace errors. [Cargo workspace regression tests](https://github.com/rust-lang/cargo/blob/39eba940bf913a566c4763c836cbe24b9f975200/tests/testsuite/workspaces.rs), GitHub search returned the `cargo check` test expecting exit 101 and the no-members message. Related primary issue [#17194](https://github.com/rust-lang/cargo/issues/17194), corroborates current virtual workspace behavior.


## Part V — Ambitious product and research extensions

These are larger research programs that build on the detailed fixes above. Their value should be demonstrated through the specified comparisons and experiments.

### A01 — Make inverse materials design a coupled inference and decision system

**Locations to extend:** §§12, 19, 24, 26, 31, 36, 54.

Represent recipe, process, uncertain latent material state, forward laws, observations, and discrepancy in one typed graph. Forward simulation predicts protocol traces; inverse inference estimates the set or distribution of states compatible with observed traces; experimental design chooses interventions that separate plausible explanations; design optimization chooses controllable recipes/routes. Every factor states its units, domains, assumptions, conservation obligations, uncertainty links and derivative availability. The graph is an extension of the existing handoff and study machinery, not a competing ledger or claim system.

**Flagship demonstration:** infer cure/network/uptake alternatives from DMA, DSC, mass and tack traces, identify which one additional protocol separates them, then generate a recipe/process edit with its predicted effect and validation requirement. Compare decision quality at equal data and compute to independently fit per-property models.

### A02 — Build a certified feasibility and impossibility engine

**Locations to extend:** §§16, 25, 26, 38.

Use exact balances, conditional mathematical bounds and interval/relaxation solvers to prove that a requested specification is impossible within a declared recipe/process/duty family, or that a candidate is feasible across stated tolerances. For cooling, account for accessible latent energy, sensible heat, heat exported to the environment, finite transfer rate, compression, and recharge. For coatings, expose mutually incompatible feel, process, adhesion, and durability requirements as minimal conflicting sets.

Return assumptions, a mathematical witness, and the smallest legitimate specification or design-space change that restores feasibility. This extends the existing knob-flip and grid logic to continuous constraints when justified. A conditional proof must not claim a physical result outside its premises.

### A03 — Add process-to-microstructure and manufacturing transfer as flagship research

**Locations to extend:** §§15–20, 31, 38–39, 54.

The current route identity is necessary but does not predict what the route creates. Add staged reduced cure/foaming/film-formation models, then more detailed mechanisms when they improve decisions: exotherm, reaction extent, viscosity evolution, blowing versus gelation, gas retention, cell nucleation/coalescence, shrinkage, solvent loss, substrate wetting and capsule damage. Validate stage outputs separately and the complete route-to-observable chain independently.

Optimize feasible process windows and yield, then test transfer across thickness, mold geometry, mixing and scale. A good small coupon is not automatically a good manufactured cushion or coating. Product-specific geometry remains journey data where the general operator exists.

### A04 — Extend catalog search to synthesis-aware creation

**Locations to extend:** §§26.3, 31.4, 18.

Keep a catalog-backed route for immediately purchasable ingredients. Add an exploratory molecular/polymer route generator whose output is a candidate reaction/process program with atom/equivalent balance, route precedent, available precursors, compatibility constraints, likely byproducts, uncertain yield and purification needs. A sourcing record can describe a synthesis route; it should not require the finished new molecule to be commercially sold.

Permit properly authorized exploratory laboratory requests with explicit unknowns; product acceptance still needs the full evidence policy. This makes novel chemistry a productive path without granting fabricated confidence. Evaluate novelty, route feasibility and empirical performance separately.

### A05 — Add discovery through model disagreement and partial identification

**Locations to extend:** §§11, 27, 28, 36.

The existing mechanism atlas and VOI pilot are useful foundations. Extend them to selecting experiments that distinguish entire mechanism families, identify non-identifiable combinations, or discover missing state variables. Maintain a challenge bank of observationally equivalent mechanisms. Choose interventions on humidity, oxygen, temperature order, thickness, washout and mechanical cycling that force predictions apart. Model-conditional candidates may be scientifically valuable even when ineligible for acceptance; the diagnostic-measurement exception should be consistently represented across all summaries.

Evaluate recovery of the correct mechanism or useful equivalence class in hidden synthetic worlds, followed by blinded physical challenges. State when data identify only a combined rate or modulus rather than individual microscopic parameters.

### A06 — Make human perception a qualified research lane

**Locations to extend:** NONGOAL-07, §§23, 38–39, 54.

Retain the strict distinction between heat transfer, probe tack and subjective feel. Add a future perception lane with instrument-conditioned sensory models, randomized blinded comparisons, within-person repeatability, participant and environmental effects, and prospective transfer tests. This directly addresses what makes cooling foam and soft-touch coatings useful. Qualification can be narrow and population-specific; absent evidence, retain the instrumental claim. Merely banning perception forever would freeze the system short of its flagship questions.

### A07 — Add a visual workbench tied to the same scientific record

**Locations to extend:** NONGOAL-09, §29, §41.3.

Create a recipe/process/state/evidence explorer: manipulate a controllable ingredient or process step, see changed predictions and assumptions, inspect the time trace and uncertainty contribution, compare counterfactual hypotheses, and inspect why a claim was granted or refused. Give franken_manim a named consumer for deterministic explanatory exports, and franken_threed a later consumer for geometry and field views once the relevant renderer path is qualified. Keep renderer outputs downstream of a scientific snapshot so a visualization cannot manufacture authority.

Repository inspection supports feasibility as an integration direction, not blanket readiness: manim's README explicitly describes a target state in places; its workspace contains rendering, scene, output and runtime crates. ThreeD's README limits current capability and states no speedup measured. Pin and validate the exact consumer path.

### A08 — Add decision economics and manufacturing yield without conflating them with accuracy

**Locations to extend:** §§25–27, 31, 38–40.

Augment the existing search objective and compute costs with explicitly modeled material cost, loading, supply alternatives, coating coverage, processing energy/time, scrap/rework, shelf stability and batch-to-batch yield. Requirements remain independent and mandatory; cost does not buy acceptance. Track Pareto fronts and expected decision loss under declared prices and duties. The output is a recipe/process portfolio robust to supplier substitutions and variation, with uncertainty in each economic input. Integration with accounting/distribution systems should be by narrow data adapters after an actual consumer is defined.

### A09 — Add reusable, transferable learning across materials families

**Locations to extend:** §§12.5, 14, 26–27, 34.

Go beyond a binary per-slot win against the null. Share learned discrepancy and process representations across related systems with explicit hierarchical pooling and provenance. Retain no-transfer baselines, family-level holdouts and local qualification. The payoff is learning that an experiment on one capsule shell, polyol family or substrate changes decisions elsewhere, without declaring every neighboring family validated. Measure improvement in held-out decision utility per experiment and false transfer rates.

### A10 — Add a benchmark of scientific discovery, not only numerical agreement

**Locations to extend:** §§2, 28, 48, 54.

Create multi-episode hidden challenges requiring a new candidate, discrimination of a missing mechanism, robust processing, and a physical or independently generated confirmation. Score useful material improvement, experiments consumed, decision regret, calibration and the quality of remaining uncertainty. Keep the existing exact-invariant and planted-defect batteries, but evaluate whether the whole system changes real formulation choices. Blinded challengers and benchmark refresh protect against optimizing to the published fixtures.


## Part VI — A revision program that increases capability

### 1. Repair the contracts before encoding them in more gates

First revise the scientific quantity types, operation-specific authority, measurement transformation roles, uncertainty-source graph, and scientific-result versus execution-attempt identity. These decisions affect nearly every future crate. Writing more local assertions before correcting their semantics would multiply the cost of changing them.

Use one worked end-to-end trace as the design test: an actual weighed recipe and route, uncertain conversion and morphology, a specified specimen and history, a measured DMA/DSC/thermal trace, an extracted observable, a fitted model, a candidate modification, and a confirmation experiment. Require every boundary to answer: what is known, what is assumed, what is measured, what is inferred, what uncertainty is shared, and what operation is permitted? Keep the implementation narrow at each step while making the scientific contract complete.

### 2. Make the first positive scientific result a coupled decision

Choose one tractable formulation/process family with actual evidence, rather than waiting for every rung to mature. For the PCM foam, a useful first coupled result is a comparison of recipes and processing windows at fixed mass/cost and specified load/contact/recharge history. The forward chain must include achieved density/morphology or an explicit uncertainty set, actual accessible enthalpy, contact and boundary conditions, and recharge. For the coating, a useful counterpart is discriminating reversible sorption, physical aging, scission, and surface residue using jointly designed mass, mechanical, chemical, and tack measurements.

A positive milestone can be either a validated design improvement or an experimentally demonstrated reduction in the number/cost of assays needed to make the correct decision. Both are valuable scientific products. A green refusal journey alone is an engineering milestone, and should remain visibly separate.

### 3. Run scientific de-risking and infrastructure work in parallel

The dependency DAG already checks out. Add resource and information dependencies: laboratory access, owner choices, instrument calibration, source rights, qualified runner capacity, and experimental duration. Pull the smallest decisive experiments and source-compatibility probes forward while the general framework develops. Do not let missing PU-network data automatically freeze an independently useful PCM or transport workstream.

| Revision stage | Deliverables | Evidence that the stage worked |
|---|---|---|
| Contract repair | Revised claim/measurement/uncertainty schemas; corrected scalar examples; executable gate predicates; workspace-specific version obligations | The counterexamples in EP-01/02/03/08/09 and the contradictions in AR05/14/17 are handled correctly. |
| Qualified execution and curation | Real bootstrap package; direct DSR adapter; durable ledger; bounded worker protocol; qualified runner; event-level data deduplication; normalized instrument records | Crash/cancellation/resource fixtures pass; a clean capsule replays; measured-derived evidence remains usable without being mislabeled. |
| First joined science path | Reduced process model, state-aware constitutive model, measurement operators, whole-pipeline endpoint validation | A held-out route/formulation changes a real decision at a stated risk and cost. |
| Active scientific learning | Randomized/block-aware experimental designs, ambiguity sets, observability reports, sequential acquisition/stopping | At fixed error control, the system improves decision quality or reduces experimental cost relative to explicit baselines. |
| Platform expansion | Synthesis routes, material architecture, multiphase/aging/surface models, richer transport/adhesion, new scientific operations, budgeted long campaigns | A new problem becomes expressible through a qualified generic extension and transfers useful learning without claiming unsupported universality. |

These are dependency priorities, not an unsubstantiated new calendar. The revised capacity model should assign dates and uncertainty from the actual staffing, lab, and runner situation.

### 4. Measure the right kind of progress

Keep three independent scorecards:

1. **Engineering integrity:** deterministic payload replay where promised, numerical conformance, no silent metadata loss, correct resource/cancellation behavior, and crash durability.
2. **Scientific capability:** what quantities and decisions are supported for which materials, histories, and selection policies; calibration/coverage; unresolved mechanisms; and answerable coverage.
3. **Research and product value:** improvement of candidate quality, robust manufacturability, experiments consumed, time to a useful decision, downstream regret, and validated transfer to a new family or geometry.

A framework can be excellent on the first scorecard and incomplete on the others. The revised plan should make that visible without pretending it is failure of the entire program. Conversely, passing hundreds of engineering gates should not be presented as evidence of useful materials discovery.

### 5. Give every major ambitious feature an earned extension path

The long-term system should be able to add a new law, observability operator, instrument, surrogate, synthesis route, or material architecture with a versioned semantic contract and qualification package. Within the current vocabulary, new journeys should remain data-only. New scientific meaning may require a general code extension. The success criterion is that the extension benefits later problems and preserves evidence semantics, rather than that all future science was anticipated in the first enum.

This is where the suite can become unusually accretive: a measured sorption operator improves coating inference, process prediction, humidity-conditioned mechanics, and durability; a qualified capsule population model improves cooling, thermal storage, and architecture design; a calibrated measurement operator improves both parameter estimation and experiment selection. Reuse should be counted in valid new decisions and information gained, not merely shared crate calls.

## Part VII — Concrete data leads and acquisition checks

The following are useful leads found during this review, not a claim that the plan's validation corpus is now complete. They have not passed FrankenChemistry's full material/method/uncertainty/independence admission policy. In particular, an open article is not automatically an available raw dataset, and multiple formulations in one article are not independent publications or laboratories.

| Primary source | Observable opportunity | Important scope and ingestion limits |
|---|---|---|
| [Palle et al., 2023, Effects of NCO/OH Ratios on Bio-Based Polyurethane Film Properties Made from Acacia mangium Liquefied Wood](https://www.mdpi.com/2073-4360/15/5/1154), DOI 10.3390/polym15051154 | Four reported NCO/OH formulations; DMA, FTIR, and solvent-extractable fraction; a candidate fixture for measured versus inferred network quantities. | DMA uses a 10 Hz, 10 °C/min protocol; this is a particular bio-based chemistry, not a generic soft-touch PU series. Crosslink density is inferred from DMA. The article says underlying data are available on request; the article's CC BY license does not create an already-downloaded raw dataset. |
| [Serrano et al., 2021, Effect of Foaming Formulation and Operating Pressure on Thermoregulating Polyurethane Foams](https://www.mdpi.com/2073-4360/13/14/2328), DOI 10.3390/polym13142328 | Recipe/pressure/PCM-loading links to morphology, density, compression, DSC and thermal behavior; especially relevant to S01's process model. | Rigid foams for building thermal storage/insulation, not viscoelastic skin-contact cushions. The article identifies its thesis origin, which must be included in deduplication and dependence tracking. Article license: CC BY. |
| [Vevere et al., 2025, Phase-Change Materials as Cryo-Shock Absorbers in Rigid Polyurethane Cryogenic Insulation Foams](https://www.mdpi.com/2073-4360/17/6/729), DOI 10.3390/polym17060729 | Formulations, foaming time/exotherm/viscosity, PCM enthalpy, DSC/DMA and mechanical/interface measurements. | Rigid cryogenic insulation and poured/sprayed processes; useful for submodel stress tests and manufacturing dependence, not direct validation of the proposed cooling duty. Article license: CC BY. |

For each acquisition lead, create a compact eligibility report before counting it toward a gate: material family, recipe completeness, process/history, specimen/experimental units, actual measurement operator, uncertainty components, raw-data availability, rights, shared lineage, and intended use. Failed eligibility is still useful information: it tells the program which missing assay or metadata must be commissioned. A measured-versus-model-derived audit is essential before using effective network density, diffusion coefficients, or fitted master curves as reference truth.

The source survey is deliberately bounded. It establishes that useful acquisition opportunities exist; it does not establish the required number of independent series, touch protocols, laboratory cohorts, or fresh blinded evaluations.

## Part VIII — Recomputed examples, exact corrections, and source limits

### A thermal counterexample with an independent energy check

S06 is an especially consequential finding because it changes the physical interpretation of the cooling flagship. Consider the deliberately idealized two-phase planar Stefan problem with a fixed hot boundary, equal solid/liquid properties, and a uniform initially subcooled solid:

\[
k=0.035\;\mathrm{W/(m\,K)},\quad \rho=50\;\mathrm{kg/m^3},\quad
c_p=1500\;\mathrm{J/(kg\,K)},\quad L=60000\;\mathrm{J/kg}.
\]

Let the hot boundary be \(T_m+4\,\mathrm K\), \(\alpha=k/(\rho c_p)\), \(s(t)=2\lambda\sqrt{\alpha t}\), \(\mathrm{Ste}_h=c_p(4\,\mathrm K)/L=0.1\), and \(\mathrm{Ste}_s=c_p(T_m-T_i)/L\). For equal phase properties, solve

\[
\frac{\mathrm{Ste}_h e^{-\lambda^2}}{\operatorname{erf}\lambda}
-\frac{\mathrm{Ste}_s e^{-\lambda^2}}{\operatorname{erfc}\lambda}
=\sqrt{\pi}\lambda.
\]

Then

\[
q_s(t)=\frac{k(T_b-T_m)}{\sqrt{\pi\alpha t}\operatorname{erf}\lambda},
\qquad q_L(t)=\rho L\lambda\sqrt{\alpha/t}.
\]

| Initial subcooling | λ | Surface-flux coefficient | Latent-front coefficient |
|---|---:|---:|---:|
| 0 K | 0.220016273 | 473.262846 | 450.899183 |
| 4 K | 0.189133632 | 548.251342 | 387.608603 |
| 8 K | 0.164309394 | 629.254760 | 336.734055 |

Flux equals the coefficient divided by \(\sqrt t\), in W/m² for time in seconds. A separate root solver and integration of the temperature fields reproduced these numbers. At 300 seconds, the initially-at-melt case absorbed 16,394.306 J/m², of which 774.700 was sensible and 15,619.606 latent. The 8 K subcooled case absorbed 21,798.024 J/m², of which 10,133.214 was sensible and 11,664.810 latent. The energy residual was below \(1.3\times10^{-10}\,\mathrm{J/m^2}\).

This is a mathematical counterexample, not a prediction for a real cushion. It excludes contact resistance, finite skin capacity, radiation, distributed phase change and supercooling. It preserves the favorable-boundary interpretation for a specified initial state. What it disproves is the claim that colder initial foam must reduce total absorbed surface heat, and the use of the initially-at-\(T_m\) flux band as a universal physical falsifier. Total heat, latent uptake, sensible storage, and rear-boundary heat need separate ledgers.

### Corrections and checks that should survive the revision

| Item | Recomputed result or correct interpretation | Disposition |
|---|---|---|
| TB upper workflow estimate | 4,550 s = 75 min 50 s, 950 s above 3,600 s | Correct the statement that the whole band fits one hour. |
| Recharge melting inequality | A phase transition above the maximum actual interface temperature is inaccessible to the intended skin-driven melting duty | Reverse the inequality and define the full charge/recharge window. |
| Gel-point narrative | 0.6832 and 0.6584 both exceed 0.6388 | Keep the two incorrect-method examples; fix the claimed sign relationship. |
| WLF reference pole | \(T_0-C'_2=T_r-C_2\) | Preserve the correct re-reference equations; use the primed coefficient afterward. |
| Compression-set basis | \(CS_{orig}=CS_{defl}(h_0-h_s)/h_0\) | Correct for any declared strain; do not confuse this identity with large-strain constitutive validity. |
| C14–C24 normal alkanes | 11 homologues | Widen the range or revise the requested subgroup count. |
| Water convention | 18.015/2 = 9.0075 g/eq, versus listed 9.008 | Pin a single convention and distinguish displayed rounding. |
| OpenFF 1–4 shorthand | 0.8333 versus 0.8333333333 differs by approximately 4×10⁻⁵ relatively | Preserve exact source precision for a 10⁻⁶ parity target. |
| Foam pMDI amount | 45.7271 pphp | Existing arithmetic reproduced. |
| Foam CO₂ loss range | 3.5721–4.3972 pphp | Existing arithmetic reproduced; retain joint mass dependence. |
| Final capsule/core fractions | Capsule 0.0933097–0.0937911; core 0.0746478–0.0844120 | Existing arithmetic reproduced. |
| Zero failures among 59 | One-sided 95% upper failure bound 0.0495076; 58 gives 0.0503393 | Existing 59-unit example is correct. |
| One failure and q≤0.05 at 95% confidence | First adequate count is 93 | Existing worked example is correct. |
| 14 successes among 14 | One-sided 95% lower success bound 0.807364 | Correct; scope remains the actual sampling population. |
| Four favorable independent pairs | One-sided sign-test tail 1/16 = 0.0625 | Existing warning is correct. |
| Base task graph | 193 beads, 453 edges, valid topological order; longest chains 7/27/39/47 to stated milestones | Preserve; add capacity and predicate satisfiability checks. |
| Appendix K | 991 indexed IDs, without duplicate indexed IDs in the checked register | Preserve; semantic consistency matters beyond counting. |

### What the GitHub inspection establishes

The architecture section gives immutable source links for asupersync, FrankenSim, franken_networkx, FrankenSciPy, Cargo, and DSR. The data/integration source list adds franken_manim and franken_threed. The inspected manifests support the need to qualify real feature/dependency closures and the usefulness of an explicit worker boundary. The inspected fs-la build code contains a stricter dependency-graph receipt path than merely assigning a development salt. The visualization repositories provide plausible consumers, but their current readiness must be tested at the chosen operation and pin; their names and READMEs do not establish universal rendering or performance claims.

The chemistry implementation repository was not accessible through the GitHub route used here, and the plan's historical FrankenSim short revision was not retrievable. Neither observation establishes that the author's local artifacts do not exist. The correct revision is a portable evidence bundle with full source/object identities, relevant patches, commands and raw outputs. That bundle should make the plan's FACT labels inspectable without access to a particular home directory.

### Final recommendation

Keep the breadth of the scientific program, strengthen the causal and experimental middle, and make evidence scope precise enough that genuine successes can be used. The most compelling resulting system would discover feasible chemistry/process/architecture combinations, explain which mechanisms and uncertainties control the outcome, buy the experiments that matter, and deliver an inspectable scientific record of the resulting decision. The proposed revisions are intended to make that larger goal executable.
