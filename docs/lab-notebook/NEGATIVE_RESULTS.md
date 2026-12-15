# Failed predictions and when to revisit them

These results are **Estimated**. Some failures occurred in simulations and others in comparisons
with published measurements. The last column links to the work that recorded or could resolve
each issue. A closed calculation does not settle an experimental question.

[Notebook](README.md) · [Evidence paths and SHA-256 digests](NEGATIVE_RESULTS.toml)

## Acids and crystals

| Route | What went wrong | Evidence needed to retry | Bead |
|---|---|---|---|
| **Hexanoic acid** · [ACIDS.md](thermal-memory/extension/ACIDS.md) · [acid-checks.json](thermal-memory/extension/acid-checks.json) | The extrapolation missed Bradley by 5.03 K and missed all five WebBook fusion entries by more than 3 K. | Predict the liquid and competing crystal free energies independently, with convergence tight enough to resolve 3 K. | `fc-bd-001-acpag` |
| **Docosanoic acid** · [TRANSFER.md](thermal-memory/extension/TRANSFER.md) · [ACIDS.md](thermal-memory/extension/ACIDS.md) | The forecast missed Bradley by 4.88 K. The WebBook comparison differs from Bradley by 4.05 K. | Establish the specimen, purity and transition behind the low reports and separate solid transitions from fusion before rescoring. | `fc-bd-001-ghp1f` |
| **Short-chain extrapolation** · [CRYSTAL.md](thermal-memory/extension/CRYSTAL.md) | The unrestricted slope missed C8 by 19.93 K. Damping was chosen after that miss. | Lock the domain and extrapolation rule before testing a new shorter series against the same baselines. | `fc-bd-001-t0w3r` |
| **Odd acids** · [TRANSFER.md](thermal-memory/extension/TRANSFER.md) · [transfer-checks.json](thermal-memory/extension/transfer-checks.json) | Damping lost to a straight line on both Bradley and WebBook. | Test separately measured odd-acid transitions with a prespecified comparator and solid identities. | `fc-bd-001-t0w3r` |
| **Paraffins** · [PARAFFINS.md](thermal-memory/extension/PARAFFINS.md) | Only 20 of 31 temperatures fell within 3 K. Both eutectic compositions missed. | Obtain phase-resolved solid compositions and activities on new odd and even pairs before choosing a common lattice. | `fc-bd-001-3hxpf` |
| **Changing only the crystals** · [LATTICES.md](thermal-memory/extension/LATTICES.md) | The separate-crystal model reached 234 of 346 temperatures within 3 K. Adding crystals cannot lower the pure-crystal floor at fixed liquid energy. | Measure liquid activities and coexisting solid compositions at the same temperatures and pressures. | `fc-bd-001-16wyt` |
| **Diacid eutectics** · [ACTIVITY.md](thermal-memory/extension/ACTIVITY.md) | Both models missed the eutectic criterion despite 116 of 121 ideal-liquid interior hits. | Identify the last crystals in the gap between the two adipic and sebacic predictions before selecting either model. | `fc-bd-001-gcasx` |

## Thermal memory

| Route | What went wrong | Evidence needed to retry | Bead |
|---|---|---|---|
| **Shared calibration** · [CONTACT.md](thermal-memory/extension/CONTACT.md) · [phase_witness.py](thermal-memory/extension/phase_witness.py) | One common regular liquid interaction and two bounded pure references cannot meet the assigned branches jointly at the reported temperature widths and nominal compositions. | Measure composition and the final crystal around the conflicting group 19 and 20 rows on the same pressure series. | `fc-bd-001-dxtsz` |
| **Contact delay** · [CONTACT.md](thermal-memory/extension/CONTACT.md) · [challenge.json](thermal-memory/extension/challenge.json) | A pooled pass hid a partially mixed failure. At the limiting interaction the revised load has less than 0.06 K margin. | Measure the opening delay, recover and assay each cell, and compare coded partial, pooled and intact preparations. | `fc-bd-001-f4vl4` |
| **Clear cell as evidence of mixing** · [RESULTS.md](thermal-memory/extension/RESULTS.md) | An unmixed cell that never nucleates can look clear on warming. | Require a cold crystal observation and independently measured cell composition, contrast and hysteresis. | `fc-bd-001-f4vl4` |
| **Pressure extrapolation** · [RESULTS.md](thermal-memory/RESULTS.md) · [CHALLENGE.md](thermal-memory/extension/CHALLENGE.md) | Individual slopes put 76 of 117 temperatures within 3 K and lost to the common slope on pressure shifts. | Test a fixed pressure law against the common slope on separately held pressure series with matching methods. | `fc-bd-001-t0w3r` |
| **Fusion heat** · [RESULTS.md](thermal-memory/RESULTS.md) · [RESULTS.md](thermal-memory/extension/RESULTS.md) | The latent heat estimate was 14.7% high despite a close comparison with the melting endpoint. | Obtain independent matched calorimetry with scan convention, composition, history and sensible heat baseline. | `fc-bd-001-jxys2` |
| **Missing pure properties** · [RESULTS.md](thermal-memory/extension/RESULTS.md) · [cold-scores.json](thermal-memory/extension/cold-scores.json) | The eutectic temperature screen failed. Octanol recovery missed the eutectic by 15.75 K. | Withhold a new family, measure its pure transitions independently and compare measured-input and missing-input predictions. | `fc-bd-001-t0w3r` |

