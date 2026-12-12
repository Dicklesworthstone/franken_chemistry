# ADR-128 — Month 3 PU network decision

D-003 · BD-123.03 · 2026-12-12 · §34.2 state 3 · **No eligible series and no funded lab**

The best direct PU series in the supplemental search has six members. Eight are needed, each with
DSC glass transition and a DMA rubbery plateau. The eight derived crosslink densities cannot stand
in for direct plateaux. [ADR-126](ADR-126-month6-open-own-defaults.md) already applies the revocable
OPEN-OWN-06 default under cooperative custody. Lab funding is zero and the ceiling stays
`Estimated`, benchmark-scored. Revisit the scope if eligible measurements or funding arrive.

**BET-05.** The compound falsifier did not fire. The filed searches found zero qualifying PU series
and **one** qualifying PCM DOI. The supplement increases the PCM count to three. Even with the
no-funding decision, the two searches did not both return zero. Neither search establishes the
proposed data coverage. Make no value claim for the network models and keep their outputs at `Prior`.

## Decision by work package

Apply the [row decisions](../delivery/branches/month-3-scope.md) to this branch. Freeze kinetic
Monte Carlo (BD-153), the K1 comparison (BD-155) and scored J-B-04 screening (BD-171). Keep the
M1 closed forms and BD-177 tooling work. Requalify the 15 dependent records. The other 255 beads
keep their own entry gates. This includes the bridge, mesoscale PCM, worker laws, coating transport,
durability, process, master curves, foam and synthetic priors. I/O still requires a named consumer.
The status below describes continuing the scoped programme. It grants no scientific admission.

If the shortage persists at month 6, K1's consequence is `UNMEASURED-KILLED` under E036.
BD-193 owns that checkpoint and its KILL-RUNG-01 record. KILL-DATA-04 requires its own trigger at
that date. No kill is issued here. Missing measurements provide no evidence of a measured miss.

## Scope and status

The following fields mirror [BRANCH-D003-SCOPED](../../plan/spec/branch_conditions.toml) under §54.0 rule 7.

```toml
scope = { hypothesis = "Scoped D-003 data branch when PU series is absent at month 3", operation = "xtask plan check --consequences DS-PU-SERIES", material_family = "crosslinked-pu-coating", observable = "network-gel-and-plateau-properties", domain = "M2-scoped-freeze", intended_use = "scoped-re-dating" }
test_disposition = "Pending"
scientific_conclusion = "Inconclusive"
portfolio_action = "Continue"
```

## Evidence

[BD-123.01](../delivery/branches/month-3-inputs.md) records the supplement hashes and ruling.
The selected scenario is `month3-s3-no-series-no-lab-freeze` from BD-610.10.
Replay with `xtask plan check --consequences dataset:DS-PU-SERIES`.

| Input | BLAKE3 |
|---|---|
| [BD-073 PU report](../delivery/BD-014_CROSSLINKED_PU_SERIES.md) | `a2ef76dd2889f3bdd7e99c189c01d374e8b46ac9c79c8d246d4a32de0acd43f0` |
| [BD-073 PCM report](../delivery/BD-015_PCM_COMPOSITE_DOIS.md) | `2ee05fe8f6a5ddcb00363fefb74dd28f889013e7dcdc9e6a12786ca0a39e2e7e` |
| [G-DATA-17](../delivery/G-DATA-17.toml) | `175e031517282783b9b56e37ad829ad33a3ce621ac71b477be1a1d98faa070c1` |
| [G-DATA-17 branch input](../delivery/G-DATA-17_BRANCH_INPUT.toml) | `c6de805fe51ec17113daa5dd581eb0fb6a206673bf062ed85a810abee0b30262` |
| BD-123.01 inputs | `fc865cfba30cfb6c66302dfdcf935d2e22a197c26baac2ae2c7e5ea3531b355c` |
| BD-123.02 per-row decision | `376b5924f36b995e14c1dd761b499f93a672beb0c05f0c2281587cecf238f38f` |
| Consequence query stdout | `9458dc8ed091999229b8f3c01b8120dab53ce42352b29c9576c9da1e9931c68c` |
