# G-WEDGE-00: the M0 exit record

**The exit is blocked. The last section gives 6 reason(s).** Candidate `30adb7000d441d10922b702347518be064d109d1`.

Written by `docs/delivery/BD-075/exit_record.py`; do not edit it. A line without evidence bound to the candidate is
`Pending`. Each status has three separate fields (plan §54.0 rule 7). A row that exits on its fallback is
`CriterionNotMet`, and never a pass.

## The nine rows (plan §37.5)

| Row | Criterion | Value | Test disposition | Scientific conclusion | Portfolio action | Fallback in force |
|---|---|---|---|---|---|---|
| 1 | Week-1 compile receipt on nightly-2026-08-31. At most one asupersync package id in the main lock on every CI run (exactly one from fchem-runtime, BD-029, on; R1 review). | nightly-2026-08-31; asupersync ids per lane run: 30adb700: 1 | CriterionMet | Inconclusive | Continue | — |
| 2 | xtask check-corpus-licenses rejects 100% of planted NC-ND, quarantine-tier and unlicensed packs | every planted pack rejected | CriterionMet | Inconclusive | Continue | — |
| 3 | An fs-matdb pack round trip compiles and replays bit-identically | the replay is bit-identical; a reordered map is caught | CriterionMet | Inconclusive | Continue | — |
| 4 | Structure parsing over the PolyMetriX set pinned to DOI 10.5281/zenodo.15210035 (PSMILES repeat units: fchem-molgraph's OpenSMILES reader with * attachment-site markers, §13.3, feeding fchem-polymer) is deterministic over two runs with zero panics. The SMARTS subset waits for its first consumer, fchem-rung-gc (M1); RDKit parity stays G-ID-07 (M3). TARGET: 100% parsed; each non-parse is a typed FCHEM-IO-* refusal and counts against the target. | 7,239 of 7,367 parsed, 128 typed refusals, 0 panics | CriterionNotMet | Inconclusive | Continue | target miss recorded: 98.3% parsed, not 100 % |
| 5 | Incremental test build ≤ 60 s (TARGET) | 29.4 s incremental test build; week 2: not fired | CriterionMet | Inconclusive | Continue | — |
| 6 | fchem-admit mints Verified only from enclosure certificates. Tests A-1 (the refusal fixture, G-GYM-09's refusal arm; the witness positive arm is separate, §27.3), A-2 and A-9 pass. The colour gate G-VV-CGR-03 is live. | A-1, A-2 and A-9 pass; K-VER admits only an interval it recomputed; CGR-03 live | CriterionMet | Inconclusive | Continue | — |
| 7 | J-B-01's stoichiometry stage and J-B-02 run on every merge with fresh receipts | J-B-01 green; J-B-02 green; both in the merge lane | CriterionMet | Inconclusive | Continue | — |
| 8 | The M0 crate list is dependency-closed and KILL-PORT-02 has not fired | 13 crates and xtask, as scheduled and dependency-closed | CriterionMet | Inconclusive | Continue | — |
| 9 | Owner-ruling packet sent in week 1. The PU-series search (DR-X2-04) and the PCM-composite DOI search (DR-X2-17) have reported series, licences and DOIs. | packet sent 2026-11-30; PU series: 7 hits; PCM composites: 10 hits | CriterionMet | Inconclusive | Continue | — |

| Row | Engineering | Empirical test | A pass permits | Without it |
|---|---|---|---|---|
| 1 | complete | KILL-SUB-01 | tooling evidence only, no materials claim (CE-TOOLING-ONLY) | nothing builds on the pin |
| 2 | complete | KILL-WEDGE-04 | tooling evidence only, no materials claim (CE-TOOLING-ONLY) | no pack is admitted |
| 3 | complete | OPEN | tooling evidence only, no materials claim (CE-TOOLING-ONLY) | no pack is replayed as evidence |
| 4 | complete, on its fallback | TARGET: 100 % parsed | identity of the parsed structures only, no property | an unparsed structure is refused |
| 5 | complete | KILL-WEDGE-01 | tooling evidence only, no materials claim (CE-TOOLING-ONLY) | the KILL-WEDGE-01 fallback |
| 6 | complete | KILL-CLM-01, KILL-WEDGE-05 | Verified for enclosures K-VER recomputed | no Verified value |
| 7 | complete | OPEN | J-B-01's exact stoichiometry; J-B-02's typed refusal | neither journey is cited |
| 8 | complete | KILL-PORT-02 | M1 crates may be created | no M1 crate is created |
| 9 | complete | G-DATA-17 | tooling evidence only, no materials claim (CE-TOOLING-ONLY) | the no-data branch's inputs are missing |

Ceiling: L1–L2 capabilities. Claims are `Verified` exact arithmetic, `Estimated` Prior, or typed refusal. Evidence rungs ER-N and ER-E0 only, DUR0 only, no `Validated`.

## Kill criteria (plan §51.1, §54.2)

| Kill | Trigger | Form | Measured on | Test disposition | Scientific conclusion | Portfolio action | Fallback |
|---|---|---|---|---|---|---|---|
| KILL-PORT-02 | A crate created ahead of its row in the §44 schedule (ADR-016), or a product crate absent from a journey receipt for 14 days | not fired | 13 crates and xtask, as scheduled and dependency-closed | CriterionMet | Inconclusive | Continue | not in force |
| KILL-WEDGE-01 | Consuming FrankenSim causes > 20% engineering-hour drag, incremental builds > 90 s, or asupersync/nightly conflicts unresolved for > 10 working days | not fired | 29.4 s incremental test build; week 2: not fired | CriterionMet | Inconclusive | Continue | not in force |
| KILL-SUB-01 | G-SUB-01 fails at two consecutive clean pins, or fs-qty fails on every toolchain the suite uses | not fired | G-SUB-01 passed in week 1; the FrankenSim pin has not moved since | CriterionMet | Inconclusive | Continue | not in force |
| KILL-ID-01 | A re-key is not invertible, or creates an anchor from a method-unstated row | not fired | both arms caught: not invertible; anchor from a method-unstated row | CriterionMet | Inconclusive | Continue | not in force |
| KILL-CLM-01 | Any positive colour or authority without an active receipt-backed admission bound to that claim and query (BET-12; §7.3) | not fired | G-CLM-04 and G-VV-CGR-01 to -08 | CriterionMet | Inconclusive | Continue | not in force |
| KILL-WEDGE-04 | T-QUARANTINE data or unattributed data in git or a pack; T-FACTS > 32 claims per source | not fired | G-DATA-06 in the merge lane | CriterionMet | Inconclusive | Continue | not in force |
| KILL-WEDGE-05 | Any surface emits Validated without an admitted receipt, or emits a multi-year service-life forecast from one accelerated test or formula as a qualified claim, grant, DUR rung or service-duty decision, or renders one without its ConditionalPrognosis conditions or with a model set that omits a member of its sealed mechanism bank, resolved from the registry and never from the payload (INV-DUR-80); a conforming, unqualified ConditionalPrognosis (§9.7) does not trigger it (ADR-082; R3X review, EP-18; R5 review) | not fired | G-CLM-02, CGR-03 and rule 14; the G-DUR-80 (e) arm is NotApplicable at M0, live at M2 | CriterionMet | Inconclusive | Continue | not in force |
| KILL-DATA-05 | Any GPL translation, gaff2.dat, SGTE, PoLyInfo, COMPASS, ORCA or MACE-OFF23 (ASL) weight in the repo or CI | not fired | G-DATA-06 in the merge lane | CriterionMet | Inconclusive | Continue | not in force |

## Live checks between M0 branches (BD-075.07)

| Check | Compares | Test disposition | Scientific conclusion | Portfolio action | Value |
|---|---|---|---|---|---|
| 1 | BD-601's runner slots against the grants BD-602's allocator issues (§46.8, §54.16) | CriterionMet | Inconclusive | Continue | equal in every scenario; no runner is qualified in the active one |
| 2 | BD-450's GR-7 and IR-2 results against the same rules over K-VER handles `fchem-admit` issued | CriterionMet | Inconclusive | Continue | the live handles give the fixture's results |
| 3 | the J-B-01 receipt against its ResourceContract, currency charges (BD-602) and lineage charges (BD-030) | CriterionMet | Inconclusive | Continue | the contract, all eleven currencies and every attempt are recorded |

## Gates outside the wedge rows

| Gate | Test disposition | Scientific conclusion | Portfolio action | Value | Record |
|---|---|---|---|---|---|
| G-CLM-70 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-450/gate_evidence.json` `b3:a5d9d96172cca877cc840b7134491276a5791f18c0ac11113dc7b8d874e51094` |
| G-ID-90 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-552/gate_evidence.json` `b3:76c8c9dbb632ef4fcade144a7f9b92d4457416cff1428107299b625097421482` |
| G-ID-92 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-551/gate_evidence.json` `b3:d556ea50b1e399948de9a1a131c8d0bcacfe457205e0e7683c9849a3683940c4` |
| G-DATA-93 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-550/gate_evidence.json` `b3:c119541c6d1283fbcc0ad3d4f6b458beb334adab239037e560b9f6e31a533890` |
| G-DATA-94 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (merge lane) | `docs/delivery/BD-075/merge.jsonl` `b3:80034522740a14598b5091654bb4752269810d02a037797029f9248fc44973a9` |
| G-DATA-95 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-561/gate_evidence.json` `b3:6c6a7e7d822f10f4f1017caea95a17d3c09f8872a9afded1bcebf170aa75c600` |

## Other gates due at M0 (plan §50, §54.2)

| Gate | Test disposition | Scientific conclusion | Portfolio action | Value | Record |
|---|---|---|---|---|---|
| G-SUB-01 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-07, week-1 record at c3c49f164464) | `docs/delivery/BD-016/gate_evidence.json` `b3:c776e3a5a2a87043f2fa2add30a122fcbf749a2f116d75cf29590b864b958a1b` |
| G-SUB-02 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (merge lane) | `docs/delivery/BD-075/merge.jsonl` `b3:80034522740a14598b5091654bb4752269810d02a037797029f9248fc44973a9` |
| G-SUB-03 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (merge lane) | `docs/delivery/BD-075/merge.jsonl` `b3:80034522740a14598b5091654bb4752269810d02a037797029f9248fc44973a9` |
| G-SUB-04 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (merge lane) | `docs/delivery/BD-075/merge.jsonl` `b3:80034522740a14598b5091654bb4752269810d02a037797029f9248fc44973a9` |
| G-SUB-05 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (merge lane) | `docs/delivery/BD-075/merge.jsonl` `b3:80034522740a14598b5091654bb4752269810d02a037797029f9248fc44973a9` |
| G-SUB-06 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-068/gate_evidence.json` `b3:979adad9a3a5d8715fa64509ebd289a651433693b1cf7c0359bd7b2467f4074c` |
| G-SUB-07 (with PD-252, correctness-debt exception) | CriterionMet | Inconclusive | Continue | planted caught, honest passes (merge lane) | `docs/delivery/BD-075/merge.jsonl` `b3:80034522740a14598b5091654bb4752269810d02a037797029f9248fc44973a9` |
| G-SUB-10 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-026/gate_evidence.json` `b3:735ac01112c041eadddde64746121328d9aab46eb06fab1bff081461257fb429` |
| G-SUB-11 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-026/gate_evidence.json` `b3:735ac01112c041eadddde64746121328d9aab46eb06fab1bff081461257fb429` |
| G-WK-00 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-09, week-1 record at 2af28635f920) | `docs/delivery/BD-016/gate_evidence.json` `b3:c776e3a5a2a87043f2fa2add30a122fcbf749a2f116d75cf29590b864b958a1b` |
| G-DATA-01 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-052/gate_evidence.json` `b3:eed9fa3b0154a49d23fbf2c7f76357107c116345480f44f567217b1dc3536884` |
| G-DATA-02 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-053/gate_evidence.json` `b3:36e2927f7cbef26361197d51bbb97ed177223c83886e681329b5ef49d0435ac4` |
| G-DATA-06 (planted NC-ND, quarantine-tier and unlicensed packs rejected 100 %) | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-054/gate_evidence.json` `b3:3a0ddcac8ea1a642a2af66af53a6d44e10ff549141eb4483369b6ce5cd8929ad` |
| G-DATA-15 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-041/gate_evidence.json` `b3:59fbcb22c4528d440def710fc6f2db2599b97897a9f95baa42e4b381110d52d6` |
| G-DATA-17 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-11-30, week-1 record at 2728a912cfdd) | `docs/delivery/G-DATA-17.toml` `b3:175e031517282783b9b56e37ad829ad33a3ce621ac71b477be1a1d98faa070c1` |
| G-ID-01 (from commit 1) | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-045/gate_evidence.json` `b3:186752061a709d22fb758c591198a089eb2447fe1615eeff1dc4ba1a6dea58d9` |
| G-ID-02 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-055/gate_evidence.json` `b3:58b23da50c905a7460cb0440f1791886e1d396f15d0c0abab0c15caed859312e` |
| G-ID-05 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-043/gate_evidence.json` `b3:22753f3f920016087bf45a0ab0871f9dfab3dd3fc2333a1698e8e9d6f2dc8038` |
| G-ID-06 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-045/gate_evidence.json` `b3:186752061a709d22fb758c591198a089eb2447fe1615eeff1dc4ba1a6dea58d9` |
| G-CLM-02 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-047/gate_evidence.json` `b3:31abdb6ca16146d4d711e31d9779187bcca2e0fc8074f4089e4c283c4c5bd881` |
| G-CLM-03 (its NL-70 arm is deferred, owner BD-459) | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-047/gate_evidence.json` `b3:31abdb6ca16146d4d711e31d9779187bcca2e0fc8074f4089e4c283c4c5bd881` |
| G-CLM-04 (K-VER and refusal arms) | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-050/gate_evidence.json` `b3:dca5c79888048ed76b7933209794070a377c794dfa0ba80b551241a18c5341c6` |
| G-RUNG-01 | CriterionMet | Inconclusive | Continue | composite met (5 components + round-trip; reusable digest; 2026-12-24) | `docs/delivery/BD-063/receipts/G-RUNG-01.json` `b3:7b6a4fb150cffaec44aa830cec84cffd69e607a6ab65937ba63f1ebbaced3d28` |
| G-RUNG-09 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-048/gate_evidence.json` `b3:c310a06080475873334c47376bc1621d005b4f2cd9d0c90fa26b28d0308f8368` |
| G-SUB-08 (in-process half; the process half is deferred) | CriterionMet | Inconclusive | Continue | a 9-thread pool, a retry storm and an overlong resume are refused; the honest runs pass | `docs/delivery/BD-075/tests.json` `b3:64a4c161eb800dbc09a2bb7682027e17c7ff5b93359882c52dd114ef9ca9f7e5` |
| G-VV-100 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-600/gate_evidence.json` `b3:b883531117ec36423d15e30aa757b1e38b232a5ece2845c26e55332de1de7e4e` |
| G-PORT-102 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-601/gate_evidence.json` `b3:4aa224fa9a00de72e05e144a9ee5cd71ec7adb178013100385c6ae3e191be18d` |
| G-SUB-100 (build arm) | Unavailable | Inconclusive | Continue | no host class is qualified; deferred below | — |
| G-SUB-101 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-602/gate_evidence.json` `b3:4ef6d68071eb702c2da5b782790b7f9b1bd878aed3d983c359d94ac67758a8c3` |
| G-SUB-102 (arm before the owner's ruling) | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-602/gate_evidence.json` `b3:4ef6d68071eb702c2da5b782790b7f9b1bd878aed3d983c359d94ac67758a8c3` |
| G-SUB-103 | Pending | Inconclusive | Continue | no record | — |
| G-SUB-105 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-605/gate_evidence.json` `b3:d1613e029b33ccb91b77624076040f4873a4e1e0fdd3134216b58108a14cb2b8` |
| G-SUB-106 (static arm, per workspace) | CriterionMet | Inconclusive | Continue | planted caught, honest passes (merge lane) | `docs/delivery/BD-075/merge.jsonl` `b3:80034522740a14598b5091654bb4752269810d02a037797029f9248fc44973a9` |
| G-VV-102 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-600/gate_evidence.json` `b3:b883531117ec36423d15e30aa757b1e38b232a5ece2845c26e55332de1de7e4e` |
| G-VV-103 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-26, exact revision) | `docs/delivery/BD-604/gate_evidence.json` `b3:f68b3d31dc2ba19635d85c63e6eedac8a79bd96ed62ba6e2fca64f98d7cd68a2` |
| G-GYM-09 (refusal arm A-1) | CriterionMet | Inconclusive | Continue | a measurement added after sealing is refused | `docs/delivery/BD-075/tests.json` `b3:64a4c161eb800dbc09a2bb7682027e17c7ff5b93359882c52dd114ef9ca9f7e5` |

