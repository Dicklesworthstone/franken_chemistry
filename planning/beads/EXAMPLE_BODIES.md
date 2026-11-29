# Reference bead bodies for round 1: BD-036 (code, §56.3) and BD-117 (gate, §56.4). What makes them good:

1. Every normative sentence carries its § and IDs and restates the rule; a bare pointer is not an elaboration.
2. Numbers are the plan's, or are recomputed and labelled so; **[U]** marks what the plan leaves open, with the
   fail-closed default stated beside it. No name, path, code or threshold appears that the plan does not hold.
3. Each test names its inputs, the property and the expected outcome or refusal code, so it can be written as is.
4. Each gate arm pairs a planted defect with an honest control; an arm the plan gives no planted defect says so.
5. "Out of scope" names the bead that owns each excluded item, so nothing is silently dropped.
6. Plan defects are proposals for the round log (after each body), never workarounds inside the body.
7. The Done-when cell is verbatim; the appended acceptance items together cover every clause of it.

<!-- BEGIN BODY BD-036 -->
# BD-036 Graph, canonical BLAKE3 identity, valence, rings, stereo indeterminacy, the M0 SMILES slice

## Purpose and background
`fchem-molgraph` (crate 3, layer L1, Alembic, WP-01) owns molecular graphs and the canonical `MoleculeId` (§13.3,
§30.2, §44.2 row 3). This bead implements its thin M0 slice (ADR-016.13): graph, identity (CG3-01, CG3-02), valence
refusals, rings, the declared aromaticity model, an OpenSMILES reader with `*` attachment sites (PolyMetriX PSMILES)
and a plain (non-canonical) SMILES writer. The writer is in M0 only because G-RUNG-01's graph → SMILES → graph round
trip is an M0 gate (§44.2 row 3; §13.5).

SR0 claims identity, never properties: identity is not a property claim and carries no colour (§13.5), and SR0
infers no Tg, density or reactivity from a name or a graph (INV-RUNG-07). Everything later keys on this identity:
`PolymerSpec` repeat units are molgraphs with attachment sites, and until the BigSMILES parser lands `J0-network`
builds `PolymerSpec` directly from repeat-unit graphs (§13.4). Both flagships need identity only (§13.5): J-A the
polyol, isocyanate, extender and PCM core/shell graphs; J-B the polyol class (ester, carbonate, ether, caprolactone),
isocyanate, crosslinker f ≥ 3, plasticizer and skin-oil simulant.

Direct dependents: BD-038 (`PolymerSpec`, BigSMILES subset), BD-063 (activates the 29 M0 gates and writes the
G-RUNG-01 bundle record from its component gates) and BD-182 (SMARTS subset and canonical SMILES output, M1). The
PolyMetriX parse (BD-039, G-WEDGE-00 row 4) runs this reader through BD-038.

## Scope
### In scope
- Graph content (§13.3): atoms (element, isotope, formal charge, explicit H count under a declared H convention),
  bond orders, disconnected components, and an attachment-site marker type for repeat units.
- `MoleculeId` over the §30.1 canonical encoding, with the §30.2 hashed content (Design).
- Valence checking against allowed valences held as data; violations refuse, never repaired (§13.3).
- Rings from franken_networkx (`fnx-algorithms`, FD-20).
- A declared aromaticity perception model whose id and version enter the identity domain (§13.3).
- Tri-state stereo per element and an explicit tautomer indeterminacy flag (§13.3; INV-RUNG-08; INV-ID-10).
- OpenSMILES reader with `*` attachment sites; plain SMILES writer.
- The typed refusal above the size cap; the p50 benchmark record (§46.4).
- The crate's first public operations, so `CONTRACT.md`'s `## Determinism class` gets its per-operation rows
  (§56.0 rule 2(c); §45.5; CG5-01).
### Out of scope
- SMARTS subset and canonical SMILES output: BD-182 (M1; OPEN-RUNG-15, `FCHEM-IO-SMARTS-UNSUPPORTED`).
- BigSMILES and `PolymerSpec`: BD-038. The PolyMetriX parse and its per-record log: BD-039.
- `StructureRef` records and G-ID-05: BD-043. CGX-04's insert-time isomorphism check sits with its owners
  `fchem-registry` and `fchem-gym` (§48.9), and no Done-when cell other than this one names CGX-04 [U].
- `EquivalenceClassId`, `EquivalencePurpose`, `EquivalenceMapping` and G-ID-90: BD-552.
- Tautomer canonicalization (not in v1) and the offline InChI tautomer audit (§13.3); neither is in this Done-when.
- mol/SDF, CIF, XYZ, OPTIMADE: `fchem-io` (M2, D-009). RDKit parity G-ID-07 (M3); RDKit is never linked (CGO-02).
- The G-RUNG-01 bundle record itself: BD-063.

## Inputs from dependencies
- **BD-035** (`fchem-molgraph` row): the `schedule.toml` row, `CONTRACT.md` with the ten headings naming the journey
  step served (`J0-network` stoichiometry), `#![forbid(unsafe_code)]`, the `loc_budget.toml` row, an empty public API
  that builds `--locked` through rch, and the first owned gates listed with their planted defects (§56.0 rule 2).
- **BD-034** (`fchem-formula`): formula grammar, `ElementalMatrix` columns with `i128` counts, `ChargeVector` and
  `SpeciesId` labels in canonical order (§13.2). `formula` is molgraph's only `fchem` dependency (§44.2 row 3).
- Transitively: BD-032's canonical-encoding module in `fchem-elements` (`Id<K>`; OPEN-SUB-07 default), periodic
  table and isotope labels; BD-018's `data/journeys/` layout and the §56.0 log schema.

## Design
- **Identity (§30.1, §30.2, §13.3).** `MoleculeId` is BLAKE3 (`fs_blake3::ContentHash`) over a canonical encoding:
  domain tag `org.franken-chemistry.molecule.v<n>`, every field length-framed with a `u64` little-endian count, map
  keys in `BTreeMap` order, no locale, no float formatting, no implicit unit. Display form `fchem:molecule:<hex64>`;
  pack-safe form `fchem.molecule.<hex64>`. It is an `Id<K>` with `Id::of<T: Canonical>(&T)`, `display()` and
  `pack_safe()`, and no `From<[u8; 8]>`. All 32 bytes are kept; a short prefix may be printed but no join, cache key
  or seal accepts it (INV-ID-09).
