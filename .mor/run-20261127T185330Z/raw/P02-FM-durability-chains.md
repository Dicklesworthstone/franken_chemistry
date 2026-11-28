RESULT_STATUS: MATERIAL_INCREMENT

# P02-FM-durability-chains: failure-mode / causal chains for the two owner design tasks

Run 20261127T185330Z. Operator: Failure Mode + Causal / Root Cause. Read-only. FrankenSim commit read:
`6383b27aa389f21f22eff1c40b6be670f1a8d264` (2026-11-27). Paths below are relative to
`/Users/jemanuel/projects/frankensim/` unless absolute. "[U]" = not verified in this run. "[S]" = seen only as a
search-engine snippet, page not fetched (not counted as verified).

## WHAT I CHECKED

FrankenSim source (module docs and line-anchored statements, no files over 1 MiB read whole):
- fs-material: `src/coating.rs` (whole), `src/healing.rs` (whole) + `healing/kinetics.rs` head, `src/visco.rs` head + item
  index, `visco/temperature.rs`, `src/thermovisco.rs` head, `src/visco_hyper.rs` head + `visco_hyper/reference.rs`,
  `visco_tensor/temperature.rs` head, `src/phase.rs` head, `phase/composite.rs`, `phase/melting.rs`,
  `phase/crystallization.rs`, `src/reaction_batch.rs` + `reaction_batch/network.rs` heads, `src/hyper.rs:990-1005`,
  `plastic/porous.rs`, `creep.rs`, `cohesive.rs`, `compression_reference.rs`, `fatigue.rs`, `recovery.rs`,
  `thermal/conduction/composite.rs`, `state_point/moisture_sorption.rs`, `state_point/moisture_diffusion.rs`,
  `osmosis/diffusion.rs`, `porous/wet/liquid/transient/solute.rs`, `contracts/part-03.md:2880-2900`; `LawNode` impls.
- fs-thermochem `CONTRACT.md` head, `src/kinetics.rs`, `src/solution.rs`, `src/stoichiometry.rs` heads.
- fs-porous `CONTRACT.md` and `src/kinetics.rs:250-270, 855-950`; fs-flux `src/miscibility.rs` and
  `miscibility/multicomponent.rs` heads; fs-thermal `src/diffusion.rs` head and anchors; fs-contact
  `src/normal_patch/adhesive.rs`, `maugis.rs` heads; fs-system `src/system.rs:5045-5100`.
- `docs/MATERIAL_REALITY_IMPLEMENTATION_PLAN.md:1447-1465` (MR47).
- matdb: `data/matdb/seed-v1` foam/PU/coating/varnish/elastomer pack manifests (Poron 4701-40, FSRI memory-foam pad,
  Hongda PU65 Prony, Rogers BISCO HT-800, Zotefoams, Parker EPDM), greps for PCM/paraffin, PU aging/humidity, compression
  set; `kitchen-v1/kinetics/frying-oil-degradation-kinetics/constitutive.tsv`.
- Keyword sweeps over `crates/` for hydrolysis, plasticizer, Flory/Hansen, tack/sticky/Dahlquist, compression set,
  urethane, photo-oxidation, scission/crosslink density, effusivity, fictive temperature/physical aging, Mullins, foam.

External literature: 12 sources fetched and quoted (listed in claims); several others seen only as snippets [S] and
not used as load-bearing evidence. Searches for (i) oligomer/sol-fraction migration causing soft-touch tack,
(ii) sebum-specific attack on soft-touch coatings, (iii) photo-oxidation causing tack, (iv) latent-heat loss of PCM
microcapsules under compression cycling in flexible foam, and (v) durability of conductive-filler / gel "cooling"
foams returned no fetched, on-point source. Those chains are kept only as hypotheses.

## CANDIDATE CLAIMS

### P02-1 — causal (task a): hydrolytic chain scission of ester-linked soft segments

- Statement: For polyester-polyol-based PU films, a credible chain to tack is: water sorption from humid air →
  hydrolysis of ester links in the soft segment (autocatalytic; acid end groups among products) → shorter chains /
  lower network connectivity → higher chain mobility and lower modulus → surface storage modulus at touch timescale
  falls toward the tack regime (P02-4). Water activity and a hydrolysable linkage are necessary conditions;
  temperature and acid end-group build-up are contributing causes; choosing a hydrolysis-susceptible polyol without
  stabilization is the formulation-level root cause for this chain.
- Scope: 2K or waterborne PU soft-feel films with ester polyols; heat + humidity exposure; months-to-years service.
  This claim does not cover polyether or polycarbonate polyols, whose hydrolysis behaviour I did not verify here.
