# Which device merits another experiment?

From checkout, run the offline acceptance test with no input files.

```sh
python3 -IB -Werror docs/delivery/BD-554/check_route_decision.py
```

The command emits deterministic JSON on standard output. Each case includes the decision,
refusal, next observation and result digest. Standard error gives elapsed seconds, peak
process memory and exit status. The 14 cases include four invalid inputs, three unresolved
outcomes, four no-build outcomes and one marginal pass repeated under reordering and
milliunit conversion. The test independently integrates 81 pulse pairs in mW and ms.
An additional negative control disables the actuation veto in the test process only.
The command fails if the independent expectations fail to catch the change.

The command `python3 -IB -Werror route_selection.py` reads private JSON on standard input.
Use `test_route_selection.request()` to generate the synthetic input and save the forecast
before generating a release. Submit a second object with `request`, `commitment` and `release`.
No private study or simulator is needed. Timing, rights and provenance remain synthetic.

Each decision checks the training histories once per bath and uses those same checks to score the
held traces in that call. A later request repeats the checks. The locks include source digests, so
a code change can also change the masked device labels. Replay old results with their original code
and inputs. Never use newly generated labels to count an exposed panel as fresh evidence.

For the exact milligram search, a feasible allocation near the continuous optimum gives a lower bound.
The search discards only rows that cannot tie that bound even with fractional thymol-bed allocations.
If no nearby allocation is feasible, it checks all rows. The final comparison always uses integer doses.

In one process, pass the same `route_comparison.Openings()` to `freeze(request, openings=holder)`,
`decide(..., openings=holder)` and `route_transport.Rehearsal(holder)`. A training delivery
containing a held timing or performance trace spends its disclosed IDs, even in a malformed
envelope. The holder checks for prior exposure before publishing a lock. All submitted panels
count as disclosed even when an earlier split stops scoring. A panel sent in place of the
commitment also counts. Only identical decision replays
can reuse that release. A standalone CLI invocation has no record of other sessions.

1. Repeat the [phase and split checks](ROUTE_DECISION.md) at 281.15, 285.15 and 293.15 K.
   Each screen has 96 assignments with fresh IDs by bath. Eighteen unseeded vertex traces
   supply the control envelopes. Each held split uses a distinct specimen and blank.
   Previously screened specimens cannot supply held split outcomes.
2. Carry those terminal envelopes, including their existing corrections, into the exact
   [allocation search](ROUTE_MAXIMIN.md). Maximize the smallest bath lower bound.
   Keep both the continuous result and the first lexicographic milligram maximizer.
   No early heat is inferred from these equilibrium results.
3. Reserve the [fine pitch](ROUTE_PITCH.md) for timing. Test the selected coarse or
   half pitch on a separate [device panel](ROUTE_COMPARISON.md). A distinct ninth arm
   dispenses the frozen robust command. Require pilot data for it and recompute the
   family size, variance limits, block count and all 27 tests. Do not select a new
   pitch after observing these tests.
4. Reproduce the full lock and compare held splits before opening timing and device data.
   Reject persistent phases. Withhold a decision for censored pairs, missing load,
   unresolved blank or late nonclosure. A fully observed failed kinetic comparison or
   tie stops the build. If terminal transfer also fails, classify the gain comparison
   as unresolved until the controls agree. Each comparison includes its required margin and the observation
   needed to revisit it. Timing compatibility cannot establish mechanism or override any veto.
5. Check terminal transfer for the three vertices, the issued split, the robust command
   and the selected stack. A common additive error can cancel out of every affine residual
   while spoiling all 54 absolute checks. These synthetic terminals assume equilibration
   including the declared tail at 120 s. The separate phase screens use 3,600 s.
   Physical use still needs independent evidence that both cutoffs reach the same state.

In the illustrative three-bath example, each vertex has a worst case of 1.2 J/g active.
The three bath planes sum to 7.2 J/g everywhere. Equal thirds attain the upper bound
of 2.4 J/g on their minimum. Splitting 12,946 mg into 4,315, 4,315 and 4,316 mg loses
6/(5 × 12,946) J/g. Three allocations tie. The synthetic optimum absorbs only 10 J
in its first minute, while the stack absorbs 150 J. Changing the former to 200 J
reverses the device decision without changing that equilibrium ranking. These are
planted examples. A research candidate authorizes no build or claim of novelty.
