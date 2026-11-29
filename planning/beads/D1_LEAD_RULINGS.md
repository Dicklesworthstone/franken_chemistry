# Round D1: lead rulings on decomposition questions

The decomposition agents' "Questions for the lead" (`planning/beads/ROUND_D1*_<agent>.md`) each carry a fail-closed
default. This file records the lead's ruling on each. "Default accepted" means the agent's default governs, and its
children stand as written. A ruling never changes a plan bead's Done-when, acceptance item 1, id, title or edges.

The agents' **Proposals** are plan defects. They are not ruled on here; they go to the D1 proposals cycle after the
round, which runs like the R1 and R2 cycles (register, integration into the plan and `br` together, cross-family
check). Each proposal's default stands in the beads until then.

## cc_d2 (pilot: BD-002, BD-004, BD-020, BD-130)

| Question | Ruling |
|---|---|
| Q-01 bundle authority (BD-004.01) | Default accepted: the owner, in writing, with name and date recorded; missing revisions are `Unavailable` until then. |
| Q-02 sibling clones in the §41.7 record (BD-004.06) | Default accepted: covered, marked "workspace-load input, not a pin". |
| Q-03 the `bead` log field for a child | Default accepted, and now in `DECOMPOSE_BRIEF.md`: the child's own ref. |
| Q-04 bundle and record storage (BD-004.01, .06) | Default accepted: the bundle outside git with path and digest recorded; the record under `docs/delivery/`. |
| Q-05 BLAKE3 in std-only xtask (BD-020.06) | Default accepted: an in-house std-only implementation checked against the published test vectors. |
| Q-06 lock-diff base and bump-PR recognition (BD-020.07) | Default accepted: `--base <rev>` set by CI to bare `main`'s head, failing closed if absent; a bump PR edits `franken-stack.lock` and reconciles every workspace lock in the same change (§41.6 rule 6). |
| Q-07 `adapters/mcp/` in the active workspace set (BD-020.02) | Default accepted: yes, when present. |
| Q-08 the `recharge` code in unadmitted forms (BD-130.07) | Default accepted: the same code in every form, raised at the card boundary; the test accepts any refusal and never `Evaluated`. |
| Q-09 KILL-WEDGE-11's disposition (BD-130.13) | Default accepted: `Unavailable` under no-runner; `OperationallyBlocked` on a G-WK-00 failure or a measured G-WK-01 miss; `Pending` with owner BD-135 in the admitted form. |
| Q-10 the ledger for `contact_heat_integral` (BD-130.05) | Default accepted: ledger (1), total heat in at the contact surface. |
| Q-11 a manifest and deferred-list mismatch (BD-130.12) | Default accepted: report to the manifest's writer and stay open; BD-130 never edits the manifest. |
| Q-12 NULL-2 (BD-130) | Default accepted: out of scope for BD-130; BD-154 joins it at M2. |

Proposals D2P-01 to D2P-07 go to the D1 proposals cycle.

## cc_d1 (pilot: BD-035, BD-036, BD-039)

