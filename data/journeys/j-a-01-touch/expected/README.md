# Expected Known Answers for J-A-01 (J0-touch)

Known-answer fixtures and labelled extraction traces populated by BD-067 / BD-064 (§37.2, §38.8):
- `GF-02a`: PCM DSC scan integral (240 kJ/kg, relative error <= 1e-9)
- `GF-02b`: Contact temperature (26.5 C at early time, absolute error <= 0.1 K)
- `GF-11`: One-phase Neumann melt front (Ste = 0.10)
- `GF-54`: Two-phase subcooled start with four-ledger closure

## M0 stage outcomes per profile (BD-067.08)

Each profile is its own run and receipt: `cargo xtask journey run J-A-01 --profile <name> --bead BD-067.08`. The
§56.0 lines of both runs (known-answer, then real-anchor) are `transcript.jsonl`; fchem-vv's
`journey_pcm_recipe_transcript` test reruns both profiles and fails on drift.

| Stage | known-answer | real-anchor |
|---|---|---|
| identity (fchem-formulation) | Evaluated: a FormulationId; both synthetic cards resolved under spec_hash, T-OPEN, stated | Failed while data/chemdb does not seal `fchem-matrix-fsri-memory-foam-pad-2022` (BD-056); then Evaluated, the pack T-FACTS, unstated |
| recipe (fchem-formulation, fchem-admit) | Evaluated: w_pcm = 3/10 exact on the mass-fraction basis, Verified through a K-VER admission (policy fingerprint and receipt id) | Failed (not run, 0 attempts) while identity is Failed; once identity resolves, as known-answer |
| latent_budget (fchem-claim) | Evaluated: 60 kJ/kg (60000 J/kg) as a Prior, colour Estimated, upper budget, unscored; the number is withheld (red) while fchem-claims.json has no row for it | Failed (not run, 0 attempts) while identity is Failed; once identity resolves, Evaluated: NoClaim by weakest wins, naming the pack's 8 unstated rows as the flipping unknown; no number |
| worker_request … passport (M1) | Absent, naming the owner crate | Absent |

The known-answer values are synthetic kernel tests, not foam predictions (§38.8).