- Evidence:
  - Tian et al., Polymers 8(5):197 (2016), https://pmc.ncbi.nlm.nih.gov/articles/PMC6432114 : "the hydrolysis of
    ester links on polymer backbone at 70 °C is the main reason"; "an autocatalytic chain scission reaction that
    breaks an ester link"; "Higher humidity results in the lower molecular weight and higher chain mobility";
    "GPC data showed a progressive shortening of polyurethane chains with increasing humidity and aging time."
  - OSTI 1074589 (plasticized Estane 5703 aging), https://www.osti.gov/biblio/1074589 : "The hydrolytic degradation
    study is focused on chain scission reactions of the polyester soft segments"; "hydrolyzed Estane shows greater
    chain mobility."
  - US7345109B2, https://patents.google.com/patent/US7345109B2/en : soft-feel coatings whose "binders used here are
    aqueous polyester-polyurethane dispersions" show a problem that "manifests itself in the formation of a tacky
    surface which therefore also gets very dirty", "Frequently, this becomes evident only when painted objects have
    been used for a relatively long time"; the invention aims at "coatings that exhibit improved hydrolytic stability."
  - PCI Magazine, https://www.pcimag.com/articles/88218-the-new-age-of-waterborne-soft-touch-coatings : hydrolysis test
    "90 °C with 90% humidity"; "the higher degree of resin hydrolytic stability results in better chemical resistance".
  - [S] Lang, Assink & Celina (core.ac.uk 71145992; fetch returned 403): polyester urethane at 80/95 °C, 100% RH
    reportedly "converts to a viscous, tacky substance". Not counted as verified.
- Inference: scission → mobility/modulus decrease is directly sourced. The last link, modulus decrease → perceived
  tack, is inferred through P02-4. The patent ties polyester-PU soft-feel binders to late-onset tack and to a
  hydrolytic-stability remedy, but its background does not itself name hydrolysis as the cause.
- Assumptions: the electronics-housing film uses an ester polyol; indoor humidity plus device and hand heat give
  enough water activity and temperature for this chain to matter over the product life (not quantified).
- Alternative/defeater check: (i) the tack could come from uptake of exogenous organics (P02-2) or from reversible
  water plasticization (P02-3) without scission; (ii) the chains co-occur in the sources (Estane studies mix
  plasticizer, water and scission). Discriminating observation: after a humidity-only exposure (no cosmetics or
  sebum, dark), dry the film and re-measure. Persistent loss of G′ at ~1 Hz and skin temperature, a persistent rise
  in the sol fraction, and GPC Mn of the extract falling → P02-1. Full recovery on drying → P02-3.
- Resolution/reversal: reversed for a given formulation if humidity-only, contaminant-free exposure produces no
  irreversible modulus or sol-fraction change while tack still appears in service.
- Materiality: HIGH. This chain is the main one that needs condensed-phase reaction kinetics coupled to mechanics,
  and that link is FrankenSim's largest gap (P02-7).
- Uncertainty basis: mechanism evidence comes from Estane and polyester-urethane elastomers, not soft-touch films. No
  kinetic constants for any soft-touch resin were found.

### P02-2 — causal (task a): uptake of exogenous organics (sun lotion, insect repellent, creams) → softening, top-layer dissolution, substrate adhesion loss

- Statement: Organic liquids applied by users (sunscreen actives, DEET, hand creams) are absorbed by the low-Tg,
  low-crosslink soft-feel film. They soften it (plasticization or swelling) or partly dissolve the top layer.
  Sustained, they can pass through the film and attack the substrate, so adhesion is lost. Contact with the migrant
  is necessary; elevated temperature is a contributing cause; low crosslink density and low Tg (needed for soft
  feel) are predisposing causes.
- Scope: soft-feel PU films on plastic substrates (sources: automotive interiors and consumer electronics).
  Sebum-specific evidence was not found [U].
- Evidence:
  - Zhou & Koltisko, JCT CoatingsTech, April 2005, pp. 54-59 (PDF fetched from
    https://www.paint.org/ct-archive/development-of-soft-feel-coatings-with-waterborne-polyurethanes and read):
    "Soft feel coatings are also used in consumer electronics, including cell phones, computers"; the suntan-lotion
    rating scale includes "(4) Softening/slight dissolution of top layer observed"; DEET test with "20 wt% N,N-diethyl-
    meta-toluamide"; elevated-temperature lotion test at 74 °C.
  - PCI Magazine (URL above): "Formulators then discovered that various creams, especially suntan lotions, caused the
    coating to soften and scratch off"; "penetrating through the coating and attacking the plastic substrate, resulting
    in adhesion loss"; "The hardest automotive specification resistance test to pass is the suntan/insect repellent
    test."
- Inference: softening → tack again goes through P02-4. These sources report softening, dissolution and adhesion
  loss. They do not use the word "sticky".
- Assumptions: electronics users apply comparable migrants (hand cream, sunscreen, sebum) at lower doses than
  automotive spot tests [U].
- Alternative/defeater check: tack from P02-1 or P02-3 alone. Discriminating observation: solvent-extract the tacky
  surface and identify foreign species (for example ethylhexyl methoxycinnamate or DEET by UV/IR/GC). Then compare a
  contaminant-only dry exposure with a humidity-only exposure. A foreign species in the extract, with tack only after
  contaminant contact → P02-2.
- Resolution/reversal: reversed for a formulation if contaminant spot tests at use temperature give no softening
  while service parts still turn tacky.
- Materiality: HIGH. This chain needs solubility and swelling thermodynamics of a small molecule in a crosslinked
  network, which FrankenSim lacks (P02-7).
- Uncertainty basis: industrial/trade sources and one technical article; no mechanistic swelling data.

### P02-3 — causal (task a): reversible water plasticization as a separable, contributing mechanism

- Statement: Absorbed water lowers PU modulus and increases chain mobility, partly reversibly. Hydrolytic aging
  leaves an irreversible remainder. A transient tack or softness that disappears on drying belongs to this chain
  and is not degradation. A simulation must keep the reversible (water-content) and irreversible (network-state)
  contributions as separate state variables, or it cannot tell P02-1 from P02-3.
- Scope: humid exposure of PU elastomers and films; hours-to-months.
- Evidence: OSTI 758888 (Estane 5703 hydrolytic degradation), https://www.osti.gov/biblio/758888 : "heating decreases
  the modulus and ultimate stress for both the dry and humid samples"; "For the Estane 5703 samples aged in humid air,
  the mechanical properties only partially recovered with time"; "Molecular weight data confirm that differences in
  the extent of the recovery". [S] Possart & Zimmer, Contin. Mech. Thermodyn. 2022 (doi 10.1007/s00161-022-01082-y;
  fetch failed): water acts mainly physically, replacing urethane H-bonds; chain cleavage reportedly too slow to matter
  within 1 y for their network (not counted).
