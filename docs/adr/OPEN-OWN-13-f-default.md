# OPEN-OWN-13(f) / OPEN-DATA-90 — Default-Governs Statement (BD-550.11)

- **Status:** Default governs (no owner ADR has ruled yet; recorded per §53.0 rule 4 and §54.13 calendar row)
- **Date recorded:** 2026-12-05
- **Owner bead:** BD-550 (`BD-550.11`)
- **Scope:** OPEN-OWN-13(f) (= OPEN-DATA-90) only. OPEN-OWN-13(a) stays with BD-174, (b) with BD-139, and (c)–(e) with BD-071.

## Governing Fail-Closed Default (§33.7, §53.2)

Until an owner ADR with counsel explicitly rules on OPEN-OWN-13(f), the fail-closed default governs every build, evaluation, CI, and curation step without blocking downstream work (§56.0 rule 6):

1. **Default deny:** Every source, record, and derived artefact carries a release-specific, two-curator `RightsRecord` under `data/chemreg/rights/`. Any purpose lacking an active grant on a verified basis or an explicit, unexpired, non-superseded `ProvisionalGrant` refuses with `FCHEM-DATA-RIGHTS-PURPOSE` (INV-DATA-93).
2. **NIST SRD and TRC ThermoML (`nist-srd`):** Releases lacking a counsel-attributed release-specific basis stay on `RightsBasis::Unknown` with empty grants (`T-QUARANTINE`). They remain denied for `Obtain`, `Retain`, `Compute`, `Validate`, `Train`, commercial use, and redistribution, while metadata discovery and acquisition planning proceed where permitted. Noncommercial requests never manufacture a grant from `RightsBasis::Unknown` (PD-446). Documented unrestricted 17 U.S.C. §105 releases outside the SRD Act (`nist-non-srd`) carry their own separate `RightsRecord` with US jurisdiction recorded.
3. **CC BY-NC-ND 4.0 packs (`seed-v1-cc-by-nc-nd-4.0`):** Retain ONLY `NonCommercialOnly` grants for `Compute` and `Validate`, with `attribution` and `no-derivatives` conditions, no commercial use (in-process or otherwise; closes L20), no derivatives, and no redistribution (`T-QUARANTINE`).
4. **Recorded attributions (§47.3, §47.7 rule 4):** Under OPEN-OWN-100's cooperative default, two-curator `signed_by` and `counsel_ref` fields are immutable content-addressed recorded attributions (BLAKE3 integrity, no authenticated identity and no signing keys held by the system) until OPEN-OWN-100 names an external custodian.