## The 29 verification gates (plan §48.14)

| Gate | Test disposition | Scientific conclusion | Portfolio action | Value | Record |
|---|---|---|---|---|---|
| G-VV-CG0-01 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CG0-01.json` `b3:3d9c5d7040fe82d9c7c73eba76d8e78e57915f268eece442e7fd744d59f2c717` |
| G-VV-CG0-03 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CG0-03.json` `b3:ef51b6207c2c960a428a8e4704b5d8dc2628cf1bfc140321ed8cdc610fb7ae9f` |
| G-VV-CG0-04 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CG0-04.json` `b3:3ce8e10945b3bc292a06d185c6ad1c0b4889bcb689a303548bce88f4aa80bf20` |
| G-VV-CG0-09 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CG0-09.json` `b3:b71dc2d235c4102b05346413461253a55557ccf648f768731b25439eae024f4f` |
| G-VV-CG0-12 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CG0-12.json` `b3:1567af6559f360f02328ac3e16a2ec19c02178bc3aabaa4b244b93cca4406dff` |
| G-VV-CG1-02 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CG1-02.json` `b3:c3b4aec995c40886d073372d4a41e38e69bf05a82cd48c55a0cc8e5743fe7225` |
| G-VV-CG3-01 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CG3-01.json` `b3:0b5bc871a55724453f8080afe0b9c32262ab305903673f4c70d2cf27882d437f` |
| G-VV-CG3-02 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CG3-02.json` `b3:2c848e1d1ea1406946b3f48e1ab727cabe9a954e03f1c8030f0699b990638894` |
| G-VV-CG3-04 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CG3-04.json` `b3:ee7a5edce4c8f7bba221fed7206929cd4d59d9ab6854f88ece533e77f64b301c` |
| G-VV-CG3-07 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CG3-07.json` `b3:55d61a131e635b763209c11123cb59fb36a4b7ab7c4b9125bcc5fbd54b14c696` |
| G-VV-CG3-11 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CG3-11.json` `b3:92b7ddbd0513a4792976d8e42663446084cce25c727666878946c975d31ff4e2` |
| G-VV-CG4-01 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CG4-01.json` `b3:0c98da03ed6b84f15cc992788816544e2a1b0a220610fb187eb0064c6bc0a632` |
| G-VV-CG4-05 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CG4-05.json` `b3:adad58f4d45d8ce502d6bb5e83faf541c231b8b71ddd74315a21558e7e336e21` |
| G-VV-CG5-01 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CG5-01.json` `b3:ee09abeffba10719d5c6aaeaaf446b837c201b7097bf1c77168b72e493d80b61` |
| G-VV-CG5-02 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CG5-02.json` `b3:8c41693b877ecb27d28f5684c46d09a763ab88627f5cc9c6f676a6c849d2edf5` |
| G-VV-CG5-03 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CG5-03.json` `b3:09a1689df49242206e9b9d87865968e23e918670589715bd5f4fb0910adf7993` |
| G-VV-CGX-04 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CGX-04.json` `b3:3a003614094fb212d2870c2761a27b57161313c0d4a7e822ea74e643120fd1f6` |
| G-VV-CGR-01 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CGR-01.json` `b3:8f2cfcbd3eb5ef4ea6c098f40ae2ca0dac5b1a15fb067912eaf1657d1ee483e6` |
| G-VV-CGR-02 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CGR-02.json` `b3:47d7af7e1b8a5ad71ed2cfe7baf7f4cca42e736449da8586cd4f8f3a16a0f87b` |
| G-VV-CGR-03 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CGR-03.json` `b3:8f78392346c6c68ac7f495059328b69efea1f1e2f29f41e9b45c7c8eed38d570` |
| G-VV-CGR-04 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CGR-04.json` `b3:5ae03651f8e6bacb437a9f4e34dbb39a40b3b68bae0a36e3765b640c9f09ef11` |
| G-VV-CGR-05 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CGR-05.json` `b3:33d658f58d01434c4cc5e91823764ccab39aa121f035fb2596c069f40ec716f9` |
| G-VV-CGR-06 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CGR-06.json` `b3:94cb96b10beeb0fb231ce40271fae8cdadd39380d10c87bd8334b6c39fccc5cb` |
| G-VV-CGR-07 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CGR-07.json` `b3:fca76dd0c939a72668ba0c4408d8edb9682daf4b5124132bfaf940b97a2bd77f` |
| G-VV-CGR-08 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CGR-08.json` `b3:488eb97b6a0deb9e5a522802ad7b8165ecb143d2e735482fb9731b5c2d08d683` |
| G-VV-CGO-01 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CGO-01.json` `b3:b4bf01139f740f2400178d001e30f4fecd81b393d3df7f99d806b75f59c0602b` |
| G-VV-CGO-02 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CGO-02.json` `b3:957662e090f01733e8dbd2a133389b1698d343db8fdd3eaadb028430a5d3707b` |
| G-VV-CGO-03 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CGO-03.json` `b3:62122f676e333ce8d574a1ea90646c5a78b1339ff7acf4a55c5a69f374f9de44` |
| G-VV-CGO-04 | CriterionMet | Inconclusive | Continue | planted caught, honest passes (2026-12-24, reusable digest from 56775f296799) | `docs/delivery/BD-063/receipts/G-VV-CGO-04.json` `b3:3f44bc24990e626320257c768982782afe3178d2d596877aa9711b065764455b` |

