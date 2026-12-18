# Matched gas cells

Question: can two equal rigid cavities have both equal gas density and equal sound speed
at 300 K, 100 kPa, yet give opposite-signed resonance offsets on either side? Match
a He/Ar/CO2 blend to N2. Predict the fixed-volume temperature response before reveal.
The code's design screen requires at least +0.5% at 270 K and at most −0.5% at 330 K.
Check sensitivity to suspended vibrational equilibrium. This is an exploratory material
screen, without a measured ternary or a safety, metrology or validation claim.

Test the physical model on every reported speed in three separately selected gas
studies (211 pure nitrogen and synthetic air, 149 Ar/CO2, 223 methane/He).
Only compositions, temperature, pressure, methods, frequency, phase, counts, chemical
identity and metadata are visible. Do not use the abstract, observations, uncertainties,
fitted coefficients or reference EOS outputs. Use molecular masses from the local engine,
published molecular frequencies and pure critical constants. Assume frozen composition,
equilibrated molecular modes and a homogeneous gas. Use the largest PR root, no binary
interaction parameters. Compare against equilibrium ideal gas and PR with no vibration
contribution. Score the full rows with repeats using the thresholds in forecast.py.
Count hits inclusively, no tuning. Report the low-pressure subset (up to 1 MPa)
separately, even if small. Errors are 100 × (prediction / observation − 1).
The three studies test constituent systems only. No data from the proposed blend.