- **Hashed content (§30.2).** Elements, formal charges, specified isotopes, bond orders, H convention and components,
  plus the aromaticity model's id and version (§13.3). Undetermined stereo, tautomer or protonation stays explicit in
  the encoding (INV-ID-10). A normalizer version bump therefore mints a new `MoleculeId`, never reuses the old hash
  (§30.8; G-ID-90 (b), BD-552).
- **Canonicalization.** Hash equality must coincide with isomorphism on regular, strongly regular and symmetric
  graphs, cages, symmetric repeat units and stereo pairs (CG3-02), and be bitwise invariant over 1,000 atom
  permutations (CG3-01). Ties are never broken by input order (PD-27). The algorithm is not fixed by the plan [U].
- **Rings (FD-20, §41.3).** `fnx-algorithms` `minimum_cycle_basis` (X-B1-8), pinned by git rev with a feature ceiling,
  `asupersync-integration` off (observed 0.4.1; asupersync optional `>=0.3.4, <0.8`). Its rayon pool is sized from
  `RAYON_NUM_THREADS`, which `.cargo/config.toml` `[env]` sets for tests (§44.1, §46.3); `std::env::set_var` is barred
  (INV-SUB-08). FACT at `16d42659c9`: neither `minimum_cycle_basis` nor `is_isomorphic` reaches the pool; the audit is
  rerun at each FD-20 bump. FD-20's fallback is in-house ring perception.
- **Valence and aromaticity (§13.3).** Allowed valences are data; the file and its source are not named [U].
  Aromaticity is a declared perception model; which model is not fixed [U]. A silently kekulized aromatic system that
  changes identity is a named failure mode (§13.5). Whether a kekulé and an aromatic serialization of one molecule
  share a `MoleculeId` is not stated: G-ID-90 (a) assigns their sameness to `EquivalenceClassId` (BD-552) [U].
- **Stereo and tautomers (§13.3).** Each stereo element is specified, unspecified-but-possible, or not stereogenic.
  Undetermined state is never stripped. Tautomers carry an explicit indeterminacy flag. A consumer that needs an
  undetermined state refuses rather than guessing (INV-RUNG-08).
- **Normalization purpose (§13.3, §30.8).** Every generalized normalization (aromaticity perception, H convention,
  tautomer policy, salt stripping) declares its `EquivalencePurpose`. Components are hashed, so the identity strips no
  salt or counterion. The `EquivalencePurpose` type arrives with BD-552, which is not an ancestor (proposal P3) [U].
- **Reader and writer.** OpenSMILES-grammar read with `*` attachment-site markers; a plain (non-canonical) writer that
  emits every hashed field, so isotope labels, charges, explicit H, stereo state and the aromatic form survive
  (§13.5 failure modes: isotope labels dropped on export; silent kekulization).
- **Size cap (§46.4).** Refuse above a size cap with a typed code. The plan fixes neither the cap nor the code
  (proposal P1) [U]. Default in force: never hash or return a partial graph above the cap.