## Deferred, not live

| Arm | Owner | Date | What would make it live |
|---|---|---|---|
| G-SUB-100, build arm | operator (OPEN-SUB-100), BD-606 | M1 (months 2–6) | Install /etc/rch/worker-execution.conf systemd_slice (MemoryMax=16G, CPUQuota=800%, TasksMax) on rch workers or route builds through RABS on root-session hosts, then re-run BD-003.06 and BD-003.07. |
| G-VV-CG5-02, cross-ISA arm | operator (OPEN-SUB-102); the owner if a second-ISA host is bought | month 2 (M0 exit; ADR-017: M0 = months 0–2), at the BD-063 decision point | an aarch64 rch lane recorded in BD-027's ISA matrix (docs/delivery/CI.md), with the CG5-02 goldens run debug and release on it |
| G-CLM-03, NL-70 arm | BD-459 | M2 (months 6–12) | the endpoint-validation fixture of BD-459 |
| G-SUB-08, process half; G-SUB-09 | BD-183, BD-606, BD-607 | M1 (months 2–6) | a child-process watchdog and a qualified host class (§42.6, §46.3) |

## Evidence for the rows

| File | BLAKE3 | Commit | Date |
|---|---|---|---|
| `docs/delivery/BD-016/gate_evidence.json` | `b3:c776e3a5a2a87043f2fa2add30a122fcbf749a2f116d75cf29590b864b958a1b` | `c3c49f1644643144c8754dabf8491c4df015ad77` | 2026-12-07 |
| `docs/delivery/BD-075/merge.jsonl` | `b3:80034522740a14598b5091654bb4752269810d02a037797029f9248fc44973a9` | `30adb7000d441d10922b702347518be064d109d1` | 2026-12-26 |
| `docs/delivery/BD-075/tests.json` | `b3:64a4c161eb800dbc09a2bb7682027e17c7ff5b93359882c52dd114ef9ca9f7e5` | `30adb7000d441d10922b702347518be064d109d1` | 2026-12-26 |
| `docs/delivery/G-WEDGE-00-row4.parse.toml` | `b3:615e19cbf44be55d2d95c258271b0874a8ff5ca11c7664428c60d9617c29a9bc` | `30adb7000d441d10922b702347518be064d109d1` | 2026-12-24 |
| `docs/delivery/BD-069/build_time_record.json` | `b3:e4b56627f1770d635d4ae5474bf279e8908dbcbd2d928d36f6a83510b86e9d0e` | `30adb7000d441d10922b702347518be064d109d1` | 2026-12-25 |
| `docs/delivery/BD-192/week2_record.json` | `b3:0efa25b411c5e2e70bfb3f97c40eb4d0a525a470c2061861b6ede75b0b24b64a` | `6d029021c4901d9a26ac8a67d93860405972db92` | 2026-12-10 |
| `docs/delivery/G-DATA-17.toml` | `b3:175e031517282783b9b56e37ad829ad33a3ce621ac71b477be1a1d98faa070c1` | `2728a912cfdd637b8373da401d833d722d8d5e22` | 2026-11-30 |
| `docs/delivery/BD-075/loc.json` | `b3:1141a35955ed5a8e268435d4c20de35ef1581a7f9f07f811d8dc4c026b45bf5e` | `30adb7000d441d10922b702347518be064d109d1` | 2026-12-24 |
| `ledger/journeys/J-B-01/7889c5c66c6afdd3daa96f4c948693bcba4eb88f1b4959d8196b15d6799230ed.30adb7000d44.json` | `b3:e762bb2a0351aab417b1a5dc213c194d4b2a4ee45b029642d52de813e7b3227c` | `30adb7000d441d10922b702347518be064d109d1` | 2026-12-24 |
| `ledger/journeys/J-B-02/98282b2222fb843c35153e9415f1485bde2000824b2649b8ef1f3bfb06e28d89.30adb7000d44.json` | `b3:8e46fde8ce24699e70593121099c00065c08d3f579f166ea886e79c94a160e32` | `30adb7000d441d10922b702347518be064d109d1` | 2026-12-24 |

