# G-DATA-90: one joint realization behind every composition

**PASS** at `efee23150905cee65df1b1f833c8335af895c7b0`, 2026-12-19. Owner: `fchem-formulation` (BD-554).

The gate tests **INV-DATA-90**: a realized composition is one joint set of masses that adds up to what was dispensed.
Bounds on single shares are for display only, commanded and weighed masses stay apart, and every basis carries its
expression class and a proof that its total is positive. The decision record is **ADR-090**.

Each arm plants a defect, which the arm must fail, and runs the honest path, which must pass.

| Arm | Bead | Planted defect | Planted test | Honest test |
|---|---|---|---|---|
| (a-joint) | BD-554.06 | independent-marginals: each share drawn from its own bounds, so the shares do not add up to 1 | `g_data_90.rs::arm_a_joint_realizations_close_and_independent_marginals_are_refused` | `g_data_90.rs::arm_a_joint_realizations_close_and_independent_marginals_are_refused` |
| (a-balance) | BD-554.06 | per-ingredient-noise: one balance's scale error applied to each ingredient separately | `g_data_90.rs::arm_a_a_shared_scale_cancels_and_per_ingredient_noise_does_not` | `shared_balance.rs::a_common_scale_leaves_every_fraction_alone_and_an_offset_does_not` |
| (a-command) | BD-554.06 | overwrite-programmed: the balance reading written over the commanded mass | `g_data_90.rs::arm_a_a_reading_written_over_the_command_is_refused` | `g_data_90.rs::arm_a_a_reading_written_over_the_command_is_refused` |
| (b-nonlinear) | BD-554.07 | PD-440: a solver that checks only the corners claims 0 for the maximum of x(1 - x) | `g_data_90.rs::arm_b_pd_440_a_vertex_only_solver_is_refused_on_a_curved_share` | `constrained_ranges.rs::splitting_never_excludes_a_supported_realization` |
| (c-denominator) | BD-554.08 | vanishing-denominator: a finite share of a total that can be zero | `g_data_90.rs::arm_c_a_finite_fraction_over_a_vanishing_total_is_caught` | `constrained_ranges.rs::a_total_that_can_vanish_is_always_refused` |

- **If an arm is red:** Gate stays red; realized-basis claims refuse.
- **Ledger:** ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait).

## What this record covers

| Field | Value |
|---|---|
| Commit | `efee23150905cee65df1b1f833c8335af895c7b0` |
| Execution inputs | `b3:29c8656883356c50b299ab1a4a9af060b6d238f7f887a918a9d2e99b2dcf7e23` |
| Log rows | `docs/delivery/BD-554/realized_efee231.jsonl` (`b3:2afe2327d7939b4eded2a413031fa12c967c6dcf00a3c28f5de6da5b5f8cdd08`) |
| End-to-end log (BD-554.09) | `b3:a0fa9a93d3e34a087c1b7d1a04297bd9f8114337e0b95c7c067f3672d0647edb` |
| Run | an rch worker (Linux x86_64), `-j 2`, within RULE 1.1; 679 tests passed and none failed in the five crates run together |

| Test file | BLAKE3 at that commit |
|---|---|
| `crates/fchem-formulation/tests/constrained_ranges.rs` | `b3:a8a86bd51cf4da08fa7f6e5ae1a63d5a683d92c31537923fcf9ed41487954211` |
| `crates/fchem-formulation/tests/g_data_90.rs` | `b3:ccf835185bb22898237f381460ad75fe598a301e542eb2eb91ad922707d54a25` |
| `crates/fchem-formulation/tests/shared_balance.rs` | `b3:5c369a25b1c8853661825dbfe57377b7cf6d86a939d61ee67ddda9aadbc431cd` |

The record counts for a later revision only while every file the gate reads is unchanged. Check with
`python3 -I docs/delivery/BD-554/check_gate_evidence.py [REVISION]`; any difference leaves the gate PENDING.

It does not show that any real batch was weighed. Every recipe and reading in these tests is illustrative or generated.
