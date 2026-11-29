# Lead notes on the round-1 proposal register (read before Phase B)

The lead checked `planning/beads/R1_PROPOSALS.md` (154 entries; PASS R1P REGISTER DONE) mechanically before
integration. These notes bind the Phase B integrator.

1. **Resolve every bead through `docs/delivery/bead_map.tsv`, never from a `br` id quoted in the register.**
   - Seven quoted ids do not exist: `fc-bd-018-7fq`, `fc-bd-087-23f`, `fc-bd-091-l3z`, `fc-bd-141-c9y8`,
     `fc-bd-182-e54`, `fc-bd-401-6f3` and `fc-bd-600-f1h`. Most sit in the register's closing command block.
   - The real ids are in `bead_map.tsv`, for example BD-600 is `fc-bd-600-898` and BD-018 is `fc-bd-018-wo7`.

2. **The ten proposed edges, tested on a scratch copy of the plan with `check_beads_dag.py`:**

   | Dependent | New dependency | Work packages |
   |---|---|---|
   | BD-091 | BD-087 | WP-19 ← WP-18 |
   | BD-131 | BD-100 | WP-33 ← WP-20 |
   | BD-136 | BD-134 | WP-28 ← WP-11 |
   | BD-300 | BD-452 | WP-40 ← WP-05 |
   | BD-300 | BD-557 | WP-40 ← WP-08 |
   | BD-401 | BD-182 | WP-11 ← WP-01 |
   | BD-555 | BD-039 | WP-34 ← WP-02 |
   | BD-557 | BD-453 | WP-08 ← WP-03 |
   | BD-559 | BD-555 | WP-34 ← WP-34 |
   | BD-600 | BD-018 | WP-27 ← WP-31 |

   What the test found:
   - Every dependency sits above its dependent in table order.
   - With all ten, the §56.1 edge count becomes 684 (674 + 10). Update the §56.1 count, every other place that states
     the edge count, and the §56.1 FACT label's rerun note.
   - The chain-length and SCC sentences are unchanged.
   - Only BD-300's two edges trip the §55.1 draws-on check. WP-40 does not draw on WP-05 or WP-08. Either add those
     draws-on entries to WP-40's §55.1 row, if the dependency is real and the row's wording supports it, or meet the
     need without the edge (preference order 1–2 of the brief). Record which one you chose and why.

3. **Apply edges to the plan and to `br` together.**
   - In the plan, append the dependency to the dependent's Depends-on cell.
   - In `br`, run `br dep add <dependent-br-id> <dependency-br-id>`.
   - Then `import_beads.py verify` must report `VERIFY OK` with 684 edges, and `br dep cycles --json` must return
     count 0.

4. **For Phase C,** in addition to every hunk:
   - the 17 `gemini-only` entries;
   - the three rejections;
   - the entries that change a rule's meaning rather than its wording. An example is R1P-023, which redefines "signed
     `EquivalenceMapping`" as attributed and review-attested, to reconcile it with §47.3's "no long-lived secrets". A
     change of meaning like that may need an OPEN item instead.
