# Recharge against a finite thermal receiver

The staged meso kernel can now follow a common-temperature PCM specimen in contact
with one well-mixed receiver whose temperature changes as it absorbs heat. A contact
stage specifies duration and conductance. The receiver's heat capacity and initial
temperature are supplied once, and its evolving state continues across every stage.

This is a conditional, unadmitted extension of the coupled recharge model
(plan §16.8, FW-29.05). Every result is Estimated. It does not open a milestone or
supply a measured material model.

## Thermal model

For specimen sensible capacity Cs, receiver sensible capacity Cb, conductance G,
and crystallization power q, the model solves

    Cs dTs/dt = G (Tb - Ts) + q
    Cb dTb/dt = G (Ts - Tb)

Both capacities are positive, separately sourced constants in J/K. The specimen
capacity includes the inert matrix and shell. Crystallization energy comes from
the original population's separately sourced exotherm. It is not inferred from
a melting DSC card.

Within each trial, the existing implicit latent calculation supplies a constant
mean power. The thermal pair is integrated analytically using its weighted
mean temperature and exponentially decaying temperature difference. Temperature-
dependent hazards and optional growth clocks use the evolving specimen temperature.
Step doubling controls errors in both temperatures and the existing population
state; the finite-growth cohort checks remain active.

The pair has no external heat supply. Its energy identity is

    specimen sensible change + receiver sensible change = crystallization heat released

The report also checks receiver sensible change against the negative of heat
transferred into the specimen. Numerical work, retries, and rejected trials share
one cumulative control budget across the complete history.

## Runnable synthetic control

`fchem meso coupled-recharge` takes the same arguments and gives the same record.

The following is an explicit synthetic heat-exchange control. Its zero hazard
keeps the original 5 J latent inventory inactive, allowing comparison with the
independent two-body Newton-cooling solution.

~~~sh
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso \
  --example finite_bath_recharge -- \
  --bath-capacity-j-k 3 3 illustrative 'synthetic receiver capacity' \
  --bath-initial-temperature-k 290 290 illustrative 'synthetic receiver initial T' \
  --bath-temperature-domain 280 320 \
  --bath-assumption 'isolated well-mixed receiver; no phase change' \
  --contact-stage contact 10 10 illustrative 'synthetic duration' \
      0.5 0.5 illustrative 'synthetic conductance' \
  --population \
  --initial-state fully-remelted --growth instantaneous \
  --heat-capacity-j-k 2 2 illustrative 'synthetic specimen sensible capacity' \
  --initial-temperature-k 300 300 illustrative 'synthetic supercooled specimen' \
  --temperature-domain 280 320 \
  --melting-onset-k 330 330 illustrative 'synthetic melting onset' \
  --relaxation-ratio 0.001 0.001 illustrative 'synthetic fast internal relaxation' \
  --relaxation-limit 0.01 \
  --thermal-assumption 'constant sensible capacity; common specimen temperature' \
  --crystallization-energy-j 5 5 illustrative 'synthetic separate crystallization heat' \
  --energy-allocation 'all exotherm assigned to one conserved capsule class' \
  --controls 1 0.0000001 0.00000001 0.00000001 0.0000001 1000000 \
  --class one 1 0.000005 0.000005 illustrative 'synthetic radius' 'intact capsule' \
  --hazard one 0.000005 300 300 illustrative 'synthetic reference T' \
      10 10 illustrative 'synthetic rate scale' 280 320 0.0000001 0.00001 \
      'synthetic exponential hazard' \
  --volume-rate one 0 0 illustrative 'inactive control' \
  --surface-rate one 0 0 illustrative 'absent surface contribution' \
  --nucleant-rate one 0 0 illustrative 'absent nucleant contribution'
~~~

Here the limiting common temperature is 294 K, and the temperature difference
at time t is 10 exp(-5t/12) K. At 10 s, the specimen is
294 + (3/5) × 10 exp(-25/6) K and the receiver is
294 - (2/5) × 10 exp(-25/6) K. These expressions describe the declared synthetic
model, not an observed material.

Changing the volume-rate pair from 0 0 to 1/60 1/60 activates the illustrative
crystallization law. Released heat then increases the pair's total sensible
energy. Add further --contact-stage declarations before --population to vary
conductance or duration without resetting either temperature or the capsule
population. A zero-conductance stage isolates the specimen while retaining the
receiver for later contact.

The population tail accepts the same classes, hazard cards, finite-growth laws,
and optional temperature-dependent growth clocks described in
[COUPLED_RECHARGE.md](COUPLED_RECHARGE.md). It cannot contain prescribed-temperature
--stage declarations: those would silently replace the finite receiver with an
external thermostat.

## What can the pad absorb after the receiver warms up?

Take the [overnight pad](../../annex/fchem-cli/examples/cases/pad-overnight.args). At 295 K a prescribed
bath can absorb any amount of heat without warming. An isolated receiver warms up. The same 97.7 g
synthetic pad can finish the night warmer and with less recovered melting capacity.

In a fresh file `finite.args` based on that example, replace both `--stage` lines together with this block.
Keep the controls and the rest of the file unchanged.

~~~text
--bath-capacity-j-k 300 300 illustrative 'SYNTHETIC receiver capacity'
--bath-initial-temperature-k 295 295 illustrative 'SYNTHETIC charged receiver'
--bath-temperature-domain 280 320
--bath-assumption 'SYNTHETIC well-mixed isolated receiver retained throughout contact'
--contact-stage 'first hour' 3600 3600 illustrative 'made up' 0.2 0.2 illustrative 'made up: under a blanket'
--contact-stage 'rest of the night' 25200 25200 illustrative 'made up' 0.2 0.2 illustrative 'made up: under a blanket'
~~~

