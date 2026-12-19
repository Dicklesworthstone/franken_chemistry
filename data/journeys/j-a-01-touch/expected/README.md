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
| identity (fchem-formulation) | Evaluated: a FormulationId; both synthetic cards resolved under spec_hash, T-OPEN, stated | Refused(FCHEM-DATA-RIGHTS-PURPOSE) while data/chemdb does not seal `fchem-matrix-fsri-memory-foam-pad-2022` and the rights record of its source `fsri-materials` grants no Obtain or Compute (BD-027.31); Failed if it is unsealed for any other reason; then Evaluated, the pack T-FACTS, unstated |
| recipe (fchem-formulation, fchem-admit) | Evaluated: w_pcm = 3/10 exact on the mass-fraction basis, Verified through a K-VER admission (policy fingerprint and receipt id) | Failed (not run, 0 attempts) while identity does not resolve, so the profile is red; then as known-answer |
| latent_budget (fchem-claim) | Evaluated. 3/10 × 200 kJ/kg capsule gives 60000 J/kg composite as an unscored Estimated Prior for full transition. | No attempt while identity does not resolve. Once the named pack resolves, its eight unstated rows imply NoClaim and no number. |
| worker_request … passport (M1) | Absent, naming the owner crate | Absent |

The known-answer values are synthetic kernel tests, not foam predictions (§38.8).