- Inference: "partially recovered" together with molecular-weight differences implies a reversible part and an
  irreversible part.
- Assumptions: the coating's upper transition is near service temperature (one soft-feel system shows Tg = 37 °C,
  P02-4), so a modest Tg depression has a large effect on G′ at skin temperature (inference, not measured).
- Alternative/defeater check: NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for a source showing that water plasticization is
  negligible in PU films. Checked the Estane and Tian studies and the Possart snippet.
- Resolution/reversal: discriminated by the dry-and-retest step in P02-1. Reversed if tack never relaxes on drying in
  any sample.
- Materiality: MEDIUM-HIGH for the evidence ladder. Without this separation an accelerated humidity test can be
  misread as degradation, or the reverse.
- Uncertainty basis: Estane is a plasticized TPU binder, not a crosslinked soft-feel film.

### P02-4 — causal / root-cause framing (task a): the soft-feel requirement places the film close to the tack boundary by design

- Statement: A soft feel needs a low Tg and low crosslink density. Chemical resistance needs the opposite. The
  formulation therefore sits by design near the region where the surface storage modulus at touch timescale is low
  enough for tack. P02-1, P02-2 and P02-3 are proximate causes that move the film across that boundary. The
  root-cause-level variable is the margin between the as-cured G′(≈1 Hz, skin temperature) and the tack threshold,
  together with how fast each mechanism erodes it. The evidence does not support naming one mechanism as "the" cause
  of stickiness.
- Scope: soft-feel PU films; the tack threshold is a PSA criterion applied by analogy.
- Evidence:
  - Zhou & Koltisko 2005 (above): "The former requires softness of the coating film, which is inherently low in glass
    transition temperature (Tg) and low in crosslinking density. The latter requires increased crosslinking density
    and higher Tg"; one polyester-polyol/PUD film "shows two glass transition temperatures, -39°C and 37°C"; "With
    NCO/OH ratio increased, the hardness increased, so did the chemical resistance, while the softness feeling was lost
    due to increased crosslinking density"; instrumental haptic measures: "none of them showed good correlation between
    the data obtained by instrument and the data based on the personal sensation of test subjects."
  - Abbott, Dahlquist criterion, https://www.stevenabbott.co.uk/practical-adhesion/dahlquist.php : "G' should be <
    0.1MPa"; Dahlquist's value "should be 0.3MPa" but "Confusingly, this seems to be the tensile modulus E"; "the
    shear modulus G ... needs to be 0.1"; "the relevant G' for a room temperature PSA at 25°C is ~1Hz".
- Inference: (i) MOR_CASE E040's "≈0.1 MPa" is consistent if read as shear G′. A readout from FrankenSim's coating law,
  which is parameterized in Young's modulus (`varnish_e0`, `crates/fs-material/src/coating.rs:19-26`) with an
  *authored* Poisson ratio (`coating.rs:116-117`), must compare E with about 0.3 MPa or convert explicitly, and must
  record that conversion as an assumption. (ii) Dahlquist is defined for PSAs against rigid probes. Carrying it over
  to skin touching a coating is a HYPOTHESIS.
- Assumptions: perceived "stickiness" tracks a low-frequency surface modulus threshold (unvalidated for skin).
- Alternative/defeater check: tack could come from a surface liquid layer (exuded migrant or low-MW fragments) with
  no change in bulk modulus. That would defeat a bulk-modulus readout. Discriminator: compare a bulk DMA G′ with a
  probe-tack or surface-wipe test. Tack that disappears after a solvent wipe while bulk G′ is unchanged → surface-film
  mechanism (P02-5b). Not excluded by the evidence.