## Phase review (plan §54.0 rule 5)

- **Gates.** Green (69): G-SUB-01, G-SUB-02, G-SUB-03, G-SUB-04, G-SUB-05, G-SUB-06, G-SUB-07, G-SUB-10, G-SUB-11, G-WK-00, G-DATA-01, G-DATA-02, G-DATA-06, G-DATA-15, G-DATA-17, G-ID-01, G-ID-02, G-ID-05, G-ID-06, G-CLM-02, G-CLM-03, G-CLM-04, G-RUNG-01, G-RUNG-09, G-SUB-08, G-VV-100, G-PORT-102, G-SUB-101, G-SUB-102, G-SUB-105, G-SUB-106, G-VV-102, G-VV-103, G-GYM-09, G-CLM-70, G-ID-90, G-ID-92, G-DATA-93, G-DATA-94, G-DATA-95, G-VV-CG0-01, G-VV-CG0-03, G-VV-CG0-04, G-VV-CG0-09, G-VV-CG0-12, G-VV-CG1-02, G-VV-CG3-01, G-VV-CG3-02, G-VV-CG3-04, G-VV-CG3-07, G-VV-CG3-11, G-VV-CG4-01, G-VV-CG4-05, G-VV-CG5-01, G-VV-CG5-02, G-VV-CG5-03, G-VV-CGX-04, G-VV-CGR-01, G-VV-CGR-02, G-VV-CGR-03, G-VV-CGR-04, G-VV-CGR-05, G-VV-CGR-06, G-VV-CGR-07, G-VV-CGR-08, G-VV-CGO-01, G-VV-CGO-02, G-VV-CGO-03, G-VV-CGO-04. Red (0): none. Pending (1): G-SUB-103. Unavailable (1): G-SUB-100. Not applicable (0): none.
- **Kills fired.** None.
- **Owner items past their deadline on 2026-12-24.** None.
- **Other items past their deadline.** OPEN-SUB-01, OPEN-SUB-02, OPEN-SUB-12, OPEN-RUNG-05, OPEN-VV-05, OPEN-VV-12, OPEN-PORT-100. A default, not a decision, governs each.
- **Crates on this candidate's journey receipts (G-SUB-06).** On: fchem-admit, fchem-claim, fchem-elements, fchem-formula, fchem-formulation, fchem-molgraph, fchem-packs, fchem-polymer, fchem-registry, fchem-runtime, fchem-specimen, fchem-xcheck. Off: none. Exempt: fchem-vv, xtask.
- **Root causes that KILL-VV-06 counts.** None. The first arm counts defects that coupons or the gym found, over two phases in a row. This is the first phase, and it has no coupon data and no `fchem-gym`. The second arm is the CGR-01 audit: `CriterionMet`.
- **No-data branch (D-003).** In force (ADR-128, §34.2 state 3). It governs no output of this candidate: no `pu-network` claim row is implemented, and no receipt has a value from `fchem-rung-network`.

### Code size against its budget (G-SUB-07)

| Crate | Lines | Target | Ceiling | Band |
|---|---|---|---|---|
| fchem-elements | 3535 | 1000–3000 | 3450 | over-ceiling |
| fchem-formula | 1506 | 2000–4000 | 4600 | normal |
| fchem-molgraph | 7113 | 8000–15000 | 17250 | normal |
| fchem-polymer | 2724 | 5000–10000 | 11500 | normal |
| fchem-formulation | 12449 | 4000–8000 | 9200 | over-ceiling |
| fchem-registry | 4848 | 2000–4000 | 4600 | over-ceiling |
| fchem-specimen | 3706 | 4000–8000 | 9200 | normal |
| fchem-claim | 18039 | 4000–8000 | 9200 | over-ceiling |
| fchem-admit | 2475 | 1000–2500 | 2875 | warn-80 |
| fchem-packs | 17049 | 5000–10000 | 11500 | over-ceiling |
| fchem-runtime | 3926 | 2000–5000 | 5750 | normal |
| fchem-vv | 20680 | 4000–8000 | 9200 | over-ceiling |
| fchem-xcheck | 1012 | 800–1600 | 1840 | normal |
| xtask | 73195 | 3000–6000 | 6900 | over-ceiling |

### The 134 OPEN items

From `plan/spec/open_items.toml`. Nothing here is decided by silence (plan §53.0 rule 4).

