# Expected outcomes for fixture journey J-Z-01

At M0: `origin-class` is `Evaluated` (green), `pack-role-check` is `Refused(FCHEM-DATA-ROLE-DESTINATION)` (green, the
file allows it), `verdict` is `Absent` (neither). `crates_exercised` is `{fchem-claim, fchem-packs}`. The e2e test
(`xtask/tests/journey_e2e.rs`) asserts these against the receipt the runner writes.
