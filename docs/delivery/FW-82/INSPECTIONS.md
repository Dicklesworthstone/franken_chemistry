# What would a dry reading settle?

A coating can exceed a tack limit when wet and clear it after drying. Ask about the same coupons
at both inspections. [The calculator](inspections.py) lists how many could be over the limit at
either inspection, at the end and at both inspections, in that order.

For **how much a reading changed**, [compare two withdrawals](PAIRED_TACK.md).
That example follows one common force zero, both gains and the original area across two
fresh sites. The count below uses its own narrower calibration assumptions.

From the repository root, run this with Python 3.11 or later. It reads the
[example panel](../../../annex/fchem-durability/examples/inputs/tack-panel/panel.exposure)
and the three original withdrawal records. The fourth visit is missing.

```sh
p=annex/fchem-durability/examples/inputs/tack-panel
python3 -IB docs/delivery/FW-82/inspections.py --gain 1 2 --files "$p/panel.exposure" "$p"/*.tack
```

## Which coupons were over the limit?

The example is synthetic. The limit is **strictly over 20 J/m²**. A reading of 20 is clear.
On a 100 mm² site the work per area is the positive part of the force curve integrated over
separation, divided by 0.0001 m². Between samples the force changes linearly. Split a segment
where it crosses zero. The wet and dry visits use distinct sites on the same specimen.

| Coupon | Wet, 10 s | Dry, 20 s |
|---|---|---|
| A | 30–60 J/m², over | 10–20 J/m², clear |
| B | 20–40 J/m², depends on gain | Missing |

Assume **one force gain** multiplies all three nominal values. It ranges from 1 through 2.
Each possible row below describes all three counts under one such gain and one classification
of the missing visit. Both coupons stay in every denominator.

| Gain | B after drying | Ever over | Over at the end | Over at both visits |
|---|---|---:|---:|---:|
| 1 | Clear | 1 | 0 | 0 |
| 1 | Over | 2 | 1 | 0 |
| Above 1 through 2 | Clear | 2 | 0 | 0 |
| Above 1 through 2 | Over | 2 | 1 | 1 |

**Recover B's dry acquisition to settle the final count.** A clear result would also rule out
any coupon being over at both visits. A high result would establish that both coupons exceeded
the limit at least once. If the result from that visit is lost, a new reading at a later time
cannot fill its place. A new panel can address the question prospectively.

To see the remaining possibilities under a proposed answer, try either command. The first uses the
original documents. The second supplies the nominal work directly and conditions on B's wet result.

```sh
python3 -IB docs/delivery/FW-82/inspections.py --gain 1 2 --files "$p/panel.exposure" "$p"/*.tack --if B dry clear
python3 -IB docs/delivery/FW-82/inspections.py --gain 1 2 --seconds 10 20 --limit 20 J/m2 \
  --coupon A 30 10 --coupon B 20 missing --if B wet clear --json
```

With B clear when wet, the only compatible gain is 1. Add `--if B dry over` to see the
single remaining triple `(2, 1, 0)`. Conditions are hypothetical. They never turn a missing reading
into an observation. A contradiction refuses the request.

## Use your own panel

- **Reduced readings.** Use `--coupon NAME WET DRY` once per coupon. Give the two increasing
  nonnegative times in seconds, and a nonnegative limit followed by `J/m2` for work per original area
  or `Pa` for peak tensile stress. Use `missing` for an unknown classification. A zero is a reading.
  These are hypothetical inputs. Supply numbers as fractions, decimals or integers.
- **Original files.** Use `--files PANEL WITHDRAWAL...` with the
  [existing example format](../../../annex/fchem-durability/examples/README.md). Every planned
  visit needs a distinct acquisition or an explicit missing reason. An acquisition must give its own
  specimen, checkpoint, probe site and exposure protocol. Both inspections must use the same method.
  Record baseline-corrected force in newtons, positive in tension and negative in compression.
  Withdrawal (`.tack`) numbers also accept exact decimal or integer powers of ten (`e`/`E` with
  exponent `-30` through `30`, such as `1.25E-03`); fraction powers, schedules and CLI flags do not.
- **An exported panel.** Give `--panel FILE` or pipe the JSON from the
  [coating_crossing tack-panel command](../../../annex/fchem-durability/src/cli/tack_panel.rs)
  into `--panel -`. This consumes the example's JSON object, including its original documents.
  It recomputes the nominal traces and checks the exported supports, event counts, roster, unit,
  scope and fraction against those documents. This checks consistency. It cannot authenticate the
  files, their origin or the actual calibration.
