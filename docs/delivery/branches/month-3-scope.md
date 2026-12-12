# Month 3 scope if the PU series is unavailable

BD-123.02 • D-003 scenario 3 • [Search and lab inputs](month-3-inputs.md)

At `bef5d05652e1f881766eaa8dcaab3e4a2d953012`, the real `plan/spec/` query reached three beads,
BD-153, BD-155 and BD-171. These are the only work items that depend on the missing series. The other
15 affected records require requalification. The query left 255 beads unaffected by this event.
Every seed resolved. No row uses the §56.5 widest manifest.

| M2 work | Effect of removing DS-PU-SERIES | Independent inputs and limits |
|---|---|---|
| PU network extension | Gate kinetic Monte Carlo (BD-153), the K1 comparison (BD-155) and scored J-B-04 screening (BD-171). | Keep the M1 closed forms. BD-177 can exercise J-B-04 tooling only. Missing measurements give no verdict on efficacy. |
| Thermodynamic bridge (BD-144) | Keep eligible. | The bridge uses its own phase data and adapter checks. |
| Mesoscale PCM and recharge (BD-145, BD-400, BD-169) | Keep eligible. | Use the supercooling fixture and independently eligible thermal data. The PCM search candidates still need curation. |
| Worker laws (BD-148) | Keep eligible under the separate worker decision. | The worker gate still applies. |
| Coating transport (BD-353, BD-190) | Keep eligible. | Use the mobile-species inventory and diffusion evidence for the relevant species and medium. |
| Durability (BD-146, BD-147, BD-403, BD-404) | Keep eligible. | Endpoint contracts and exposure histories carry their own conditions. |
| Process (BD-302 through BD-305) | Keep its own entry conditions. | Require the bridge, a measured cure trajectory card and the OPEN-DATA-40 search record. |
| Master curves, foam and synthetic priors (BD-165, BD-170, BD-352) | Keep eligible. | Respect each row's data checks. The GF-50 controls support `SeedPrior` only. |

The I/O row still requires a named consumer. The §56.5 freeze variants of BD-176, BD-177, BD-178 and
BD-180 release only their specified edges into gated work. Eligibility here means the PU-series absence
does not block the row. It certifies neither the availability nor the admission of that row's own data.

## Replay

`xtask plan check --consequences dataset:DS-PU-SERIES` ran on RCH and locally. Both exited 0 with
zero compiler findings and identical stdout. The query ignores policy adjacency and resource edges.
The [G-VV-101 record](../gates/G-VV-101.md) covers the planted adjacency leak, single-law overreach
and PD-458 status-map rejection. Its plan specification, propagation code and test are unchanged since
`4d479d9efe620b126ce921049733f5cc4ff016f8`. The selected scenario is
`month3-s3-no-series-no-lab-freeze`. The three-scenario log and selected line are distinct inputs.

| BLAKE3 input | Digest |
|---|---|
| Consequence query stdout | `9458dc8ed091999229b8f3c01b8120dab53ce42352b29c9576c9da1e9931c68c` |
| G-VV-101 record | `e7edfb5b475daf37a1e2ee2afbad3108969ef1f7bc199d0d610cc2157f1cfa0f` |
| [BD-610.10 log](../BD-610/e2e_month3.jsonl) | `4734a6ce79e673730f7806ba56a52223d28802c3c1c5658746c1d4655ea03e78` |
| Selected line including LF | `eb774ef3bf656a4f9548de40d29a38de1f4a1d4f4da55c70f025680050136665` |
