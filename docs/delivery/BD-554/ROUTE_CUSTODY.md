# Can the predictor see the answers?

[route_custody.py](route_custody.py) rehearses a two-stage release for `fc-bd-001-h3sqd.8`.
The holder, predictor and scorer share one Python process. All new records are **synthetic**.
Every result is `Estimated`, `admitted=false`, `grants=[]`. Real scoring is pending.

Run from this directory with Python 3.11 or later. These commands write only to stdout.

```sh
python3 -IB -Werror route_custody.py --pre-grid
python3 -IB -Werror route_custody.py
python3 -IB -Werror route_custody.py --private | python3 -IB -Werror route_custody.py --verify
python3 -IB -Werror test_route_custody.py
python3 -IB -Werror route_custody.py --real
```

The last command always exits 2 with `FCHEM-GYM-ACQUISITION-UNWITNESSED`. The public commands emit
only the lock hashes, scope and authority fields. The private manifest contains the synthetic identities,
inputs, commitments, forecasts, outcomes, misses, grouped counts and deterministic work counters.
`--verify` compares its bounded stdin byte for byte with the reconstructed private manifest and returns
the public locks on success. Supply only this fixture. Keep any external study or restricted bytes outside Git.

## Release order

1. **Holder intake.** Require exactly the two registered synthetic articles, each with a distinct family,
   publication, preparation, lot, source, unit and assigned aliases. The exposure inventory binds both
   [clearing studies](CLEARING.md#replay), including their source, input and prediction hashes, the
   [notebook forecast registry](../../lab-notebook/FREEZES.toml), and primary and transfer thermal-memory
   source digests. The closed roster also excludes unlisted historical studies, pilots and the selected
   pitch from .28. A new row or device name cannot turn an old pitch into a blind .14 target.
2. **Pre-grid lock.** The predictor uses only the fabricated pure cards to find each minimum.
   The holder commits the protocol, roster, exposure inventory and private grid and outcome pins.
   SHA-256 covers compact sorted-key JSON with a final newline. Prediction and scoring functions have
   separate source hashes. Changing an outcome pin changes the receipts while leaving forecast bytes intact.
3. **Grid release.** The holder checks the first lock. Only unit and integer mole percent of A are accepted.
   Each pair needs three distinct interior points. Sort by registered unit and increasing composition before
   checking the private grid pin. Only coordinates reach the predictor. Phase, branch, publication order,
   source summaries and response-derived ranges are forbidden inputs.
4. **Response-blind lock.** Bind the first digest, canonical coordinates and every prediction and subset flag.
   The holder releases all endpoints together only after this second lock. A release spends all underlying
   groups in the shared in-memory ledger, even on a bad outcome digest. Commit all participating forecasts
   before any release or obtain disjoint units for subsequent tests.
5. **Private scoring.** Recheck both locks, reconcile unit, slot and endpoint, then score once. The two
   entries of each stratum follow roster order. A missing, failed or censored result stays in the attempted
   denominator. An omitted target invalidates the entire release.

| Endpoint | Sealed unit | Prediction deadline | Release authority |
|---|---|---|---|
| Minimum temperature | Binary pair | Before coordinates | Holder after both locks |
| Last crystal | Unit and composition slot | Before any response | Holder after both locks |
| Liquidus temperature | Unit and composition slot | Before any response | Holder after both locks |
| Uptake by 60 s | Whole device | Before any response | Holder after both locks |
| Equilibrium uptake | Whole device | Before any response | Holder after both locks |

## What the rehearsal tests

At nominal 101 kPa the constant-fusion model uses the larger of the two pure-crystal saturation
temperatures. For component mole fraction `z`, it computes `(h + Ω(1-z)²)/(h/Tm - R log z)`.
The ideal and regular branches use fixed Ω of 0 and 500 J/mol. Bisection locates their respective
crossings without a grid. The controls interpolate pure melting points linearly and pick the majority
component, breaking a mole-fraction tie by higher pure melting point. Synthetic version 2 abstains
when both quantities tie or when two crystal branches coincide. This changes the rehearsal code
hash. It leaves the original grid and response pins intact. A phase disagreement or a temperature
spread of at least 15 K selects 3 of 6 grid points. Minima and heat controls appear only in the full panel.
The two heat arms are fixed synthetic control predictions, with positive uptake in J/g of active fill.

Scores sum absolute errors or count wrong phases. Misses exceed 3 K or 1 J/g, or have a wrong label.
For example, the first group's linear control misses the middle point by 16 K. It scores 2 of 3
temperatures because the last is censored. On the second group's two disagreement points, the majority
control misses one phase and the ideal model misses none. These are checks on data handling only.

A release attempt spends the identities fixed at intake before checking authority, time order,
the packet, the method or the outcome pin. A refused submission cannot be repaired and rescored
as fresh. Concurrent calls may accept the release and create its manifest at most once each.

No role is authenticated. The pins provide neither secrecy nor a time witness. The ledger protects sessions
sharing the same set within a process. A new CLI execution is a replay. Work counters describe the bounded
fixture, without certifying host limits. The general baseline runner and inferential scorer belong to .31
and .32. Real transfer requires .33 intake, rights, fresh independently held evidence and a witnessed release
by the acquisition owner `fc-bd-001-jpuut`. No existing forecast is revised or fitted here.
