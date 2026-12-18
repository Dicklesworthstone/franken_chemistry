# Which measurements can see a hidden ternary contribution?

Run `python3 -IB -Werror route_observables.py` for a synthetic table. All energies share
the mole-fraction convention and the same pure reference states at 101 kPa. The bath
is 281.15 K unless specified. The [Gibbs perturbations](route_twins.py) are shifts
relative to one hypothetical reference. They are conditional on a homogeneous liquid.

Write φ = x_M x_T x_C, d = x_M − x_T and s = T/281.15 K. The alternatives are
base, entropy (9000 s φ), heat (10000 (1−s) φ), transverse (−9000 s φ d²) in
J/mol and fast (only the first-minute margin changes). At the issued composition
the illustrative base has a +140 J/mol thymol solid-minus-liquid margin, −1 J/g
mixing enthalpy and −0.1 J/device g gain above a required margin. Fast has +0.3
J/device g. A positive phase margin clears only this one crystal check. Positive
heat means absorption. No relation between enthalpy and the first-minute rate is assumed.

Each row gives the observable, state, units, predictions, additive individual error
and coefficients of common errors on [−1, 1]. Potential readings are relative to
the common reference. Use the trace row only for excess insertion. The full chemical
potential diverges at zero concentration. The temperature row assumes fixed composition.
A real application would have to establish the stated phases, methods and precision.

The binary M reading sees none of these perturbations. Insertion of C at the same
binary state sees +2250 J/mol for the entropy alternative. The equimolar dilution
line misses the transverse contribution. The off-axis difference sees −116.32 J/mol.
Heat changes by +1.5202 J/g for the heat alternative even though every chemical
potential at the cold bath is unchanged.

For each opposite decision, an individual test requires a strict gap between its
two closed bands. For joint observations solve |Δ − A u| ≤ 2e with −2 ≤ u ≤ 2,
where u is the difference between the two feasible calibration vectors. Each vector
applies to the entire bundle. The [exact rational solver](melt_window.py) checks
feasibility for the printed predictions. Null means infeasible in the full_overlap
field. An object supplies a feasible calibration difference. A matched blank can
resolve an otherwise hidden offset. Repeating one uninformative reading cannot.