- Resolution/reversal: reversed if paired DMA and human tack panels show no threshold relation between G′(1 Hz,
  32-37 °C) and perceived tack.
- Materiality: HIGH for the plan. It defines the gym's scored observable for task (a) and says that observable must
  be measured state (G′ at touch conditions, sol fraction), not a lifetime.
- Uncertainty basis: one technical article for the Tg/crosslink trade-off. The Dahlquist number varies across
  sources, as Abbott himself notes.

### P02-5 — causal HYPOTHESES (task a), kept as defeaters, not established chains

- Statement: Two further chains are mechanistically plausible but did not survive this run's bounded literature
  check as tack chains: (a) photo-oxidation of soft segments at the surface (UV/visible; light is necessary); (b)
  migration of unreacted polyol, sol fraction or low-MW additives to the surface (an off-ratio or incomplete cure is
  the predisposing cause). Both remain HYPOTHESIS.
- Evidence: Zhou & Koltisko 2005 Table 2 lists Tinuvin 292 and Tinuvin 1130 in a soft-feel formulation. This shows
  formulators guard against light, not that light causes tack. [S] a 2018 Polym. Degrad. Stab. study of aromatic
  poly(urethane-urea) reportedly found UV changes "predominantly occurred at the surface" (not fetched). MOR_CASE
  E041 (EXTERNAL-UNVERIFIED) lists oligomer migration. My searches for (b) found no fetched source.
- Discriminating observations: (a) a dark-control versus light-exposure pair at equal T/RH, plus ATR-FTIR depth
  profile → surface-localized oxidation; (b) sol-fraction extraction of *unaged* cured films across NCO/OH ratios. A
  high initial extractables content that correlates with later tack → (b).
- Resolution: promote either to a causal claim only with a fetched source or a measured correlation.
- Materiality: MEDIUM. Leaving them out would wrongly narrow the model set. Asserting them would be overreach.
- Uncertainty basis: no direct evidence.

### P02-6 — observation: what FrankenSim already implements on the mechanics/readout side of task (a)

- Statement: FrankenSim already carries the *readout* half of the coating chains for a fixed material state:
  - frequency-domain viscoelastic laws: fractional Zener (`crates/fs-material/src/visco.rs:276`), generalized Maxwell /
    Prony (`visco.rs:391`), band-limited lowering with out-of-band refusal (`visco.rs:20-27`);
  - a source-bound isotropic viscoelastic film (`crates/fs-material/src/coating.rs:34-108`) bound to a modified
    fractional Zener fit with explicit frequency support;
  - WLF/Arrhenius time-temperature shift (`crates/fs-material/src/visco/temperature.rs:33-55`), reused by
    thermoviscoelasticity (`crates/fs-material/src/thermovisco/temperature.rs:34`) and by the polymer-welding mobility
    dose (`crates/fs-material/src/healing/kinetics.rs:62`);
  - generic sorption and transport: monotone moisture sorption isotherms
    (`crates/fs-material/src/state_point/moisture_sorption.rs:1-7,30`), nonlinear moisture diffusivity
    (`state_point/moisture_diffusion.rs:1-8,31`), and a canonical scalar diffusion operator for heat, moisture,
    *species* and charge with a source term `q(x,u)` (`crates/fs-thermal/src/diffusion.rs:1-20, 811, 876-886`);
  - elastic adhesion contact: JKR (`crates/fs-contact/src/normal_patch/adhesive.rs:1-14`) and Maugis–Dugdale
    (`normal_patch/maugis.rs:1-6`); cohesive interface damage for coating/substrate debonding
    (`crates/fs-material/src/cohesive.rs:1-20`).
- Scope: code facts at commit 6383b27. No build or test was run (MOR_CASE: `cargo check` not executed).
- Inference: a Dahlquist-type readout (P02-4) can be computed from the existing film law *at a declared fixed state*
  without new physics. The diffusion operator plus sorption charts could carry water into the film.
- Alternative/defeater check: whether the `fs-thermal` diffusion operator is wired to `fs-material` state points for a
  coating layer was not verified (bounded).
- Resolution/reversal: reversed if these modules fail to build in isolation (MOR_CASE A1) or refuse thin-film use.
- Materiality: MEDIUM. It sets which parts the build order can consume rather than build (Loss item 4).
- Uncertainty basis: module docs and signatures read; behaviour not executed.

### P02-7 — observation: missing links for task (a), each stated in FrankenSim's own no-claim text