- **All three modes.** Supply `--gain LOW HIGH` only if the same positive multiplicative correction
  applies to every reading. Its range must include 1. The area is fixed, the baseline offset is zero and
  the separation gain is 1. Use `--gain 1 1` for nominal readings without gain uncertainty. A common
  source name alone cannot establish a common gain. The files must explicitly agree with the stated interval.
- **Limits.** Use at most 16 coupons, two visits, 1 MiB total file input and 2–4,096 samples per withdrawal.
  The horizon must be the second visit. A persistent input event must use the full gap between visits.
  At least one recorded visit is required. Unsupported requests exit 2 with a reason.
- **Trace units.** On `--files` and `--panel`, `inspections.py` checks each withdrawal before counting.
  Separation must be at most 0.5 m, force magnitude at most 500 N, original contact area at most 0.1 m²,
  film thickness at most 0.1 m, debond rate at most 0.5 m/s and temperature at least 100 K. A value outside
  these limits gives exit 2 and `FCHEM-PROT-EXTRACT-UNDEFINED`. Check the original units even if the trace
  passes. For example, enter 2 mm as 0.002 m and 20 mN as 0.02 N. The number 20 would also pass as newtons.
  These limits apply to this two-visit tool. The general
  [Rust panel calculation](../../../annex/fchem-durability/src/tack_panel.rs) handles other panel shapes
  and a wider range of calibrations for its individual event bounds.

## Check the force sign

With `--files` or `--panel`, check that a known pull gives a positive force. A reversed withdrawal
can otherwise look like zero work and zero peak stress. The reader checks each original acquisition
even when the exported supports and counts agree with it.

If no sample is positive, the reader compares the drop from the starting force to the most negative
sample with one tenth of the nominal contact load (contact pressure × original area); at zero
contact pressure any drop triggers this check. If a withdrawal has positive samples, it applies
native `fchem`'s sign screen using at least 1,000 Pa for contact pressure (one tenth of
`max(contact_pressure_pa, 1,000 Pa) × original_area_m2`): when the largest compression exceeds that
threshold, the starting compression is at most one tenth of it, and peak positive tension is at most
half of it, the withdrawal is refused as ambiguous. Either trigger stops the calculation with
`FCHEM-PROT-EXTRACT-UNDEFINED` and identifies the visit. The shared gain does not change this input
check.

For the example at 10,000 Pa on 0.0001 m², the contact load is 1 N. Starting at zero, a dip to
−0.1 N is on the allowed boundary. A dip to −3 N triggers the refusal, and so does that same −3 N
pull preceded by a +0.001 N noise sample, whereas a genuine +3 N pull that dips to −0.5 N on
release still passes. At zero or low contact pressure on 0.0001 m², a trace with a positive sample
allows compression up to −0.01 N before that screen triggers. A probe unloading from −1 N toward
zero can still give a zero reading. In that case the output flags the absence of sampled tension.
This screen cannot detect every sign or baseline error. It never changes the input. If the
instrument uses negative tension, change the sign of every force sample and regenerate any export.
Reduced `--coupon` readings carry no trace to check.

## Reading the output

`--json` keeps the original missing status, each condition, all joint triples and their gain intervals.
For a positive reading *v*, its classification changes just above *limit / v*. The right endpoint
belongs to the clear side of that crossing. The tool splits the gain range at every crossing,
including a singleton if needed at the lower end. For each interval it combines the feasible
three-count contributions of the coupons. The union keeps the shared gain intact. Taking all
combinations of the three marginal ranges would also permit impossible answers, such as
`(1, 0, 1)` in the example.

Each open visit gets two sets of count ranges, conditional on clear and over. An entry in
`decides` means the count is open now and becomes unique under **either** answer.
The calculation allows either classification of each missing reading. It assigns no probabilities.

All conclusions are `Estimated` and limited to the named inspections. They say nothing about
unobserved excursions, continuous persistence, skin perception, adhesion mechanisms, population
risk or years of service. No admission or grants follow.

Run `python3 -IB docs/delivery/FW-82/test_inspections.py -v` to exercise the example,
the export format, the joint counts and the refusal cases.
