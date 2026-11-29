# Pending bead-body fixes for round 2

The Claude re-checks of the round-1 proposal fix pass (`3edf48a`) found no High. They left four small defects, all in
bead bodies. None changes a plan cell, a Done-when or an acceptance item. The polisher whose round-2 partition holds
the bead applies the fix first, before polishing that bead:
- re-read the current text in `br show <id> --json`;
- apply the replacement with `br update`, following `BEADS_BRIEF.md`;
- log the bead's line as "pending fix applied", or "rejected" with the plan text that refutes it.

| Bead | Partition | Source (exact current text and replacement) | Severity | Defect |
|---|---|---|---|---|
| BD-093 | R2_cc_p1 | `R1_PROPOSALS_VERIFY_cc_v2.md`, re-check section, N1 | Medium | The unit test and failure table still assign `FCHEM-GYM-CAPABILITY` to a missing `capabilities` Explicit, against the new Done-when |
| BD-093 | R2_cc_p1 | `R1_PROPOSALS_VERIFY_cc_v2.md`, re-check section, N2 | Low | The body still says "M0/BD-092" |
| BD-160 | R2_cc_p3 | `R1_PROPOSALS_VERIFY_cc_v2.md`, re-check section, N3 | Low | The new custody clause has no test or evidence line |
| BD-551 | R2_agy_p1 | `R1_PROPOSALS_VERIFY_cc_v1.md`, re-check section, R1 | Low | Two lines still mark the isotope refusal code and its source as unknown; §13.1, §29.6 and App. K now name both |

The plan nit from cc_v3's re-check (N1, the §9.7 struct comment at 129 characters) was applied by the lead.
