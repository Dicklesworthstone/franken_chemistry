# Can one binary observation transfer across temperature and composition?

Second freeze. The first six ternary studies are exposed. Use four further papers in sparse_mask.py.
For each of 35 distinct pairs select the reported temperature nearest 298.15 K, then the interior
composition nearest an equimolar blend, taking the lower temperature and then lower fraction on ties.
Use only this one mixture's density, speed and sodium D-line index. At each temperature use its pure
controls. Average repeated pure values only where spread is at most 0.101 kg/m³, 1 m/s or 0.00001
respectively. These limits were chosen after inspecting pure inputs. Nominal pressure 101–101.325 kPa.
No held-out mixture value inspected. Retain all other interior points (702 rows, 2,106 scalar targets).

The primary model fixes the measured molar departures divided by x(1-x) across composition and
temperature. Score against linear interpolation of those departures to zero at the pure ends, a
one-point x(1-x) correction of raw observables relative to mole averaging, mole and volume averages,
additive density with Wood and Lorentz–Lorenz, and Nomoto for sound speed. The latter four use only
pure controls. Retain the first protocol's errors, limits, timing, and impedance tests. Count a joint
hit only if all three properties pass. Report pooled results, equal-paper MAE and the split between
other compositions at the anchor temperature and all predictions at a different temperature. Claim
a gain over the two equally informed controls only if the primary MAE is lower than both on pooled
and equal-paper scores for that property. No selection after reveal. Model estimates only.
