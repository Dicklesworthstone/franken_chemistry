# Question of Record — RS-20261127-how-should-frankenchemistry-be

## Question
What architecture, scale ladder, gym design, material representation, consumption posture toward FrankenSim and
the franken suite, and build order should FrankenChemistry adopt so that a bottom-up virtual chemistry and
materials-design system can design materials like (a) a viscoelastic foam with cooling properties and (b) a
soft-touch electronics coating that does not turn sticky over time, while keeping every claim it makes within
FrankenSim's evidence discipline?

## Paradox
The owner asks for a *complete bottom-up* system, from atoms and molecules up to product behaviour. FrankenSim, the
system it must extend, forbids calling any property "validated" without in-regime measurements (`MATURITY_LEVELS.md`
L4; `fs-matdb` "a citation-only claim can never be Validated"). Its own plan forbids service-life prediction from a
constitutive formula or one accelerated test (MR47). Its corpus is mostly cured-state scalars with 97% unstated
uncertainty (MOR_CASE E013, E015). Bottom-up molecular methods are known to need calibration before they predict
properties like tack, aging or comfort quantitatively. So either (i) "bottom-up" must mean something narrower than
first-principles prediction, or (ii) the evidence discipline must gain a way to carry computed, uncalibrated claims
usefully without laundering them, or (iii) there is a hidden mechanism, such as using bottom-up models for
*ranking, screening and mechanism discrimination* rather than absolute prediction, that makes the two compatible.
A second tension: the owner wants FrankenSim *leveraged and expanded*, but FrankenSim's dependency state is
inconsistent today (asupersync 0.5.0 in the lock, 0.6.2 and 0.7.0 linked, pinned nightly; E010–E012). Sibling plans
had to lift instead of consume (E030).

## Falsifier
The question is **already answered** if a FrankenSim or suite document already specifies a molecular or chemistry
layer with crate ownership, a molecule/formulation data model and a virtual-experiment protocol model. Check with
`rg -il 'smiles|molecular dynamics|force field|formulation' ~/projects/frankensim/*.md ~/projects/frankensim/docs`
and read the hits.

The question is **malformed** (the bottom-up layer adds nothing) if, for *both* flagship tasks, every decisive
property can be shown to have no published quantitative structure–property or mechanism model, so that the system
reduces to data curation plus FrankenSim continuum solvers. The decisive properties are: storage modulus near 1 Hz at
skin temperature, Tg and its drift, hydrolysis or oxidation rate, plasticizer migration, thermal effusivity and
latent heat, compression set, and foam cell-gas diffusion. Each pass must report which side of this line its domain
falls on, with evidence.

## Scope
- Consumption posture and substrate: build on asupersync, the franken suite and FrankenSim crates (consume, lift,
  upstream, or a mix); the crate map; the fs-material enumeration ratchet; how matdb is extended.
- The scale ladder: which molecular, mesoscale and continuum rungs to build, how they hand off, what each can
  honestly predict, and pure-Rust feasibility on the reference hardware.
- The gym: the unit of work (a virtual experiment), action and observation spaces, scoring against requirements,
  discovery and confirmation lanes, anti-exploitation, and the agent surface.
- Material representation: molecules, polymers, networks, formulations or recipes, process routes, aging states,
  and how structure → property → performance claims carry uncertainty and provenance.
- Durability evidence: what the system may say about long-term behaviour (tack, hydrolysis, migration, compression
  set, PCM cycling), and how.
- Data and calibration: corpus extension, open datasets and their licences, the validation corpus.
- Flagship journeys, wedge, build order, kill criteria and pre-mortem.

## Out of Scope
- Writing implementation code, or modifying any sibling repository (frankensim, asupersync, other franken projects
  are read-only; changes there are recorded as upstream asks).
- Wet-lab procurement, lab automation hardware, and physical test execution.
- Regulatory, toxicological, REACH/RoHS or safety certification, beyond recording that the system makes no such claim.
- Business model, pricing, partners, and IP strategy.
- GPU kernel micro-design (only feasibility and budget-level claims are in scope).
- UI or visual design beyond the agent and CLI surface.

## Mode
fresh-question

## Provenance
Owner request in session 2026-11-27 (MOR_CASE E002, E003), after a full study of frankensim, franken_mining and
franken_accounting plans and the frankensim materials database (MOR_CASE E004–E038).

## Stakes
The verdicts fix the first-quarter decisions that are most expensive to reverse: dependency posture, core data model,
crate boundaries, and the gym's unit of work (MOR_CASE decision contract). A wrong posture forces a rewrite. A
laundered claim discredits the system. A breadth-first plan delivers no end-to-end journey. Different verdicts route
to different crate maps and different first milestones in `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`.

## Initial paradox bead
H-000 (origin: anomaly_spawned): "A bottom-up chemistry system can be compatible with FrankenSim's evidence
discipline only if bottom-up models are used for screening, ranking and mechanism discrimination, with a typed claim
class that cannot be read as absolute prediction until in-regime calibration promotes it."