## Cooling and coatings

| Route | What went wrong | Evidence needed to retry | Bead |
|---|---|---|---|
| **Reuse of PW05** · [RESULTS.md](cooling-rate/RESULTS.md) · [study3.jsonl](cooling-rate/study3.jsonl) | The simulated advantage over P05 became a deficit on use three under slow freezing. | Measure freezing kinetics and heat uptake through at least the third use at the stated rest time. | `fc-bd-001-7olb8` |
| **Short rest** · [recovery.json](cooling-rate/recovery.json) · [recovery-ten.json](cooling-rate/recovery-ten.json) | With 60 s rests and 1,200 s freezing, a three-use gain became a fourth-use loss. | Record at least four consecutive matched contacts, including recovery heat and the retained fraction. | `fc-bd-001-7olb8` |
| **Filled face under load** · [COMPRESSION.md](cooling-rate/COMPRESSION.md) · [compression.jsonl](cooling-rate/compression.jsonl) | A first-use advantage reversed on subsequent contacts when surface resistances differed. | Measure both face resistances under load and compare equal-inventory coupons over repeated contacts. | `fc-bd-001-0qgnf` |
| **First probe trace** · [PROBES.md](cooling-rate/PROBES.md) · [probe.jsonl](cooling-rate/probe.jsonl) | Indistinguishable first contacts were compatible with opposite third-use outcomes. | Add both end-of-rest face temperatures with measured sensor uncertainty and test predictions against the third contact. | `fc-bd-001-7mx84` |
| **Coating strength** · [RESULTS.md](coating-mechanics/RESULTS.md) · [comparison.json](coating-mechanics/comparison.json) | Replacement bonds restored connectivity while original strands were lost. Reconnection alone cannot establish strength retention. | Measure strand survival and mechanical response on the same specimen under the complete pulse and recovery history. | `fc-bd-001-jacox` |

## Liquid transfer

| Route | What went wrong | Evidence needed to retry | Bead |
|---|---|---|---|
| **Two coating feeds** · [RESULTS.md](surface/RESULTS.md) · [scores.json](surface/scores.json) | The ideal and group Butler paths both missed the surface tension target. The revised pair used disclosed data. | Test both original paths and the fixed revision on independent tension and density readings across the same feed grid. | `fc-bd-001-5pbxb` |
| **Acoustic source identity** · [RESULTS.md](acoustic/RESULTS.md) · [audit.json](acoustic/audit.json) | Conflicting species assignments and duplicate series prevent treating the selected matches as independent confirmation. | Recover unambiguous sample identities and deduplicate the series before using a match as a control. | `fc-bd-001-yzzdo` |
| **Acoustic timing** · [RESULTS.md](acoustic/RESULTS.md) · [ternary_scores.json](acoustic/ternary_scores.json) | The joint timing and impedance requirement failed on 55 of 66 states in a separate ternary test. | Measure density and sound speed together at independently prepared endpoints and the proposed midpoint. | `fc-bd-001-6kfag` |
| **Ternary correction** · [RESULTS.md](ternary-response/RESULTS.md) · [scores.json](ternary-response/scores.json) | Even with three interior observations only 175 of 225 states met both density and index conditions. | Freeze the correction and its simpler comparator before testing jointly held ternary interiors. | `fc-bd-001-nd6uq` |
| **Optical transfer** · [RESULTS.md](liquid-response/RESULTS.md) · [sparse_scores.json](liquid-response/sparse_scores.json) | Three refractive index misses remained in the cycloalkane study. | Test the same binary calibration against independently held compositions and temperatures with known optical precision. | `fc-bd-001-im6z6` |
