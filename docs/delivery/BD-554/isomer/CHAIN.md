# Can other chain lengths predict a fatty acid mixture?

Trial ID fc-bd-001-dny3i
Population Every binary solid–liquid equilibrium temperature in 10.1016/j.tca.2009.06.018.
Conditions 90–110 kPa or atmospheric, straight even saturated acids C8 to C20 differing by six carbons.

This follow-up was chosen after the first trial failed. Its title and ThermoML metadata show six
pure melting datasets and six binary series. The outcome file, abstract and article have not
been requested. The DOI and title fragment were absent in the 0dd742e checkout. Related
compounds are familiar to the project. No claim of historical non-exposure or external custody.

The only input paper is 10.1016/j.fluid.2017.04.007, previously used in the project. Extract only
its pure C10 through C18 even acid fusion data. For each candidate pair exclude **both** target
molecules before computing any property. Four in-domain pair forecasts are frozen, C8+14,
C10+16, C12+18 and C14+20. Every other pair is an explicit coverage failure.

The primary arm uses BD-554 thermal_crystal.melting with the nearest remaining homologue
(tie goes to shorter) and thermal_estimates.chain_card for the fusion enthalpy. Use the ideal
liquid and separate pure crystals in thermal_estimates.binary. Check the primary arm against
(1) linear interpolation of its two predicted melting points, (2) the unanchored empirical
Joback groups in fragments with the same equilibrium solver, and (3) the unmodified chain_card
temperature and heat with the same solver. No measured binary data. All coefficients are existing
empirical choices. This is generalization under a model, not a first-principles quantum prediction.

Evaluate chain.point exactly at each experimental liquid mole fraction of the shorter component.
Use every interior row including repeats. Keep endpoints separate. Count unrecognized rows as
uncovered. Report mean absolute error (MAE), mean over pair MAEs, largest error, bias and number
within 3 K. Require full coverage, MAE ≤3 K, ≥80% within 3 K and smaller MAE than all three
controls. Report crystal assignments if present as secondary evidence without altering the gate.
Do not tune or select a winner on these results. The first study stays failed regardless.
