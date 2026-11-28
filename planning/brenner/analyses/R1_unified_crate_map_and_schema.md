# R1 — Unified crate map, ID scheme, key schema and glossary

| Field | Value |
|---|---|
| Task | Phase 6 reconciliation R1 (pane cc_2), session `RS-20261127-how-should-frankenchemistry-be`, per `intake/MO-06-distill-reconcile.md` |
| Inputs | B1–B7; X1–X5; ADJ_cc2_X1_X4_X5, ADJ_cc3_X2, ADJ_cod1_X3; MOR report (claims cited C###); `IDEA_WIZARD_30_5_15.md` (IW); FrankenSim at `f3656d0ebd`, read-only |
| Precedence | (1) a settled adjudication (DR-X*-n); (2) a verified MOR claim; (3) the owning pass (B1 substrate, B2 rungs, B3 gym, B4 representation, B5 wedge/data, B6 verification, B7 interop); (4) an **R1-RULING** with its reason |
| COI | I wrote B2, X2 and ADJ_cc2. DR-X3-14 overrides the crate atlas I proposed in ADJ_cc2 (`fchem-graph`, bare `fchem-gc`), and R1 follows DR-X3-14. |
| Labels | FACT, DESIGN, TARGET (a number to calibrate), OPEN (with a fail-closed default), [U] (not verified here) |

## 0. Rulings (each becomes an ADR, §3.1)

| ADR | Ruling | Authority |
|---|---|---|
| ADR-001 | Rung crates are `fchem-rung-{gc,network,meso,md}`. Bare `fchem-gc` etc. (B2, B7) are aliases. | DR-X3-14; B6 §5.2 |
| ADR-002 | The graph crate is `fchem-molgraph`. `fchem-graph` (B2), `fchem-structure` (B3) and `fchem-mol` (B5) are aliases. | DR-X3-14; B7 §1.2 |
| ADR-003 | One claim crate (`fchem-claim`) absorbs `fchem-ladder`, the claim half of `fchem-provenance`, and B4's `evidence_bridge`. `ClaimOriginClass` is deleted. | X1 I-6; DR-X2-11 |
| ADR-004 | One admission crate, `fchem-admit`, holds the only `AdmissionVerifier` impl. It is deny-all until `fchem-ledger` provides a `ReceiptStore`. **R1-RULING** (separate crate, not a ledger module): it keeps the authority surface small and makes the `check-color` ast-grep rule crate-scoped. | IW-02; DR-X1-3 |
| ADR-005 | Licence tiers, quarantine and corpus sealing live in `fchem-packs`, which also absorbs `fchem-corpus`. | B7 §1.2; B5 §5.1 |
| ADR-006 | B4 modules map to crates: `material` → `fchem-formulation` + `fchem-registry`; `specimen` → `fchem-specimen`; `durability` → `fchem-durability`; `evidence_bridge` → `fchem-claim` + `fchem-packs`. B7's folding of specimen/durability into `fchem-registry` is rejected, because order-sensitive history is a different invariant from content identity. | X1 I-6; B6 §5.2 |
| ADR-007 | **R1-RULING:** a new L1 crate, `fchem-wire`, holds the `FCHEMWK` v1 frame. It must build in both the main and worker workspaces, so it cannot live in Cx-bearing `fchem-fsim-client`. | DR-X5-9; X5 E-2 |
| ADR-008 | `fchemd` is a second bin of `fchem-cli`, not a crate. `fchem-mcp` is a separate workspace while fastmcp_rust is on asupersync `=0.6.2`. | B3 §6.2; C018, C019 (R003) |
| ADR-009 | `fchem-vv` owns the gauntlet drivers (`gauntlet` feature, non-release), planted fixtures, the `fchem-claims.json` checker and the fs-vvreg wrapper. `fchem-arena` owns the scoring null comparators. | B5 §6.1; B6 §5.6 |
| ADR-010 | Kinetics algebra belongs to fs-thermochem and is reached only through `fchem-thermo-bridge`. No `fchem-*` rate-law algebra. Missing condensed-phase forms become UA-07/UA-08; the interim posture is in §6 X-R1-1. | E006; C076, C089 |
| ADR-011 | No edits to fs-material or fs-couple (the E009 ratchet scans only those `src/` trees). New behaviour enters as data (cards/params) or as `fchem-laws` adapters on owners' existing traits. `LawNode` is used only where a `ConstitutiveGraph` consumer exists. | B1 §5.3; DR-X5-8 |
| ADR-012 | Tier A is consumed by exact git rev (or a FrankenChemistry-owned pinned clone), never by a bare path into the shared `~/projects/frankensim` tree. This supersedes B1 Amendment 3. Tier B is used only in the worker workspace, after the R002 probe. | C005, C057, C014, C045; R001, R002; DR-X5-6 |
| ADR-013 | The main toolchain is `nightly-2026-08-31`. This closes ADJ_cc2's OPEN on DR-X5-3. The worker uses the same toolchain if R002 passes on it (else §6 X-R1-4). | C007, C008 |
| ADR-014 | **R1-RULING:** IDs that collided are renamed. B2's scale rungs become `SR0, SR1a, SR1b, SR2, SR3, SRM-*`. B4's durability ladder becomes `DUR0–DUR4`. MOR R005's claim rungs become `ER-*`. Milestones are `M0–M6` and never stand for months. | collision across B2, B4 and MOR |

## 1. Canonical crate map

### 1.1 Topology (DESIGN)

```
franken_chemistry/
├── Cargo.toml              # main workspace; one asupersync via [patch.crates-io] (G-SUB-02)
├── rust-toolchain.toml     # nightly-2026-08-31
├── franken-stack.lock      # revs: frankensim, asupersync, frankensqlite, frankenscipy, franken_networkx
├── crates/fchem-*          # §1.2
├── xtask/
├── data/chemdb/            # sealed measured/reference packs only (NL-05)
├── data/chemreg/           # structure records
├── data/journeys/          # flagship specifics as data (INV-SUB-05)
├── ledger/                 # fchem-ledger store; computed transient packs + sidecars (NL-08)
├── workers/fsim-worker/    # separate workspace, Tier B only: fchem-fsim-worker (bin), fchem-laws
├── adapters/mcp/           # separate workspace: fchem-mcp
└── annex/fchem-gymnasium/  # off the default graph (B3 §6.13)
```

### 1.2 Crate table

**Columns:**
- **L** is the FrankenSim-compatible layer.
- **Owner:** every row below is owned here. Upstream work is a UA ask (§4.7).
- **FS (how):** `A` = Tier A by git rev; `B` = Tier B, worker only; `—` = none.
- **Serves:** a scale rung or gym component.
- **LOC:** a TARGET range of non-test Rust. Calibrate at M1. FACT anchors: fs-qty 8,950; fs-matdb 14,678; fs-evidence 37,120 (B1:62-64).
- **Ph:** the creation phase (§1.5).

| # | Crate | L | Responsibility | fchem deps | FS (how) | Serves | LOC | Ph |
|---|---|---|---|---|---|---|---|---|
| 1 | `fchem-elements` | L0 | Periodic table, atomic-weight intervals, isotopes, from a sourced pack | — | fs-qty, fs-evidence (A) | SR0 | 1–3k | M0 |
| 2 | `fchem-formula` | L1 | Formula grammar → `ElementalMatrix` rows; charge; hydrates; `SpeciesId` labels | elements | fs-qty (A) | SR0 | 2–4k | M0 |
| 3 | `fchem-molgraph` | L1 | Graph, canonical BLAKE3 identity, valence, rings, explicit stereo/tautomer indeterminacy, SMILES/SMARTS subset | formula | fs-blake3 (A) | SR0, SR1a | 8–15k | M0 |
| 4 | `fchem-io` | L1 | BigSMILES, mol/SDF V2000/V3000, CIF 1.1/2.0, XYZ/extXYZ, OPTIMADE JSON; `FCHEM-IO-*` refusals | molgraph, polymer | — | SR0 | 6–12k | M2 |
| 5 | `fchem-polymer` | L1 | `PolymerSpec`, MWD with basis, architecture; `NetworkModel`/`Morphology` records (computation lives in rung-network) | molgraph | fs-qty, fs-evidence (A) | SR0, SR1b | 5–10k | M1 |
| 6 | `fchem-formulation` | L1 | `IngredientRef`, `FormulationSpec` (exact simplex), `ProcessRoute`, `CandidateDesign`; formulator-native kinds (IW-05) | molgraph, polymer | fs-qty (A) | SR0; action space | 4–8k | M0 |
| 7 | `fchem-registry` | L1 | Content-addressed records; `StructureRef`; the `MaterialStateId` mapping (§4.1) | molgraph, polymer, formulation | fs-blake3, fs-matdb (A) | matdb join | 2–4k | M0 |
| 8 | `fchem-specimen` | L1 | `SpecimenRef`, `ExposureHistory`, `StateCheckpoint`, `ObservationRef`; order-sensitive identity | registry | fs-matdb, fs-blake3 (A) | gym records; DUR | 4–8k | M1 |
| 9 | `fchem-claim` | L1 | Origin × form × granted permission; `SlotId`/`SlotClaim`; `EstimatedDeclaration`; RAG policy; never redefines `Color` | registry, specimen | fs-evidence, fs-matdb (A) | all rungs; gym | 4–8k | M0 |
| 10 | `fchem-admit` | L1 | The only `AdmissionVerifier`; policy `P-FCHEM-ADMIT-1`; deny-all until a `ReceiptStore` exists | claim | fs-evidence (A) | authority | 1–2.5k | M0 |
| 11 | `fchem-packs` | L1 | matdb export/import; `LicenseTier`; quarantine; lints NL-01…05, 08; corpus seal; MVC manifests; bin `fchem-pack` | registry, claim | fs-matdb, fs-evidence (A) | data | 5–10k | M0 |
| 12 | `fchem-thermo-bridge` | L1 | The **only** importer of fs-thermochem: species thermo, EOS/activity, all kinetics evaluation; CG0-05/07 gates | formula | fs-thermochem (A, volatile) | SR1, DUR | 2–5k | M2 |
| 13 | `fchem-rung-gc` | L2 | Group contribution/QSPR; methods as licensed packs; Tg/ρ/c_p/δ screens | molgraph, polymer, claim | fs-evidence (A) | SR1a | 4–8k | M1 |
| 14 | `fchem-rung-network` | L2 | Flory–Stockmayer, Macosko–Miller, ν_e, M_c, w_sol, plateau modulus (G = νRT), Tg(p); integer-count kinetic MC | polymer, formulation, claim | fs-evidence, fs-qty (A) | SR1b | 6–12k | M2 |
| 15 | `fchem-rung-meso` | L3 | Cellular scaling (endpoint or refuse, CG3-08); composite k/effusivity bounds; film-migration fallback (UA-23); tack *screen* only | polymer, claim | fs-evidence (A) | SR2 | 6–12k | M2 |
| 16 | `fchem-rung-md` | L3 | Classical MD with FF typing and network builder. Cx-free (`Checkpoint` + `KernelBudget`); per-slot admission | molgraph, polymer, claim | — (frankenscipy) | SR3 | 15–30k | M3 |
| 17 | `fchem-durability` | L3 | Endpoint contracts with required axes; DUR adapters; competing-channel cards evaluated via the bridge; forecast objects, never "service life" | specimen, claim, thermo-bridge | fs-evidence, fs-eproc, fs-govern (A) | DUR | 5–10k | M2 |
| 18 | `fchem-protocol` | L4 | `ProtocolCard` → `ProtocolId`; stage algebra; `ObservableDef`, `ExtractionRule`, `InstrumentModel`; the 7 kernels (B3 §6.4) | specimen, claim, wire | fs-evidence (A) | protocols | 8–15k | M1 |
| 19 | `fchem-arena` | L4 | Tasks (`TaskId`), requirement language, verdicts, scorecards, NULL-0/1/2/R, pre-analysis plans | claim, protocol | fs-evidence (A) | tasks/scoring | 5–10k | M2 |
| 20 | `fchem-ir` | L4 | Canonical JSON AST + schema (`StudyId`); lowering to bounded worker opcodes; no fs-ir | protocol, arena, wire | — | studies | 6–12k | M3 |
| 21 | `fchem-wire` | L1 | `FCHEMWK` v1 request/response frames; per-observable fs-evidence codecs; `RunOutcome` | specimen, claim | fs-evidence, fs-matdb (A) | worker boundary | 1.5–3k | M1 |
| 22 | `fchem-fsim-client` | L4 | Main-side worker protocol; cancel → drain → finalize | wire, runtime | — | worker boundary | 2–4k | M1 |
| 23 | `fchem-ledger` | L4 | fsqlite study/provenance ledger (copies the fs-ledger pattern, E023); `ReceiptStore`; computed namespace | claim, specimen, runtime | — (frankensqlite) | receipts | 5–10k | M2 |
| 24 | `fchem-runtime` | L5 | The only constructor of `asupersync::Cx`; budget adapters; hard resource envelopes; replay | — | — (asupersync 0.7.0) | all | 2–5k | M0 |
| 25 | `fchem-gym` | L5 | Study admission/execution; prediction registry with an independent acquisition commitment; gap ladder → gated VOI; detectors; journeys harness | arena, ir, protocol, fsim-client, ledger, admit | fs-voi, fs-vvreg, fs-eproc (A) | gym core | 10–20k | M1 |
| 26 | `fchem-vv` | UTIL | Gauntlet drivers, planted fixtures, `fchem-claims.json`, fs-vvreg `PartitionLedger` wrapper | claim, packs | fs-vvreg, fs-eproc, fs-package, fs-checker (A); fs-mms etc. dev [U] | verification | 4–8k | M0 |
| 27 | `fchem-cli` | L6 | Bins `fchem` (JSON-lines robot CLI, typed refusals) and `fchemd` (job daemon, single ledger writer) | gym | — | agent surface | 4–8k | M1 |
| — | `xtask` | CI | `check-chem-claims`, `check-corpus-licenses`, `check-substrate`, `check-maturity`, `check-color`, internal ratchet | — | — | CI | 3–6k | M0 |
| [M] | `fchem-rung-{cg,qm,mlip,phasefield}` | L3 | Moonshot lanes; names reserved, **not created** before their gate (KILL-PORT-01) | as SR3 | — | SRM-* | 0 | ≥M3 |

**Worker workspace (Tier B):**

| Crate | L | Responsibility | FS (how) | LOC | Ph |
|---|---|---|---|---|---|
| `fchem-fsim-worker` (bin) | L4 | Batched evaluation over existing owners (`visco`, `thermovisco`, `visco_hyper`, `PcmComposite`, `crystallization`, `coating`, fs-thermal conduction per DR-X2-15, fs-porous); in-memory seal check via fs-matdb; **no fs-matdb-store** (DR-X5-10) | fs-material, fs-thermal, fs-porous (B: pinned clone, own salt, root patch) | 4–8k | M1, after R002 |
| `fchem-laws` | L3 | Adapters on owners' traits for missing laws: cellular-solid law, a finite-rate crystal-fraction composite (C082), a T/moisture seam on the film law (C074) | fs-material (B) | 4–10k | M2 |

**Other workspaces:**
- `adapters/mcp/fchem-mcp` (1.5–3k lines, M2) speaks the `fchem` verb schema to `fchemd` over a local socket and links no gym core (B3 §6.2).
- `annex/fchem-gymnasium` stays outside the default graph (B3 §6.13).

### 1.3 FrankenSim dependency ledger (FD)

Closures come from ADJ_cc2's `[dependencies]` parse at `f3656d0ebd`, ADJ_cc3 and C005/C015.

| FD | Crate(s) | Tier | Closure | How | Evidence |
|---|---|---|---|---|---|
| FD-01 | fs-qty (+ fs-blake3, fs-obs, fs-ivl, fs-math) | A | in-repo; `generic_const_exprs` | git rev | C005, C007 |
| FD-02 | fs-evidence | A | in-repo | git rev | C005 |
| FD-03 | fs-matdb | A | in-repo | git rev | C005 |
| FD-04 | fs-thermochem | A, volatile | 8 crates | git rev; named only in `fchem-thermo-bridge` | C005; B1:295 (211 commits in 30 days) |
| FD-05 | fs-vvreg | A | 5 | git rev | C005 |
| FD-06 | fs-voi | A | 6 | git rev; gated behind G-GYM-08 | C017 |
| FD-07 | fs-surrogate | A | deps all optional | git rev | C005 |
| FD-08 | fs-eproc | A* | 2 | git rev | ADJ_cc2 DR-X1-7 |
| FD-09 | fs-package, fs-checker, fs-crosswalk | A* | 6 / 7 / 1 | git rev | ADJ_cc2 DR-X5-7 |
| FD-10 | fs-govern | A* | 7 | git rev | ADJ_cc2 DR-X1-7 |
| FD-11 | fs-material (+ fs-thermal, fs-la, …) | B | 41 crates incl. asupersync via fs-exec | worker only | C015, C016, C046; DR-X5-2 |
| FD-12 | fs-porous, fs-gas, fs-bo, fs-uq | B | 174–176 packages (fs-bo, fs-uq) | worker only, after R002 | C015, C016 |
| FD-13 | fs-matdb-store, fs-ledger | B | fs-matdb-store has 42 crates, with fsqlite | **not consumed**; fs-ledger is copied as a pattern | DR-X5-10 |
| FD-14 | fs-ir, fs-session | B | fs-ir has 34 crates (Cx and fsqlite) | **not consumed** | DR-X4-13 |
| FD-15 | fs-mms, fs-casebook, fs-detaudit | dev | [U] | `fchem-vv` dev-deps, after G-SUB-01 | B6 §5.1 |
| FD-16 | asupersync 0.7.0 | runtime | — | `[patch.crates-io]`, once; singleton proof on every CI run | C010, C011; DR-X5-1 |
| FD-17 | frankensqlite | suite | — | rev pin (at `7579d6a82` at adjudication); M2+ | ADJ_cc2 header |

`A*` means the closure is in-repo by path parse, but git-rev resolution has not been run (§6 X-R1-8).

A closure check at every rev bump must show only the in-repo set for FD-01 to FD-10 (C061; G-SUB-03). The shared FrankenSim checkout carries uncommitted edits, so it is never a build source (C045; DR-X5-6).

### 1.4 Ownership invariants

| INV | Rule |
|---|---|
| INV-SUB-01 | No edits to fs-material or fs-couple (E009 ratchet). Laws enter as data or as `fchem-laws` adapters. |
| INV-SUB-02 | E006 ownership: fs-thermochem owns species, elements, charge, NASA-9, mixtures, EOS/phase equilibrium, kinetics algebra and conservation checks; fs-matdb owns claims and cards; fs-material owns the `ConstitutiveGraph`; fs-gas and fs-flux own reactive transport. FrankenChemistry composes these and never re-implements them. |
| INV-SUB-03 | Exactly one asupersync package id per workspace (main, worker, mcp) |
| INV-SUB-04 | `asupersync::Cx` may be named only in `fchem-runtime`, `-fsim-client`, `-ledger`, `-gym` and `-cli`. L1 crates and rung kernels are Cx-free (B1 I-3; DR-X5-12). `fs_exec::Cx` appears only in the worker. |
| INV-SUB-05 | No crate is named after a flagship (B1 R-RAT-4); flagship specifics live in `data/journeys/` |
| INV-SUB-06 | Closed, ratcheted counts: protocol kernels, `fchem-ir` opcodes, and worker request kinds (≤ 12, B1 I-W4) |

### 1.5 Creation schedule (DR-X2-19)

| Gate | Crates that exist (cumulative) | Count |
|---|---|---|
| G-WEDGE-00 (month 2) | elements, formula, molgraph, formulation, registry, claim, admit, packs, runtime, vv | 10 (+ xtask) |
| G-WEDGE-01 (month 6) | + polymer, specimen, rung-gc, protocol, gym, wire, fsim-client, cli; worker | 18 + 1 |
| G-WEDGE-02 (month 12) | + io, thermo-bridge, rung-network, rung-meso, durability, arena, ledger; laws; mcp | 25 + 2 + 1 |
| M3+ | + rung-md, ir; [M] lanes only after their gates | 27 + 2 + 1 |

B5 PM-1's crate-count signal is restated as **KILL-PORT-02**: any crate created ahead of its row, or more than 10 at G-WEDGE-00. The M1 row exceeds DR-X2-19's ≤ 10 (§6 X-R1-6).

## 2. Name mapping

| Name as used (where) | Canonical |
|---|---|
| `fchem-elements`, `fchem-formula` (B1, B2, B6, B7) | unchanged |
| `fchem-molgraph` (B1, B6, B7, X1, X3) | `fchem-molgraph` |
| `fchem-graph` (B2, X1, X2, X3, ADJ_cc2) | `fchem-molgraph` |
| `fchem-structure` (B3 §6.2) | `fchem-molgraph` (graph) + `fchem-registry` (records) |
| `fchem-mol` (B5, B7 alias column) | `fchem-molgraph` |
| `fchem-io` (B7) | `fchem-io` |
| `fchem-polymer` (B1, B6, B7) | `fchem-polymer` (records only) |
| `fchem-network` (B2, B7, X3, X5) | `fchem-rung-network`; network records in `fchem-polymer` |
| `fchem-formulation` (B1, B6, B7) | `fchem-formulation` |
| `fchem-recipe` (IW-05) | `fchem-formulation` (semantic-kinds module) |
| `fchem-registry` (B1, B6, B7) | `fchem-registry` (B7's specimen/durability contents move out, ADR-006) |
| `material` (module, B4) | `fchem-formulation` + `fchem-registry` |
| `specimen` (module, B4); `fchem-specimen` (X1, B6) | `fchem-specimen` |
| `durability` (module, B4); `fchem-durability` (X1, B6) | `fchem-durability` |
| `evidence_bridge` (module, B4) | `fchem-claim` + `fchem-packs` |
| `fchem-claim` (B1, B6, B7, X, ADJ, IW) | `fchem-claim` |
| `fchem-ladder` (B2, B7, X3) | `fchem-claim` (slot types; deps fs-evidence/fs-qty only, per X1 I-8) |
| `fchem-provenance` (B5, B6, B7) | `fchem-claim` (origin) + `fchem-packs` (licence) |
| `ClaimOriginClass` (B5) | deleted; `fchem-claim::ClaimOrigin` (DR-X2-11) |
| `fchem-admit` (IW-02) | `fchem-admit` |
| `fchem-packs` (B1, B6, B7) | `fchem-packs` |
| `fchem-corpus`, `fchem-corpus-pack` (B5, B6, B7) | `fchem-packs` + bin `fchem-pack` |
| `fchem-thermo-bridge` (B1, B6, B7) | `fchem-thermo-bridge` |
| `fchem-kinetics-<form>`, `fchem-polymer-descriptor` (B1 §5.4) | law-id prefixes for constitutive-v1 cards (§4.6), not crates |
| `fchem-rung-*` (B1, B6, X3) | family prefix (ADR-001) |
| `fchem-gc` (B2, B7, X5) / `fchem-rung-gc` (B1, B6) | `fchem-rung-gc` |
| `fchem-rung-ff` (B1) | `fchem-rung-md` (FF typing module) + FF parameter packs in `fchem-packs` |
| `fchem-md` (B2, B5, B7, X1, X5) / `fchem-rung-md` (B1, B6) | `fchem-rung-md` |
| `fchem-meso` (B2, B7, X3, X5) / `fchem-rung-meso` (B6, ADJ_cod1) | `fchem-rung-meso` |
| `fchem-cg`, `fchem-qm`, `fchem-mlip`, `fchem-phasefield` (B2, B7) | `fchem-rung-cg`, `-qm`, `-mlip`, `-phasefield` [M] |
| `fchem-calphad` (B7) | none; B7 rejects CALPHAD for both flagships |
| `fchem-protocol`, `fchem-arena`, `fchem-gym`, `fchem-ir` (B3, B6, B7) | unchanged (`fchem-ir`: AST only, DR-X4-13) |
| `fchem-wedge` (B5, B6, ADJ_cc3) | `fchem-gym` journeys harness + `data/journeys/` |
| `fchem-fsim-client`, `fchem-fsim-worker`, `fchem-laws` (B1, B6, B7, X5) | unchanged |
| `FCHEMWK` frame (X5 E-2, DR-X5-9) | `fchem-wire` |
| `fchem-ledger`, `fchem-runtime` (B1, B6, B7, X5) | unchanged |
| `fchem-vv` (B5, B6) | `fchem-vv` |
| `fchem-maturity` (B5) | `capability-maturity.json` + `xtask check-maturity` |
| `fchem-claims` / `fchem-claims.json` (B5, B6) | a registry file owned by `fchem-vv` |
| `fchem-gate-tolerances.toml`, `fchem-golden-couplings` (B6) | data files owned by `fchem-vv` |
| `fchem-cli` / bin `fchem` (B1, B3, B6, B7) | `fchem-cli` |
| `fchemd` (B3) | a bin of `fchem-cli` (ADR-008) |
| `fchem-mcp` (B3, B7, X5) | `adapters/mcp/fchem-mcp` |
| `annex/fchem-gymnasium` (B3, B7) | unchanged |
| `fchem-softtouch`, `fchem-memoryfoam` (B1) | forbidden (INV-SUB-05) |
| `fchem-enumeration-ratchet` (B1 §5.3) | xtask internal ratchet (INV-SUB-06) |
| `fchem-brenner-target` (B1, B2) | not a crate; a target directory |
| `xtask check-claims` (B5) | `xtask check-chem-claims` (B6 §5.10) |

## 3. ID scheme

### 3.1 Prefixes

IDs are never reused or deleted. A superseded row stays and gets `superseded_by`.

| Prefix | Meaning | Format | Absorbs |
|---|---|---|---|
| GOAL / NONGOAL | Goals / explicit non-goals (e.g. no service-life claims, MR47) | `GOAL-01` | sibling convention |
| BET | A hypothesis with a falsifier and a milestone | `BET-01` | β1–5 (B2), BET-G1–5 (B3), BET-B5-*, β-B6-* |
| INV | Code- or CI-enforced invariant | `INV-<AREA>-01` | I-*, I-M*, I-W*, R-RAT-*, INV-B6-* |
| NL | No-laundering rule | `NL-01` | mining NL-1…8 precedent |
| G | Gate | `G-<AREA>-01` | G-B1-*, GATE-*, G-FC-*; B6 rows as `G-VV-CG0-01` |
| KILL | Kill criterion with fallback (E036: unmeasured = killed) | `KILL-<AREA>-01` | K1–K4, K-B1-*, KILL-B5-*, K-B6-*, B3 KILL-* |
| ADR | Decision record | `ADR-001` | §0 |
| OPEN | Open item with fail-closed default | `OPEN-<AREA>-01` | OPEN-T1/G, OPEN-GYM-*, OPEN-B5-*, O-B6-* |
| FD | Dependency-ledger row | `FD-01` | robotics FD-01…17 precedent |
| M0–M6 | Milestones (§3.2) | `M3` | B5 M0–M4; B3's local M1–M4 |
| BD | Build-order bead, topological | `BD-001` | robotics precedent |
| RISK | Risk row | `RISK-01` | PM-1…PM-6 |
| UA | Upstream ask | `UA-01` | §4.7 |
| DR | Disagreement-register row (session artefact) | `DR-X1-01` | cited verbatim, not renumbered |
| J / TASK / PROT | Journey; task file; protocol card | `J-A-01`; `TASK-J-A-01-01`; `PROT-DSC-01` | A = cooling foam, B = soft-touch coating |
| SR | Scale rung | `SR0`, `SR1a`, `SR1b`, `SR2`, `SR3`, `SRM-QM` | B2 R0–R3, [M] |
| W | Rung work slot | `W1`…`W7` | B2 |
| DUR | Durability ladder | `DUR0`…`DUR4` | B4 R0–R4 |
| ER | Claim evidence rung | `ER-N`, `ER-E0`, `ER-E1`, `ER-V` | MOR R005 |
| GF / PD | Known-answer fixture / planted defect | `GF-01` / `PD-01` | B3 GF-1…7; B6 P1…P12 |
| MVC / NULL | Validation corpus / null comparator | `MVC-0`; `NULL-0/1/2/R` | B5; DR-X2-08 |
| P-FCHEM-* | Admission policy name | `P-FCHEM-ADMIT-1` | IW-02 |
| FCHEM-<AREA>-<CODE> | Stable refusal code | `FCHEM-IO-SMILES-SYNTAX` | B1, B7 |

**Area codes:**

| Code | Area |
|---|---|
| SUB | substrate |
| DATA | corpus/licence |
| ID | identity/keys |
| CLM | claims/authority |
| RUNG | rungs |
| DUR | durability |
| PROT | protocols |
| GYM | gym |
| VV | verification |
| WK | worker |
| WEDGE | wedge exits |
| PORT | portfolio |
| OWN | owner decisions |

### 3.2 Milestones (B5's ladder, extended)

| ID | Months | Content | Exit |
|---|---|---|---|
| M0 | 0–2 | Owner-ruling packet with workspace approval (S001, S003; C152); Tier A pins; R002 probe; method-keyed Tg model (C124); licence firewall; deny-all claim/admit core | G-WEDGE-00 (G-FC-0) |
| M1 | 2–6 | Wedge 1A: PCM-polymer thermal-touch and Tg coupons; worker round trip; identity-collision test | G-WEDGE-01 (G-FC-1, relabelled per DR-X2-03) |
| M2 | 6–12 | Wedge 1B: foam scaling; a coating screen that must beat NULL-R; the coating network coupon if a PU series is sourced (DR-X2-04, -16) | G-WEDGE-02 |
| M3 | 12–18 | MD per-slot admission (DR-X3-08); semi-empirical gate; MVC-2 if OPEN-OWN-LAB is approved | G-WEDGE-03 |
| M4 | 18–24 | Dual-flagship co-design; first ER-V attempts | G-WEDGE-04 |
| M5 | 24–30 | Assimilation; DUR2/DUR3 checkpoint forecasts (C144) | G-WEDGE-05 |
| M6 | 30–36 | The earliest DUR4 claim, which needs ≥ 59 units observed through the full horizon (DR-X1-8) | G-WEDGE-06 |

### 3.3 Local → canonical

| Local (source) | Canonical |
|---|---|
| G-B1-0 LEAF-BUILD / -1 ONE-CX / -2 DRIFT | G-SUB-01 / -02 / -03 |
| MOR R002 probe; G-B1-3 WORKER-ADMIT; G-B1-4 RECONV | G-WK-00; G-WK-01; G-WK-02 |
| G-B1-5 LAUNDER | G-DATA-01 |
| K-B1-1 | KILL-SUB-01 |
| B1 I-1…I-4 | INV-SUB-03, -04; INV-WK-01, -02 |
| B1 I-M1…I-M4; ADJ_cc2 I-M5 | NL-01…NL-04; NL-05 |
| B1 I-W1…I-W5 | INV-WK-03…07 |
| B1 R-RAT-1…4 | INV-SUB-01, -05, -06 |
| B1 OPEN-T1; OPEN-G | closed by ADR-013; closed by ADR-012 |
| B2 β1…β5 | BET-01…05 |
| B2 K1 / K2 / K3 / K4 | KILL-RUNG-01 / KILL-RUNG-02 / NL-06 / KILL-PORT-01 |
| B2 SlotClaim invariants | NL-06…08, INV-CLM-* |
| B2 R0, R1a, R1b, R2, R3, [M] | SR0, SR1a, SR1b, SR2, SR3, SRM-* |
| B3 GATE-GYM-01…05, GATE-PRED-01, GATE-QUAL-01, GATE-VOI-01, GATE-CONTRAST-01 | G-GYM-01…05, -06, -07, -08; G-CLM-01 |
| B3 KILL-GYM, KILL-VOI, KILL-CONTRAST, KILL-PROTOCOL-*, KILL-RLPROC | KILL-GYM-01…05 |
| B3/B6 INV-GYM-01…10 | unchanged; INV-GYM-06 gains an independent acquisition commitment (DR-X4-9) |
| B3 OPEN-GYM-1…8; BET-G1…5 | OPEN-GYM-01…08; BET-06…10 |
| B3 GF-1…GF-7 | GF-01…07 (GF-05 corrected to νRT, DR-X4-12) |
| B3 local M1 ≈ 3 mo … M4 ≈ 18 mo (B3:625) | months, then §3.2 |
| B4 R0–R4; B4.1…B4.4 | DUR0–DUR4; BD rows |
| B5 G-FC-0…4; GATE-B5-SUBSTRATE | G-WEDGE-00…04; G-WK-00 |
| B5 KILL-B5-01…08 | KILL-WEDGE-01…08. The throughput arm of KILL-B5-03 is deleted and its density arm moves to B6 (DR-X2-05). |
| B5 BET-B5-1…5; PM-1…5; PM-6 (DR-X2-21) | BET-11…15; RISK-01…05; RISK-06 |
| B5 OPEN-B5-LAB / -LIC-1 / -LIC-2 / -RIDER | OPEN-OWN-LAB / OPEN-DATA-01 / -02 / OPEN-OWN-RIDER |
| B5 Null-0/1/2; DR-X2-08 Null-R | NULL-0/1/2/R |
| B6 CG*-nn | G-VV-CG*-nn |
| B6 K-B6-1…3; O-B6-1…8; INV-B6-1…3; β-B6-1…4; P1…P12 | KILL-VV-01…03; OPEN-VV-01…08; INV-VV-01…03; BET-16…19; PD-01…12 |
| B6 UA-B6-1…5; B1 UA-1…12; B2 UA-1…3; B3 UA-1…5 | §4.7 |
| ADJ_cc2 A-1…A-10 | G-GYM-09 (A-1), G-CLM-02 (A-2), G-PROT-01 (A-3, A-8), G-ID-01 (A-4), G-DUR-01 (A-5), G-WK-03 (A-6), G-GYM-10 (A-7), G-DATA-02 (A-9), G-SUB-02 (A-10) |
| IW-01…IW-30; MOR C/R/S/E### | cited verbatim in ADR rationale |

## 4. Key schema

### 4.1 Identities

**Hash rule (DESIGN):**
- An identity is `fs_blake3::ContentHash` over a canonical encoding: sorted keys, exact decimals or rationals, and a schema-version tag.
- The string form is `fchem:<kind>:<hex64>`.
- Lineage keeps the full 32 bytes. FACT: `material_answer`'s 8-byte `provenance_prefix` (`fs-matdb/src/query.rs:1990-1992`) gives about 2³² birthday work (X1 §3.8), so a short form is never a key.

| Identity | Owner | Hashed content / rule |
|---|---|---|
| `ElementId`, `SpeciesId` | fs-qty | consumed; `fchem-formula` emits labels |
| `MoleculeId` | fchem-molgraph | Graph with elements, charges, specified isotopes, bond orders, H convention and components. Undetermined stereo/tautomer state stays explicit and is never stripped. |
| `IngredientRef` | fchem-formulation | `MoleculeId`, `PolymerSpecId`, a PCM subassembly, or an opaque grade + spec revision. The lot is a separate receipt (B4). |
| `PolymerSpecId` | fchem-polymer | Repeat units with attachment sites, architecture, MWD artefact with basis, end groups. A distribution is never inferred from moments. |
| `NetworkModelId` | fchem-polymer | Model, support, estimator, seed/ensemble receipt. An output, never an action (DR-X1-6). |
| `FormulationId` | fchem-formulation | Slots, roles, and an exact simplex per named basis/stage (CG0-04) |
| `ProcessRouteId` | fchem-formulation | Ordered operations, setpoints/trajectories, branch/merge rules; independent of the recipe digest |
| `CandidateDesign` | fchem-formulation | `(FormulationId, ProcessRouteId)`; edits are realizable inputs only |
| `StructureRef` | fchem-registry | `(StructureKind ∈ {Molecule, RepeatUnit, Network, Formulation, ProcessRoute}, ContentHash)` (B1) |
| `SpecimenRef` | fchem-specimen | Lot, recipe revision, realized route receipt, geometry/stack, cut, parent links. Virtual specimens bind solver version + seed and are marked synthetic. |
| `ExposureHistoryId` | fchem-specimen | Ordered T/RH/medium/strain/recovery segments. Order-sensitive (G-ID-01: wet→hot ≠ hot→wet). |
| `StateCheckpointRef` | fchem-specimen | Time, age reference, parent hash, reservoirs/fields, schema |
| `ObservationRef` | fchem-specimen | Raw artefact, specimen, method + revision, instrument/calibration, condition trace, censoring, use rights; wraps `fs_matdb::ObservationId`. A simulated trace never qualifies (NL-05). |
| `ProtocolId` | fchem-protocol | `ProtocolCard` canonical JSON (procedure only) |
| `TaskId` | fchem-arena | Decision, requirement, authority |
| `StudyId` | fchem-ir | Candidate assignment, model, attempt (X4 §2 D) |
| `RunReceipt` | fchem-gym | What executed: inputs, state, versions, seed, determinism class, budget, outcome |
| `SlotId` | fchem-claim | `<consumer-crate>::<law>::<parameter>` (B2 §5.2) |
| `SlotClaim.subject` | fchem-claim | `(CandidateDesign, Option<StateCheckpointRef>)`; a state-sensitive slot refuses `None` (DR-X1-5) |
| `CorpusSeal` | fchem-packs | Hash over sorted `(pack_id, content_hash, kind, origin, role, wire_version)` (DR-X3-10) |
| `GateId`, `ClaimRowId` | fchem-vv | A closed enum generated from the register; a `(subject_family, numerical_image, qoi)` row (B6 §5.6) |

**`MaterialStateId` mapping** (`fs-matdb/src/cards.rs:428-437`; DR-X5-13):

| Field | Holds |
|---|---|
| `chemistry` | `fchem:formulation:<hex>` or `fchem:molecule:<hex>` |
| `phase` | the achieved phase/morphology tag |
| `process` | `fchem:route:<hex>` |
| `revision` | the card revision |

Specimen and exposure history never enter `MaterialStateId`.

### 4.2 Property keys

**FACT:**
- `PropertyKey` carries `name`, `QuantitySpec` and optional method contexts in its identity. Hardness already works this way: `hardness_test: Option<Box<HardnessTestContext>>`, set by `with_hardness_test` (`fs-matdb/src/lib.rs:581-599`, `:621`).
- Tg has no context today, so DMA and method-unstated Tg share `glass_transition_temperature` (C122, C123).

**Rules (DESIGN):**
1. Keys are `snake_case`. A seed-v1 key whose definition matches is reused verbatim. New keys carry no `fchem_` prefix, so they can graduate.
2. A method that changes the quantity is part of identity. A method that only changes uncertainty becomes a mandatory validity axis.
3. Specimen state is a mandatory validity axis on the card, never part of the key. Containment then refuses a query that omits a declared axis (`fs-evidence/src/lib.rs:564`; DR-X1-4). Examples: `cure_state`, `aging_checkpoint`, `moisture_content`, `recovery_time`, `counterface_class`.
4. Unknown context uses the corpus's `*_known [0,0]` convention, which 3,805 of 6,397 claims already carry (ADJ_cc2, reproducing X1 §3.1).
5. Each method convention gets its own key, and keys are never pooled. Compression set under ISO 815-1 and under the ISO 7214 / 8067 family are separate keys (DR-X1-11).

**Transition temperatures (MOR R006, C124):**

| Key | Method | Mandatory axes |
|---|---|---|
| `tg_dsc_midpoint` | DSC half-step (**anchor** for linear amorphous bulk homopolymers) | `heating_rate`, `cooling_rate`, `thermal_history`, `specimen_mass` |
| `tg_dsc_onset` | DSC extrapolated onset | as above |
| `tg_dma_tan_delta_peak` | DMA tan δ peak | `frequency`, `heating_rate`, `strain_amplitude`, `deformation_mode`, `specimen_geometry` |
| `tg_dma_loss_modulus_peak`, `tg_dma_storage_onset` | DMA E″/G″ peak; E′/G′ onset | as above |
| `tg_tma` | TMA | `heating_rate`, `load`, `specimen_geometry` |
| `glass_transition_temperature` | legacy, method unstated | `test_method_known [0,0]`. Kept so re-keying is lossless (C124); never an anchor. |

DSC and DMA values are not pooled without a registered transfer model. Each observation carries a method id, an independence group, and σ_r/σ_R (C124). The preferred upstream form is one key plus a `ThermalTransitionTestContext` (UA-03, the hardness precedent). The names above are the fallback and re-key into it losslessly.

**Flagship keys (DESIGN):**

| Key(s) | Axes / note |
|---|---|
| `storage_modulus`, `loss_modulus`, `loss_tangent` | `frequency`, `temperature`, `deformation_mode`, `strain_amplitude`. The coating readout is near 1 Hz at skin temperature (C074). |
| `wlf_c1`, `wlf_c2`, `wlf_reference_temperature` | `temperature_window`, mode |
| PU spectra under `varnish_*` | **forbidden** (DR-X1-9). Use GeneralizedMaxwell + WLF, or UA-04. |
| `latent_heat_fusion`, `melting_onset_temperature`, `crystallization_onset_temperature`, `supercooling_degree` | `scan_rate`, `cycle_index`, `capsule_state` |
| `effusivity`, `contact_temperature`, `contact_heat_flux` | `contact_time`, `initial_temperatures`, `contact_condition` |
| `compression_set_iso815_1`, `compression_set_iso7214` | `method_variant`, `strain`, `dwell_duration`, `dwell_temperature`, `recovery_time`, `recovery_temperature` |
| `sol_fraction`, `crosslink_density_effective` | `solvent`, `extraction_time`, `method`. Observed or predicted, never an action. |
| `probe_tack_max_stress`, `probe_tack_work` | `probe_material`, `contact_time`, `contact_pressure`, `debond_rate`, `contamination`. These are the no-tack acceptance keys (DR-X4-7). |
| `extractables_fraction`, `mass_change` | `medium`, `time`, `temperature` |

### 4.3 Claim classes and evidence rungs

One owner, `fchem-claim`, merges B1 `ChemClaimOrigin`, B2 `UseClass`, B3 `ClaimForm` and B5 `ClaimOriginClass` (deleted) (DR-X2-11, DR-X3-09, DR-X1-3, DR-X3-05). fs-evidence types are used unchanged, and no parallel colour or ladder type is added (R004, C148).

| Axis | Type | Values | Rule |
|---|---|---|---|
| Origin | `ClaimOrigin` | `Computed{rung, run}`, `Calibrated{rung, run, calibration_set}`, `Measured{observation}` | Only Measured can back a positive colour |
| Form | `ClaimForm` | `Prior`, `Ordinal{pairs, flip_prob}`, `AnchoredContrast{anchor, delta, band}`, `Absolute`, `MechanismDiscrimination{hypotheses, llr}`, `NoUsefulBound{cause}` | `flip_prob` only with calibrated errors (X4 §2 E) |
| Permission | `UsePermission` (derived) | `SeedPrior`, `Rank`, `AnchoredDelta`, `AbsoluteThreshold` | Granted by `fchem-claim`, never declared by a provider, and intersected at the endpoint (DR-X3-05). Maps B2 `UseClass`. |
| Declared colour | `EstimatedDeclaration` | wraps `Color::Estimated` only | Carried by every computed or virtual record (DR-X1-3) |
| Authority | `Option<AdmittedColor>` | from `fchem-admit` only | FrankenSim's default verifier is deny-all (`fs-evidence/CONTRACT.md:1167-1172`) |
| Numerical | `NumericalKind` | Exact, Enclosure, Estimate, NoClaim | Weakest wins; `Unstated` → NoClaim (`fs-matdb/src/query.rs:1474-1484`) |
| Claim class | fs-evidence `ClaimClass` | the closed 8 | Never extended locally. A contrast maps to no class (DR-X4-3; UA-14). |
| Evidence rung | `EvidenceRung` | `ER-N` NoClaim; `ER-E0` Estimated, unscored; `ER-E1` Estimated, benchmark-scored; `ER-V` Validated(regime, dataset) | R005 (C120, C121). ER-E1 → ER-V needs a one-sided lower bound over independent held-out clusters (C131, C132). Literature compilations cap at ER-E1. |
| Durability rung | `DurRung` | DUR0 structure only … DUR4 duty-cycle reliability via fs-govern CR-07 | DUR4 needs ≥ 59 units observed through the full horizon (DR-X1-8). Report "durability forecast" objects, never "service life" (R008; C142, C143). |
| Maturity | `capability-maturity.json` | L1–L5 verbatim | Applies to capabilities, not claims; no "L3-RANK" (DR-X2-10) |

**No-laundering rules:**

| NL | Rule |
|---|---|
| NL-01 | No computed value is written as an `observation` row (B1 I-M1) |
| NL-02 | fchem pack ids start with `fchem-` (B1 I-M2) |
| NL-03 | Nothing is written under `frankensim/data/matdb/` (B1 I-M3) |
| NL-04 | Licence allow-list (B1 I-M4; §4.5) |
| NL-05 | `data/chemdb` holds measured or reference data only. Provenance that resolves to a `RunReceipt` is refused (DR-X5-11). |
| NL-06 | A computed `SlotClaim` never takes a positive colour, never gives an Absolute verdict without a calibration receipt, and never enters chemdb (B2 K3) |
| NL-07 | Granted permission ≤ the weakest input's permission (mining NL-1 analogue) |
| NL-08 | Computed transient packs carry a sidecar binding origin, role, wire version and input selection. They are refused as observations, holdout data or positive endpoints, including on worker re-import (DR-X3-10). |

### 4.4 Pack families and namespaces

| Family | Status | Use | Namespace |
|---|---|---|---|
| `material-tsv-v1`, `interface-tsv-v1` | existing | Measured/reference scalars and curves | `data/chemdb` |
| `species-v1`, `nasa9-v1` | existing (ideal gas only) | Gas thermo | `data/chemdb` |
| `kinetics-v1` | existing (one first-order reaction; 0 packs) | — (C146) | — |
| `constitutive-v1` | existing (≤ 128 models × ≤ 128 params, ≤ 32 axes) | Mechanism cards, polymer descriptors, formulations | `data/chemdb` (measured/literature); `ledger/computed` (computed) |
| `FSMATPK`, `FSMODPK` | existing codecs | **Worker inputs only** for computed values (DR-X5-9, -11) | `ledger/computed` |
| `fchem.structure.v1`; `fchem.sidecar.v1` | local | Structure records; registry hashes, uncertainty, licence tier, origin/role | `data/chemreg`; beside each pack |
| `species-v2`, `kinetics-v2`, `formulation-v1`, `polymer-v1` | asks UA-05, -06, -09, -10 | — | — |
| `dma-master-v1`, `dsc-curve-v1`, `compression-set-v1` | ask UA-12 | Measured only | — |
| `protocol-v1` | ask UA-02 | Typed method identity | — |

### 4.5 Licence tiers (B5 §5.1, as adjudicated)

| Tier | Admits | Amendments |
|---|---|---|
| T-OPEN | SPDX allow-list (CC-BY-4.0, CC0, MIT, BSD-3); NIST works outside the SRD Act | NIST SRD is never T-OPEN (DR-X2-12). PolyMetriX: CC-BY-4.0, pinned to DOI 10.5281/zenodo.15210035 (DR-X2-13). RadonPy PI1070: BSD-3, `Computed-MD`, no Tg role (DR-X2-14). |
| T-SHAREALIKE | CC-BY-SA, isolated | — |
| T-FACTS | Facts-only extraction, ≤ 32 claims per source | the cap is policy [U] |
| T-QUARANTINE | Raw bytes held, not redistributed | SRD sources; NC/ND |

### 4.6 Law ids

- Law ids take the forms `fchem-kinetics-<form>`, `fchem-polymer-descriptor`, `fchem-cellular-<model>` and `fchem-tack-screen`.
- Every card names its evaluator. For kinetics the evaluator is always `fchem-thermo-bridge` → fs-thermochem (INV-SUB-02).
- Competing-channel aging laws are constitutive-v1 cards evaluated on the consumer side by `fchem-durability` (C146).

### 4.7 Upstream asks (records only; FrankenSim is read-only)

| UA | Target | Ask | From | Fallback |
|---|---|---|---|---|
| UA-01 (P0) | fs-matdb | Observation method class {Measured, Computed, Derived, LiteratureCompiled}; only Measured is Validated-eligible (closes the free-String `method`, `lib.rs:785`) | B1 UA-1 | NL-01/05/08 |
| UA-02 | fs-matdb | Typed `ProtocolId` on `ObservationDataset.method`; `protocol-v1` | B3 UA-2 | local cards |
| UA-03 | fs-matdb | `ThermalTransitionTestContext` in `PropertyKey`; lossless Tg re-key | R006, C124 | §4.2 names |
| UA-04 | fs-material | Generalised film-spectrum key names in place of `varnish_*` (keys are data) | X1 §3.6 | GM + WLF |
| UA-05 | xtask, fs-matdb | `species-v2` (condensed phases, opaque structure ref) | B1 UA-2 | material-tsv-v1 |
| UA-06 | xtask, fs-matdb, fs-thermochem | `kinetics-v2` (modified Arrhenius, orders, multi-reaction, uncertainty) | B1 UA-3 | constitutive-v1 |
| UA-07 | fs-thermochem | Condensed-phase (autocatalytic) hydrolysis rate laws | C076, R009 | X-R1-1 |
| UA-08 | fs-thermochem | Flory–Huggins with chain-length asymmetry, Gibbs–Duhem-tested | B6 UA-B6-4; C076 | X-R1-1 |
| UA-09 / UA-10 | xtask, fs-matdb, store | `formulation-v1` / `polymer-v1` | B1 UA-4, UA-5 | constitutive-v1 + sidecar |
| UA-11 | fs-matdb | Per-parameter uncertainty/covariance on `ConstitutiveModelCard` | B1 UA-6 | sidecar |
| UA-12 | xtask, fs-matdb | Measured DMA master-curve, DSC h(T) and compression-set families | B2 UA-3 | tsv curves |
| UA-13 | fs-matdb-store | Feature-gate the fs-material edge | B1 UA-7 | in-memory seal |
| UA-14 | fs-evidence | A `RelativeContrast`/`Ranking` claim class | B3 UA-4; B2 UA-2 | `ClaimForm`, no class |
| UA-15 | fs-evidence | Canonical `Evidence<T>` envelope codec | B1 UA-8 | `fchem-wire` codecs |
| UA-16 | fs-vvreg / fs-evidence | Typed held-out-evidence binding; a registered-before time witness | B3 UA-1; R004, C148 | amended INV-GYM-06 |
| UA-17 | fs-evidence | Lab random-effect uncertainty, population discrepancy, CRPS/interval/Brier scoring, de-dup by lineage | R004, C148 | local in `fchem-vv` |
| UA-18 | fs-qty | The stable macro fallback | B1 UA-9 | the pinned nightly |
| UA-19 | fastmcp_rust, frankensearch, frankengraphdb, frankenjax | Move to asupersync 0.7.0 | B1 UA-10 | separate workspace |
| UA-20 | frankensim | Graduation: cellular scaling, network statistics, a reaction-source law node, sorption-aging closures | B1 UA-12 | rung crates, `fchem-laws` |
| UA-21 | fs-ir | A domain-extension namespace | B3 UA-3 | `fchem-ir` AST |
| UA-22 | fs-material | A glass-transition plateau in `thermovisco` | B3 UA-5 | refuse T-sweeps through Tg |
| UA-23 | FrankenSim film/MR46 | A 1-D solid-film diffusion law with partition and surface accumulation | B2 UA-1 | `fchem-rung-meso` local |
| UA-24 | fs-vvreg, DETERMINISM_CLASSES, fs-mms, fs-thermochem | Chemistry seeding; a fixed-partition replay class; asymptotic-range helper; cross-ISA goldens | B6 UA-B6-1, -2, -3, -5 | B6 defaults |
| UA-25 (low) | frankensim | A resolvable committed `Cargo.lock` | B1 UA-11 | moot for git-rev consumers (C005, C057) |

## 5. Glossary (62 terms)

| Term | Definition |
|---|---|
| AdmittedColor | fs-evidence's capability-gated positive-evidence handle; here, minted only by `fchem-admit` |
| AdmissionVerifier | The capability that turns receipts into `AdmittedColor`. FrankenSim's default is deny-all. |
| Anchor | A measured in-family observation with stated uncertainty, used as the base of a computed delta |
| AnchoredContrast | A claim form: anchor plus a computed same-protocol difference with a joint band |
| Arena | `fchem-arena`: tasks, requirements, verdicts, scoring; runs no physics |
| asupersync | The suite runtime; 0.7.0, one package id per workspace |
| BigSMILES | A stochastic-object SMILES extension for polymers |
| CandidateDesign | `(FormulationId, ProcessRouteId)`, the optimiser's unit |
| ClaimClass | fs-evidence's closed 8-class taxonomy |
| ClaimForm | What a claim asserts (§4.3) |
| ClaimOrigin | Computed, Calibrated or Measured |
| Closure | A crate's transitive normal-dependency set; the basis of Tier A/B |
| Color | fs-evidence's *declared* colour (Verified/Validated/Estimated); not authority |
| Constitutive-v1 | The pack family for arbitrary law ids and parameters with validity axes |
| CorpusSeal | A hash over the admitted packs, binding origin and role |
| Cx | `asupersync::Cx`; held only by the five crates in INV-SUB-04 |
| Dahlquist criterion | A PSA wetting screen (G′ ≲ 0.1 MPa) [U]; a Rank screen here, never tack acceptance |
| Deny-all | The fail-closed authority state |
| Determinism class | The declared reproducibility scope of a result; weakest owner wins (B6 §5.4) |
| DUR0–DUR4 | The durability ladder, from structure only up to duty-cycle reliability |
| E006 | FrankenSim's ownership rule (INV-SUB-02) |
| Effusivity | √(kρc_p); sets contact temperature on touch |
| Endpoint contract | The method, axes, units and band that define a decision quantity |
| Enumeration ratchet | FrankenSim's frozen counts of fs-material/fs-couple surface items |
| ER-N/E0/E1/V | Claim evidence rungs (§4.3) |
| EstimatedDeclaration | A newtype holding only `Color::Estimated` |
| Evidence<T> | fs-evidence envelope: value, numerical/statistical/model slices, provenance |
| ExposureHistory | Ordered environmental segments; order-sensitive |
| FCHEMWK | The worker wire frame (`fchem-wire`) |
| FD row | A dependency-ledger entry |
| Five Explicits | FrankenScript's operation identity, idempotency, dry-run, budget and fields, adopted for studies |
| Flip probability | P(an ordinal claim's order is wrong); only with calibrated errors |
| Gap ladder | The deterministic per-requirement evidence-purchase order; the default before VOI |
| Gauntlet | B6 tiers CG0–CG5, CGX, CGR, CGO |
| Git-rev pin | An exact `rev =` dependency; the Tier A mode |
| Journey | A flagship end-to-end path stored as data |
| Kinetics algebra | Rate-law forms, rate assembly, reversibility, falloff; owned by fs-thermochem |
| L1–L5 | FrankenSim capability maturity levels |
| LawNode | fs-material's `ConstitutiveGraph` node trait (3 production impls, DR-X5-8) |
| MaterialStateId | fs-matdb's (chemistry, phase, process, revision) card identity |
| Method-keyed property | A property whose method is part of its identity |
| MR47 | FrankenSim's ban on service-life prediction from one formula or test |
| MVC | Minimum validation corpus (B5) |
| NL rule | A no-laundering invariant (§4.3) |
| NULL-0/1/2/R | Mandatory comparators: lookup, simple models, rule of thumb |
| ObservationRef | A real measurement on a real specimen |
| PartitionLedger | fs-vvreg's discovery/confirmation split record |
| Planted defect | A wrong fixture a gate must fail |
| Prediction seal | A prediction committed before its scoring measurement is acquired |
| ProcessRoute | Ordered process operations; hashed separately from the recipe |
| ProtocolCard / ProtocolId | A virtual-test procedure as data, and its hash |
| R002 probe | MOR's one-crate Tier B probe |
| RECONV | B1's gate for moving Tier B in-graph (G-WK-02) |
| RunReceipt | The record of what executed |
| SlotClaim | A value for one parameter slot of one consuming law |
| SpecimenRef | A physical or explicitly synthetic specimen's identity and lineage |
| SR0–SR3, SRM | Scale rungs: identity, GC (1a), network (1b), meso, MD; moonshots |
| StateCheckpoint | A specimen state at a point in its history |
| Tier A / Tier B | Git-rev-consumable in-repo closures / Cx-bearing worker-only crates |
| UsePermission | SeedPrior, Rank, AnchoredDelta or AbsoluteThreshold; granted, never declared |
| VOI | Value of information (fs-voi), gated behind G-GYM-08 |
| Worker | `fchem-fsim-worker`, the separate-workspace Tier B process |

## 6. Contradictions R1 could not reconcile

| X-R1 | Contradiction | Why R1 cannot settle it | Fail-closed default | Cheapest decisive step |
|---|---|---|---|---|
| X-R1-1 | **Condensed-phase kinetics vs E006.** E006, C076 and R009 put hydrolysis rate laws and Flory–Huggins in fs-thermochem (or ask for a maintainer decision). B6 CG0-05/06/07 name `fchem-durability` and `fchem-rung-meso` as condensed-phase owners. | Maintainer acceptance is open (C004). Whether fs-thermochem's operation tree can express autocatalytic condensed-phase mass action was not checked [U]. | No local rate-law algebra. Use cards via the bridge where expressible; otherwise only Ordinal/MechanismDiscrimination from measured rates. File UA-07/08 at M0. | Read fs-thermochem's kinetic operation tree (`CONTRACT.md:3043-3054`) for concentration basis and catalyst species |
| X-R1-2 | **LawNode vs adapters.** R009/C076 say to attach "through LawNode". DR-X5-8 finds 3 LawNode impls, none in visco/phase/coating. | Both facts hold. Which seam the maintainers want is a C004 question. | `fchem-laws` adapters; LawNode only with a graph consumer | Ask in the owner packet (S003) |
| X-R1-3 | **Specimen/durability placement.** B7 folds them into `fchem-registry`; X1, B6 and ADJ_cc2 separate them. | No adjudication covered B7 | Separate crates (ADR-006) | The operator confirms at atlas freeze |
| X-R1-4 | **Worker toolchain.** C007/C008 say any `generic_const_exprs` nightly works. FrankenSim builds on -07-06, and fs-la's build script needs its own salt and the side-by-side layout (C016). | No outside Tier B compile has run (C002) | Worker on -08-31 if R002 passes; else -07-06 plus dual-toolchain CI for `fchem-wire`, `-claim`, `-specimen`, `-registry` | Run R002 on -08-31 |
| X-R1-5 | **Horizon.** B5 plans 24 months; MO and DR-X1-8's DUR4 floor need 36. | The owner has not committed to 36 months (MOR decision horizon: 24–36) | §3.2 | Owner ruling |
| X-R1-6 | **Crate count.** PM-1/DR-X2-19 want ≤ 10; R1's month-6 list is 18 + 1. | The identity crates and worker edge are needed for the M1 identity-collision exit (ADJ_cod1 §4). Merging them saves crates at a later refactor cost. | §1.5 with KILL-PORT-02 | The operator accepts 19, or merges polymer→molgraph, wire→claim, fsim-client→runtime and hosts the cli bin in gym (15) |
| X-R1-7 | **Tg remedy.** R006 calls for new keys per method; fs-matdb's hardness precedent is one key plus a context. | A maintainer preference | Local keys; ask UA-03; re-keying is lossless either way | The owner packet |
| X-R1-8 | **Git-rev for fs-eproc, fs-package, fs-checker, fs-crosswalk, fs-govern.** Their closures are in-repo by path parse, but C005 verified resolution for 11 crates only. | No `rev =` resolution was run here | Admit after `cargo metadata` shows the in-repo set (G-SUB-03) | One `cargo metadata` in the M0 workspace |
| X-R1-9 | **PCM benchmarks.** B5 assumes 6+ CC-BY PCM-composite benchmarks and names none (DR-X2-17, OPEN). | A data fact | The thermal half of G-WEDGE-01 rests on synthetic oracles | The 1–2 day DOI search |
| X-R1-10 | **PU series.** B2 K1 needs ≥ 8 measured crosslinked-PU formulations by month 9; no MVC names one (DR-X2-04, OPEN). | A data fact | Network rungs make no value claim; OPEN-OWN-LAB is decided by M1 | A two-engineer-day curation search by month 2 |
