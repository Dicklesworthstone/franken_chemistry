# Liquid pair challenge, 13 December 2026

## Question and information boundary

Can pure-liquid controls alone predict an interior mixture, then select two distinct binary liquids
for a differential time-of-flight check with little change in visible refractive index? Two separate
reference cells. No claims about two phases in contact, optical spectra, safety or device performance.

Use all six papers listed in split.py, chosen on metadata, identities, availability and completeness.
No substitution after unmasking. The same machine holds the downloaded JSON, including the answers.
The splitter parses the documents but reads property values only from one-component blocks.
The predictor works on pure controls, identifiers, methods, conditions and row locators only.
The local freeze binds raw file digests, masked input, model code and predictions. No external custodian,
blinding against model training, or evidence of independence between publications. The historical
phase and group inputs loaded at import are unused in these calculations.

## Estimates and scoring

All 337 interior states, all three endpoints, no fitting. Match compound, reported temperature,
nominal atmospheric pressure and sound frequency when given. First component by numeric registry id.
Normalize mass times mole fraction to mass fractions before calling surface/transfer.py optics.
Assume additive volumes. Use volume-weighted Lorentz–Lorenz (LL) and a Wood-type volume average
of pure isentropic compressibilities combined with predicted density. Compare with Nomoto's
additive molar sound velocity. No measured mixture density enters any forecast.

Primary endpoints are additive density, LL index and Wood sound speed. Compare absolute errors
with mole averages on all three, a mass average on density, and volume averages on index and speed.
Report mean absolute error (MAE), signed mean prediction minus observation, worst absolute error,
and count within 5 kg/m³, 0.001 index units, 15 m/s respectively. Compute by paper, over rows, and
equal-paper mean MAE. A method adds predictive value here only if it beats *each* corresponding
arithmetic control on both pooled and equal-paper MAE. These are exploratory tolerances chosen
before seeing mixture values. No scientific or instrument qualification. Papers share systems and
authors, and rows on a curve are dependent.

## Design trial

Choose from the measured composition grid, excluding methanol from design only. Count every pair of
different binaries with identical temperature grids once. For each pair use the worst absolute optical
gap over LL and volume estimates and temperatures. Orient fast minus slow by the sign of the summed
Wood and Nomoto differences. Maximize the smallest signed speed difference over both models and all
temperatures, breaking ties by smaller worst optical gap then enumeration order. No interpolation.

- Primary single-temperature pick from the 9,975 pairs at 298.15 K with predicted index gap at most
  0.001. Require measured absolute gap at most 0.001 and measured signed speed difference at least 30 m/s.
- Primary four-temperature pick from 513 pairs with the same optical filter at all four temperatures.
  Require absolute gap at most 0.001 and signed speed difference at least 10 m/s at *every* temperature.
- Secondary single-temperature picks restrict the optical filter to 0.0001 (margin) or require a common
  ingredient with the original 0.001 filter (shared). Both face the original 0.001 and 30 m/s test.
  These choices were added after inspecting predictions, before measuring errors.

Score point values using decimal differences at the boundary. Show available uncertainty and
whether a conservative sum of the two reported uncertainty widths could change the decision.
Report one-way delay contrast for a nominal 10 mm path as a derived estimate only. Keep all misses.
All predictions are Estimated, with no grants. No new compound or route novelty is assumed.