From the repository root, with the staged CLI, NumPy, SciPy and Bun available, use fresh output paths.

~~~sh
D=docs/delivery/BD-554
fchem --args finite.args > receiver.json
python3 -IB "$D/exposure.py" duty receiver.json "$D/counted/overnight-use.json" 22 --flux-step 1 > duty.json
python3 -IB "$D/exposure.py" duty receiver.json "$D/counted/overnight-use.json" 22 --flux-step 1 --check duty.json
~~~

Try changing both capacity values to 500 or to 1000000 J/K. The [next use](../delivery/BD-554/counted/overnight-use.json)
asks for 22 W/m² over 1,200 seconds with a source limited to 305 K. The request is excluded after the
first hour in each run. The second endpoint includes the first hour and seven more hours of contact.

| Receiver capacity (J/K) | Receiver at 8 h (K) | Decision at 22 W/m² | Sufficient through (W/m²) | First excluded tick up to 22 |
|---:|---:|---|---:|---:|
| 300 | 298.298 | Excluded | 18 | 21 |
| 500 | 297.387 | Indeterminate | 20 | none |
| 1,000,000 | 295.002 | Sufficient | 22 | none |

These are conditional bounds at the listed times on a positive 1 W/m² dial. At 300 J/K, 19 and
20 W/m² are unresolved. Detach the receiver before each independent next use. The pad starts at
its own computed temperature. Heating uses the recovered **melting** inventory once. The same records
can drive [a fixed hot face or finite probe](../delivery/BD-554/README.md#can-a-finite-probe-melt-the-recovered-inventory).

`exposure.py` checks the signed receiver heat using its accumulated temperature change, all three
energy residuals, each class inventory and the common work allowance. For a contact of duration t and
conductance G, the temperature difference D = Ts − Tb loses the fraction 1 − r of its initial value,
where r = exp(−Gt(1/Cs + 1/Cb)). A nonnegative crystallization release Q during that stage adds
between rQ/Cs and Q/Cs to the final difference. The reader uses this necessary check with a rounding
and residual allowance. It cannot reconstruct the release times or certify a numerical trajectory.
For a counted sample each article has its own receiver, starting from the same declaration. Counts
weight the reported means. They never give one article the energy stored in another receiver.

Before relying on a real pad, measure the heat capacity and mixing of the receiver, log both
temperatures throughout the rest, and check the next melting curve and applied heat flux on that pad.

## Library API

The public owners are in fchem_rung_meso::pcm_coupled:

- FiniteBath: sourced receiver capacity, initial temperature, temperature domain,
  and the explicit well-mixed, constant-capacity premise.
- FiniteBathStage: a named duration and conductance; no temperature reset.
- coupled_recharge_finite_bath: uses the existing CoupledPopulation and
  CoupledControls and returns FiniteBathRecharge.
- FiniteBathTrace: the complete specimen CoupledTrace plus receiver temperature,
  accumulated receiver temperature change, receiver sensible energy change,
  receiver energy residual, and joint energy residual.
- FiniteBathRecharge::continue_recharge: append contact stages to the exact
  retained specimen/receiver checkpoint, returning the complete history.

For a schedule supplied in two calls, use the first result directly:

~~~rust,ignore
let first = coupled_recharge_finite_bath(&population, &receiver, &first_contacts, controls)?;
let complete = first.continue_recharge(&later_contacts)?;
~~~

Continuation keeps the original receiver, its compensated temperature change,
both energy references, nucleation depth, unfinished growth cohorts, and growth
clocks. It gives the same numerical result as passing the same ordered stage
schedule in one call. Stage labels remain unique across the entire history;
the stage limit and numerical work budget cannot restart with another call.
An unsupported extension leaves the original result available for a different
supported contact schedule. Public rounded traces are reports, not restart data.

The existing coupled_recharge function keeps its prescribed-bath API and behavior.

## Output and boundaries

The command emits one JSON record with schema fchem.finite-bath-recharge.v1.
It retains all receiver, population, thermal, growth, and numerical declarations.
Each contact stage contains the specimen trace and the receiver state. Receiver
temperature changes are accumulated separately from its absolute temperature,
so a very large receiver can retain a physically small numerical temperature
increment and nonzero heat transfer even when the displayed absolute temperature
rounds to its initial value. Receiver-domain checks also use these retained increments
against exact bound-minus-initial offsets, so rounding cannot make positive warming
pass a zero-width declared temperature domain.

All input quantities must be explicit point selections; ranges are refused
rather than silently replaced by midpoints. The specimen and receiver temperature
domains, sub-melting restriction, common-specimen-temperature premise, and
cumulative work limits are checked. A late refusal emits no completed prefix.

There is no receiver replacement, external heating, receiver evaporation or phase
change, specimen remelting, or internal specimen temperature gradient in this
slice. Local error estimates and numerical conservation diagnostics do not
establish a global error enclosure, physical validation, a product ranking, or
service life. Source labels retain supplied provenance without authenticating the
underlying material data.

Focused controls are in pcm_finite_bath.rs and finite_bath_recharge_cli.rs.
They exercise independent heat-exchange limits, latent-energy closure, receiver
state carry, the large-receiver limit, explicit input handling, and typed refusals.
After building the example, finite_bath_recharge_process.py accepts the binary's
path and checks its actual JSON output, quote/backslash/Unicode source retention,
independent heat exchange, latent-energy closure, help, and refusal exit status.