| Question | Ruling |
|---|---|
| Q-1 `check-substrate` (BD-019) for BD-035 | Default accepted. BD-019 is unrelated to BD-035 in the plan graph (neither ancestor nor descendant, checked), so waiting cannot deadlock. BD-035.03 requires its green log and BD-035 stays open while BD-019 is. P-6 asks the proposals cycle for the edge or the removal. |
| Q-2 evidence infrastructure outside the ancestry (BD-059, `xtask bench`) | Default accepted: gate records in the BD-063/BD-075 form under `docs/delivery/`, a gate cited only once its record exists; `xtask bench` if present at the closing revision, otherwise a std-only bench writing the same fields, with the harness recorded. |
| Q-3 checks owned by non-ancestors (BD-020, BD-026) | Default accepted: run where present at the closing revision, never wait for them; BD-036.03 confirms the FD-20 pin itself with `cargo metadata --locked`. |
| Q-4 malformed API input | Default accepted: a crate-local Rust error; refusal codes come only from §29.6. |
| Q-5 the aromaticity model | Default accepted: one declared model with a stable id and version hashed into every `MoleculeId`, documented in `CONTRACT.md`; the implementer reports the choice. |
| Q-6 activation of shared M0 gates | Default accepted, per D-013. |
| Q-7 the BD-039 run comparison | Default accepted: also exclude the measured `budget.wall_s` and `budget.rss_mib`, keep `budget.cores`. |
| Q-8 the PubChem subset | Default accepted: CID and computed SMILES only, about 20 compounds, operator-retrieved, tier in a committed sidecar. |
| Q-9 the md5 pin check | Default accepted: a std-only md5 checked against RFC 1321's vectors; a mismatch stops the run as `Refused`. |
| Q-10 checkouts without the pinned file | Default accepted: logged `Refused` and never evidence; only an `Evaluated` pin line closes BD-039.05 and BD-039.06. |
| Q-11 smaller defaults | All accepted except one. The `bead` log field holds the child's own ref (cc_d2 Q-03; `DECOMPOSE_BRIEF.md`), not the plan bead's. A polishing round fixes BD-035's, BD-036's and BD-039's children. |

Close-out children are `kind:receipt` (`DECOMPOSE_BRIEF.md`). cc_d1 used `kind:record` (BD-035.03, BD-036.17,
BD-039.06). A polishing round relabels them.

Proposals P-1 to P-6 go to the D1 proposals cycle. P-1 and P-2 are errors in sections the container loses: the
children already carry the corrected text, and the archive keeps the old.

## Coverage closure (`COVERAGE_CLOSURE.md`)

Of the 251 items no bead named, 240 have an owner and 11 are exempt. The lead checked the 11 exemptions: 10 are
summary subsections that name where each of their items is owned, and NONGOAL-03 has no enforcing check in the plan.
All are accepted.

The 19 items needing the lead keep their fail-closed owners, as the table gives them. Several are plan defects and
go to the D1 proposals cycle:
- "atlas freeze" is undefined (OPEN-ID-06, OPEN-VV-01);
- PROT-DSC-03 is missing from BD-088's plan row (§23.3 dates it M1);
- three refusal codes are catalogued but never raised (FCHEM-ID-JOINT-SUPPORT, FCHEM-ID-SOURCE-AMBIGUOUS,
  FCHEM-ID-UNKNOWN-COMPOSITION);
- §36.5 sorption fitting has no owner bead;
- FW-12's items (KILL-DUR-02, J-A-05, TASK-J-A-05-01) have no forward owner if OPEN-OWN-08 keeps a 24-month horizon.

The closure round writes each OWN row into its owner, in the child that delivers it, or as a new child. It also
covers these gaps found outside the 251:
- the ADR-001 to ADR-014 records;
- §11.3's AN-### anomaly records and its refusal-rate monitor (BD-159);
- §17's `tg_md_descriptor` slot.

§33.1 L7486's citation of RISK-17, where the content is RISK-12's, goes to the proposals cycle.

## Lanes and forward agents (batched)

To save tokens, the lead does not rule on these agents' questions one by one. Each fail-closed default stands in the
beads. The D1 proposals cycle reviews every question together with the proposals, and anything it overturns is
fixed then:
- cc_e3, lane 3: 61 beads, all now containers;
- cc_f1: FW-01 to FW-23;
- cc_f2's subagents: FW-24, and FW-26 to FW-32 and FW-35, with their notes copied into its log.

The forward importer skipped three §56.6 rows whose phase is a condition rather than a milestone ("At SRM-QM
entry", "After OPEN-OWN-02 admits campaigns", "Every phase"). They are now FW-47 to FW-49. The existing FW ids were
not renumbered, so FW-37 onward sit one row below their table position.