- Statement: Every chemistry-to-modulus link that P02-1 to P02-3 need is absent:
  1. Condensed-phase, autocatalytic, spatially resolved hydrolysis kinetics. `reaction_batch` is
     "one irreversible equation, exactly two consumed species, constant k/volume/temperature"
     (`crates/fs-material/src/reaction_batch.rs:3-6,18-22`). fs-thermochem kinetics is "elementary ideal-gas kinetics"
     (`crates/fs-thermochem/src/kinetics.rs:1`). The fs-porous ROS2 kinetics is a fixed food card set
     (`crates/fs-porous/src/kinetics.rs:930-948`). There is no reaction-source `LawNode`: only
     `hyper/cards.rs:496`, `conductor/graph.rs:760`, `thermoelectric/graph.rs:366` implement it.
  2. Network state → modulus (crosslink density, sol fraction, scission statistics): no polymer-chain or network
     statistics anywhere (MOR_CASE E026; my sweep for scission/crosslink density found no fs-material hit).
  3. A polymer Tg–composition law: Gordon–Taylor exists only as a food-crust card with a starch default
     (`crates/fs-porous/src/kinetics.rs:860-911`). The visco shift explicitly infers no "moisture shift"
     (`crates/fs-material/src/visco/temperature.rs:12-14`). Thermoviscoelasticity has "No glass-transition plateau"
     (`crates/fs-material/src/thermovisco.rs:20`).
  4. Small-molecule uptake and swelling in a crosslinked polymer: the only liquid solution model is an equal-size
     regular solution that excludes "unequal molecular sizes" (`crates/fs-thermochem/src/solution.rs:1-12`).
     Miscibility transport uses equal partial molar volumes (`crates/fs-flux/src/miscibility.rs:1-12`). Dense-film
     permeation states "competitive sorption, plasticization, swelling ... need additional constitutive laws"
     (`crates/fs-material/contracts/part-03.md:2886-2893`).
  5. State-dependent film mechanics: `ResolvedCoating` is a fixed conditioning-state fit; "no missing mechanical,
     thermal, curing or moisture data is inferred" (`crates/fs-material/src/coating.rs:3-8`).
  6. Rate- or viscoelasticity-dependent adhesion (probe tack): JKR excludes "viscoelasticity ... rate-dependent work
     of adhesion" (`crates/fs-contact/src/normal_patch/adhesive.rs:12-14`).
  7. Data: no soft-touch PU or polyol-specific pack, and no PU aging/humidity series in seed-v1. My greps over 38
     PU-mentioning packs found aging/humidity text only as a no-inference note (for example
     `data/matdb/seed-v1/rec-tpu-easyflex-golovkin2026-creep-reference`: "No ... permanent set ... is inferred").
  `healing.rs` (polymer-welding dose) is not a degradation model: "does not model chain orientation,
  disentanglement, crystallization, degradation" (`crates/fs-material/src/healing.rs:12-14`).
- Scope: commit 6383b27; keyword sweeps may miss differently named code.
- Inference: for task (a), FrankenSim has the readout end and generic transport, but none of the causal middle.
- Alternative/defeater check: searched `crates/` for hydroly*, plasticiz*, Flory/Hansen, scission/crosslink,
  urethane, fictive/physical aging, tack/Dahlquist. The hits were unrelated (aqueous salt hydrolysis, food, mbd).
  NONE_IDENTIFIED_AFTER_BOUNDED_CHECK.
- Resolution/reversal: reversed by finding a condensed-phase reaction-to-mechanics coupling under another name.
- Materiality: HIGH. This is the new physics FrankenChemistry must supply. Under E009/E028 it belongs in new
  domain-general crates, not as growth of fs-material's enumerated surface.
- Uncertainty basis: grep coverage. Module docs are explicit about their exclusions.

### P02-8 — causal (task b): latent-capacity exhaustion, an in-use loss of cooling feel that is not degradation

- Statement: A PCM cooling foam absorbs heat at near-constant temperature only until its PCM mass in the heated
  zone has melted (capacity = m_PCM × latent heat). After that, heat uptake falls to sensible storage and conduction,
  and the cooling feel fades within a session. It returns only after the PCM refreezes. This is a design-capacity
  chain (necessary condition: the heat input over the session exceeds the latent capacity of the contact layer),
  not an aging chain. It must be separated from P02-9 and P02-10, or "lost cooling" will be misattributed to
  degradation.
- Scope: transient contact (seconds to hours); first-law derivation.
- Evidence: first-law derivation (capacity is finite). The initial "cool feel" is a contact-heat-flux quantity:
  NCSU TPACC, https://textiles.ncsu.edu/tpacc/comfort-performance/qmax-warm-cool-touch-test/ : Qmax "indicates the
  instantaneous thermal feeling sensed when there is initial contact of the material with the skin surface"; "the
  qmax value largely depends on the contact area between skin and fabric surface." [S] a consumer review states that
  once the PCM is "fully liquefied, it cannot absorb excess heat" (not counted).
- FrankenSim coverage: PCM-in-matrix calorics with local thermal equilibrium (`crates/fs-material/src/phase/composite.rs:1-17`);
  PCM-composite conduction with parallel/series bounds, "not a universal foam ... mixing rule"
  (`crates/fs-material/src/thermal/conduction/composite.rs:1-12`); thermal effusivity and Carslaw–Jaeger contact
  partition (`crates/fs-system/src/system.rs:5051-5096`). Missing: a skin-contact scenario (a body heat source and a
  contact resistance) as a protocol, a PCM or paraffin material pack (none in seed-v1; greps for
  paraffin/octadecane/microencapsul hit only incidental notes), and a cellular-solid effective-conductivity law
  (MOR_CASE E037).