- **Determinism (§45.5; §48.6 "Determinism per rung").** SR0 identity crates are C0 (`Exact`) and `cross-isa`
  (integer, rational, BLAKE3). Each public operation gets a `## Determinism class` row: numerical semantics
  `ExactValue`, replay scope `cross-isa`, stochastic estimand none, portability the ISAs on which it was shown (on the
  single-ISA branch, CG5-02's cross-ISA arm is deferred, BD-063). Bound provenance is filled under CG5-01 [U].

## Epistemic and safety rules that apply
- Identity carries no colour, grant or authority (§13.5). The proposition kind is `graph-equivalence`, upstream
  `claim_class` none; its certificate is a sound canonicalization and equivalence witness checked against the
  independent exhaustive-permutation oracle (n ≤ 9); its mandatory gates are CG3-01, CG3-02, CGX-04 and CG5-01
  (§48.12). A local certificate confers no colour (§48.12).
- Refusals are typed `FCHEM-IO-*` codes from §29.6. A refused input is never repaired (§13.3). The catalogue check
  fails an emitter that writes a code absent from §29.6 (§29.6), so no new code is invented here.
- No flagship identifier in any crate name, module path, public type or `cfg` feature (INV-WEDGE-01; INV-SUB-05).
- External chemistry codes are oracles only, under `tests/oracles/` (G-SUB-10); RDKit is never linked (CGO-02).
- RULE 1.1: every test and benchmark runs through rch with `timeout` ≤ 3600 s, ≤ 8 threads, ≤ 16 GiB (§56.0 rule 5).

## OPEN items and defaults in force
- **OPEN-SUB-07** (codec home): default, a module in `fchem-elements`; a new crate only via OPEN-OWN-09.
- **OPEN-RUNG-15 / OPEN-B7-SMARTS**: M1, BD-182; nothing in this bead parses SMARTS.
- **No OPEN item** covers the size cap, its refusal code, the valence table's source, the aromaticity model or the
  canonicalization algorithm [U]. Default: the clause "typed refusal above the size cap" is not met until §29.6 holds
  the code (P1).
- **Benchmark miss.** §46.4 labels ≤ 1 ms p50 a TARGET calibrated at M1; the Done-when says "≤ 1 ms p50 benchmark
  recorded". Whether a recorded miss blocks closure is not stated [U]. Fail-closed default: a miss is reported to the
  lead and the bead stays open.

## Tests
### Unit
One or more per public item (§56.0 rule 3). Inputs marked "e.g." are illustrative and may be swapped for equivalents.
- Reader accepts plain, bracket, isotope (e.g. `[2H]`), charged, multi-component (e.g. `CC(=O)[O-].[Na+]`) and
  `*`-site inputs (e.g. `*CC(*)c1ccccc1`); each yields the documented atoms, bonds, components and site markers.
- `FCHEM-IO-SMILES-SYNTAX` on grammar failures (e.g. an unclosed ring bond `C1CC`, an unbalanced branch `C(C`).
- `FCHEM-IO-SMILES-VALENCE` on an atom outside its allowed valences (e.g. pentavalent carbon `C(C)(C)(C)(C)C`); the
  test asserts that no graph is returned and that no H count or charge was altered.
- `FCHEM-IO-SMILES-STEREO-AMBIG` on ambiguous stereo input; the plan defines it only as "SMILES stereo ambiguous", so
  the fixture follows OpenSMILES's conflicting-marker cases [U].
- Stereo tri-state: e.g. `F/C=C/F`, `F/C=C\F` and `FC=CF` give three distinct `MoleculeId`s; the double bond of
  `CC(C)=CC` is recorded as not stereogenic. The tautomer flag is present in the encoding.
- `MoleculeId`: 32 bytes; display matches `fchem:molecule:[0-9a-f]{64}` and pack-safe `fchem.molecule.[0-9a-f]{64}`;
  a change to any hashed field (one isotope, one charge, the H convention, the aromaticity model version) changes it.
- Rings: ring membership and cycle basis on small fixtures (e.g. cyclohexane, naphthalene, cubane) match their
  known values; the test environment carries `RAYON_NUM_THREADS` from `.cargo/config.toml`.
- Writer: emits a string the reader accepts for every graph the reader produced.
- Size cap: a graph one atom above the cap refuses with the registered code; one at the cap evaluates.
### Property and metamorphic
- **Round trip (G-RUNG-01's clause).** Random graphs → plain SMILES → graph: `MoleculeId` equal. The generator covers
  isotopes, formal charges, explicit H, several components, fused and spiro rings, aromatic systems under the
  declared model, all three stereo states, and `*` sites.
- **CG3-01.** For each random graph, 1,000 random atom permutations give a bitwise-identical 32-byte `MoleculeId`
  (§48.6; `exact` semantics, `bound = 0`, §48.13).
- **CG3-02.** On regular and strongly regular graphs, cages, symmetric repeat units and stereo pairs: hash equality ⇔
  isomorphism, full 256-bit identities. The independent oracle is exhaustive permutation for n ≤ 9 (at most 9! =
  362,880 bijections). It is needed because molgraph links franken_networkx at runtime, so fnx `is_isomorphic`
  (FD-20's CG3-02 oracle) is not independent of the code under test (§48.6; §41.3). E.g. families: K₄ and K₃,₃
  (cages); the cube Q₃ (cubane's skeleton) against the Wagner graph (both 3-regular on 8 vertices, non-isomorphic, so
  the hashes differ); the Paley graph on 9 vertices (strongly regular); `*CC*` (two symmetric attachment sites); and
  E/Z and R/S pairs (the hashes differ).
- **CG3-11 (path independence).** Every admissible path to one graph (built through the API, read from SMILES, read
  from an atom-permuted SMILES, written and re-read) yields one `MoleculeId`. An identity has no tolerance, so
  "agrees within the composed bound" means equality here. §48.6 lists the owners as `fchem-formulation` and
  `fchem-polymer` (P2).
- **Never repaired.** For arbitrary strings, the reader returns either a graph whose every atom is within its allowed
  valences or a typed refusal; it never returns a graph with a changed bracket H count or charge.
- **No panics.** Arbitrary byte strings never panic the reader (zero panics is G-WEDGE-00 row 4's criterion for
  this reader on the PolyMetriX set, BD-039).
### End-to-end journey check
- Stage `J0-network`/identity (this bead's `e2e:` tag). §39.11's J-B-01 table names no stage "identity" (P4) [U].
- An integration test reads the ingredient molecules (diol, triol, diisocyanate; §37.4, §39.11) from
  `data/journeys/j-b-01-network/` (§37.2 layout; BD-018). The plan does not name the molecules [U]. For each it
  parses, hashes, writes and re-reads, asserts `MoleculeId` equality, and logs one refusal fixture with its code.
- One JSON-lines object per event with the §56.0 fields (names fixed by BD-018): `ts`, `run`, `bead` = `BD-036`,
  `journey` = `J-B-01`, `stage` = `identity`, `crate` = `fchem-molgraph`, `git_rev` (40-hex), `inputs` (BLAKE3 of
  each input file), `outcome` (`Evaluated` or `Refused`), `refusal` (code or null), `colour` = null and `grants` = []
  (identity carries neither, §13.5), `policy` (value for a claim-free event [U]), `budget` {`wall_s`, `rss_mib`,
  `cores`}, `elapsed_ms`.
- The stage emits a quantity not among its inputs (the `MoleculeId`; INV-WEDGE-02). The journey bead that composes
  the stage reruns the same check (§56.0 rule 3); no bead is named for an identity stage, and molgraph's first
  receipt is `J0-network` stoichiometry (BD-035), composed by BD-065 [U]. The crate must appear in
  `crates_exercised` within 14 days (G-SUB-06). It counts only when a stage consumes the output of one of its public
  operations, never for a trace span (§37.1; ADR-118); 14 days absent freezes it (KILL-WEDGE-10).
### Gate arms, planted defects and honest controls
| Gate | Planted defect (must fail) | Honest control (must pass) |
|---|---|---|
| G-RUNG-01 round-trip clause | No PD id in the plan; the §13.5 failure modes give the planted writers: one that drops isotope labels, one that silently kekulizes [U] | The real writer on the round-trip generator |
| CG3-01 | PD-27 (ties broken by input order) also makes the hash depend on atom order wherever refinement leaves tied atoms that no automorphism exchanges (deduced here). CG3-01's own PD-09/PD-11 pair belongs to `fchem-formulation` (BD-041) | The real canonicalizer over 1,000 permutations |
| CG3-02 | PD-27, ties broken by input order | Hash equality ⇔ isomorphism on every family above |
| CG3-11 | None named for molgraph; PD-33 (dropped end groups) is `fchem-polymer`'s (P2) [U] | Every path above gives one `MoleculeId` |
| CGX-04 | PD-47, a short-prefix alias (an 8-byte prefix gives about 2³² birthday work, X1 §3.8) | Full 32-byte ids on every key path |

The plan fixes PD-47 and the rule (INV-ID-09; no `From<[u8; 8]>`, §30.1), not how the gate detects the alias [U].
G-ID-05's analogous gate uses ast-grep plus a unit test (§30.7). Every planted test exists, is not `#[ignore]`d and
fails its gate, and every honest control passes (CGR-06; PD-57). CG3-01, CG3-02, CG3-11 and CGX-04 are among the 29
M0 gates (§48.14). They activate in the PR that creates their first owner crate (D-013), and BD-063 records them at
HEAD.

## Failure modes and refusals
| Condition | Outcome |
|---|---|
| Input fails the OpenSMILES grammar | `FCHEM-IO-SMILES-SYNTAX` |
| Atom outside its allowed valences | `FCHEM-IO-SMILES-VALENCE`, never repaired |
| Ambiguous stereo | `FCHEM-IO-SMILES-STEREO-AMBIG` |
| Graph above the size cap | Typed refusal, code not yet in §29.6 (P1) |
| Canonical ties broken by input order | Defect: CG3-01 and CG3-02 fail (PD-27) |
| Silent kekulization; isotope labels dropped on export | Defect: the round trip fails (§13.5) |
| Undetermined stereo or tautomer state stripped | Defect: INV-ID-10, INV-RUNG-08 |
| A short prefix used as a key | Defect: CGX-04 fails (PD-47); INV-ID-09 |

## Budget and envelope
- LOC: 3–6k non-test lines by month 2, within the crate's 8–15k TARGET (§44.2 row 3; §54.11). 80 % warns; 100 %
  needs `BUDGET-AMEND-nnn` first, except a correctness, security or data-integrity fix, which merges with a
  `DEBT-nnn` record (§56.0 rule 5; §44.4; ADR-118).
- Hot path (§46.4): canonical molecule identity for ≤ 200 heavy atoms, ≤ 1 ms p50 on one ≤ 8-core host; a TARGET,
  calibrated at M1, with no measured basis. Record the value, artefact, commit and date (§50.0).
- RULE 1.1 for every test and benchmark (§56.0 rule 5).

## Evidence required to close
- The named unit, property and integration tests above, green through rch at the closing revision.
- `gate_evidence` records (registry, before M1; §50.0) for CG3-01, CG3-02, CG3-11 and CGX-04, each with planted and
  honest arms live and bound to the candidate (§49.3 rule 2).
- The benchmark record, and the e2e JSON-lines log with its digest.
- A close reason specific to this bead that names those tests and records (§56.0 rule 1; CGR-08, PD-59). No gate is
  cited before its record exists in `docs/delivery/`.

## Done when (plan text, verbatim)
The ADR-016.13 M0 slice: valence refusals, rings, the declared aromaticity model, OpenSMILES read with `*` attachment sites and a plain SMILES writer (SMARTS and canonical SMILES output wait for BD-182); property test: graph → SMILES → graph round trip preserves the canonical identity on random graphs (G-RUNG-01's round-trip clause); property tests: identity invariant under random atom permutation (CG3-01), complete canonicalisation (CG3-02), path independence (CG3-11); CGX-04 fails PD-47; ≤ 1 ms p50 benchmark recorded; typed refusal above the size cap; e2e: `J0-network`/identity

## Plan references
§13 (table), §13.3, §13.4, §13.5 (INV-RUNG-07, INV-RUNG-08, G-RUNG-01, failure modes, J-A and J-B); §29.6 (IO row);
§30.1, §30.2, §30.7 (INV-ID-09, INV-ID-10, G-ID-05), §30.8; §37.1–§37.4; §39.11; §41.3 (FD-20); §44.1; §44.2 row 3;
§44.3 (ADR-016.13); §45.5; §46.3; §46.4; §48.6 (CG3-01, CG3-02, CG3-11; determinism per rung); §48.9 (CGX-04,
PD-47); §48.10 (CGR-06, CGR-08); §48.12 (`graph-equivalence`); §48.13; §48.14; §50.0; §54.11; §55.1 (WP-01);
§56.0 rules 1–5; App. K (PD-27, PD-33, PD-47; `FCHEM-IO-SMILES-*`). Beads: BD-034, BD-035, BD-038, BD-039, BD-041,
BD-043, BD-063, BD-065, BD-182, BD-552.
<!-- END BODY BD-036 -->

**BD-036: kind label.** `kind:code`, and `crate:fchem-molgraph`.

**BD-036: acceptance items to append** (after the imported Done-when item):
- [ ] Reader: OpenSMILES grammar with `*` attachment sites; `FCHEM-IO-SMILES-SYNTAX`, `-VALENCE` and `-STEREO-AMBIG` each returned on its fixture; no valence repaired (unit tests)
- [ ] `MoleculeId`: 32-byte BLAKE3 over the §30.1 encoding (tag `org.franken-chemistry.molecule.v<n>`), display and pack-safe forms, no `From<[u8; 8]>` (INV-ID-09)
- [ ] Hashed content per §30.2 plus the aromaticity model id and version; tri-state stereo and the tautomer flag explicit (INV-ID-10, INV-RUNG-08)
- [ ] Rings through `fnx-algorithms` `minimum_cycle_basis` under the `RAYON_NUM_THREADS` cap; no `std::env::set_var` (INV-SUB-08)
- [ ] Round-trip property over random graphs covering isotopes, charges, explicit H, components, rings, aromatic systems, three stereo states and `*` sites
- [ ] CG3-01: 1,000 random atom permutations per graph give a bitwise-identical `MoleculeId`
- [ ] CG3-02: hash equality ⇔ isomorphism on regular, strongly regular, cage, symmetric repeat-unit and stereo-pair fixtures against the exhaustive oracle (n ≤ 9); PD-27 fails and the honest canonicalizer passes
- [ ] CG3-11: every admissible construction path gives one `MoleculeId`
- [ ] CGX-04: PD-47 (short-prefix alias) fails and full 32-byte keys pass
- [ ] Size cap: refusal above it with a §29.6-registered code (P1); no partial graph hashed
- [ ] Benchmark: p50 for canonical identity at ≤ 200 heavy atoms recorded through rch with value, artefact, commit and date (§46.4, §50.0)
- [ ] `CONTRACT.md` `## Determinism class`: one §45.5 row per new public operation (CG5-01)
- [ ] e2e: `J0-network`/identity integration test reads `data/journeys/j-b-01-network/` and writes §56.0 JSON-lines
- [ ] Every planted arm live and failing, every honest control passing, none `#[ignore]`d (CGR-06); all runs under RULE 1.1 through rch
- [ ] LOC inside the 3–6k month-2 slice, or a `BUDGET-AMEND-nnn` / `DEBT-nnn` record
- [ ] Close reason names the tests, the `gate_evidence` records and the log digest (CGR-08)

**BD-036: proposals for the round log.**
- P1 (plan defect). The Done-when cell requires "typed refusal above the size cap" and §46.4 reads "typed refusal above
  a size cap", but §29.6 holds no such code and no section fixes the cap. Proposal: mint the code in §29.6's IO row
  and state the cap beside §46.4's "≤ 200 heavy atoms".
- P2 (plan defect). BD-036 cites "path independence (CG3-11)", but §48.6 row CG3-11 reads "`fchem-formulation`,
  `fchem-polymer` | … | PD-33 dropped end groups". Proposal: add `fchem-molgraph` to the owner column and name its
  planted defect, or drop CG3-11 from BD-036.
- P3 (missing dependency). §13.3 requires that "any generalized normalization … declares its `EquivalencePurpose`", but
  that type is BD-552's, and BD-552 is not an ancestor of BD-036. Proposal: say how the M0 slice records the purpose
  (an M0 placeholder field, or a note that BD-552 retrofits it).
- P4 (wording). The `e2e:` tag `J0-network`/identity names a stage that §39.11's J-B-01 table does not list (its stages
  are Ingredients, Equivalents, Network, Plateau eligibility, Tack, Passport). Proposal: add the stage or map the tag
  to stage 1.

<!-- BEGIN BODY BD-117 -->
# BD-117 Per-slot admission machinery (G-RUNG-06)

## Purpose and background
G-RUNG-06 is the only way a slot earns a grant beyond `PriorUse` (a `RankGrant`, `ContrastGrant` or `ThresholdGrant`,
§6.4). "Being computable is not admission" (§12.5). The R3X review (EP-15; ADR-082) split two questions that had been
one. "Accurate enough for this use" is **validity**: the use's registered absolute or ranking risk contract, met on a
frozen test, and the source of every permission. "Better than a comparator" is **utility**: a mandatory
`UtilityComparison` against the cheaper nulls, printed beside the validity verdict, which drives portfolio allocation
and never validity (§12.5 item 2b; §25.5). A provider that meets its contract while tying the null keeps its
permission and reports "no gain over NULL-x"; one that beats a weak null but misses its contract is not admitted.

The gate is live for each slot from M1 (§50.2), with fallback "the slot stays `Prior`". It sits in WP-10 (Ladder):
`fchem-claim` holds the slot types and `xtask` the checks (§55.1), and the register owner is "`fchem-claim` + the rung
crate" (§50.2). The `UtilityComparison` record lives in `fchem-arena` (§25.5). For the flagships: J-B's decisive
slots are network statistics, the sol inventory, migration D and the Tg shift; J-A's are continuum and composite
(§12.7). Network ranking is Rank-only under GR-2's ranking-risk contract (G-RUNG-06), while KILL-RUNG-01 decides
rung investment, not this permission (§40.2 row 9; §51.0). The `J0-network` plateau-modulus registry row lists
G-RUNG-06 in its battery, with `permitted_uses` `["Rank"]` and null arms `R-NULL`, `NULL-0`, `NULL-R` (§49.2).

Direct dependents: BD-118 (G-RUNG-10, ladder cost honesty), BD-134 (G-RUNG-14; KILL-RUNG-03 recorded as a
`UtilityComparison`, no grant revoked), BD-193 (the month-6 K1 design check runs "through BD-117's admission
machinery"), BD-155 (K1, G-RUNG-13) and BD-300 (the worked trace fixture).

## Scope
### In scope
- The frozen validity test record: cohorts, losses, effect, ties, censoring, lot/source clusters and power, sealed
  before outcome access, against the use's registered risk contract (§12.5 item 2; §50.2; D-004).
- The separate `UtilityComparison` record against the cheaper nulls (§25.5), printed beside the validity verdict.
- The admission evaluation per slot, provider, family and regime, which writes an `AdmissionVerdict` into
  `SlotSpec.admissions` (§12.2; §12.5 items 3–4), with misses tombstoned.
- The records `grant()` reads to issue a grant beyond `PriorUse`; `grant()` never reads `UtilityComparison`.
- Refusal of an underpowered design; the G-RUNG-06 fixture arms (a), (b) and (c) and PD-184.
### Out of scope
- `grant()`, `OperationGrant`, the private `GrantSet`, IR-1…IR-4 and `registries/permission_policy.toml` v1: BD-450.
- `PredictiveGuarantee` and `SelectionPolicy` at the grant layer (G-CLM-71): BD-451 (not an ancestor).
- `SlotSpec`, `SlotClaim` and G-RUNG-09: BD-048. `SlotSemantics` and G-RUNG-53: BD-350.
- NULL-0/1 computation: BD-091. NULL-2, NULL-R and pre-analysis plans arrive at M2 (ADR-016.4); G-GYM-12 at M2.
- The typed `ErrorControlTarget` (G-CLM-80): BD-500 (M2). ER-V promotion, G-CLM-05 and K-PROMO in `fchem-admit`.
- The G-CLM-01 contrast gate itself (M3), K1 (BD-193, BD-155), BD-134, and ladder cost (BD-118).
- The specimen-overlap unit builder and its tests: BD-193's Done-when.
- The OC-envelope driver for stochastic gates (CGR-80): BD-505, not an ancestor (P4).

## Inputs from dependencies
- **BD-048**: `SlotSpec` {`slot`, `consumer`, `kind`, `semantics`, `state_sensitive`, `mandatory_axes`,
  `cheaper_nulls` (R∅, NULL-0/1/2, Null-R, every cheaper admitted provider), `admissions`, `monotone_maps`};
  `AdmissionVerdict` {`Admitted { grant, family, regime }`, `SeedPriorOnly`, `MeasuredMiss`, `UnmeasuredKilled`,
  `Pending`}; `SlotClaim` with a `(CandidateDesign, Option<StateCheckpointRef>)` subject; G-RUNG-09; CGX-06 (PD-49).
- **BD-091**: the minimal arena: tasks, requirements, tri-state verdicts, NULL-0/1, the two-table scorecard
  (G-GYM-04), a null arm on every scored claim, and GF-06 and GF-09.
- Transitively: BD-450 (`grant()` with private constructors; `FCHEM-CLM-NO-IMPLICATION`), BD-047 (origin × form,
  `EstimatedDeclaration`), BD-059 (`fchem-claims.json`; candidate-bound `gate_evidence`), BD-090 (`fchem-arena` row),
  BD-075 (the G-WEDGE-00 gate record, the M0 exit).

## Design
- **Admission conditions (§12.5; B2 §5.3 as amended by DR-X3-11 and D-004).** P is admitted for slot S at permission U
  only if all hold:
  1. *Verification*: P is at L2 for its method card (independent oracle, closed form or exact check, §48).
  2. *Validity*: P meets the use's registered absolute or ranking risk contract (§10.5's success-rate bound, GR-2's
     ranking-risk contract, or G-CLM-01's arms) on identical eligible specimens, sealed before outcome access. An
     ordinal pass can grant `Rank`; `AnchoredDelta` also needs G-CLM-01's magnitude arm and a measured in-family
     anchor (GR-3). A `ThresholdGrant` also needs one of §6.4's threshold rules (GR-4, GR-7 or GR-8).
  2b. *Utility*: the mandatory `UtilityComparison`, printed beside item 2 and never part of it.
  3. *Family and regime* are named; outside them the grant does not exist.
  4. *Outcome*: `Admitted`, `SeedPriorOnly`, `MeasuredMiss`, `UnmeasuredKilled` or `Pending` (designed but not yet
     powered, resolving to `UnmeasuredKilled` at a registered deadline; E036). Misses are tombstoned, never deleted.
     `MeasuredMiss` is `CriterionNotMet`, not a disproof (§54.0 rule 7).
- **The validity record.** It is frozen before outcome access and declares cohorts, losses, material effect, ties,
  censoring, lot/source clusters and power (§50.2; D-004). The plan names no type for it [U]. Its content follows
  §10.5. The target frame and estimand, a fixed sampling rule and planned n, one unit per independent dependence
  block, p₀ and a material p₁, the success predicate and scope, and the planned power (default ≥ 0.80 at p₁) are all
  registered first. Every allocated unit stays in the denominator: a refusal, an unusable readout or an unresolved
  outcome is never a success. Dependence blocks come from lineage, lab, lot or batch, repeated specimens and shared
  draws or fits, and are closed transitively before outcomes (§10.4, which adds "missing dependence provenance blocks
  promotion"). For a pairwise or ordinal loss the unit is a disjoint prespecified matched pair or an independently
  sampled panel, so an all-pairs design over one specimen set is one unit (§12.5 item 2; §15.4).
- **Exact binomial contracts.** Pass iff P[Binomial(n, p₀) ≥ k] ≤ α; planned power is that tail at p₁ (§10.5). There
  is no universal n, and no count transfers between designs (34/100 has an upper tail of ≈ 1; §10.5). A design
  below its planned power is not run (§10.5). The α allocation follows OPEN-CLM-02's default until BD-500's typed
  targets exist.
- **`UtilityComparison` (§25.5, verbatim fields).** `subject: ArmRef`, `arms: Vec<ArmRef>` (every applicable null and
  cheaper admitted provider), `cohort: CohortRef` (identical specimens, information set and scoring rule),
  `accuracy: Vec<PairedDifference>` (per registered loss, with its interval), `cost: CostFrontierPoint` (compute, lab
  tests, latency, memory), `coverage: CoverageDelta`, `sample_efficiency: Option<LearningCurveRef>`,
  `decision_regret: Option<RegretEstimate>`, `capabilities: Vec<ArmCapability>`; commented "fchem-arena; never an
  input to grant()".
  - Coverage counts refusals and abstentions under the registered rule. The declared gain is tested against every
    applicable cheaper predictor, or against a strongest comparator selected on discovery data only (§12.5 item 2b).
  - Nulls run through the same protocol, requirement and budget pipeline with equal access (§25.5). A null that
    cannot predict a cell records "no prediction" and is never dropped (INV-GYM-16).
  - Where NULL-R defers, §25.5's decision rule applies: a registered cost, else a descriptive report.
  - At M1 only R∅ (NULL-0 at slot level) and NULL-1 exist; how the record lists NULL-2 and NULL-R before M2 is
    unstated (P3) [U].
- **Printing.** The verdict and the comparison print side by side. A tie with a valid provider prints "no gain over
  NULL-x". Portfolio allocation may prefer a cheaper arm of equal validity (§25.5).

## Epistemic and safety rules that apply
- Grants are built only by `grant()` (INV-CLM-03). `UsePermission` has no `Ord`, and no code takes a minimum over it
  (INV-CLM-70). A grant of one kind yields another only through IR-1…IR-4 (§6.4).
- A slot without a passing validity record holds `PriorUse` only. A request beyond it refuses
  `FCHEM-CLM-NO-IMPLICATION`; a use outside a held grant's family or regime refuses `FCHEM-CLM-PERMISSION-EXCEEDED`.
- A `SlotClaim` holds only what every load-bearing input supports (NL-07; CGX-06). A state-sensitive slot refuses a
  `None` subject (`FCHEM-ID-STATE-REQUIRED`, INV-RUNG-02); an out-of-domain input refuses `FCHEM-RUNG-OUT-OF-DOMAIN`
  (INV-RUNG-03).
- Rung outputs stay `Estimated`. `Validated(regime)` comes only from `fchem-admit`, so this bead writes no colour
  (`check-color`, PD-54, PD-55).
- A utility kill stops investment and revokes no permission earned under §12.5 item 2 (§15.4; §51.0; BD-134).
- RULE 1.1 for every run (§56.0 rule 5).

## OPEN items and defaults in force
- **OPEN-CLM-02**: FWER by Bonferroni over Clopper–Pearson tests (valid under any dependence); e-BH only for labelled
  exploratory FDR lists, never for an FWER endpoint.
- **OPEN-GYM-11** (M2, NULL-R): an unsourced rule is not admitted.
- **No OPEN item** for: the validity record's type name; the refusal code of an underpowered design (P2); how the
  M2-only arms are recorded at M1 (P3); the e2e slot and provider (P1) [U]. Default for an underpowered design: it is
  not run and its slot's verdict is `Pending` (§12.5 item 4; §10.5).

## Tests
### Unit
- Exact critical count k(n, p₀ = 0.8, α), from the §10.5 worked examples. At α = 0.05: n = 30 → 28, 37 → 34, 40 → 37,
  100 → 87. At α = 0.025: 30 → 29, 37 → 35, 41 → 38. At α = 0.025, n = 14 has no passing count (0.8¹⁴ = 0.044).
- Power at p₁ = 0.95. At α = 0.05: n = 14 → 0.488, 30 → 0.81, 37 → 0.888. At α = 0.025: 30 → 0.554, 37 → 0.718,
  41 → 0.853, 47 → 0.793. All recomputed here and in agreement with §10.5 and G-RUNG-06.
- Underpowered refusal (planned power 0.80). At α = 0.05, n = 31–36 is refused (non-monotone power: n = 30 runs at
  0.81) and n = 37 runs. At α = 0.025, n ≤ 40 and n = 47 are refused, and n = 41 runs.
- Denominators: converting one success to a refusal or an unusable readout never raises the pass decision.
- `AdmissionVerdict`: each variant from a fixture record. `Pending` turns `UnmeasuredKilled` at its registered
  deadline, checked on a fixed UTC date. A `MeasuredMiss` tombstone survives re-evaluation. A query outside the
  admitted family or regime holds no grant.
- `UtilityComparison`: every field populated. `arms` equals the slot's applicable `cheaper_nulls`. A null with no
  prediction keeps its "no prediction" column (INV-GYM-16). The printed line reads "no gain over NULL-x" on a tie.
### Property and metamorphic
- **`grant()` invariance (Done-when).** Random validity records, each paired with random mutations of every
  `UtilityComparison` field (arms added or removed, accuracy and its interval, cost, coverage, sample efficiency,
  regret, capabilities), give a byte-identical `GrantSet`.
- **Separation, the other way.** Mutating the validity record across its pass boundary changes the verdict; the same
  `UtilityComparison` is carried unchanged beside it.
- **Seal.** A record whose seal postdates outcome access admits nothing; its refusal code is unstated [U].
### End-to-end journey check
- `J0-network`: one integration run writes the validity record and the `UtilityComparison` as **separate** JSON-lines
  events with the §56.0 fields (names fixed by BD-018). For validity: `outcome`, `grants` (the `GrantSet` `grant()`
  returned) and `policy` (the permission policy fingerprint). For utility: the arms and their paired differences.
  Neither event carries the other's fields. Inputs come from `data/journeys/j-b-01-network/` (`nulls.toml` holds the
  journey's null arms, §37.2).
- The plan does not name the slot or provider. The registry's `J0-network` Rank row is the plateau modulus, whose
  provider (`fchem-rung-network`, BD-115/BD-116) is not an ancestor, and the network stage is `Absent` until it lands
  (§37.4; P1) [U]. `crates_exercised` must list `fchem-claim` and `fchem-arena` through consumed public-operation
  outputs (§37.1).
### Gate arms, planted defects and honest controls
| Arm (G-RUNG-06, §12.7) | Fixture (plan values; recomputed here) | Must hold |
|---|---|---|
| (a) equal validity | Two providers, true success 0.95, contract p₀ = 0.8, n = 37, pass at ≥ 34 (tail 0.0450); power 0.888 each (0.88811) | Both keep the same validity status, and the cheaper wins the cost frontier with no fabricated accuracy advantage |
| (b) weak-null winner, PD-184 | True success 0.70 against a weak null at 0.30 on the same 37 units, one-sided exact McNemar: wins in 95 % of runs (0.9526 under independent per-unit errors [U]); meets the contract in 0.1 % (0.0014) | Planted PD-184, a constructor that admits on the null comparison alone, fails; the honest evaluator does not admit |
| (c) tie, still valid | A provider that ties its null and meets its contract; the plan gives no numbers [U] | It keeps its permission and prints "no gain over NULL-x" |
| No validity record | A slot with only a `UtilityComparison` | It stays `Prior` (`PriorUse` only) |
| Underpowered design | Planted n = 36 at α = 0.05 (power 0.732); honest n = 37 (0.888) | The planted design is refused before outcome access; the honest one runs |

- Arms (a) and (b) are stochastic as stated (power 0.888; 95 %). A seeded realisation is a stochastic gate under its
  registered operating characteristic (§48.2; CGR-80), whose driver (BD-505) is not an ancestor (P4) [U]. A
  deterministic realisation instead gives both providers of arm (a) one success vector.
- Both directions live (CGR-06): each planted test exists, is not `#[ignore]`d and fails the gate, and each honest
  control passes. An arm the selected branch defers is listed with owner, date and acquisition, never `PASS`
  (§56.0 rule 4; G-VV-100).

## Failure modes and refusals
| Condition | Outcome |
|---|---|
| Admission on a null comparison alone | Defect PD-184; G-RUNG-06 fails |
| `UtilityComparison` read by `grant()` | Defect; the invariance property fails |
| Design below its planned power | Not run; `Pending` (code unstated, P2) |
| Overlapping comparisons counted as independent units | Defect against §12.5 item 2 and §15.4 |
| Refusal, abstention or unusable readout counted as a success, or dropped | Defect against §10.5 and §25.5 |
| Null arm dropped where it cannot predict | Defect against INV-GYM-16 |
| Strongest comparator chosen on scoring data | Defect against §12.5 item 2b |
| A count carried from another design | Defect (§10.5) |
| Use beyond held grants; outside family or regime | `FCHEM-CLM-NO-IMPLICATION`; `FCHEM-CLM-PERMISSION-EXCEEDED` |
| FDR result offered for an FWER endpoint | `FCHEM-CLM-ERROR-TARGET-MISMATCH` (typed targets: BD-500, M2) |

## Budget and envelope
- `fchem-claim`: 4–8k LOC TARGET (§44.2 row 9); `fchem-arena`: 5–10k, 2–4k by month 6 (§44.2 row 19). 80 % warns;
  100 % needs `BUDGET-AMEND-nnn`, except a correctness, security or data-integrity fix with `DEBT-nnn` (§56.0 rule 5).
- The fixture statistics are exact sums over n ≤ 100 and cost little. Every run goes through rch under RULE 1.1.

## Evidence required to close
- Gate records for every G-RUNG-06 arm above, both directions, at the closing revision. From M1 these are
  `fchem-ledger` entries (§50.0), each with value, artefact, commit and date.
- The named unit and property tests; the e2e JSON-lines log digest and its journey receipt hash (§56.7 rule 4).
- A close reason specific to this bead (§56.0 rule 1; CGR-08, PD-59), with no gate cited before its record exists.

## Done when (plan text, verbatim)
A frozen test record (cohorts, losses, effect, ties, censoring, clusters, power; D-004) against the use's risk contract, and a separate `UtilityComparison` record against the cheaper nulls (§12.5, §25.5; R3X review, EP-15); a slot without a passing validity record stays Prior; a planted underpowered test is refused; G-RUNG-06 fixture arms: two equal-validity providers keep equal status while the cheaper wins the cost frontier, PD-184 (admission on a weak-null comparison alone) fails, and a provider tying its null keeps its permission with "no gain over NULL-x"; property test: `grant()` output is invariant to any change in the `UtilityComparison` record; e2e: `J0-network` logs validity and utility records separately in JSON-lines

## Plan references
§6.3 (`OperationGrant`, `SlotClaim`), §6.4 (GR-1…GR-8, IR-1…IR-4); §10.4; §10.5 (C130, C132; G-CLM-05 counts;
`ErrorControlTarget`); §12.2 (`SlotSpec`, `AdmissionVerdict`); §12.3; §12.5; §12.7 (G-RUNG-06, INV-RUNG-02, -03);
§15.4; §25.5 (`UtilityComparison`, INV-GYM-16); §25.6; §25.8 (G-CLM-01); §37.1, §37.2, §37.4; §40.2 row 9; §44.2
rows 9 and 19; §44.3 (ADR-016.4); §48.2; §48.10 (CGR-06, CGR-08); §49.2; §50.0; §50.2 (G-RUNG-06 row); §51.0;
§54.0 rule 7; §55.1 (WP-10); §56.0 rules 1, 4, 5; §56.7 rule 4; ADR-082; D-004; E036; OPEN-CLM-02; OPEN-GYM-11;
App. K (PD-184). Beads: BD-048, BD-091, BD-450, BD-451, BD-500, BD-505, BD-115, BD-116, BD-118, BD-134, BD-155,
BD-193, BD-300.
<!-- END BODY BD-117 -->

**BD-117: kind label.** `kind:gate`, and `crate:fchem-claim` and `crate:fchem-arena`.

**BD-117: acceptance items to append** (after the imported Done-when item):
- [ ] Validity record: frozen before outcome access with cohort, loss, effect, ties, censoring, lot/source clusters and power; every allocated unit kept in the denominator (§10.5, §12.5)
- [ ] `UtilityComparison` in `fchem-arena` with every §25.5 field; "no prediction" arms kept (INV-GYM-16); printed beside the verdict
- [ ] `AdmissionVerdict` written per slot, provider, family and regime; `Pending` turns `UnmeasuredKilled` at its deadline; misses tombstoned
- [ ] Exact-binomial unit vectors from §10.5 (critical counts and powers at α 0.05 and 0.025) pass
- [ ] Underpowered planted design (n = 36 at α 0.05) refused before outcome access; honest n = 37 runs
- [ ] Arm (a): equal validity status for both 0.95 providers; the cheaper wins the cost frontier
- [ ] Arm (b): PD-184 fails and the honest evaluator does not admit the 0.70 provider
- [ ] Arm (c): a provider that ties its null and meets its contract keeps its permission and prints "no gain over NULL-x"
- [ ] A slot without a passing validity record holds `PriorUse` only; a Rank request refuses `FCHEM-CLM-NO-IMPLICATION`
- [ ] Property: `grant()` output byte-identical under random mutation of every `UtilityComparison` field
- [ ] e2e: `J0-network` JSON-lines with validity and utility as separate events (§56.0 fields)
- [ ] Every planted arm live and failing, every honest control passing (CGR-06); deferred arms listed with owner and date, never `PASS`
- [ ] Gate records (`fchem-ledger`, §50.0) for each arm; close reason names tests, records and receipt hash (CGR-08)

**BD-117: proposals for the round log.**
- P1 (missing dependency). The Done-when cell ends "e2e: `J0-network` logs validity and utility records separately",
  but the `J0-network` Rank slot's provider is `fchem-rung-network` (BD-115, BD-116), which is not an ancestor, and
  §37.4 reads "Network stages `Absent` until then". Proposal: name a fixture provider for the e2e, or add an edge to
  BD-116. That edge crosses work packages (WP-10 draws on WP-05, WP-19 and WP-26 only, §55.1), so it would trip the
  draws-on check.
- P2 (plan defect). "A planted underpowered test is refused", but §29.6 holds no code for it. §12.5 item 4 gives the
  state `Pending`, and §10.5 says such a design "is not run". Proposal: mint a code, or state that `Pending` is the
  refusal.
- P3 (plan gap). §12.5 item 2b requires NULL-2 and NULL-R among the arms, but ADR-016.4 reads "NULL-2, NULL-R,
  pre-analysis plans at M2". Proposal: state how an M1 record lists arms that do not exist yet.
- P4 (missing dependency). Arms (a) and (b) are stated as probabilities (power 0.888; "in 95% of runs"), but BD-505's
  OC-envelope driver (CGR-80) is not an ancestor. Proposal: fix a deterministic realisation in G-RUNG-06's text, or
  add the edge. Also state the joint law behind the 95 % figure; independent per-unit errors reproduce 0.9526.

PASS BEADS EXAMPLES DONE