| Item | Owner | Deadline | What governs | Default |
|---|---|---|---|---|
| OPEN-SUB-01 | operator | Week 1 | a default, not a decision | A FrankenChemistry-owned pinned clone (about 784 MiB sync); a normal-build hash preflight as an integrity check only (G-SUB-105 (a)); upstream change is the read-only audit's (G-SUB-105 (b)) |
| OPEN-SUB-02 | operator | Week 1 | a default, not a decision | Worker on nightly-2026-08-31 if G-WK-00 passes on it; on observed toolchain incompatibility try -07-06 plus dual-toolchain CI for the wire closure: fchem-wire, fchem-elements and FD-01…03 (§43.1) |
| OPEN-SUB-03 | operator | Week 1; closed_by: ADR-121 | a decision: ADR-121 | Admit each only after cargo metadata shows the in-repo set |
| OPEN-SUB-11 | operator | M1 (months 2–6) | a default, not a decision | fchem-wire per-observable codecs |
| OPEN-SUB-12 | operator | Week 1 (BD-003) | a default, not a decision | CI runs through DSR directly, never GitHub Actions, on the owner's host through rch until BD-603 fixes DSR's invocation (§47.6, ADR-103). main moves only by xtask integrate, a compare-and-swap after a verified candidate-bound qualification receipt. Hooks are conveniences, not enforcement: the earlier "enforced by the checked-in pre-push hook" could never fire on a local fast-forward (R3X review, AR04). The authority is the local protected bare repository; the existing GitHub origin is a push-only publication mirror updated from bare main after each CAS, never an authority or a fetch source for it, and never force-pushed (R7 review); each run's receipt and log hash in the merge log (docs/delivery/CI.md) |
| OPEN-SUB-100 | operator | M1 (months 2–6), before BD-081's first worker spawn (BD-606); blocks every child-process kernel and the worker: the live arms listed in §54.3 and the timed pilot runs BD-120 and BD-189. The affected beads close on their worker-free forms (R3X review, AR01) | a default, not a decision | None qualified: every job not bounded by construction (every child-process kernel and every worker session) refuses FCHEM-SUB-HOST-UNQUALIFIED, and KILL-SUB-03 is recorded for macos-dev. Only in-process, bounded-by-construction kernels and worker-free journey stages run, on macos-dev, under cooperative containment. Substantial builds through rch are Unavailable unless OPEN-OWN-01 grants §46.1's labelled bootstrap build exception (R7 review). The live-worker and hard-boundary arms in §46.1 are recorded Unavailable (no eligible host; §54.0 rule 7; §46.1), and §43.4's fail-closed rule governs claims |
| OPEN-SUB-101 | operator | M1 (months 2–6) (BD-084); separate restore receipt from BD-675 | a default, not a decision | Only a filesystem that passes G-SUB-104's write/recovery arm on its host; any other refuses FCHEM-SUB-STORE-UNQUALIFIED |
| OPEN-SUB-102 | operator | M0 (months 0–2) (BD-063) | a default, not a decision | The single-ISA branch: no cross-isa claim; the arm deferred with owner, date and acquisition (§54.0 rule 2) |
| OPEN-SUB-103 | operator | M0 (months 0–2) (BD-603) | a default, not a decision | DSR hosts the adapter in an rch-eligible clean candidate worktree selected by --work-dir. The static check refuses a dirty checkout before calling the separately installed verifier. The separate worktree materializes the candidate's locked .deps/ checkouts. The out-of-tree run directory holds both receipts, bound by the full clean-candidate source snapshots and aggregate verification in §47.6 (R6 review). [U] until BD-603 runs it once; until then the adapter runs on the owner's host through rch, on the same command path. Never GitHub Actions (R3X review, AR04) |
| OPEN-SUB-170 | operator | M1 (months 2–6), before BD-081's first worker spawn | a default, not a decision | No: the worker and every child-process kernel wait for OPEN-SUB-100, and their gates stay Unavailable (§46.1) |
| OPEN-WK-01 | operator | Month 6 onward | a default, not a decision | The union of all three families' conditions (G-WK-02); 50 commits per 30 days as an unvalidated start |
| OPEN-DATA-01 | data lead | Month 1 (MVC-0 freeze) | a default, not a decision | ThermoML bulk XML is T-QUARANTINE; commit locators, plus SHA-256 digests of bytes obtained under a granted Obtain; fetch-at-test and bounded T-FACTS (≤ 32 claims per source) only for a release whose §33.7 RightsRecord grants Obtain, Retain and Compute or carries a counsel-signed FactsOnly basis, otherwise denied under OPEN-DATA-90's default (R7 review) |
| OPEN-DATA-02 | data lead | Month 2 | a default, not a decision | T-QUARANTINE; excluded from MVC-0 |
| OPEN-DATA-13 | data lead | M0 (months 0–2) | a default, not a decision | Refuse any element without a provenance row |
| OPEN-DATA-12 | data lead | Month 2; tripwire month 4 | a default, not a decision | F-E2 unscored; the thermal half of G-WEDGE-01 rests on synthetic oracles and seed-v1 anchors |
| OPEN-DATA-11 | data lead | Month 2; branch month 3 | a default, not a decision | Network rungs make no value claim; branch at month 3: series → build rungs with K1; lab → timed to the batch; neither → no new physics crate beyond the month-6 row whose scoped evidence depends on the series; a row with its own eligible data opens by BD-123's scoped record (§54.0 rule 7; G-VV-101) |
| OPEN-DATA-14 | data lead | M1 (months 2–6) | a default, not a decision | PI1070 for ρ, c_p and k only, Computed-MD, pinned to a commit |
| OPEN-DATA-15 | data lead | Before each pack ships | a default, not a decision | Quarantine on doubt; dataset-level T-OPEN only after the lineage audit (R007) |
| OPEN-DATA-90 | data lead | Month 1; blocks any ungranted use of these sources | a default, not a decision | Deny every purpose lacking a release-specific recorded basis or an explicit expiring ProvisionalGrant (scope, evidence, expiry, reviewers); NIST SRD/ThermoML releases with RightsBasis::Unknown stay denied for compute/validate/commercial/redistribution while metadata discovery and planning proceed where permitted; CC BY-NC-ND 4.0 packs keep only their documented non-commercial licence grants |
| OPEN-DATA-91 | data lead | KILL-SUB-05 (month 6) | a default, not a decision | Each affected pack's export waits; local use, sealing and journeys proceed; legacy consumers get only a declared downgraded view |
| OPEN-DATA-93 | data lead | Month 9, before MVC-2 acquisition | a default, not a decision | Native record only; export mappings wait |
| OPEN-ID-06 | operator | M0 (months 0–2); closed_by: ADR-006, confirmed at the atlas freeze (commit 86900f3: registries/schedule.toml keeps fchem-specimen (M0 (months 0–2)) and fchem-durability (M2 (months 6–12)) on rows separate from fchem-registry) | a decision: ADR-006 | Separate crates (ADR-006) |
| OPEN-RUNG-14 | operator | Month 9 (G-RUNG-13) | a default, not a decision | No rung classified Rank or Absolute without matched evidence |
| OPEN-RUNG-02 | operator | Before W3 (≥ M3 (months 12–18)) | a default, not a decision | Charged-FF slots Prior only, discrepancy +∞; SR3 starts with nonpolar united-atom systems |
| OPEN-RUNG-03 | operator | M2 (months 6–12) | a default, not a decision | ν_e and w_sol as a ModelBracket (ideal, kinetic MC); Rank-only |
| OPEN-RUNG-04 | operator | M2 (months 6–12) | a default, not a decision | Universal constants Prior only; transition-region E′(1 Hz) verdicts Indeterminate without an in-family master curve |
| OPEN-RUNG-05 | operator | Week 1–month 2 | a default, not a decision | Plan on the reference figures, labelled projected |
| OPEN-RUNG-06 | operator | M2 (months 6–12) | a default, not a decision | Excluded; low-airflow foams flagged outside the SR2 cellular rung's domain |
| OPEN-RUNG-09 | operator | M2 (months 6–12) | a default, not a decision | fchem-rung-meso local implementation, never an fs-material edit |
| OPEN-RUNG-15 | operator | M1 (months 2–6) | a default, not a decision | Enumerated primitives plus depth-bounded recursion; unknown tokens refused (FCHEM-IO-SMARTS-UNSUPPORTED) |
| OPEN-RUNG-16 | operator | ≥ month 12 | a default, not a decision | fchem-rung-mlip dormant; MACE-OFF23 (ASL) weights banned |
| OPEN-RUNG-17 | operator | Month 2; closed_by: ADR-122 | a decision: ADR-122 | ADR-016.8 (§44.3): the off-graph probe probes/w7-md-pilot/, which nothing depends on and which expires at the month-12 K2 decision; until the operator confirms, only the timing half runs (the X-B2-1 kernel receipt): probe engine code and unit/liveness tests (BD-119, BD-402) may land inside probes/w7-md-pilot/, while production NVT/NPT density runs (BD-120) and any W7 descriptor are withheld until confirmation (beads R1); an item still unconfirmed at G-RUNG-07's month-6 end records KILL-RUNG-04 UNMEASURED-KILLED, status OperationallyBlocked (BD-120; beads R2) |
| OPEN-DUR-01 | operator | M2 (months 6–12) | a default, not a decision | All three state variables (water uptake, irreversible scission, a migrant species inventory with a per-transition ledger; §39.2, R3X review, S05) from the first schema; build moisture first via MR46 machinery (engineering order only); no mechanism ranking before marker evidence |
| OPEN-ID-02 | operator | M2 (months 6–12) | a default, not a decision | Separate keys per standard family (compression_set_iso815_1, _iso7214, _iso1856, _astm_d3574_d), each with a mandatory basis axis and basis_known [0,0]; basis conversion within one key only; never pooled |
| OPEN-CLM-01 | operator / reviewer | Before any ER-V attempt (M4 (months 18–24)) | a default, not a decision | K-OBS and K-PROMO deny-all: no Validated and no L4 until one exists (§7.1) |
| OPEN-GYM-01 | operator | M1 (months 2–6) | a default, not a decision | standard_ref.relation = InspiredBy; nothing says "conformant" (FCHEM-PROT-CONFORMANCE-UNPINNED, alias FCHEM-REF-104) |
| OPEN-GYM-02 | operator | M1 (months 2–6) | a default, not a decision | The owner only; neither verb over MCP |
| OPEN-GYM-03 | operator | M2 (months 6–12) | a default, not a decision | Each medium a named card with a composition; no claim about real skin oil |
| OPEN-GYM-04 | operator | M2 (months 6–12) | a default, not a decision | Physical observables only (G′, friction, contact temperature, heat flux); no psychophysical claim |
| OPEN-GYM-05 | operator | M2 (months 6–12) | a default, not a decision | B4's representation edit types; no contrast across edit classes |
| OPEN-GYM-06 | operator | M2 (months 6–12) | a default, not a decision | 25% of each requirement box's grid density as sealed interior points; one reserved model-form variant per law family; no model-robust label until one exists |
| OPEN-GYM-07 | operator | M2 (months 6–12) | a default, not a decision | JSON over a local socket, one copy per call, charged to the receipt |
| OPEN-GYM-08 | operator | M2 (months 6–12) | a default, not a decision | Declared grid plus sealed points in confirmation; no continuous-box claim without an fs-ivl enclosure |
| OPEN-GYM-09 | operator | When data exist (BET-10) | a default, not a decision | G′ is a covariate on every tack-relevant verdict and may appear in a view labelled "Rank screen, unvalidated"; it never removes a candidate and never accepts; acceptance needs probe tack (G-DUR-01) |
| OPEN-VV-01 | operator / reviewer | M0 (months 0–2); closed_by: ADR-001…014, at the atlas freeze (commit 86900f3: registries/schedule.toml encodes §44.2–§44.3's one crate map, and cargo xtask check-schedule (G-SUB-05) passes on it) | a decision: ADR-001 | Closed in substance by R1 (ADR-001…014); formally closes at atlas freeze (BD-017's registries/schedule.toml commit; beads D1) |
| OPEN-VV-02 | operator / reviewer | M1 (months 2–6) | a default, not a decision | Hand-derived MMS forcing plus a discrete-residual self-check; no symbolic generation in CI |
| OPEN-VV-03 | operator / reviewer | M1 (months 2–6) | a default, not a decision | CG2 rows lint-only; no CitationReceipt minted |
| OPEN-VV-04 | operator / reviewer | M3 (months 12–18) | a default, not a decision | Registry one-host with the worker count stated; fast-mode for any claim needing worker invariance |
| OPEN-VV-05 | operator / reviewer | Week 1 | a default, not a decision | fs-mms and the other dev-dependencies admitted only after G-SUB-01 |
| OPEN-VV-06 | operator / reviewer | M0 (months 0–2) | a default, not a decision | chem-v1.tsv enforces ≥ 25% mechanically; stricter cohort rules apply on top |
| OPEN-VV-07 | operator / reviewer | M1 (months 2–6) | a default, not a decision | Protocol fixtures InspiredBy (as OPEN-GYM-01) |
| OPEN-VV-08 | operator / reviewer | M0 (months 0–2) | a default, not a decision | Calibrated at M0 between honest and planted residuals, recorded in the ratchet |
| OPEN-VV-09 | operator / reviewer | M1 (months 2–6) | a default, not a decision | CG4 claims limited to the fed 12 |
| OPEN-VV-10 | operator / reviewer | M1 (months 2–6) | a default, not a decision | claim_class: "none" for ordinal and contrast rows and for the proposition kinds §48.12 matches to no class only (R6X review, R01); the kind's local floor, the exactness floor and declared scope gates; permitted_uses ⊆ {SeedPrior, Rank}, a definitional quantity's K-VER ThresholdGrant (GR-7) excepted |
| OPEN-VV-11 | operator / reviewer | M0 (months 0–2) | a default, not a decision | Consume as dev-dependencies after G-SUB-01; if disallowed, lift with provenance (about five small crates) |
| OPEN-VV-12 | operator / reviewer | Week 1 | a default, not a decision | Every CI job within one envelope; 64 core-hours is a sum of independent jobs; no restart-chain relation runs |
| OPEN-PORT-01 | operator | Month 6 | a default, not a decision | ≤ 3 active research lanes while G-WEDGE-02 is red (KILL-WEDGE-06); never count an upstream slot; a program-owned portfolio file modelled on FrankenSim's |
| OPEN-PORT-100 | operator | Week 2; recalibrated at each phase review | a default, not a decision | The base scenario takes the stress scenario's inputs, so every reported date and §54.0 rule 8's feasibility test use them: high effort, every OPEN at its fail-closed default, no lab, no second ISA host, no qualified Linux runner (so the worker gates are Unavailable and M1 exits in its fail-closed worker form, §46.1; R4 review) |
| OPEN-WEDGE-08 | operator | Month 2; closed_by: ADR-123 (operator half; OPEN-OWN-09 stays open with owner) | a decision: ADR-123 | The worker-free journey from month 1; J0-touch at the later of G-WEDGE-00 and G-WK-00 (ADR-016.10) and by month 6; the coating refusal journey on the same contract from the first claim crate |
| OPEN-WEDGE-09 | operator | Month 24 | a default, not a decision | Forecast performance grants no DUR rung above DUR1; DUR2 exposure-bounded comparisons keep their own §9.2 evidence |
| OPEN-SUB-04 | operator | Month 6 onward (G-WK-02) | a default, not a decision | The D-011 union; 50 commits per 30 days as an unvalidated start |
| OPEN-SUB-05 | operator | §46.3 (KILL-SUB-03) | a default, not a decision | Answered per host class by ADR-100 (§46.6): a cgroup v2 boundary on linux-cgroup2 (OPEN-SUB-100); on macos-dev, cooperative containment plus a sampled-RSS watchdog at TARGET 14 GiB, which is detection, never a hard cap, so every job not bounded by construction, the worker included, refuses there (§46.1; R3X review, AR01) |
| OPEN-SUB-06 | operator | §45.2 | a default, not a decision | Refuse with FCHEM-NUM-OVERFLOW; no bigints |
| OPEN-SUB-07 | operator | §47.1 | a default, not a decision | A module in fchem-elements; a new crate only via OPEN-OWN-09 |
| OPEN-SUB-08 | operator | §41.3 | a default, not a decision | Not admitted without a named consumer |
| OPEN-SUB-09 | operator | §46 | a default, not a decision | No GPU until the owner says whether "8 cores" covers it |
| OPEN-SUB-10 | operator | Before distribution | a default, not a decision | As OPEN-OWN-13 |
| OPEN-DATA-03 | data lead | §10.6 | a default, not a decision | Registered dependence blocks per §10.4 (one primary-reference lineage is never split across blocks); design effect for planning only |
| OPEN-DATA-04 | data lead | §10.6; G-DATA-70 | a default, not a decision | Every assigned unit retained; early failures resolve at once; withdrawals reported and carried as partial-identification bounds; complete-case scores labelled "conditional on ascertainment"; IPCW only under a registered ascertainment model and positivity conditions with UncappedIpcw, CappedIpcw (tilted target or valid bias bound) and RestrictedPopulation kept separate (R3X review, EP-13; R6X review, ED-02) |
| OPEN-DATA-05 | data lead | MVC-0 freeze | a default, not a decision | Pin 15210035 by md5; a newer record enters only as a new pin after a row diff |
| OPEN-DATA-06 | data lead | §32.10 | a default, not a decision | No staging PRs; eligibility computed only |
| OPEN-DATA-07 | data lead | §33.6 | a default, not a decision | Keep the cap |
| OPEN-DATA-09 | data lead | KILL-CLM-02 (month 18) | a default, not a decision | No ER-V score without one |
| OPEN-DATA-10 | data lead | Week 1; G-DATA-05, G-ID-02; closed_by: ADR-127 | a decision: ADR-127 | fchem-pack compiles alone, and reads the four seed-v1 Tg packs' declared properties.tsv subset directly into NormalizedPack::new so G-ID-02 can run; packs flagged parity-unverified; G-DATA-05 red; none staged upstream (R2 review) |
| OPEN-ID-01 | operator | §8.7 | a default, not a decision | None; heating_rate is mandatory and a query without it refuses |
| OPEN-ID-03 | operator | §8.7 | a default, not a decision | Local method-named keys |
| OPEN-ID-04 | operator | G-ID-04 | a default, not a decision | Same-lab scope only, through a complete same-lab MeasurementModel; cross-lab ER-V refuses until a between-lab component is identified; ER-E1 reports a declared bracket and its sensitivity (R3X review, EP-11) |
| OPEN-ID-05 | operator | §8.7 | a default, not a decision | Legacy DMA key, dma_convention_known [0,0]; candidate target tg_dma_storage_onset; never an anchor while unstated |
| OPEN-CLM-02 | operator / reviewer | G-CLM-05, G-CLM-80 | a default, not a decision | FWER by Bonferroni over CP tests (valid under any dependence); e-BH only for labelled exploratory FDR lists |
| OPEN-CLM-03 | operator / reviewer | M0 (months 0–2) | a default, not a decision | D-005 with in-memory recomputation receipts; a strict ADR-004 reading defers K-VER to the M1 receipts-only fchem-ledger (ADR-016.5) |
| OPEN-CLM-04 | operator / reviewer | §6.9 | a default, not a decision | ER-V regimes on untyped SI box axes plus exact categorical joins; L4 corpus refs resolve against fchem-vv's fs-vvreg datasets |
| OPEN-CLM-05 | operator / reviewer | G-CLM-05 | a default, not a decision | 0.8 (C132) |
| OPEN-CLM-06 | operator / reviewer | §0.3 | a default, not a decision | Use AN-### locally; §0.3 adds it |
| OPEN-CLM-70 | operator / reviewer | Month 18 (M3 exit); before the first K-PROMO attempt | a default, not a decision | None registered; optimizer picks need prospective selected-candidate confirmation (§27.3) or print "exploratory: selection not covered" |
| OPEN-CLM-80 | operator / reviewer | Month 12 (M2; BD-159) | a default, not a decision | ε = the nominal miss rate; α_r = α/[r(r+1)] per fresh start or successive maturity cohort (R7 review); the betting variant |
| OPEN-DUR-80 | operator | Reviewed at the G-WEDGE-05 exit (month 30) | a default, not a decision | No route: lifetime requests refuse as qualified claims and are expressible only as a ConditionalPrognosis |
| OPEN-GYM-80 | operator | Month 12 (M2 exit) | a default, not a decision | Seeded PRNG with the seed's hash committed in the seal and revealed after acquisition; no external witness |
| OPEN-DUR-02 | operator | M2 (months 6–12) | a default, not a decision | No local rate-law algebra |
| OPEN-DUR-03 | operator | §9.8 | a default, not a decision | Bounds only; Indeterminate |
| OPEN-DUR-04 | operator | §9.8 | a default, not a decision | They may add flags, never clear one |
| OPEN-DUR-05 | operator | §9.8 | a default, not a decision | A planted-defect fixture only, never a PU prior |
| OPEN-RUNG-01 | operator | Months 2–6 (G-RUNG-07) | a default, not a decision | TraPPE dev-only fixtures; OpenFF Sage if shipping is needed |
| OPEN-RUNG-07 | operator | §19.3 | a default, not a decision | No local FH phase-equilibrium solve; χ from δ as a Rank screen only; partition coefficients from measurement or refused |
| OPEN-RUNG-08 | operator | §17.7 | a default, not a decision | CPU only |
| OPEN-RUNG-10 | operator | §15.4; month 12 for SRP | a default, not a decision | Declared input with interval; no cure-kinetics prediction. From M2 SRP's route prediction competes for the slot, on measured cure trajectories (§20A; OPEN-OWN-40), and replaces the declared interval only after G-RUNG-40 and G-RUNG-06 |
| OPEN-RUNG-11 | operator | §14 | a default, not a decision | No scraped textbook table is bundled; users may load local packs; every transcription passes the two-source rule (G-VV-CGO-03); Joback table rights take the same default |
| OPEN-RUNG-12 | operator | §17.7 | a default, not a decision | Descriptor only |
| OPEN-RUNG-13 | operator | §18 | a default, not a decision | X3's ≤ 2 active lanes before month 24, the stricter value |
| OPEN-RUNG-50 | operator | M2 exit, month 12 (BD-180); blocks absolute J-B uptake claims | a default, not a decision | ψ_mix only through fchem-thermo-bridge (UA-08 extended) or a measured card; ψ_network and the scalar free/constrained equilibrium local in fchem-rung-meso; no coupled transport–deformation claim; no absolute swelling or uptake claim before G-RUNG-50 |
| OPEN-GYM-10 | operator | §26.2 | a default, not a decision | JSON only until it round-trips with identical semantics |
| OPEN-GYM-11 | operator | §25.5 | a default, not a decision | An unsourced rule is not admitted |
| OPEN-GYM-12 | operator | §27.3 | a default, not a decision | A Shadow world may not share a law card with the candidate chain |
| OPEN-GYM-13 | operator | §25.3 | a default, not a decision | forall-tol not evaluated; "robust-satisfied" never printed |
| OPEN-WEDGE-01 | operator | Month 2 | a default, not a decision | Network stages Absent until the crate's row; decided by ADR-016.3 (§44.3) |
| OPEN-WEDGE-02 | operator | §38.9 | a default, not a decision | Authored semi-infinite analog declared on the card; outputs labelled "skin-analog"; no comfort or perception claim |
| OPEN-WEDGE-03 | operator | §38.9 | a default, not a decision | Report Q(t) and time to exhaustion over a declared flux grid, each flux capped where it would need the contact surface above the skin-analog temperature (conduction limit from the enthalpy solver at the declared initial temperature field, verified by GF-11 and GF-54; R3X review, S06); no verdict |
| OPEN-WEDGE-04 | operator | KILL-RUNG-08 | a default, not a decision | Only with a measured in-band DMA trace showing the plateau |
| OPEN-WEDGE-05 | operator | §39.13 | a default, not a decision | Every verdict labelled "instrumental tack"; a panel endpoint is a separate owner requirement |
| OPEN-WEDGE-06 | operator | §37.8 | a default, not a decision | None adopted; §37.6 stays illustrative |
| OPEN-WEDGE-07 | operator | §38.9 (PROT-CS-03) | a default, not a decision | Humidity-dependent viscoelastic outputs refused; not built before dry-against-humid data exist |
| OPEN-RUNG-40 | operator | Month 12; blocks the M3 1-D row | a default, not a decision | 0-D only: a foam route outside the adiabatic-core domain, or a film reduction outside its own balance criterion (INV-RUNG-491), refuses FCHEM-RUNG-PROCESS-SPATIAL |
| OPEN-DATA-40 | data lead | Month 9; blocks G-RUNG-40 | a default, not a decision | G-RUNG-40 unscored; G-RUNG-140 and G-GYM-40 arm (r) unmeasured; SRP slots SeedPrior; KILL-RUNG-40 UNMEASURED-KILLED at its date |
| OPEN-SUB-40 | operator | M3 entry (month 12) | a default, not a decision | (a): no renderer and no Cargo edge |
| OPEN-RUNG-60 | operator | M4 exit (month 24); blocks a single-variant recharge claim | a default, not a decision | Carry both variants; every recharge claim takes their envelope |
| OPEN-DATA-750 | data lead | Month 6 (before MVC-0 seal) | a default, not a decision | Any source with an unresolved two-key disagreement, or a resolved disagreement exceeding the quantity's stated measurement uncertainty, is dropped from evidence until registered in registries/curation-thresholds.toml |
| OPEN-OWN-01 | owner | Week 1; closed_by: ADR-120 | a decision: ADR-120 | Nothing builds; planning, data searches, the licence survey and upstream asks proceed |
| OPEN-OWN-02 | owner | Week 1; at the latest month 2; closed_by: ADR-124 | a default, not a decision (ADR-124 records it) | Binding; a cap in fchem-runtime, hard only through a qualified host class's OS boundary (§46.6; ADR-100); retries and resumes charged cumulatively; no executed chained campaigns: campaigns are designed, refuse FCHEM-SUB-CAMPAIGN-UNAPPROVED and offer only a dry-run feasibility report (§46.8; ADR-102) |
| OPEN-OWN-03 | owner | Month 2 (G-WEDGE-00); closed_by: ADR-124 | a default, not a decision (ADR-124 records it) | A local sealed data/chemdb, a destination-agnostic emitter (ADR-019) and a replicated licence gate (C022); nothing under frankensim/data/matdb/ (NL-03) |
| OPEN-OWN-04 | owner | Requested week 1; latest month 6; closed_by: ADR-126 | a default, not a decision (ADR-126 records it) | ADR-018 (below) |
| OPEN-OWN-05 | owner | Month 6; closed_by: ADR-126 | a default, not a decision (ADR-126 records it) | Score both, labelled separately; neither is called "cooling" (J0-touch) |
| OPEN-OWN-06 | owner | Month 3; closed_by: ADR-126 | a default, not a decision (ADR-126 records it) | Accept the ceiling; wet-lab spend zero; the highest honest rung is "Estimated, benchmark-scored" (C121) |
| OPEN-OWN-07 | owner | Month 2; closed_by: ADR-124 | a default, not a decision (ADR-124 records it) | The MOR weighting |
| OPEN-OWN-08 | owner | Horizon by month 6, with OPEN-OWN-06; for the optional DUR4 scope, funding, design and enrollment by month 36 − H (month 0 for H = 36); closed_by: ADR-126 | a default, not a decision (ADR-126 records it) | No DUR4 claim within the plan |
| OPEN-OWN-09 | owner | Month 2, before any crate beyond the month-2 list; closed_by: ADR-124 | a default, not a decision (ADR-124 records it) | ADR-016: separate crates, dependency-closed, with KILL-PORT-02 and the 14-day freeze (the meta default preferred merges; ADR-016 binds) |
| OPEN-OWN-10 | owner | Month 6; closed_by: ADR-126 | a default, not a decision (ADR-126 records it) | Ester, ether and polycarbonate as separate families (no cross-family pooling, §28A A09; beads R2); all PCM chains carried |
| OPEN-OWN-11 | owner | Month 6 (the first J-A/J-B task files); closed_by: ADR-126 | a default, not a decision (ADR-126 records it) | Conditioned endpoints with bounds; verdicts Indeterminate; no conformance verdict |
| OPEN-OWN-12 | owner | Month 6; closed_by: ADR-126 | a default, not a decision (ADR-126 records it) | No qualified claim or DurabilityForecast below the lowest tested temperature; regime-bounded comparisons and a conforming ConditionalPrognosis only (INV-DUR-02) |
| OPEN-OWN-13 | owner | (c), (d), (e), (f) month 1 (MVC-0 freeze; closed_by: ADR-124); (b) month 6, before any external sharing (closed_by: ADR-126); (a) before the W7 parameters leave dev-only, and recorded at the month-12 K2 decision in any case (remains open) | a default, not a decision (ADR-124 records it) | TraPPE only as dev-only fixtures, never shipped; OpenFF Sage (CC-BY-4.0 per B7; its fit for n-alkane PCM liquids [U]) as the shippable alternative; internal use only under the rider, with open packs kept apart from rider-licensed code; T-FACTS tables quarantined; PI1070 for ρ, c_p and k only; PolyMetriX at dataset-level T-OPEN with the lineage audit; (f) deny every purpose lacking a release-specific recorded basis or an explicit expiring ProvisionalGrant (§33.7; NIST SRD/ThermoML with RightsBasis::Unknown stay denied for compute/validate while metadata planning proceeds where permitted; CC BY-NC-ND 4.0 keeps only its documented non-commercial licence grants) |
| OPEN-OWN-14 | owner | Filed week 1; answer by month 6, before the M2 coating-kinetics work; closed_by: ADR-126 | a default, not a decision (ADR-126 records it) | No local rate-law algebra (ADR-010); mechanism claims only as MechanismDiscrimination or Ordinal from measured rates; time integration at L3 in the worker, except lumped process balances in fchem-process (ADR-040); fchem-laws adapters, with LawNode only where a ConstitutiveGraph consumer exists (ADR-011); local method keys that re-key losslessly; NL-01/05/08 in place of UA-01 |
| OPEN-OWN-40 | owner | Month 9 | a default, not a decision | (c): CureTrajectory cards inside their box; other forms refuse FCHEM-RUNG-PROCESS-RATE-FORM |
| OPEN-OWN-41 | owner | Month 18 | a default, not a decision | No study; instrumental claims only (NONGOAL-07 as amended) |
| OPEN-OWN-42 | owner | Month 18 | a default, not a decision | None issued; route programs stay NoClaim records |
| OPEN-OWN-43 | owner | Month 18 | a default, not a decision | Cost reported as an unweighted axis; no economic objective |
| OPEN-OWN-100 | owner | Month 6, before any confirmation lane records a blinded result; closed_by: ADR-126 | a default, not a decision (ADR-126 records it) | Cooperative agents: verb-level capability policy at fchemd, described as an accidental-misuse barrier; every confirmation record labelled custody: cooperative; no claim, gate or score asserts custody against the run principal |

## What stops the exit

- G-SUB-103: no record of it in docs/delivery
- BD-063 is open
- BD-068 is open
- BD-069 is open
- BD-074 is open
- BD-603 is open