- Inference: of all the chains, this one is the most representable with existing FrankenSim owners, given authored
  data.
- Alternative/defeater check: the fade could instead come from P02-9 (no recharge) or P02-10 (lost capacity).
  Discriminator: a hot-plate or skin-simulant heat-flux trace over a session, then a rest at an ambient below the
  crystallization onset, then a repeat. Full recovery after rest → P02-8.
- Resolution/reversal: reversed if the cooling fades even when the latent enthalpy is not exhausted (heat-flux
  integral below the DSC latent capacity of the contact layer).
- Materiality: HIGH. It is a cheap first end-to-end journey candidate, and it guards the evidence ladder against
  calling a capacity limit "degradation".
- Uncertainty basis: no fetched peer-reviewed measurement of in-use PCM foam cooling duration.

### P02-9 — causal (task b): supercooling / failure to recrystallize prevents recharge

- Statement: Microencapsulated alkane PCMs can supercool strongly. If crystallization onset lies below the ambient
  the foam returns to, the PCM does not refreeze between uses and its latent capacity is never recharged. The user
  sees cooling that is weak or absent after the first use, with no material loss. Small capsule size is a
  contributing cause, and missing nucleating agent a formulation-level cause.
- Evidence: Zhang, Fan, Tao & Yick, J. Colloid Interface Sci. (2005),
  https://research.polyu.edu.hk/en/publications/crystallization-and-prevention-of-supercooling-of-microencapsulat/ :
  "The DSC cooling behavior of microencapsulated n-octadecane is affected by the average diameters"; "maximum degree of
  supercooling of the microencapsulated n-octadecane is approximately 26.0°C" "at a heating and cooling rate of
  10.0°C/min"; "decreased by adding 10.0 wt% of 1-octadecanol".
