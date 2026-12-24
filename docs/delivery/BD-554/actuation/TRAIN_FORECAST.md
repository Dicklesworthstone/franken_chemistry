# Does a clean first pair survive repeated commands?

BD-554 · fc-bd-001-w55pw · RS-20261224-quiet-muscles · T-020–021 · 24 December 2026 UTC
Base 30adb700 with local Q1–222 exposed. In [Q220](pulse_study.json) the two 4.5 kPa
spectra agree at 10 Hz, but the one-mode law touches four times during the strong
slot. The two-mode law has only 2.73 µm of minimum clearance after cutoff.
Its long time constant is about 159 ms. I have seen the 221-layer, 11-volume
static stress ranges at 100 µm gap, and expect little margin for extra clearance.
I have not run the gap control or more than two consecutive commands in these models.

Keep that geometry, constant split, nominal masses and damping. Send six identical
weak–strong pairs, 12 slots, one unbroken state including the 55 ms rests. Compare
elastic, one and two modes with the Q220 weight of 4.5 kPa. Keep the strong peak
criterion ≥ 1.5 mm separately for **each** strong slot. Require one connected
engagement per command and strictly positive clearance throughout every rest,
starting at 45 ms. No new voltage or thermal assumption. Results are Estimated.

## Q223 · Fixed installation, no resets

1. Expect the elastic control to meet all 12 slots.
2. Expect the two-mode law to lose its initial pass by the third pair.
3. Expect the one-mode law to fail in all six pairs.
4. Expect the two-mode strong peak to drift less than 0.05 mm from first to last.
5. Expect both strong peak and minimum gap in the last two pairs to agree within
   2 µm for each law. This is a check on the simulated interval only.

## Q224 · Change one mounting dimension

Repeat at 120, 150 and 200 µm of initial gap. No retuning. Compare absolute signed
clearance, peak and contact counts on both commands throughout.

1. Expect 120 µm to recover the full two-mode train.
2. Expect 120 µm to leave the one-mode law failing.
3. Expect at least one common gap to work for all three.
4. Expect the two-mode strong peak at 200 µm to clear 1.5 mm every time.
5. Expect one common gap to give at least 10 µm of minimum post-cutoff clearance
   throughout, while meeting every command under all three laws.

## Q225 · Charge the extra gap to the other two tests

Compare the target mechanical stress with the available stress on the same mounting
for static touch and centered grip. Use all Q216 admissible splits and their joint
constraint, as well as the one constant split used throughout this train.
For each target find the largest gap supporting all splits, and the corresponding
limit for the constant split, in 0–400 µm. Check static thresholds by direct
force roots. Keep the dynamic and static conditions separate.

1. Expect the all-split static touch margin at 100 µm to buy less than 50 µm of extra gap.
2. Expect the all-split grip to tolerate at least 150 µm.
3. Expect the constant split to clear both static targets at 150 µm.
4. Expect at least one of the four sampled gaps to pass the train under all three
   loss laws plus both static tests with the constant split.
5. Expect no sampled gap to meet the three train conditions plus both all-split
   static tests.

Fifteen conditions. Reapply the Q219 refinement, event and energy requirements on
all slots and charge the returned energy at the same 95% recovery. Keep exact
decisions and failures, including a failed first pass or a censored upper limit.
The fixture has no attraction, sliding, leakage, noise or thickness scatter. Repeatability
in this exercise cannot establish durability, safe drive, or operation of a real pad.
