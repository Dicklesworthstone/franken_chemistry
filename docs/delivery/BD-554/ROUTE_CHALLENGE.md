# Adversarial phase replay

Run `python3 -IB -Werror route_challenge.py` from this directory.
This combines independent synthetic checks. Their reference compositions differ.
No result is admitted. The physical phase energies and independent observations remain missing.

* At fixed composition the entropy perturbation 9000 (T/T*) x_M x_T x_C shifts
  the free energy but contributes no heat. At 281.15 K, 9000 < 4RT*, a sufficient
  convexity bound for this ideal-liquid example. Indeed 1/x + k(2x−1)/(RT*) is
  positive for each component since x(1−2x) ≤ 1/8. A liquid can therefore resist
  demixing while losing to a crystal. The enthalpic perturbation leaves the entire
  isothermal potential map unchanged at T* and shifts heat.
* At fixed amounts of the other species, differentiation of the extensive Gibbs
  shift gives the partial potentials. Their mole-weighted sum recovers the molar
  value. Both [path orientations](ROUTE_PATHS.md) recover 276.48 J/mol at C.
* The [global challenge](ROUTE_STABILITY.md) compares two finite lever solvers,
  includes competing solid solutions and withholds support on a truncated search.
  A mislabeled 3:2 formula total must fail normalization.
* Each of six [history panels](ROUTE_HISTORY.md) contains 96 assignments. Clear
  synthetic data permit a split forecast. Persistent crystals reject one liquid.
  A seed-sized signal, noisy diffraction and heat still changing at the final
  sample each prevent the forecast. Crystals after just one approach direction
  still veto the endpoint. Rehearsals do not count as independent preparations.
