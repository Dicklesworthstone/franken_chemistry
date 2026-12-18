# When could narrowing the pitch change a ranking?

Run `python3 -IB -Werror route_transport.py --example` and `python3 -IB -Werror test_route_transport.py`.
All values are synthetic and Estimated. The only supported calculation is a one-way manufactured limit.

Use a fixed binary layer, one mole with constant total molar density and zero swelling. The exchange
potential in J/mol is 10000(x − ½). Equal opposite fluxes in the molar frame use the rank-one
mobility (D/10000) [[1,−1],[−1,1]] per unit concentration. Faces have zero external species flux.
The initial mole fraction is ½ + ¼ cos(πz/L), with L half the pitch. Its contrast decays at π²D/L².
The code diagonalizes the cell-centred no-flux update. The independent test steps face fluxes directly.
Take a purely entropic mixing free energy with g/T fixed with this curvature at the bath, so the mobile mixing enthalpy is zero.
Mobile and wall entropy rates are diagnostics. They omit any interfacial dissipation.

Take a separate crystal reservoir. Prescribe converted fraction s/L equal to the lost contrast and
a latent sink of 120 J per full traverse. The interface advances toward remaining solid. Thus
`G θ + C dθ/dt = 120 ds/dt / L`, where θ is bath minus layer temperature. This integrated Stefan
balance assumes constant latent heat, no density change, fast contact and no thermal feedback on motion.
A front position alone gives no thermodynamic justification for this closure. Per trigger, subtract
the same 2 J actuation blank. Hold the total heat capacity at 130 J/K including 30 J/K of inactive
mass. Assume C/G = C/UA + (h/2)²/α with h the thickness. Compare illustrative penetration L²/B
(B = 2×10⁻⁷ m²/s) and interface L/v (v = 2×10⁻⁴ m/s) times without fitting either. Vary h and
UA separately at fixed capacity. Steps exceeding D Δt/Δz² = 0.45 are logged and halved before evolution.
The exact two-exponential solution also covers coincident rates. At zero D both flux and plateau vanish.

## Synthetic result

At 60 s from trigger with a 5 s delay, use D = 10⁻⁸ m²/s ±10%, h = 5 mm, UA = 10 W/K.
Against an assumed 0.018/s two-feed process with the same thermal lag and plateau, the 8 mm
stack loses 0.226–0.259 J/g of device while 4 mm gains 0.061–0.121 J/g. The bracket follows
from continuity and monotone completion with rate at fixed lag. We widen the analytic endpoint
range by the largest 32-cell error at three D settings. This is a numerical sensitivity diagnostic.
Neither that error nor the assumed D range bounds physical model error.

In the [pitch rehearsal](ROUTE_PITCH.md), freeze both the front forecast and a one-rate baseline
using the four coarse training half-times before the two fine releases. Both underpredict both
held 120 J pulses. Diffusion and wetting remain compatible with the timing alone. A release attempt
spends the cohort within one holder session. Use `Rehearsal.timing_only` for the early reveal.
Pass the same `Openings` object to later solvers. Submitted IDs, embedded trace identities and
assigned units all count, even for a bad nonce. If disclosure occurs while the model is running,
the solver cannot publish a fresh lock. Only assigned training devices and blanks are allowed
before the lock. A misplaced held trace spends its identifiers even in a rejected training packet.
This includes responses hidden inside a nonce, commitment or forecast argument.
At reveal the holder checks the stored digest of the forecasts, method and numerical policy,
rechecks the timing commitment and scores the frozen transport values without solving again.
Standalone calculation replays provide no custody.
Actual ranks require mutual diffusion, phase identity, swelling, contact and front imaging,
matched heat and independently established thresholds. The device assumptions remain unverified.