- FrankenSim coverage: equilibrium charts explicitly add no hysteresis or supercooling
  (`crates/fs-material/src/phase.rs:85-86`; `phase/melting.rs:5` "not a phase-diagram, kinetic, hysteresis or
  supercooling model"). A finite-rate Nakamura crystal fraction exists (`phase/crystallization.rs:1-16`), whose
  "parent/crystal source domains must explicitly support supercooling" (`crystallization.rs:351`). I did not verify
  whether it composes with the PCM-in-matrix composite (`phase/composite.rs`). Treat that as an open integration gap.
- Inference: representing this chain needs a separate crystal-fraction state per PCM population and its rate law.
- Alternative/defeater check: P02-10 (capacity actually lost). Discriminator: DSC of excised foam at slow,
  service-like rates (heating and cooling). Melting enthalpy intact but crystallization onset below ambient → P02-9.
  Melting enthalpy reduced → P02-10.
- Resolution/reversal: reversed for a product if slow-rate DSC shows a crystallization onset above its service
  ambient.
- Materiality: MEDIUM-HIGH. It is measurable cheaply, and it is a direct test of the phase library's
  kinetic-vs-equilibrium split.
- Uncertainty basis: the 26 °C figure is a maximum at 10 °C/min for one system. It is not a product value.

### P02-10 — causal HYPOTHESIS (task b): latent capacity lost by capsule rupture, leakage or migration under compression cycling

- Statement: Repeated compression of a flexible foam might rupture PCM microcapsules or let PCM leak, lowering the
  latent enthalpy per gram over the product life. HYPOTHESIS: my bounded search found no fetched flexible-foam study
  that measures latent enthalpy before and after compression cycling. [S] a 2025 bio-based flexible PU/PCM foam
  study reportedly "confirmed resistance to cyclic loading" (not fetched).
- Discriminating observation: DSC latent enthalpy per gram of foam and capsule SEM before and after N standardized
  compression cycles, with a thermal-cycling-only control.
- FrankenSim coverage: none (no capsule damage, no PCM mass loss in `phase/composite.rs`, which fixes masses).
- Resolution: promote with a measured enthalpy decline attributable to mechanical cycling.
- Materiality: MEDIUM. If it is real it is the true *durability* chain for cooling, and it would need a damage law
  coupled to calorics.
- Uncertainty basis: absence of evidence in a bounded search, not evidence of absence.

### P02-11 — causal (task b): loss of recovery by physical viscoelastic decay accelerated by temperature and humidity

- Statement: Flexible PU foam load and stress relaxation and creep increase with temperature and, less strongly, with
  relative humidity. FTIR attributes the large increase above about 100 °C to hydrogen-bond disruption and possible
  urea/urethane link degradation. Higher hard-segment content raises the decay. For a viscoelastic (memory) foam this
  appears as slower or incomplete recovery and softening. The physical part recovers with time or heat. The
  chemical part does not (P02-12).
- Evidence: Moreland, Virginia Tech dissertation (flexible slabstock PU foams vs T and RH),
  https://vtechworks.lib.vt.edu/handle/10919/39057 : "Up to 100°C, temperature accelerates the viscoelastic decay";
  "a significant increase in the viscoelastic decay at temperatures greater than 100°C"; "Overall, the effects of
  temperature are greater on the viscoelastic decay than humidity"; "A greater amount of viscoelastic decay ... is
  observed for the higher hard segment foams"; "this significant increase is due to additional hydrogen bond
  disruption as well as possible degradation in the urea and urethane links."
- FrankenSim coverage: finite-strain visco-hyperelasticity (Reese–Govindjee, `crates/fs-material/src/visco_hyper.rs:1-6`),
  prescribed temperature ramps through tensor Prony memory (`crates/fs-material/src/visco_tensor/temperature.rs:1-8`),
  and WLF/Arrhenius shift (P02-6). Missing: a humidity/moisture shift (`visco/temperature.rs:14`), Tg-plateau
  behaviour (`thermovisco.rs:20`), and Mullins-type cyclic softening (`crates/fs-material/src/hyper.rs:998` "no
  damage/Mullins effect"). Data: one seat-foam Prony reference at one condition
  (`data/matdb/seed-v1/hongda-pu65-deng2025-prony-reference/manifest.tsv`).
- Alternative/defeater check: P02-12 (chemical set) or cell-strut damage [U]. Discriminator: a recovery-time
  series after a standard compression-set hold (thickness at 30 min, 24 h, then after re-drying or a mild reheat).
  Set that decays toward zero → P02-11.
- Resolution/reversal: reversed if the residual set does not decay with recovery time or reheating.
- Materiality: MEDIUM-HIGH. It defines the minimum recovery observable and the moisture-shift gap.
- Uncertainty basis: slabstock conventional foams, not viscoelastic memory foam. The humidity effect is "small".

### P02-12 — causal (task b): permanent set by chemical stress relaxation (dual-network mechanism)

- Statement: Under a held compression at elevated temperature or in a reactive environment, bond scission and
  re-formation create a second network whose natural state is the compressed shape. On release, the two networks
  balance at a residual strain, which is permanent set. This is distinct from viscoelastic relaxation. For PU
  foams the scission step can be hydrolysis or thermal degradation of urea/urethane links (P02-11 FTIR evidence).
  Its application to PU foam is an inference from rubber studies.
- Evidence: Duncan, Akutagawa, Ramier & Busfield, Macromolecules 56(17):6704 (2023),
  https://pmc.ncbi.nlm.nih.gov/articles/PMC10501203/ : "a breakdown of the original network and the simultaneous
  creation of a new network"; "Upon release, the rubber does not return to its original length and instead exhibits a
  permanent set"; "is distinct from viscoelastic stress relaxation and is called chemical stress relaxation." Test
  context: US8604094B2, https://patents.google.com/patent/US8604094B2/en : "Compression set is a measure of permanent
  partial loss of original height"; "compressing ... by 90% ... at 70° C. for 22 hours" per ASTM D3574; "Humid aging is
  an accelerated aging test method under conditions of 220° F. for 3 hours at 100% relative humidity."
- FrankenSim coverage: a *prescribed* natural-configuration change exists. `ViscoHyperelastic::change_reference_from`
  (`crates/fs-material/src/visco_hyper/reference.rs:1-10,103`; `visco_hyper.rs:32-39`) changes one reference `G` at
  fixed `F` with an energy ledger. A dual network needs a *second* equilibrium network born in the deformed state,
  with kinetics-driven weights, so this is only a partial seam. Deshpande–Fleck porous plasticity gives permanent
  volumetric set by a different (plastic) mechanism (`crates/fs-material/src/plastic/porous.rs:1-14`). Matdb has
  compression-set scalars only, for non-PU foams (`data/matdb/seed-v1/rogers-bisco-ht800-2026`, Zotefoams EV/LD packs),
  with no T/RH/time series.
- Alternative/defeater check: P02-11 (slow viscoelastic recovery read too early) and cell-strut fracture [U].
  Discriminator: dry-heat versus humid aging at the same hold (humidity-specific excess set → hydrolysis-driven
  scission), the recovery series in P02-11, and FTIR of the urea/urethane carbonyl region.
- Resolution/reversal: reversed for a foam if all set recovers on extended recovery or reheat.
- Materiality: HIGH for the "foam that keeps its recovery" claim. It needs a reaction-kinetics → network → natural-
  configuration coupling that FrankenSim does not have.
- Uncertainty basis: mechanism verified for rubbers. PU-foam transfer is not verified here.

### P02-13 — design_option: minimal model set and state vector for task (a)

- Statement: The smallest model set that can tell P02-1, P02-2 and P02-3 apart (not predict life) carries, per
  through-thickness cell of the film: water content w; migrant concentration c_m (one or more species); hydrolysable
  bond concentration and acid end-group concentration; a network state (effective crosslink density and sol
  fraction); temperature. Laws:
  - [reuse] sorption isotherm and Fickian diffusion (P02-6 owners);
  - [new] autocatalytic condensed-phase hydrolysis rate law with water activity and acid catalysis;
  - [new] scission → network-state mapping;
  - [new] small-molecule uptake in a crosslinked network (Flory–Rehner/Flory–Huggins class, unequal sizes);
  - [new, generic] polymer Tg(w, c_m, network) mixing law (the fs-porous Gordon–Taylor form is food-only);
  - [new coupling] Tg shift → WLF reference shift, and network state → rubbery modulus scaling;
  - [reuse] viscoelastic spectrum (`visco`, `coating`) evaluated at about 1 Hz and skin temperature;
  - [readout] a Dahlquist-type threshold flag, with E-vs-G conversion recorded as an assumption.
  Reversible (w) and irreversible (network, c_m non-volatile) contributions must stay separate state variables.
- Inference: from P02-1 to P02-4 and P02-7. Per MR47 (`docs/MATERIAL_REALITY_IMPLEMENTATION_PLAN.md:1447-1465`), the
  output is a mechanism-attributed state trajectory under *declared* exposures, never a service life. Per MR47's "one
  bounded sourced mechanism first", the build order should start with the reversible water-plasticization chain
  (P02-3, mostly reuse plus a Tg law), then hydrolysis (P02-1), then migrant uptake (P02-2).
- Alternative: a data-only route that ranks formulations from spot-test scores without mechanism. It is cheaper but
  cannot separate chains, so it fails the discrimination requirement. Kept as a baseline.
- Resolution: the model set is sufficient when, on a held-out exposure factorial (humidity-only, contaminant-only,
  light-only, dark control), the simulated attribution matches the measured reversible/irreversible split and the
  extract identity.
- Materiality: HIGH. This feeds the model-library build order directly.
- Uncertainty basis: no calibration data exists in matdb (P02-7 item 7).

### P02-14 — design_option: minimal model set for task (b) and the discriminating observables for both tasks

- Statement: For the foam, the minimal set is:
  - PCM composite calorics [reuse `phase/composite.rs`];
  - a finite-rate crystal fraction per PCM population [extend; the `crystallization.rs` composition is unverified];
  - foam effective conductivity and contact effusivity [reuse `fs-system` effusivity; new cellular-solid conduction];
  - visco-hyperelastic recovery with a moisture shift [reuse `visco_hyper`; new moisture shift];
  - a dual-network chemical-set law driving a second natural configuration [new; partial seam at
    `visco_hyper/reference.rs:103`];
  - optionally a capsule-damage/latent-loss variable, only if P02-10 is confirmed.
  The cheapest discriminating observations, which serve as gym protocol candidates:
  - (a) a dry-and-retest reversibility test; humidity-only vs contaminant-only vs light-only exposure factorial;
    solvent extraction with GPC/IR of the extract; DMA G′ at about 1 Hz and 32-37 °C;
  - (b) a session heat-flux trace plus rest-and-repeat (P02-8); slow-rate DSC melting and crystallization (P02-9 vs
    P02-10); DSC enthalpy before and after compression cycling (P02-10); a compression-set recovery-time series plus
    dry vs humid aging (P02-11 vs P02-12).
- Inference: each observation flips the attribution between two named chains (stated per claim above).
- Materiality: HIGH for the durability evidence ladder. Rungs can be defined as "chain attributed by discriminating
  observation" before any "trend under declared exposure" claim. Neither rung is a lifetime.
- Uncertainty basis: test choice is reasoned, not benchmarked for cost.

### P02-15 — question: pivotal unknowns

- Q1. Which polyol and crosslinker class the owner's soft-touch target uses (ester vs ether vs carbonate). This
  decides whether P02-1 is in scope at all.
- Q2. Whether perceived skin tack follows a low-frequency modulus threshold (P02-4). No source tested Dahlquist
  against skin.
- Q3. Whether a quantitative scission → network → G′ relation has been published for crosslinked soft-feel films
  (none found).
- Q4. For the cooling foam: the PCM type, capsule size and nucleating agent, the latent capacity per area of the
  contact layer, and whether compression cycling degrades capsules (P02-10 unverified).
- Q5. Whether "cooling" in the owner's sense means initial touch (effusivity/qmax) or sustained heat absorption
  (latent capacity). These are different observables and different chains.
- Q6. Whether `phase/crystallization.rs` can drive the PCM fraction inside `phase/composite.rs` without new code
  (not verified).

## NULL OR BLOCKED RESULT

Not null. Partial nulls inside the result: chains P02-5(a), P02-5(b) and P02-10, and any durability chain for
conductive-filler or gel "cooling" foams, are unsupported after bounded search and are labelled HYPOTHESIS or [U].
No numeric rates or lifetimes are asserted. Source values quoted (for example 26 °C supercooling, 90 °C/90% RH, 70 °C/22 h)
are test conditions or reported maxima, not product predictions.

Verified external sources (fetched and quoted): 12. They are PMC6432114 (Tian 2016), OSTI 1074589, OSTI 758888,
US7345109B2, PCI Magazine 88218, Zhou & Koltisko JCT 2005 (PDF read), Abbott Dahlquist page, NCSU TPACC Qmax, PolyU
Zhang 2005 abstract, Moreland (VT), Duncan 2023 (PMC10501203), and US8604094B2.
