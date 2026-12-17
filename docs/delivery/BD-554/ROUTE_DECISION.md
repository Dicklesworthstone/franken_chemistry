# Does the cold-bath result justify a first-minute trial?

Run the first screen at 281.15 K, 101 kPa and ±0.01 saturation mole fraction stress. This is a
**synthetic rehearsal** on the existing [binary support](ROUTE_SUPPORT.md). The study behind that
support is already exposed. All outputs are Estimated. The physical experiment, independent custody,
application load and pilot budget remain open under `fc-bd-001-jpuut`.

## Where to stop

1. Run the [two histories and phase checks](ROUTE_ENDPOINT.md) on a separate screening cohort.
   A persistent solid or second liquid rejects the single-liquid design even if a heat calculation
   would look favorable. Unresolved detection, mass balance or history differences call for new
   assays. Neither path computes a heat forecast.
2. On support, take the 18 matched unseeded control traces, six per vertex. Integrate to the final
   hold. For each vertex retain the entire interval including the work and wall allowance.
   An issued trace in this set is an error. The screening cohort has its own issued specimens with
   heat-plateau checks. These specimens cannot serve as the held observation.
3. Reserve a fresh unseeded issued device, matched blank and preparation from the same lot.
   Lock the three anchor intervals, carrier weights, code and [control register](ROUTE_STACK.md)
   before releasing its heat. Keep the finest pitch sealed. Save the forecast and its commitment
   separately. The CLI does not authenticate custody or prove a one-time release.
4. Require the held device to pass its own warm-to-cold assay, composition, timing, work and
   recovery checks and agree with the cohort. Subtract the forecast from its observed change
   in enthalpy. If zero is excluded, revisit work, interfaces, transfers and phases. If zero is
   included but the residual width exceeds the illustrative 0.05 J/g resolution budget, improve
   precision. A narrow overlap only supports designing the next [load and pilot study](ROUTE_POWER.md).
   It gives no performance guarantee, transport mechanism or permission to build.

## Reproduce

Run tests from anywhere. Use the [private working directory](CLEARING.md#replay) for the CLI,
with CALC pointing at this directory. Keep all generated records private.

```sh
python3 -IB -Werror "$CALC/test_route_decision.py"
python3 -IB -Werror "$CALC/route_decision.py" < cold-screen.json
python3 -IB -Werror "$CALC/route_decision.py" < cold-reveal.json
```

The first input contains only `nonce`, `screen` (the endpoint panel), `controls` (the three
anchor templates without heat), `traces` and `carrier_readings`. Use null for a missing screen,
control panel, trace set or weighing. Record simultaneous signed mass transfers using the
[allocation input contract](ROUTE_ALLOCATION.md). Require zero isolated dose, the original total
and agreement with the commanded M dose to 0.01 g at every corner. The reveal contains
`request`, `commitment` and `release`. The latter contains `origin`, `initial`, `history` and
`trace` for the separate held unit. Each CLI input is at most 2 MiB.

For example, with the calculation directory on the Python path, construct the private inputs in order.

```python
import route_decision as decision
import test_route_decision as exercise
packet = decision.endpoint.support.replay()
request = exercise.case(packet)
lock = decision.freeze(packet, request)
# Retain lock independently before this step.
release = exercise.held(request, lock, "7")
comparison = decision.compare(packet, request, lock["commitment"], release)
```

The fabricated controls supply 120, 240 and 360 J per 100 g fill. A ±1 mg transfer moves M between
1,587 and 1,589 mg out of 12,946 mg carrier. The issued split lies on the wet edge, so the isolated
coefficient is exactly zero. The predicted interval is 72909/32365 to 72915/32365 J/g. The synthetic
7 J/g release fails closure. A planted midpoint passes by construction. Neither tests a real material.
