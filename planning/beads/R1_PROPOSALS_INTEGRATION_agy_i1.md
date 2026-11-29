# Round-1 Bead Proposals Integration Log (`agy_i1`)

- **Phase:** B — Integration of accepted entries from `planning/beads/R1_PROPOSALS.md` into `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` and `br`
- **Integrator:** `agy_i1`
- **Binding rules:** `AGENTS.md`, `planning/beads/R1_PROPOSALS_BRIEF.md`, `planning/beads/R1_PROPOSALS_LEADNOTES.md`, `planning/beads/BEADS_BRIEF.md`
- **Bead ID resolution:** Every `BD-NNN` resolved strictly through `docs/delivery/bead_map.tsv`
- **Batch order:** Category 7 (wording) → 6 (owner/register) → 3 (refusal codes) → 4 (planted defects) → 5 (e2e stages) → 1 & 2 non-edge → 2 edges last

## Applied Entries

| Entry | Cat | Disposition | Plan edits | `br` updates (resolved via `bead_map.tsv`) |
|---|---|---|---|---|
| `R1P-001` | 7 | Accept | §56.2 `BD-003` (L13664) & §56.7 item 1 (L14135): allow already-committed import script/graph verified at committed hashes (`398636f`) + `import_beads.py verify` | `BD-003` (`fc-bd-003-1sz`): Done-when, acc[0], Design/Evidence updated; note appended |
| `R1P-009` | 7 | Accept | §46.8 (L11027): align `G-SUB-102` pre-ruling M0 (`BD-602`) vs post-`OPEN-OWN-02` campaign arm (§50.1/§56.6) | `BD-602` (`fc-bd-602-zfo`): Scope aligned with §46.8; note appended |
| `R1P-017` | 7 | Accept w/ corr. | §39.11 (L9230–L9231): add `e2e` stage tags `identity` (stage 1) and `stoichiometry` (stage 2) | `BD-036` (`fc-bd-036-om8`), `BD-038` (`fc-bd-038-qd8`), `BD-552` (`fc-bd-552-dak`): stage mismatch caveats resolved; notes appended |
| `R1P-019` | 7 | Accept | §56.3 `BD-039` (L13723): define PubChem subset as NIH-origin-only (`T-OPEN`) reader smoke fixture excluded from G-WEDGE-00 row 4 count | `BD-039` (`fc-bd-039-mxu`): Done-when, acc[0], Scope/Design updated; note appended |
| `R1P-020` | 7 | Accept | §31.5 (L6963), §31.6 (L7000), §37.2 (L8214): move illustrative recipes to `data/journeys/recipes/` | `BD-041` (`fc-bd-041-dxy`), `BD-554` (`fc-bd-554-afx`), `BD-018` (`fc-bd-018-wo7`), `BD-302` (`fc-bd-302-yntd`): recipe paths updated; notes appended |
| `R1P-023` | 7 | Accept | §30.8 (L6773): define signed `EquivalenceMapping` as attributed/review-attested immutable `equivmap` record (no in-process key, §47.3; flagged for Phase C per lead notes #4) | `BD-552` (`fc-bd-552-dak`): Design & OPEN caveats resolved; note appended |
| `R1P-026` | 7 | Accept | §27.3 `G-GYM-09` (L5807), §50.2 `G-GYM-09` (L12158), §7.7 `G-CLM-04` (L1504): stage `G-GYM-09` M0/M1/M2 and map L2–L7 to canonical §29.6 codes | `BD-050` (`fc-bd-050-96l`): OPEN caveats resolved; note appended |
| `R1P-030` | 7 | Accept | §30.6 (L6715–L6716) & §8.5 (L1683–L1686): align `seed-v1` re-key tables to canonical `rekey.v1` spellings | `BD-055` (`fc-bd-055-74o`): Design aligned to §30.6 table; note appended |
| `R1P-032` | 7 | Accept | §48.4 `CG1-02` (L11474): "local orders of the last three refinement levels (last two consecutive local orders) agree within 0.2" | `BD-058` (`fc-bd-058-f90`): Design mismatch note resolved; note appended |
| `R1P-037` | 7 | Accept | §5 `NS-02` (L793): date `J-B-02` refusal journey to M0 (`BD-066`; gym harness M1 `BD-131`) | `BD-066` (`fc-bd-066-0dn`): §5 NS-02 alignment noted; note appended |
| `R1P-039` | 7 | Accept | §53.1 `OPEN-RUNG-17` (L12589): clarify engine/unit tests (`BD-119`, `BD-402`) may land in probe while `BD-120` density runs wait on confirmation | `BD-072` (`fc-bd-072-1iv`), `BD-119` (`fc-bd-119-cnj`), `BD-402` (`fc-bd-402-oqq`), `BD-120` (`fc-bd-120-h2g`): OPEN ambiguity removed; notes appended |
| `R1P-041` | 7 | Accept | §56.3 `BD-075` (L13788): align rows 1–9 wording with §37.5 named fallbacks on rows 4–5 | `BD-075` (`fc-bd-075-p0b`): Done-when, acc[0], Design updated; note appended |
| `R1P-042` | 7 | Accept | §44.2 (L10400) & §56.0 rule 3 (L13490): align 14-day clock to crate creation and define "all" journeys at M1 | `BD-076` (`fc-bd-076-o20`), `BD-107` (`fc-bd-107-pzd`): OPEN caveats resolved; notes appended |
| `R1P-044` | 7 | Accept | §56.4 `BD-079` (L13798): separate `FCHEM-WK-*` transport/request refusals from `FCHEM-PROT-*` domain outcomes inside `ScientificResult` | `BD-079` (`fc-bd-079-qei`): Done-when, acc[0], Failure modes updated; note appended |
| `R1P-053` | 7 | Accept | §56.4 `BD-089` (L13816): replace unnamed `J0-touch` DSC stage with `J0-touch`/identity GF-02a through `PROT-DSC-01` | `BD-089` (`fc-bd-089-ysp`): Done-when, acc[0], e2e updated; note appended |
| `R1P-054` | 7 | Accept w/ corr. | §56.4 `BD-089` (L13816): add `KILL-WK-03` & `No-runner` forms; §56.2 `BD-016` (L13678), §56.7 item 5 (L14153), §56.1 (L13586, 15→16 forms) synced | `BD-089` (`fc-bd-089-ysp`), `BD-016` (`fc-bd-016-i6s`): Done-when, acc[0], branch forms updated; notes appended |
| `R1P-059` | 7 | Accept | §44.2 row 14 (L10419): mark `FD-18` (`fs-rand`) on `fchem-rung-network` as from M2 (`BD-153`) | `BD-115` (`fc-bd-115-n70`): FD-18 M2 note resolved; note appended |
| `R1P-062` | 7 | Accept | §42.6 (L9886) & §45.6 (L10716, L10733): declare handoff deadline & G-GYM-101 OC registration under CGR-05, fix `CouplingId` as BLAKE3 content hash | `BD-607` (`fc-bd-607-n0p`), `BD-609` (`fc-bd-609-rj7`): caveats resolved; notes appended |
| `R1P-063` | 7 | Accept | §56.4 `BD-096` (L13827): specify `JourneyReceipt` scientific fields match while execution-record metadata may differ | `BD-096` (`fc-bd-096-hef`): Done-when, acc[0], Design/OPEN updated; note appended |
| `R1P-064` | 7 | Accept | §50.1 `G-WK-03` (L12068): define "unequal source state" via `FCHEM-WK-SEAL-MISMATCH`/`-STACK-MISMATCH` and `FCHEM-ID-HISTORY-MISMATCH` | `BD-097` (`fc-bd-097-tzg`): Design/Failure modes updated; note appended |
| `R1P-072` | 7 | Accept | §56.4 `BD-106` (L13844): clarify month-6 red team runs as studies under one lineage RULE 1.1 envelope under `OPEN-OWN-02` default | `BD-106` (`fc-bd-106-st4`): Done-when, acc[0], OPEN updated; note appended |
| `R1P-077` | 7 | Accept | §37.2 (L8227), §37.4 (L8320), App. K `### J` (L16459, 13→14; Total 1,529→1,530): add `WEDGE-1A` and `data/journeys/wedge-1a-tg-coupon/` | `BD-401` (`fc-bd-401-tly`), `BD-114` (`fc-bd-114-45p`), `BD-133` (`fc-bd-133-7mtl`), `BD-018` (`fc-bd-018-wo7`): `WEDGE-1A` path cited; notes appended |
| `R1P-078` | 7 | Accept | §14.4 (L3011) & §56.4 `BD-114` (L13866): map homopolymer-on-network to `FCHEM-RUNG-OUT-OF-DOMAIN` [301] and mark `≤ 10 µs` as TARGET | `BD-114` (`fc-bd-114-45p`): Done-when, acc[0], Failure modes updated; note appended |
| `R1P-080` | 7 | Accept | §56.4 `BD-116` (L13868) & §48.3 `CG0-11` (L11464): add `INV-RUNG-11` `FCHEM-RUNG-PLATEAU-PREMISE` check and exact rational fixture `r=1, f_w=g_w=3 → p_c=1/2` | `BD-116` (`fc-bd-116-g1o`): Done-when, acc[0], Scope/Tests updated; note appended |
| `R1P-083` | 7 | Accept | §12.5 item 2b (L2728) & §12.7 `G-RUNG-06` (L2765): mark `NULL-2`/`NULL-R` `Absent (M2, BD-154)` at M1; state exact McNemar law and canonical deterministic realizations for `BD-117` | `BD-117` (`fc-bd-117-r78`): M1 null staging, McNemar law, deterministic arms updated; note appended |
| `R1P-085` | 7 | Accept | §17.1 (L3636), §48.5 `CG2-61` (L11499), App. K (L16823, `PD-545`, PD 194→195, Total 1,530→1,531): scope `CG3-60` to M3, state KE formulas, mint `PD-545` | `BD-402` (`fc-bd-402-oqq`): `PD-545`, KE formulas & `CG3-60` scope updated; note appended |
| `R1P-094` | 7 | Reject | None (no plan defect: `kind:owner-ruling` matches §56.0 rule 6) | None |
| `R1P-106` | 7 | Reject | None (no plan defect: `"at most one"` `RankGrant` admits zero under `PriorUse`) | None |
| `R1P-109` | 7 | Accept | §37.2 (L8226), §37.4 `J-B-03` (L8321), §56.4 `BD-132` (L13910): add M1/M2 journey dirs and scope M1 `J-B-03` to committed single-Tg seed/synthetic fixture | `BD-132` (`fc-bd-132-v9pc`): Done-when, acc[0], Design/e2e updated; note appended |
| `R1P-113` | 7 | Accept | §37.4 `J-A-04` (L8319): align card to `PROT-CS-04` (foils `-01/-02`) and chemical refusal staging M1 `-NO-ADMITTED-RUNG` → M2 `-CHEMICAL-SET` | `BD-186` (`fc-bd-186-o145`): Design/Failure modes aligned; note appended |
| `R1P-114` | 7 | Accept | §56.4 `BD-135` (L13915): tie "fresh" to `INV-WEDGE-04` and exclude `BD-133` GC Tg coupon (no `PROT-*` card) from 3-protocol census | `BD-135` (`fc-bd-135-qdmm`): Done-when, acc[0], Design/OPEN updated; note appended |
| `R1P-116` | 7 | Accept | §51.1 `KILL-VV-04` (L12361): require written equivalence proof for equivalent mutants; audit as independent ≤ 1-hour RULE 1.1 jobs | `BD-137` (`fc-bd-137-stzf`): Design/Budget/OPEN updated; note appended |
| `R1P-117` | 7 | Accept | §51.1 `KILL-VV-01` (L12358) & §56.3 `BD-063` (L13774): assign `docs/delivery/wedge-1-manifest.json` freeze to `BD-063` | `BD-063` (`fc-bd-063-msb`): Done-when, acc[0], Scope updated; `BD-138` (`fc-bd-138-xn2k`): producer cited; notes appended |
| `R1P-119` | 7 | Accept | §51.1 `KILL-SUB-05` (L12347): define "accepted" (merge or written acceptance) and post-month-6 checkpoints (`Pending (<date>)`) | `BD-140` (`fc-bd-140-eoqp`): Design caveats resolved; note appended |
| `R1P-120` | 7 | Accept | §51.1 `KILL-GYM-04` (L12375) & §34.3 MVC-0 (L7675): make PASS rule explicit and tie missing ≥ 2-scan-rate DSC traces to `UNMEASURED-KILLED` | `BD-185` (`fc-bd-185-kj94`): Design/OPEN updated; note appended |
| `R1P-123` | 7 | Accept | §56.7 item 5 (L14156) & §37.5 `G-WEDGE-01` row 7 (L8365): note `BD-143` freeze changes no M1 form; clarify row 7 thresholds are hard under fallback `none` | `BD-142` (`fc-bd-142-vjyv`), `BD-133` (`fc-bd-133-7mtl`): row-7 fallback ambiguity removed; notes appended |
| `R1P-128` | 7 | Reject | None (refuted by §56.5 & `check_beads_dag.py`: `BD-161` is gated on `WK0`/`WK1`/`NR`, not a fallback-form bead) | None |
| `R1P-130` | 7 | Accept | §42.7 (L9909) & §56.5 `BD-168` (L14033): record `adapters/mcp/` toolchain pin policy (`nightly-2026-08-31` or isolated `nightly-2026-08-25` override) in `registries/runtime-identity.toml` | `BD-168` (`fc-bd-168-ypcv`): Done-when, acc[0], OPEN updated; note appended |
| `R1P-131` | 7 | Accept | §56.5 `BD-188` (L14047): require C1/C2 decomposition modes for `BD-189` and clarify NVE energy-drift control constraint rule | `BD-188` (`fc-bd-188-4gc3`): Done-when, acc[0], Design/Gate arms updated; note appended |
| `R1P-132` | 7 | Accept | §56.5 `BD-189` (L14048), §50.2 `G-RUNG-15` (L12147), App. K (L16824, `PD-550`, PD 195→196, Total 1,531→1,532): define C1/C2 RULE 1.1 run charging, cap-stopped rule, mint `PD-550` | `BD-189` (`fc-bd-189-ryba`): Done-when, acc[0], Design/Gate arms/Failure modes updated; note appended |
| `R1P-135` | 7 | Accept | §56.5 `BD-175` (L14050) & `BD-310` (L14066): restrict `CAP-QUEUED` to eligible cap-held lanes; classify entry-gate-blocked/unfunded lanes as `design (unfunded/gated)` per `G-PORT-101` | `BD-175` (`fc-bd-175-zoev`), `BD-310` (`fc-bd-310-v5sh`): Done-when, acc[0], Design/Tests updated; notes appended |
| `R1P-146` | 7 | Accept | §30.2 `CandidateDesign` (L6585) & §56.5 `BD-308` (L14064): add `Option<MaterialArchitecture>` to `CandidateDesign` identity; name `data/journeys/j-a-01-touch/` | `BD-308` (`fc-bd-308-5mdw`): Done-when, acc[0], Design/OPEN/e2e updated; note appended |
| `R1P-149` | 7 | Accept | §56.5 `BD-306` (L14058): state `BD-561` `OPEN-DATA-40` verdict requirement and sealed design-input alternative/power (`146/200` at power 0.8) | `BD-306` (`fc-bd-306-kcoq`): Done-when, acc[0], OPEN P3/P4 resolved; note appended |
| `R1P-150` | 7 | Accept | §56.5 `BD-310` (L14066): fix lane records path `docs/delivery/lanes-28a.md` and default per-lane re-open trigger | `BD-310` (`fc-bd-310-v5sh`): Done-when, acc[0], Design/OPEN P1/P3 resolved; note appended |
| `R1P-151` | 7 | Accept | §56.5 `BD-307` (L14063): name `ClusterAccessLog` in `fchem-ledger` and §50.0 `fchem-ledger` storage + `docs/delivery/` rendering | `BD-307` (`fc-bd-307-kj58`): Done-when, acc[0], OPEN P1/P2 resolved; note appended |
| `R1P-153` | 7 | Accept | §56.5 `BD-302` (L14059): state 0-D balance scope (cure, energy, rheology, vitrification) and hash-pinned §20A.2 `GF-76` eigen-series fixture | `BD-302` (`fc-bd-302-yntd`): Done-when, acc[0], Scope/Design/Tests updated; note appended |
| `R1P-154` | 7 | Accept | §56.4 `BD-141` (L13926): name single `xtask` generator emitting checked-in journey READMEs & refusal catalogue diffed in CI (`xtask docs --check`) | `BD-141` (`fc-bd-141-r7lw`): Done-when, acc[0], Design/OPEN updated; note appended |

### Batch 1 Check Results (Category 7 — 44 applied, 3 rejected)
- `check_plan_ids.py`: `defined=1829 referenced=1761 undefined=21 dup_in_K=0`; `beads=258 edges=674`; `cycles=0`; `topo_order_violations=0`
- `check_beads_dag.py`: `Projections: 75 of 75 OK`; `ALL OK`
- `import_beads.py verify`: `VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD id`
- `import_beads.py lint`: `lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems`

| Entry | Cat | Disposition | Plan edits | `br` updates (resolved via `bead_map.tsv`) |
|---|---|---|---|---|
| `R1P-002` | 6 | Accept | App. F (L14980, L14993): promote `UA-26`, `UA-27`, `UA-28` into table rows with Owner repo, Priority (`P2`), Needed (`M1`/`M2`/`M1`), Fallback (already in App. K) | `BD-012` (`fc-bd-012-k8t`): UA table rows & Design updated; note appended |
| `R1P-003` | 6 | Accept | §37.2 `INV-WEDGE-04` (L8269): name exit-record checks (`BD-075`/`142`/`180`) and `fchem doctor` (`BD-111`) as freshness enforcers; `xtask check-maturity` (`BD-024`) checks notation | `BD-024` (`fc-bd-024-5ew`): Scope mismatch resolved; note appended |
| `R1P-004` | 6 | Accept | §50.1 `G-SUB-11` (L12070): remove unreferenced `and xtask/oracle-*` so only `tests/oracles/` is exempted | `BD-026` (`fc-bd-026-aly`): Design mismatch resolved; note appended |
| `R1P-010` | 6 | Accept | §48.6 `CG3-04` (L11516), §56.3 `BD-032` (L13722) & `BD-052` (L13754): add `fchem-elements` to `CG3-04`, scope `BD-032` e2e to element-count vectors, assign `PD-29` pack path to `BD-052` | `BD-032` (`fc-bd-032-2k9`), `BD-052` (`fc-bd-052-68v`), `BD-063` (`fc-bd-063-msb`): Done-when, acc[0], Gate arms updated; notes appended |
| `R1P-013` | 6 | Accept | §48.6 `CG3-01` (L11513), App. K (`PD-540`, L16828): add `fchem-formula` to `CG3-01` owners and mint `PD-540` | `BD-033` (`fc-bd-033-09t`), `BD-034` (`fc-bd-034-00x`): Gate arms cite `PD-540`; notes appended |
| `R1P-015` | 6 | Accept | §48.6 `CG3-11` (L11523), §48.9 `CGX-04` (L11574), App. K (`PD-541`, L16829): add `fchem-molgraph` to both owners and mint `PD-541` | `BD-035` (`fc-bd-035-vuc`), `BD-036` (`fc-bd-036-om8`): Gate arms cite `PD-541` & owners; notes appended |
| `R1P-018` | 6 | Accept | §48.3 `CG0-01` (L11457), §29.6 (L6387 149→150 / 229→230; L6398 IO), App. K (`FCHEM-IO-MWD-INVALID`, FCHEM 267→268, PD 196→198, Total 1,532→1,535): add `fchem-polymer` (`PD-14`) & mint `-MWD-INVALID` | `BD-038` (`fc-bd-038-qd8`): `FCHEM-IO-MWD-INVALID` & `CG0-01` owner updated; note appended |
| `R1P-029` | 6 | Accept | §56.3 `BD-550` (L13757): add `OPEN-OWN-13 (f)` (`OPEN-DATA-90`) §53.0 rule 4 ADR/default clause | `BD-550` (`fc-bd-550-i6r`): Done-when & acc[0] updated; note appended |
| `R1P-036` | 6 | Accept | §48.11 `CGO-03` (L11607): add `fchem-vv` (driver, M0 fixture) to `CGO-03` owners | `BD-061` (`fc-bd-061-qny`): Design owner list updated; note appended |
| `R1P-046` | 6 | Accept | §48.7 `CG4-03` (L11538), §56.4 `BD-081` (L13808) & `BD-607` (L13831): add `fchem-fsim-client` to `CG4-03`, scope `BD-081` to client boundary, move `PD-36` `SlotClaim`/tombstone arm to `BD-607` | `BD-081` (`fc-bd-081-xgi`), `BD-607` (`fc-bd-607-n0p`): Done-when, acc[0], Gate arms updated; notes appended |
| `R1P-047` | 6 | Accept | §29.6 SUB row (L6401): add `-STORE-UNQUALIFIED` to `fchem-ledger`'s owned codes | `BD-084` (`fc-bd-084-d2e`): owner-column caveat resolved; note appended |
| `R1P-049` | 6 | Accept | §48.6 `CG3-05` (L11517): add `fchem-protocol` (TTS card boundary, M1) alongside worker (M1) and `fchem-rung-meso` (M2) | `BD-085` (`fc-bd-085-hxz`): CG3-05 card-boundary ownership updated; note appended |
| `R1P-056` | 6 | Accept | §56.3 `BD-025` (L13701): set `fchem-ir` opcode ratchet `current` to 0 at M0/`BD-092`, raised to v1 count by `BD-093` | `BD-025` (`fc-bd-025-m34`), `BD-092` (`fc-bd-092-qzy`), `BD-093` (`fc-bd-093-jlb`): Done-when, acc[0], ratchet notes updated; notes appended |
| `R1P-089` | 6 | Accept | §34.5/§51.1/App. K `KILL-DATA-02`, §53.0 (`18→19`, `133→134`), §53.1 & App. K (`OPEN-DATA-750`, OPEN `133→134`, Total `1,535→1,536`), §56.4 `BD-121`: mint `OPEN-DATA-750` and name `fchem-pack diff` | `BD-121` (`fc-bd-121-j4i`): Done-when, acc[0], Design/OPEN updated, `crate:fchem-packs` added; note appended |
| `R1P-093` | 6 | Accept | §50.3 `G-VV-101` (L12262), §56.4 `BD-610` (L13890), §56.0 (L13511): stage `xtask plan check` (M1) vs `fchem-vv` (M3), fix `science`+dataset→record edge kinds, add non-journey `"journey": null` rule | `BD-610` (`fc-bd-610-wug`): Done-when, acc[0], Design/OPEN/e2e updated; note appended |
| `R1P-097` | 6 | Accept | §56.4 `BD-453` (L13894): add `G-ID-04` ER-E1-with-bracket arm and name admitted DSC reference card under `data/journeys/j-a-01-touch/` | `BD-453` (`fc-bd-453-piz`): Done-when, acc[0], Scope/e2e updated; note appended |
| `R1P-111` | 6 | Accept | §14.3 Learner row (L2988) & §50.2 `G-RUNG-14` (L12146): replace `fsci-linalg` with pure-Rust deterministic dense ridge solver (FD-19 confinement); freeze pre-split paired MAE/margin/decision rule | `BD-134` (`fc-bd-134-3ny7`): Design/OPEN updated; note appended |
| `R1P-121` | 6 | Accept | §56.4 `BD-193` (L13929): name `fchem-arena` as owner of K1 independent-unit builder | `BD-193` (`fc-bd-193-wn2t`): Done-when, acc[0], Scope updated, `crate:fchem-arena` added; note appended |
| `R1P-139` | 6 | Accept | §56.5 `BD-184` (L14054): clarify "zero flagship-specific Rust outside `data/`" (`INV-WEDGE-01`), generic 6-part `FCHEM-GYM-EXTENSION-GAP` emitter in `fchem-gym`/`fchem-cli` | `BD-184` (`fc-bd-184-4zq5`): Done-when, acc[0], Scope/Design updated; note appended |
| `R1P-143` | 6 | Accept w/ corr. | §56.5 `BD-180` (L14069): preserve `BD-400`'s exact shelving-record clause and cite `BD-404` (`G-DUR-60` arm (a)) & `BD-403` (`G-DUR-61` arms (a),(b),(d),(e)) via `BD-172` | `BD-180` (`fc-bd-180-i327`): Done-when & acc[0] updated; note appended |
| `R1P-148` | 6 | Accept | §56.5 `BD-306` (L14059): name `RouteEvaluationPlan` and sealed synthetic-arm harness in `fchem-arena` | `BD-306` (`fc-bd-306-kcoq`): Done-when, acc[0], Design/OPEN updated, `crate:fchem-arena` added; note appended |

### Batch 2 Check Results (Category 6 — 21 applied)
- `check_plan_ids.py`: `defined=1833 referenced=1765 undefined=21 dup_in_K=0`; `beads=258 edges=674`; `cycles=0`; `topo_order_violations=0`
- `check_beads_dag.py`: `Projections: 75 of 75 OK`; `ALL OK`
- `import_beads.py verify`: `VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD id`
- `import_beads.py lint`: `lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems`

| Entry | Cat | Disposition | Plan edits | `br` updates (resolved via `bead_map.tsv`) |
|---|---|---|---|---|
| `R1P-007` | 3 | Accept | §29.6 SUB row (L6401), §42.2 (L9788), §56.3 `BD-029` (L13714), App. K: mint `FCHEM-SUB-RUNTIME-PROFILE` | `BD-029` (`fc-bd-029-pwv`), `BD-606` (`fc-bd-606-rph`): Done-when, acc[0], Failure modes updated; notes appended |
| `R1P-011` | 3 | Accept | §29.6 ID row (L6393), §13 table (L2785), App. K: mint `FCHEM-ID-UNKNOWN-ELEMENT` | `BD-032` (`fc-bd-032-2k9`): Failure modes/OPEN updated; note appended |
| `R1P-012` | 3 | Accept | §29.6 ID row (L6393), §13 table (L2786), App. K: mint `FCHEM-ID-FORMULA-SYNTAX` | `BD-034` (`fc-bd-034-00x`): Failure modes/OPEN updated; note appended |
| `R1P-014` | 3 | Accept | §29.6 IO row (L6398), §46.4 (L10859), §56.3 `BD-036` (L13727), App. K: mint `FCHEM-IO-GRAPH-SIZE-CAP` (200-heavy-atom default cap) | `BD-036` (`fc-bd-036-om8`): Done-when, acc[0], Design/OPEN/Failure modes updated; note appended |
| `R1P-043` | 3 | Accept | §29.6 WK row (L6399, add `fchem-wire`), §43.6 rule 6 (L10312), §56.4 `BD-077` (L13803), App. K: mint `FCHEM-WK-FRAME-MALFORMED` & `FCHEM-WK-VERSION-MISMATCH` | `BD-077` (`fc-bd-077-92g`): Done-when, acc[0], Design/OPEN/Failure modes updated; note appended |
| `R1P-050` | 3 | Accept | §29.6 PROT row (L6397), §24.3 (L5032), §56.4 `BD-086` (L13820), App. K: mint `FCHEM-PROT-STATE-EFFECT` | `BD-086` (`fc-bd-086-vkw`): Done-when, acc[0], OPEN/Failure modes updated; note appended |
| `R1P-057` | 3 | Accept | §29.6 GYM row (L6396, add `fchem-ir`), §29.3 (L6290), §56.4 `BD-093` (L13827), App. K: mint `FCHEM-GYM-EXPLICIT-MISSING` | `BD-093` (`fc-bd-093-jlb`): Done-when, acc[0], Design/Failure modes updated; note appended |
| `R1P-082` | 3 | Accept | §29.6 GYM row (L6396), §12.5 item 4 (L2737), §56.4 `BD-117` (L13874) & `BD-193` (L13929), App. K: mint `FCHEM-GYM-DESIGN-INELIGIBLE` | `BD-117` (`fc-bd-117-r78`), `BD-193` (`fc-bd-193-wn2t`): Done-when, acc[0], OPEN/Failure modes updated; notes appended |
| `R1P-110` | 3 | Accept | §14.1 Joback (L2962, add `T_m`), §56.4 `BD-114` (L13871) & `BD-133` (L13912): bind retired-holdout refusal to existing `FCHEM-GYM-CLUSTER-REUSE` [844] and Joback `T_m`/`ΔH_f` | `BD-114` (`fc-bd-114-45p`), `BD-133` (`fc-bd-133-7mtl`): Done-when, acc[0], Scope/Failure modes updated; notes appended |
| `R1P-118` | 3 | Accept | §56.4 `BD-139` (L13925): map late DUR4 roster refusal to existing `FCHEM-DUR-OUT-OF-HORIZON` | `BD-139` (`fc-bd-139-8gsk`): Done-when, acc[0], Design/Failure modes updated; note appended |
| `R1P-127` | 3 | Accept w/ corr. | §29.6 RUNG (L6395 expand `-BARRIER-STATE-MISMATCH` & `-SOURCE-UNRESOLVED`), CLM use (L6392 mint `-AMBIGUITY-UNDECLARED`), §56.5 `BD-460` (L14013) & `BD-190` (L14040), App. K | `BD-146` (`fc-bd-146-81wy`), `BD-460` (`fc-bd-460-snrh`), `BD-190` (`fc-bd-190-88by`): Done-when, acc[0], Failure modes updated; notes appended |
| `R1P-129` | 3 | Accept | §27.3 (L5802) & §56.5 `BD-157` (L14016): set top-level `FCHEM-GYM-PRESEAL-INGEST` [850] at `predict.score` with K-OBS clause code in structured cause metadata | `BD-157` (`fc-bd-157-zgfm`): Done-when, acc[0], Design/OPEN updated; note appended |
| `R1P-144` | 3 | Accept | §29.6 GYM row (L6396), §54.15 (L13223), §56.5 `BD-309` (L14066), App. K: mint `FCHEM-GYM-PANEL-INCOMPLETE` | `BD-309` (`fc-bd-309-jhca`): Done-when, acc[0], Design/OPEN/Failure modes updated; note appended |
| `R1P-147` | 3 | Accept | §29.6 GYM row (L6396), §20A.6 (L4383–L4384), §56.5 `BD-306` (L14059), §29.6 counts (`150→162` / `230→242`), App. K (`FCHEM 268→280`, Total `1,536→1,548`): map `PD-220` & mint `FCHEM-GYM-BASELINE-INPUT-LEAK` | `BD-306` (`fc-bd-306-kcoq`): Done-when, acc[0], OPEN/Failure modes updated; note appended |

### Batch 3 Check Results (Category 3 — 14 applied)
- `check_plan_ids.py`: `defined=1845 referenced=1780 undefined=21 dup_in_K=0`; `beads=258 edges=674`; `cycles=0`; `topo_order_violations=0`
- `check_beads_dag.py`: `Projections: 75 of 75 OK`; `ALL OK`
- `import_beads.py verify`: `VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD id`
- `import_beads.py lint`: `lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems`

| Entry | Cat | Disposition | Plan edits | `br` updates (resolved via `bead_map.tsv`) |
|---|---|---|---|---|
| `R1P-021` | 4 | Accept | §48.3 `CG0-03` (L11459), App. K (`PD-542`): mint formulation-level positivity planted defect `PD-542` | `BD-040` (`fc-bd-040-dwm`), `BD-041` (`fc-bd-041-dxy`): Gate arms cite `PD-542`; notes appended |
| `R1P-060` | 4 | Accept | §50.2 `G-GYM-15` (L12197), App. K (`PD-543`): mint passport-coverage planted defect `PD-543` | `BD-094` (`fc-bd-094-99e`), `BD-100` (`fc-bd-100-hqw`): Gate arms cite `PD-543`; notes appended |
| `R1P-084` | 4 | Accept | §50.2 `G-RUNG-10` (L12184), App. K (`PD-544`): name `G-WK-07`/`G-WK-05/100`/`G-WK-06` receipts, `Withheld(missing_receipts)`, and mint `PD-544` | `BD-118` (`fc-bd-118-bam`): Design/OPEN/Gate arms updated with `PD-544`; note appended |
| `R1P-086` | 4 | Accept | §50.2 `G-RUNG-07` (L12145), App. K (`PD-546`): name `probes/w7-md-pilot/w7-reference.toml` and mint `PD-546` | `BD-120` (`fc-bd-120-h2g`): Design/Gate arms updated with `PD-546`; note appended |
| `R1P-092` | 4 | Accept | §50.1 `G-DATA-03` (L12103), App. K (`PD-547`): state pre-audit deterministic seeded draw rule and mint `PD-547` | `BD-122` (`fc-bd-122-qdp`): Design/OPEN/Gate arms updated with `PD-547`; note appended |
| `R1P-095` | 4 | Accept | §50.1 `G-DATA-18` (L12079), App. K (`PD-548`, PD `198→204`, Total `1,548→1,554`): define matched formulation-level evidence item and mint `PD-548` | `BD-124` (`fc-bd-124-5pv`): Gate arms updated with `PD-548` & matched-pair definition; note appended |

### Batch 4 Check Results (Category 4 — 6 applied)
- `check_plan_ids.py`: `defined=1851 referenced=1786 undefined=21 dup_in_K=0`; `beads=258 edges=674`; `cycles=0`; `topo_order_violations=0`
- `check_beads_dag.py`: `Projections: 75 of 75 OK`; `ALL OK`
- `import_beads.py verify`: `VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD id`
- `import_beads.py lint`: `lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems`

| Entry | Cat | Disposition | Plan edits | `br` updates (resolved via `bead_map.tsv`) |
|---|---|---|---|---|
| `R1P-031` | 5 | Accept | §56.3 `BD-055` (L13760): add `e2e:` `J0-touch`/identity resolving the five re-keyed `seed-v1` rows under corpus seal | `BD-055` (`fc-bd-055-74o`): Done-when, acc[0], e2e updated; note appended |
| `R1P-051` | 5 | Accept | §56.4 `BD-086` (L13820): cite `FCHEM-PROT-MUTATED` [105] and add `e2e:` `J0-touch`/protocol cards (`protocol.check`) | `BD-086` (`fc-bd-086-vkw`): Done-when, acc[0], e2e updated; note appended |
| `R1P-052` | 5 | Accept | §56.4 `BD-087` (L13821): state provider-trait injection from `fchem-gym` (`BD-095`) and add `e2e:` `J0-touch`/initial-touch kernel fixture | `BD-087` (`fc-bd-087-s99`): Done-when, acc[0], Design/OPEN/e2e updated; note appended |
| `R1P-058` | 5 | Accept | §56.4 `BD-093` (L13827): fix eight §26.2 v1 opcodes, absent-target lowering refusal rule, and add `e2e:` `J0-touch` §26.2 study | `BD-093` (`fc-bd-093-jlb`): Done-when, acc[0], Design/OPEN/e2e updated; note appended |
| `R1P-065` | 5 | Accept | §56.4 `BD-098` (L13836) & `BD-108` (L13858): assign `eval.census` to `BD-098`/`BD-108` and add `e2e:` `J0-touch`/verdicts gap-ladder + `eval.census` | `BD-098` (`fc-bd-098-i7f`), `BD-108` (`fc-bd-108-lhk`): Done-when, acc[0], OPEN/e2e updated; notes appended |
| `R1P-067` | 5 | Accept | §56.4 `BD-099` (L13838): add `e2e:` simplex design over `data/journeys/j-b-01-network/recipe.toml` via `study.estimate` | `BD-099` (`fc-bd-099-zb2`): Done-when, acc[0], e2e updated; note appended |
| `R1P-069` | 5 | Accept | §50.2 `G-GYM-03` (L12153) & §56.4 `BD-101` (L13846): scope refusal battery to M1-existing crates (defer post-M1) and add `e2e:` `J0-touch` planted DSC closure violation | `BD-101` (`fc-bd-101-250`): Done-when, acc[0], Design/e2e updated; note appended |
| `R1P-102` | 5 | Accept | §56.4 `BD-127` (L13899): add `e2e:` emit and round-trip `J0-touch` PCM/matrix cards across all five `Destination` variants | `BD-127` (`fc-bd-127-p62`): Done-when, acc[0], e2e updated; note appended |
| `R1P-104` | 5 | Accept | §36.6 `G-DATA-12` (L8074) & §56.4 `BD-128` (L13901): set ΔH tolerance (`≤ 1e-9` on GF-02a), name `fchem-protocol` host, add `e2e:` `J-B-03`/DMA + `J0-touch`/GF-02a | `BD-128` (`fc-bd-128-22d`): Done-when, acc[0], Design/e2e updated; note appended |
| `R1P-125` | 5 | Accept w/ corr. | §56.5 (11 M2 code beads: `BD-147`, `149`, `151`, `152`, `154`, `156`, `158`, `161`, `165`, `167`, `168`): append explicit `e2e:` clauses to all 11 | All 11 resolved via `bead_map.tsv` (`fc-bd-147-9kt9` … `fc-bd-168-ypcv`): Done-when, acc[0], e2e/OPEN updated; notes appended |

### Batch 5 Check Results (Category 5 — 10 applied)
- `check_plan_ids.py`: `defined=1851 referenced=1786 undefined=21 dup_in_K=0`; `beads=258 edges=674`; `cycles=0`; `topo_order_violations=0`
- `check_beads_dag.py`: `Projections: 75 of 75 OK`; `ALL OK`
- `import_beads.py verify`: `VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD id`
- `import_beads.py lint`: `lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems`

| Entry | Cat | Disposition | Plan edits | `br` updates (resolved via `bead_map.tsv`) |
|---|---|---|---|---|
| `R1P-005` | 1 | Accept | §56.3 `BD-600` (L13710): scope e2e to M0 exit record form rendered with closing-revision dispositions (`Pending` where unrecorded) | `BD-600` (`fc-bd-600-898`): Done-when, acc[0], e2e updated; note appended |
| `R1P-008` | 1 | Accept | §56.3 `BD-029` (L13718), `BD-602` (L13719), `BD-030` (L13720): scope L0 runtime e2e to fixture closure over `data/journeys/j-b-01-network/` (`BD-065` reruns real stage) | `BD-029` (`fc-bd-029-pwv`), `BD-602` (`fc-bd-602-zfo`), `BD-030` (`fc-bd-030-fve`): Done-when, acc[0], e2e updated; notes appended |
| `R1P-022` | 1, 6 | Accept | §56.0 rule 3 (L13499, bead-owned fixture when composing journey lands downstream), §56.3 `BD-043` (L13738, `J0-network`/identity and `J0-touch`/identity) | `BD-043` (`fc-bd-043-nzq`, Done-when/acc[0]/e2e), `BD-041` (`fc-bd-041-dxy`), `BD-045` (`fc-bd-045-knt`), `BD-047` (`fc-bd-047-h76`): e2e fixture note updated; notes appended |
| `R1P-027` | 1, 7 | Accept | §13.1 (L2812, sourced nuclide-mass table + `FCHEM-ID-UNKNOWN-ELEMENT`), §50.1 `G-ID-92` (L12132), §56.3 `BD-551` (L13752, M0 rendering arm), §56.4 `BD-100` (L13843, M1 passport arm) | `BD-551` (`fc-bd-551-h69`), `BD-100` (`fc-bd-100-hqw`): Done-when, acc[0], Gate arms updated; notes appended |
| `R1P-033` | 1 | Accept | §56.3 `BD-450` (L13774): scope M0 e2e to fixture `J0-network`/network `SlotClaim` + test-only policy (`BD-116`/`BD-117` rerun live M1 plateau bracket) | `BD-450` (`fc-bd-450-bes`, Done-when/acc[0]/e2e), `BD-116` (`fc-bd-116-g1o`), `BD-117` (`fc-bd-117-r78`): M1 rerun noted; notes appended |
| `R1P-075` | 1 | Accept | §56.4 `BD-182` (L13873): scope e2e to SMARTS matching over `BD-039` PolyMetriX repeat units (structures only; `BD-114`/`BD-133` rerun on wedge-1A coupon) | `BD-182` (`fc-bd-182-xnk`): Done-when, acc[0], e2e updated; note appended |
| `R1P-079` | 1 | Accept | §56.4 `BD-350` (L13876): scope e2e to fixture `J0-network`/network `SlotClaim` with plateau semantics (`BD-116` reruns on real bracket) | `BD-350` (`fc-bd-350-uth`): Done-when, acc[0], e2e updated; note appended |
| `R1P-081` | 1 | Accept | §56.4 `BD-117` (L13878): scope e2e to fixture Rank-slot provider on `J0-network` inputs (`BD-129` reruns with `BD-116`) | `BD-117` (`fc-bd-117-r78`): Done-when, acc[0], e2e updated; note appended |
| `R1P-087` | 1 | Accept | §56.4 `BD-451` (L13883): scope e2e to fixture scoring model on `J0-network`/network inputs (`BD-129` reruns on live stage) | `BD-451` (`fc-bd-451-gpa`): Done-when, acc[0], e2e updated; note appended |
| `R1P-088` | 1, 3 | Accept w/ corr. | §6.9 `G-CLM-73` (L1313), §29.6 counts (`162→163` / `242→243`) & CLM use row (L6392), §50.2 `G-CLM-73` (L12177), §56.4 `BD-452` (L13884, live rerun in `BD-130`), App. K (`FCHEM-CLM-UNIT-SENSITIVITY`, FCHEM `280→281`, Total `1,554→1,555`) | `BD-452` (`fc-bd-452-bqw`): Done-when, acc[0], e2e, Gate arms, Failure modes updated; note appended |
| `R1P-090` | 1, 2 | Accept | §56.4 `BD-554` (L13891): carry shared balance calibration locally in `JointLaw` (adopted by `BD-452`/`BD-142`) and run e2e over §31.6 recipe fixture (`BD-170` composes `J-A-03`) | `BD-554` (`fc-bd-554-afx`): Done-when, acc[0], Design, e2e updated; note appended |
| `R1P-103` | 1 | Accept | §56.4 `BD-556` (L13904): assert `Downgraded` and `LossReport` on downgraded view record (passport rendering checked at `BD-100`/`BD-142`) | `BD-556` (`fc-bd-556-dha`): Done-when, acc[0], e2e updated; note appended |
| `R1P-112` | 1, 7 | Accept | §36.4 (L8036, `DeformationMode` closed enum & linear Prony `admitted_max_strain` rule), §56.4 `BD-351` (L13918, fixture J-A-04 PROT-CS-04 e2e; `BD-186` adopts) | `BD-351` (`fc-bd-351-g315`): Done-when, acc[0], Design, e2e updated; note appended |
| `R1P-016` | 2 | Accept | §13.3 (L2845): clarify `BD-036` M0 slice carries canonical graph identity only and `BD-552` attaches full `EquivalencePurpose` and retrieval policies | `BD-036` (`fc-bd-036-om8`), `BD-552` (`fc-bd-552-dak`): Design/Scope staging updated; notes appended |
| `R1P-024` | 2 | Accept | §30.7 `G-ID-90` (L6740): use `ObservationRef` and opaque authority handles at M0 (`BD-552`), checking `PhysicalMeasurementEventId` at `BD-142` and admissions at `BD-050`/`BD-065` | `BD-552` (`fc-bd-552-dak`): Design/OPEN updated; note appended |
| `R1P-025` | 2 | Accept w/ corr. | §48.9 `CGX-06` (L11587) & §56.3 `BD-048` (L13757): split `PD-49` unit arms across `BD-048` (arm 1) & `BD-450` (arm 2) while keeping `CGX-06` activation at M1 (`BD-136`) | `BD-048` (`fc-bd-048-cl2`, Done-when/acc[0]/Gate arms), `BD-450` (`fc-bd-450-bes`, Gate arms PD-49 arm 2); notes appended |
| `R1P-028` | 2, 7 | Accept w/ corr. | §33.2 (L7469, M0 placement-only tiers from `licence-map.toml`, re-based on `RightsRecord` in `BD-550`), §34.5 (L7703, MVC manifest minimal fields); `CG0-09` stays in `BD-053` | `BD-052` (`fc-bd-052-68v`): Out of scope, Design, OPEN updated; note appended |
| `R1P-034` | 2 | Accept w/ corr. | §56.3 `BD-450` (L13782): test `IR-2`/`GR-7` `Verified` enclosures with crate-internal test fixture (`BD-075` checks live K-VER handles; avoids inverted layer edge) | `BD-450` (`fc-bd-450-bes`, Done-when/acc[0]/OPEN/Unit), `BD-075` (`fc-bd-075-p0b`, live interop check noted); notes appended |
| `R1P-035` | 2 | Accept | §56.3 `BD-060` (L13783): exact-binomial OC recomputation inside M0 `CGR-05` test (§48.13), generalized to `BD-505`'s `CGR-80` driver at M1 | `BD-060` (`fc-bd-060-qlc`): Done-when, acc[0], Out of scope, Gate arms updated; note appended |
| `R1P-038` | 2 | Accept | §56.3 `BD-066` (L13795): scope M0 resolvable-fix check to registered `PROT-*` IDs & well-formed `EvidenceActionPlan::Actions` (full `G-CLM-06` in `BD-502`) | `BD-066` (`fc-bd-066-0dn`): Done-when, acc[0], Design updated; note appended |
| `R1P-040` | 2, 7 | Accept w/ corr. | §56.3 `BD-601` (L13805): reconcile runner slots with declared `HostCapacity`/`ResourceContract` schema (live `BD-602` at `BD-075`) & M0 actuals at `G-WEDGE-00` | `BD-601` (`fc-bd-601-bsd`, Done-when/acc[0]/Design/Gate arms), `BD-075` (`fc-bd-075-p0b`, live reconciliation noted); notes appended |
| `R1P-045` | 2 | Accept | §56.4 `BD-183` (L13819, fixture child binaries; `fchem` internal exec mode once `BD-108` lands) & `BD-108` (L13870, internal child-exec mode wired to `BD-183`) | `BD-183` (`fc-bd-183-yhd`), `BD-108` (`fc-bd-108-lhk`): Done-when, acc[0], Scope updated; notes appended |
| `R1P-048` | 2 | Accept w/ corr. | §29.7 (L6487), §56.4 `BD-607` (L13844) & `BD-109` (L13871): `BD-675` owns `fchem-ledger` checkpoint/restore APIs; `BD-109` exposes `fchem store checkpoint` & `restore --verify` | `BD-675` (`fc-bd-675-7cf`, Scope/Design), `BD-607` (`fc-bd-607-n0p`, Done-when/acc[0]/Scope/Inputs/Gate arms), `BD-109` (`fc-bd-109-2qt`, Done-when/acc[0]/Scope); notes appended |
| `R1P-061` | 2, 7 | Accept | §56.4 `BD-095` (L13843): name §42.3 regions under RULE 1.1 cap (§42.4 meet) & in-process single-writer `ReceiptStore` (moved behind `fchemd` in `BD-109`) | `BD-095` (`fc-bd-095-ln5`): Done-when, acc[0], Design, OPEN updated; note appended |
| `R1P-066` | 2 | Accept | §7.6 (L1471) & §56.4 `BD-502` (L13852): M1 builds `EvidenceActionPlan` from registered closed-form forward operators (`BD-506` replaces with `ObservabilityReport` at M2) | `BD-502` (`fc-bd-502-vy7`): Done-when, acc[0], Design, OPEN updated; note appended |
| `R1P-068` | 2 | Accept w/ corr. | §29.4 (L6308) & §56.4 `BD-100` (L13854): default guarantee/selection-policy fields fail-closed empty (`"exploratory: selection not covered"`) until `BD-451` (avoiding backward edge) | `BD-100` (`fc-bd-100-hqw`): Done-when, acc[0], OPEN updated; note appended |
| `R1P-070` | 2 | Accept | §38.5 (L8719): monotone box upper-vertex bounds such as `GF-82` certify directly via `fs-ivl` monotonicity in `BD-103`, while nonlinear/rational composition waits for `BD-554` | `BD-103` (`fc-bd-103-v2k`): OPEN updated; note appended |
| `R1P-071` | 2 | Accept | §56.4 `BD-104` (L13864): use fixture-local `PredictionSeal`, `AcquisitionCommitment` and virtual-qualification records at M1 (live chains/full runs in M2 at `BD-156`/`157`/`160`/`164`) | `BD-104` (`fc-bd-104-sy7`): Done-when, acc[0], Design, OPEN updated; note appended |
| `R1P-073` | 2, 6 | Accept w/ corr. | §56.4 `BD-108` (L13873): stage `task.audit`/`eval.detect` when `BD-103`/`BD-101` close, `study.*` in-process until `BD-109`, `journey run` over current harness until `BD-112`, full verb set verified at `BD-142` | `BD-108` (`fc-bd-108-lhk`, Done-when/acc[0]/Scope/Design), `BD-142` (`fc-bd-142-vjyv`, Evidence full verb-set check); notes appended |
| `R1P-074` | 2 | Accept | §56.4 `BD-608` (L13875): test `ingest:admin`-class refusal across CLI, raw socket and M1 MCP-shape fixture client (`BD-151`/`BD-168` live re-run) and `custody: cooperative` on fixtures (`BD-156`/`BD-160` live) | `BD-608` (`fc-bd-608-der`, Done-when/acc[0]/Scope/Gate arms), `BD-151` (`fc-bd-151-s309`), `BD-168` (`fc-bd-168-ypcv`): live re-run noted; notes appended |
| `R1P-096` | 2, 3, 4 | Accept | §8.7 `G-ID-03` (L1710), §50.1 `G-DATA-13` (L12127, mint `PD-549`) & `G-ID-03` (L12145), §56.4 `BD-126` (L13908, pack-level §8.4 lint, `FCHEM-DATA-AXES-MISSING` / `FCHEM-CLM-UNSTATED-UNCERTAINTY`), App. K (`PD-549`, PD `204→205`, Total `1,555→1,556`) | `BD-126` (`fc-bd-126-7ww`): Done-when, acc[0], Design, OPEN, Gate arms updated; note appended |
| `R1P-099` | 2, 7 | Accept | §56.4 `BD-560` (L13911): distinguish four shared-node kinds and four target classes, and refuse `FittedParameter`/`LatentStateInference` as observations at M1 until `BD-456`'s `ScoringTarget` in M2 | `BD-560` (`fc-bd-560-821`): Done-when, acc[0], Design, OPEN updated; note appended |
| `R1P-100` | 2 | Accept | §56.4 `BD-125` (L13912): scope `BD-125` to curating and sealing MVC-0 item 4 planted-truth oracle fixtures (executed under `G-VV-CG2-02` by `BD-088`/`BD-130`) | `BD-125` (`fc-bd-125-6fz`): Done-when, acc[0], Scope, Gate arms updated; note appended |
| `R1P-105` | 2 | Accept | §56.4 `BD-454` (L13917): hash `Estimand`/`ProtocolTransfer` into `fchem-registry` keys and export canonical estimand digest for `ProtocolCard`s (verified at `BD-142`) | `BD-454` (`fc-bd-454-fmvl`): Done-when, acc[0], Scope, Design, OPEN updated; note appended |
| `R1P-107` | 2, 7 | Accept | §56.4 `BD-130` (L13924): bind §38.1 four-ledger closure to CGR-05 registered tolerance in `fchem-gate-tolerances.toml` and replay through `BD-096`'s `fchem-vv` check (CLI `G-WK-06` is `BD-110`'s) | `BD-130` (`fc-bd-130-zkt7`): Done-when, acc[0], Design, OPEN updated; note appended |
| `R1P-124` | 2 | Accept w/ corr. | §9.7 (L1948) & §56.5 `BD-504` (L14021): place `ForecastRegistrationRef`/`MechanismBankRef` + seal trait in L1 (`fchem-claim`/`fchem-registry`), L1 fixture test in `BD-504`, live `BD-156` seal binding in `BD-172` (rejects backward `BD-504→BD-156` edge) | `BD-147` (`fc-bd-147-9kt9`), `BD-504` (`fc-bd-504-9l7w`, Done-when/acc[0]/Design/OPEN), `BD-172` (`fc-bd-172-ecl2`, live seal check noted); notes appended |
| `R1P-126` | 2, 6 | Accept | §44.2 row 4 (L10433, acyclic `FCHEM-IO-*` constants via L0 `fchem-elements` or re-export) & §56.5 `BD-149` (L14023, add **D-009 unopened-row form** while keeping `R1P-125`'s active `e2e:`) | `BD-149` (`fc-bd-149-jn56`): Done-when, acc[0], OPEN updated; note appended |
| `R1P-133` | 2, 7 | Accept | §56.5 `BD-174` (L14070): record binding W7-probe disposition (scheduled for fold into M3 `fchem-rung-md` if `BET-09` passed, or frozen immediately if `KILL-RUNG-04` fired even at K2 ≥ 0.21 ns/run) | `BD-174` (`fc-bd-174-9162`): Done-when, acc[0] updated; note appended |
| `R1P-134` | 2 | Accept | §56.5 `BD-175` (L14071): scope 12-module table here to M2-entry state (`scheduled`/`gated` per `BD-143`); `BD-180` reconciles final M2 active-or-shelved states of `BD-400`/`403`/`404` | `BD-175` (`fc-bd-175-zoev`, Done-when/acc[0]/OPEN), `BD-180` (`fc-bd-180-i327`, Evidence updated); notes appended |
| `R1P-136` | 2, 7 | Accept w/ corr. | §37.2 (L8243, add `j-b-film-cure/`), §56.5 `BD-302` (L14080) & `BD-304` (L14082): register `fchem-durability::coating::initial_water` consumer `SlotSpec` in L1 `fchem-claim` (rejects L3→L3 edge) & name `data/journeys/j-b-film-cure/` | `BD-302` (`fc-bd-302-yntd`), `BD-304` (`fc-bd-304-f8a3`): Done-when, acc[0], Design/OPEN/e2e updated; notes appended |
| `R1P-137` | 2, 6 | Accept w/ corr. | §56.5 `BD-187` (L14073): clarify `FCHEM-DUR-CHEMICAL-SET` is carried in shared L1 `fchem-claim` per §29.6 so `BD-187` stays decoupled from D-003-gated `BD-146` (rejects `BD-187→BD-146` edge) | `BD-187` (`fc-bd-187-ca5r`): Done-when, acc[0], Design, Failure modes updated; note appended |
| `R1P-138` | 2 | Accept | §56.5 `BD-184` (L14074): clarify stages whose rung crates (`BD-145`/`BD-190`) are absent or gated under active branch honestly return `FCHEM-PROT-NO-ADMITTED-RUNG` (stays unlinked from D-003) | `BD-184` (`fc-bd-184-4zq5`): Done-when, acc[0], Design updated; note appended |
| `R1P-140` | 2 | Accept | §56.5 `BD-303` (L14081): register `fchem-laws::fchem-cellular-<model>::*` consumer `SlotSpec` IDs (`open_cell_fraction`, `relative_density`) in L1 `fchem-claim` so `G-RUNG-09` resolves without a worker edge / under `KILL-WK-03` | `BD-303` (`fc-bd-303-akup`): Done-when, acc[0], Design updated; note appended |
| `R1P-141` | 2 | Accept w/ corr. | §56.5 `BD-309` (L14086): seal EP-24 contamination-screening precondition here and execute via `BD-458`'s `EvaluationThreatModel` after `BD-180` before M3 arm (r) outcome access (avoids cross-WP edge) | `BD-309` (`fc-bd-309-jhca`): Done-when, acc[0], Design, OPEN updated; note appended |
| `R1P-142` | 2, 7 | Accept | §47.5 CI table (L11160, add `xtask scorecards`), §56.5 `BD-311` (L14088, ancestor receipts with explicit `Pending` coverage deficits for unclosed siblings) & `BD-180` (L14089, full closed M2 rerun) | `BD-311` (`fc-bd-311-ejre`), `BD-180` (`fc-bd-180-i327`): Done-when, acc[0], OPEN/e2e/Evidence updated; notes appended |
| `R1P-145` | 2 | Accept w/ corr. | §56.5 `BD-308` (L14085): scope `GF-45` to closed-form early-time top-layer contact-temperature test over `MaterialArchitecture` (full layered conduction in M3 `G-RUNG-42`; rejects D-003-breaking `BD-308→BD-145` edge) | `BD-308` (`fc-bd-308-5mdw`): Done-when, acc[0], OPEN, Unit updated; note appended |
| `R1P-152` | 2 | Accept | §20A.2 Vitrification row (L4263) & §56.5 `BD-302` (L14080): consume SR1b `Tg(p)` as `SlotClaim` (fixture in unit tests; `FCHEM-PROT-NO-ADMITTED-RUNG` while unadmitted past D-003 per ADR-016.3) | `BD-302` (`fc-bd-302-yntd`): Done-when, acc[0], Design updated; note appended |

### Batch 6 Check Results (Category 1 & Category 2 non-edge — 47 applied)
- `check_plan_ids.py`: `defined=1853 referenced=1789 undefined=21 dup_in_K=0`; `beads=258 edges=674`; `cycles=0`; `topo_order_violations=0`
- `check_beads_dag.py`: `Projections: 75 of 75 OK`; `ALL OK`
- `import_beads.py verify`: `VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD id`
- `import_beads.py lint`: `lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems`

| Entry | Cat | Disposition | Plan edits | `br` updates (resolved via `bead_map.tsv`) |
|---|---|---|---|---|
| `R1P-006` | 2 (edge) | Accept | §56.3 `BD-600` (L13728): add `BD-018` to `Depends on` (`BD-017, BD-016, BD-018`); §56.1 edge count (`674→684`) | `br dep add fc-bd-600-898 fc-bd-018-wo7`; `BD-600` (`fc-bd-600-898`) Inputs & e2e updated; note appended |
| `R1P-055` | 2 (edge) | Accept | §56.4 `BD-091` (L13847): add `BD-087` to `Depends on` (`BD-090, BD-086, BD-087`); §56.1 longest chains empirically updated (`BD-142` `41→42`, `BD-180` `51→52`; see Verification Notes below) | `br dep add fc-bd-091-3eg fc-bd-087-s99`; `BD-091` (`fc-bd-091-3eg`) Inputs & OPEN updated; note appended |
| `R1P-076` | 2 (edge) | Accept | §56.4 `BD-401` (L13892): add `BD-182` to `Depends on` (`BD-113, BD-182`) | `br dep add fc-bd-401-tly fc-bd-182-xnk`; `BD-401` (`fc-bd-401-tly`) Scope & Inputs updated; note appended |
| `R1P-091` | 2 (edge), 1 | Accept | §56.4 `BD-555` (L13910): add `BD-039` to `Depends on` (`BD-052, BD-045, BD-039`, covering `BD-122` transitively) & scope e2e to fixture manifest over `BD-039` PolyMetriX parse (`BD-125` reruns on sealed MVC-0) | `br dep add fc-bd-555-r02 fc-bd-039-mxu`; `BD-555` (`fc-bd-555-r02`, Done-when/acc[0]/Inputs/e2e), `BD-122` (`fc-bd-122-qdp`, transitive `BD-039` noted); notes appended |
| `R1P-098` | 2 (edge) | Accept | §56.4 `BD-559` (L13917): add `BD-555` to `Depends on` (`BD-121, BD-045, BD-057, BD-453, BD-555`) | `br dep add fc-bd-559-r1j fc-bd-555-r02`; `BD-559` (`fc-bd-559-r1j`) Inputs updated; note appended |
| `R1P-101` | 2 (edge) | Accept | §56.4 `BD-557` (L13920): add `BD-453` to `Depends on` (`BD-053, BD-045, BD-555, BD-453`) | `br dep add fc-bd-557-413 fc-bd-453-piz`; `BD-557` (`fc-bd-557-413`) Out of scope & Inputs updated; note appended |
| `R1P-108` | 2 (edge), 7 | Accept | §56.4 `BD-131` (L13932): add `BD-100` to `Depends on` (`BD-066, BD-096, BD-100`) & define contract (`journey.toml`, §37.1, §37.3) and `fchem.passport.v1` receipt schema | `br dep add fc-bd-131-zhte fc-bd-100-hqw`; `BD-131` (`fc-bd-131-zhte`) Done-when, acc[0], Scope/Inputs/OPEN updated; note appended |
| `R1P-115` | 2 (edge), 6 | Accept | §48.4 `CG1-01`/`CG1-03` (L11497–L11499, annotate M1 worker `BD-079` vs M2 `fchem-rung-meso`/`fchem-durability`), §56.4 `BD-136` (L13944, add `BD-134` to `Depends on`) | `br dep add fc-bd-136-cez7 fc-bd-134-3ny7`; `BD-136` (`fc-bd-136-cez7`) Inputs/Design/OPEN updated; note appended |
| `R1P-122` | 2 (edge), 7 | Accept | §55.1 `WP-40` (L13468, add `WP-05, WP-08` to `Draws on`; see Lead Notes #2 rationale below), §56.4 `BD-300` (L13952, add `BD-452, BD-557`, `seed-v1` trace source, `**KILL-WK-03 form**` & `**No-runner form**`), §56.2 `BD-016` (L13707, +`BD-300`), §56.4 `BD-082` (L13832, +`BD-300`), §56.7 item 5 (L14181, +`BD-300`), §56.1 (L13542 `674→684` + rerun note, L13615 `16→17` WK0 & `9→10` WK1 forms) | `br dep add fc-bd-300-1dys fc-bd-452-bqw` & `fc-bd-300-1dys fc-bd-557-413`; `BD-300` (`fc-bd-300-1dys`), `BD-016` (`fc-bd-016-i6s`), `BD-082` (`fc-bd-082-lti`): Done-when, acc[0], Inputs/Design/OPEN updated; notes appended |

### Batch 7 Check Results (Category 2 edges — 9 applied, +10 edges)
- `check_plan_ids.py`: `defined=1853 referenced=1789 undefined=21 dup_in_K=0`; `beads=258 edges=684 unknown_deps=[]`; `cycles=0 []`; `sinks_not_named_elsewhere=0 []`; `topo_order_violations=0 []`
- `check_beads_dag.py`: `beads 258 edges 684 badcols []`; `kahn visited 258 of 258 (cycle-free)`; `Projections: 75 of 75 OK`; `§55.1 WPs 41 | draws-on mismatches: (none)`; `largest WP SCC 35 outside ['WP-04', 'WP-15', 'WP-16', 'WP-21', 'WP-39', 'WP-41']`; `ALL OK`
- `import_beads.py verify`: `plan: 258 beads, 684 edges; br: 258 issues, 684 blocks edges between BD issues` → `VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD id`
- `import_beads.py lint`: `lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems`
- `br dep cycles --json`: `{"cycles":[],"count":0,"active_count":0,"archived_closed_count":0,"total_count":0,"blocking_only":false,"include_closed":false,"scope":"active"}`
- `br sync --status`: `Dirty issues: 0`, `Status: In sync`

## Binding Decisions & Phase C Flags

### Lead Notes #1 — Bead ID Resolution
- Every `BD-NNN` across all 154 entries and all 10 `br dep add` commands was resolved exclusively through `docs/delivery/bead_map.tsv`. The seven non-existent `br` IDs printed in `planning/beads/R1_PROPOSALS.md` (`fc-bd-018-7fq`, `fc-bd-087-23f`, `fc-bd-091-l3z`, `fc-bd-141-c9y8`, `fc-bd-182-e54`, `fc-bd-401-6f3`, `fc-bd-600-f1h`) were never used; real IDs (`fc-bd-018-wo7`, `fc-bd-087-s99`, `fc-bd-091-3eg`, `fc-bd-141-r7lw`, `fc-bd-182-xnk`, `fc-bd-401-tly`, `fc-bd-600-898`) were verified against `bead_map.tsv` and `import_beads.py verify`.

### Lead Notes #2 — `BD-300` (`R1P-122`) §55.1 `Draws on` Choice & Empirical Longest-Chain Update
- **`WP-40` `Draws on` choice (`R1P-122`):** Chose to **add `WP-05, WP-08` to `WP-40`'s §55.1 `Draws on` cell** and add both edges `BD-300 → BD-452` (`WP-05`) and `BD-300 → BD-557` (`WP-08`). Rationale: `WP-40`'s §55.1 row explicitly owns `"the worked end-to-end trace fixture (M1)"` (`BD-300`), and `BD-300` cannot genuinely verify `PD-146` (dropping a shared source in `fchem-claim::budget`, `BD-452`) or measured-vs-inferred `TransformRole`s (`BD-557`) through public APIs without those upstream crates. Adding `WP-05, WP-08` creates zero cycles, zero draws-on mismatches, and leaves the 35-WP SCC completely unchanged.
- **Empirical chain-length finding vs. Lead Notes #2 line 30:** Running `check_beads_dag.py` after applying all 10 edges confirmed that the 35-WP SCC is unchanged (`35 of 41`, same 6 WPs outside: `WP-04, WP-15, WP-16, WP-21, WP-39, WP-41`), but **`BD-091 → BD-087` (`R1P-055`) lengthened the M1 and M2 longest chains by +1 vertex** (consistent with `R1_PROPOSALS.md` L2460/L2471):
  - `BD-016`: `7` (unchanged)
  - `BD-075`: `27` (unchanged)
  - `BD-142`: `41 → 42` (`… 075 → 076 → 085 → 086 → 087 → 091 → 093 → 095 → 098 → 502 → 100 → 108 → 109 → 112 → 141 → 142`; `BD-141` and `BD-300` tie at depth 41 because the protocol→arena→IR path `076 → 085 → 086 → 087 → 091 → 093 → 095` is 1 vertex longer than the parallel worker path `076 → 077 → 078 → 079 → 081 → 095`)
  - `BD-180`: `51 → 52` (`… 142 → 143 → 150 → 156 → 158 → 306 → 302 → 303 → 305 → 307 → 180`)
  - §56.1 prose, chain table, and Reading paragraph were updated to match `check_beads_dag.py`'s exact computed values, along with the §56.1 FACT rerun date (`2026-11-29`), edge count (`674 → 684`), and fallback-form totals (`WK0`: `15 → 17`; `WK1`: `9 → 10`; `NR`: `19 → 21`).

### Newly Minted IDs & Register Totals (+26 IDs)
- **§29.6 canonical refusal codes (+14: `80 + 149 = 229` → `80 + 163 = 243`, 6 named + 32 numeric aliases):** `FCHEM-SUB-RUNTIME-PROFILE`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-MWD-INVALID`, `FCHEM-WK-FRAME-MALFORMED`, `FCHEM-WK-VERSION-MISMATCH`, `FCHEM-PROT-STATE-EFFECT`, `FCHEM-GYM-EXPLICIT-MISSING`, `FCHEM-GYM-DESIGN-INELIGIBLE`, `FCHEM-CLM-UNIT-SENSITIVITY`, `FCHEM-CLM-AMBIGUITY-UNDECLARED`, `FCHEM-GYM-PANEL-INCOMPLETE`, `FCHEM-GYM-BASELINE-INPUT-LEAK`.
- **Planted defects (`PD-540…550`, +11):** `PD-540` (`R1P-013`), `PD-541` (`R1P-015`), `PD-542` (`R1P-021`), `PD-543` (`R1P-060`), `PD-544` (`R1P-084`), `PD-545` (`R1P-085`), `PD-546` (`R1P-086`), `PD-547` (`R1P-092`), `PD-548` (`R1P-095`), `PD-549` (`R1P-096`), `PD-550` (`R1P-132`).
- **Open questions (`750–799` block, +1):** `OPEN-DATA-750` (`R1P-089`; §53.0 total `133 → 134`, technical `114 → 115`, owner `19` unchanged, Data and licences `18 → 19`).
- **Appendix K:** `FCHEM` = `281`, `PD` = `205`, `OPEN` = `134`, grand total = `1,556 IDs` (exact row match across every subsection).

### Lead Notes #4 — Phase C Cross-Family Verification Pointers
In addition to every plan hunk and `br` update, Phase C (Claude verifier) should specifically audit:
1. **The 17 `gemini-only` entries:** `R1P-124`, `R1P-125`, `R1P-126`, `R1P-127`, `R1P-128` (rejected), `R1P-129`, `R1P-130`, `R1P-133`, `R1P-134`, `R1P-137`, `R1P-138`, `R1P-139`, `R1P-140`, `R1P-141`, `R1P-142`, `R1P-143`, `R1P-144` (plus the Gemini-only `fchem-durability::coating::initial_water` `SlotSpec` sub-item of `R1P-136`).
2. **The 3 rejected entries:** `R1P-094`, `R1P-106`, `R1P-128` (confirming no plan edit was needed and no defect was missed).
3. **Meaning-changing entries** (rather than pure wording), in particular `R1P-023` (redefining "signed `EquivalenceMapping`" as an attributed, review-attested immutable record under §47.3's no-long-lived-secrets rule — verify whether an `OPEN` item is warranted instead), plus any entry introducing an explicit L1 `SlotSpec`/trait seam or scope split (`R1P-124`, `R1P-136`, `R1P-140`, `R1P-145`).

## Final Verification Outputs

```text
$ python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
defined=1853 referenced=1789 undefined=21 dup_in_K=0
beads=258 edges=684 unknown_deps=[]
cycles=0 []
sinks_not_named_elsewhere=0 []
topo_order_violations=0 []
(All 21 UNDEF entries are the known source-document provenance false positives: AN-001, BET-1/2/7, G-FC-4, GF-1, NL-1/4/8, OPEN-GYM-1, OPEN-OWN-LAB/RIDER, UA-1..UA-9.)

$ python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
beads 258 edges 684 badcols []
duplicate ids [] | duplicate deps in a row [] | unknown or not-earlier deps []
kahn visited 258 of 258 (cycle-free)
sources ['BD-001', 'BD-013'] | sinks ['BD-180']
per section {'56.2': 17, '56.3': 72, '56.4': 95, '56.5': 74}
beads not reaching their own phase exit: []
beads not reaching BD-180: []
M2 beads upstream of an M0/M1 exit: []
chain BD-016 7 | chain BD-075 27 | chain BD-142 42 | chain BD-180 52
Projections: 75 of 75 OK
§55.1 WPs 41 | draws-on mismatches (wp, listed-only, derived-only): (none)
WPs without beads [] | bead WPs unknown []
BD ids cited in Part IX but missing []
largest WP SCC 35 outside ['WP-04', 'WP-15', 'WP-16', 'WP-21', 'WP-39', 'WP-41']
ALL OK

$ python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
plan: 258 beads, 684 edges; br: 258 issues, 684 blocks edges between BD issues
VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD id

$ python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems

$ RUST_LOG=error br dep cycles --json
{"cycles":[],"count":0,"active_count":0,"archived_closed_count":0,"total_count":0,"blocking_only":false,"include_closed":false,"scope":"active"}

$ RUST_LOG=error br sync --status
Dirty issues: 0 | JSONL exists: true | Status: In sync

$ python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews
entries=99 logs=['I-A', 'I-AR', 'I-D', 'I-EP1', 'I-EP2', 'I-S1', 'I-S2']
owner logs not yet written: []
no disposition in owner log (0): []
no R3X citation in plan (0): []

Self-audit (258 beads, 154 entries, registers, Appendix K):
[AUDIT-1] Log rows: 154/154 | dups=[] | missing=[] | extra=[]
[AUDIT-2] Appendix K: stated_total=1556, actual_rows=1556, sec_mismatches=[]
[AUDIT-3] §29.6: table1=80 (stated 80), register=163 (stated 163), sum=243 (stated 243)
[AUDIT-4:issues.jsonl] 258 beads checked | verbatim Done-when mismatches=[] | acc[0] mismatches=[]
[AUDIT-4:br_live] 258 beads checked | verbatim Done-when mismatches=[] | acc[0] mismatches=[]
All 26 minted IDs verified in owning registers and Appendix K.
```

PASS R1P INTEGRATION agy_i1 DONE
