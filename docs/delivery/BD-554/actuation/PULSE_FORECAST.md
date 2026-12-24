# Does the same decision survive a pulse?

24 December 2026 UTC · BD-554 · fc-bd-001-w55pw · RS-20261224-quiet-muscles · T-019–021
Base 30adb700 with local Q1–218, the earlier [two-mass test](CAMPAIGN.md#two-mass-model),
the [reported stack sizing comparison](CAMPAIGN.md#stack-sizing)
and the FW-82 relaxation calculations exposed. No results yet from these combined models.
Twenty conditions, **Estimated**. Static passage alone gives no dynamic guarantee.

## Q219 · Changing the law at fixed volume

Transfer the *same* two extreme touch laws and the constant split of Q216 to the
T-020 pulse at 200 layers and 11 units. Also run those three unchanged at 221 layers,
holding volume fixed. Compare the T-020 ideal neo-Hookean case at E = 19 kPa,
141 layers, 8 units with the earlier 1.060 and 1.656 mm. The rate-independent cases
have no attraction. Require a single connected positive spring contact per pulse, no
contact from each cutoff to the next command or end, and at least 1.5 mm on the strong
pulse. Record weak travel separately. No grading of perceptual response.

1. Expect the published simulation control to agree to 0.002 mm on both peaks.
2. Expect the 200-layer low-resistance split to meet the combined criterion.
3. Expect the 200-layer high-resistance split to miss it.
4. Expect all three at 221 layers to meet it.
5. Expect at least one 200-layer dynamic strong peak to differ from its own static
   travel by over 0.1 mm.

## Q220 · Matching a whole complex modulus

Use a superposed passive axial Maxwell response, acting on engineering strain for the
mounted displacement. Use the constant split at 221 layers and 11 units. Compare one
mode at angular frequency times relaxation time equal to one with two positive modes at
0.1 and 10. Match both storage and loss *exactly* at 10 Hz. Single-mode added modulus
K = 1.5, 4.5, 12 and 30 kPa. The equilibrium tensile and compression curves remain fixed.
The linear axial loss added at large strain is a hypothesis. Check the FW-82 coefficients
and retain dissipation and storage in each realization.

1. Expect at least one pair to differ in strong peak by over 0.1 mm.
2. Expect at least one pair to disagree on the combined criterion.
3. Expect the two-mode version to have a smaller strong peak in at least three pairs.
4. Expect both K = 30 kPa versions to miss the criterion.
5. Expect the ratio of internal heat over the two pulses, larger over smaller, to
   exceed two in some pair.

## Q221 · Test the release and the mass assumption

At 221 layers, 11 units and constant split repeat the elastic case and the two
4.5 kPa cases. Change the moving share of stack mass from 1/3 to 1. Also try
1/3 with pad damping reduced from 3 to 1 N s/m. Keep contact and both commands.

1. Predict some secondary contact in the heavy cases.
2. Predict some secondary contact in the low damping cases.
3. Predict at least one post-cutoff touch among these six.
4. Predict one low-damping strong peak more than 5% above its reference.
5. Predict at least one 4.5 kPa treatment to *remove* a failure of the elastic
   case under a common mass and damper.

## Q222 · A second reading and the cost of the command

Use the two spectra at each K. Compare the storage and loss differences at 1, 5, 10,
20 and 100 Hz against independent ±100 Pa half widths on each channel for each of
the two laws. A disjoint channel needs over 200 Pa absolute difference. Rank frequencies
by the larger channel gap. For the 221, 11 nominal-mass, nominal-damper cases compute
the gross, returned and net terminal work, heat in each damper and material, final
storage and source cost at 95% recovery over both pulses.

1. Predict 100 Hz to maximize separation for each K.
2. Predict 20 Hz to give a disjoint channel at every K.
3. Predict the weakest case to be separable at 1 Hz.
4. Predict a source cost change above 10% relative to the one-mode case in some pair.
5. Predict greater internal heating than the pad damper in at least one case.

Use the earlier 20, 5, 20, 55 ms rise, plateau, discharge and rest and a .75 then
1 normalized charge pair. Keep one clock without resetting either mass or any
internal variable. Check event roots, peak and gap extrema, and terminal energy
including the electrical return. Require a second step bound to agree on decisions,
engagement counts, both peaks and clearances within 0.002 mm, and final absolute
energy residual below 10⁻⁷ J. Reject uncertain comparisons. None of these tests
constitutes measured rheology, electrical limits, or evidence about a real gripper.
