# BD-126 & BD-453 Candidate-Bound Gate Evidence (`G-ID-03`, `G-DATA-13`, `G-ID-04`)

- **Candidate Revision:** `83ea7f32a195dd9889f1a4b64aa963cf8003fefb`
- **Date:** `2026-12-20`
- **Outcome:** `PASS` (candidate-bound; any copy or arm bound to another revision or altered input digest reads stale and `PENDING` via `docs/delivery/BD-126/verify_gate_evidence.py`)
- **Ledger Ingestion (D1P-025):** ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait)
- **Fallback if Any Arm Is Red (§8.7, §36, §50.1):** Gate stays red.
- **Machine-Readable Records (`BD-063` form):**
  - `BD-126.08` (`G-ID-03`, `G-DATA-13`, `G-ID-04` lint arm; scope arms open for `BD-453`): `docs/delivery/BD-126/gate_evidence.json` (`b3:32772179cba3051fb72c77e398cd4d5f6239871c32eeccc8a53bb3b3e1feac31`, `execution_input_digest = b3:87dd622a566c78b4b3b639ef89dac560ffe32f67490388699fe042ab35b55e71`, `rch` `rch-worker` `j-30160879672623726`)
  - `BD-453.07` (combined `G-ID-04`: `BD-126.06` lint arm + `BD-453.04`/`.05` four scope arms): `docs/delivery/BD-453/gate_evidence.json` (`b3:8e0dc96083f72f2c6ec73d93150c83b2a1565d2d2daf90b22373e3b3c2069668`, `execution_input_digest = b3:b4ed30bc84f6bd5a135f735da759744cd89ba140bbb947a56103b910eab55afd`, `rch` `rch-worker` `j-30160879672623726` + `j-30160879672623292`)

## `G-ID-03`, `G-DATA-13`, and `G-ID-04` Two-Direction Arms (CGR-06; §48.2; §50.1)

| Gate | Arm | Child | Planted (`FAIL`) | Honest (`PASS`) | Artefact BLAKE3 |
|---|---|---|---|---|---|
| `G-ID-03` | `durability-missing-recovery-time` | `BD-126.04` | `g_id_03::g_id_03_planted_missing_recovery_time_refuses` | `g_id_03::g_id_03_honest_complete_durability_card_passes` | `b3:0f41fc627d569babdada29c1ceab0995ac14e05258957343bf34bbe49338d8de` |
| `G-DATA-13` | `pd549-endpoint-mandatory-axes` | `BD-126.05` | `g_data_13::g_data_13_pd_549_planted_missing_endpoint_axes_refuse` | `g_data_13::g_data_13_honest_complete_endpoint_cards_pass` | `b3:89119616b83ac7eda3bb1380e8c33c3898ea6ecde3d787c005e66c7650f17a01` |
| `G-ID-04` | `lint-arm-declared-section-8-4-components` | `BD-126.06` | `g_id_04_lint::g_id_04_lint_planted_missing_calibration_refuses_lint_and_er_v`, `g_id_04_lint_planted_undecomposed_sigma_r_only_refuses_lint_and_er_v` | `g_id_04_lint::g_id_04_lint_honest_complete_same_lab_budget_passes` | `b3:acd3bf7269cef462aa48bddfb07bbdba63d308a1e035a4f27a32b687c4b25336` |
| `G-ID-04` | `scope-same-lab-vs-arbitrary-lab` | `BD-453.04` | `g_id_04_scope::g_id_04_planted_same_lab_admitting_arbitrary_lab_fails` | `g_id_04_scope::g_id_04_honest_same_lab_admits_same_lab_and_refuses_cross_lab` | `b3:56afc9eee170f252f7b7482d20d2df7f87c11b58df200a618471b1b321597cbe` |
| `G-ID-04` | `sigma-r-decomposition-no-readd` | `BD-453.04` | `g_id_04_scope::g_id_04_planted_sigma_r_readded_to_repeatability_fails` | `g_id_04_scope::g_id_04_honest_sigma_r_decomposes_to_sigma_l_without_readding` | `b3:56afc9eee170f252f7b7482d20d2df7f87c11b58df200a618471b1b321597cbe` |
| `G-ID-04` | `pd175-shared-calibration-floor` | `BD-453.05` | `g_id_04_bracket::g_id_04_planted_pd175_shared_u_cal_averaged_away_fails` | `g_id_04_bracket::g_id_04_honest_shared_u_cal_floors_l_lab_mean_at_1_00_k` | `b3:e6a9adb87e00c4a512e83ad04bd2e3cf8136316eb13e93f4a3bea2816f8873b9` |
| `G-ID-04` | `incomplete-budget-er-v-refusal-er-e1-bracket` | `BD-453.05` | `g_id_04_bracket::g_id_04_planted_incomplete_budget_admitted_for_er_v_fails` | `g_id_04_bracket::g_id_04_honest_incomplete_budget_refuses_er_v_and_brackets_er_e1` | `b3:e6a9adb87e00c4a512e83ad04bd2e3cf8136316eb13e93f4a3bea2816f8873b9` |
