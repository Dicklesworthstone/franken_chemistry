# What observation would change the device decision?

Run `python3 -IB -Werror route_next.py --example`. This generates the same
[three-bath decision](ROUTE_SELECTION.md) used by the acceptance test with a planted
actuation artifact. The cost units and observations are synthetic. No procurement,
laboratory work, approval, or physical scoring occurs.

Without flags the CLI accepts a private JSON object. Provide the original selection
`request` and `resources`. An early stop can be reproduced directly. For a completed
freeze also provide its `commitment` and the full `release`. Supplying a claimed verdict
alone cannot start a selection. The program reruns the decision and binds its digest.

The first unresolved prerequisite determines the next question. Missing starting
evidence prompts an excess-crystal check before considering the terminal phase.
Missing endpoint histories alone prompt a persistent-phase assay. An incompatible
terminal comparison prompts an energy check. A censored paired device or unresolved
actuation artifact prompts a fresh first-minute comparison. A nonunique timing
signature after a successful device test leaves the transport question open.
A negative product result and an unavailable application load each stop selection,
for different reasons.

Use `example()` for resource fields. The [selector](ROUTE_SELECTOR.md) considers one
conditional question at a time, with one matched reference, one calibrated reading,
an independent direct assay and a microscopic calculation with no discriminating
prediction. All predictions and example noise levels are explicit hypothetical inputs.
A failed control still requires repair before collecting a new comparison.

In the example the two candidate gains differ by 0.4 J/device g. A ±0.3 J/device g
common offset hides the gap. Matched subtraction cancels it. Each of the two individual
errors must be strictly below 0.1 J/device g for equal precision. At ±0.05 the pair
costs two units and beats the three-unit direct assay. A one-unit limit leaves both
actions feasible. Simulating an observable on which both models agree cannot help.
