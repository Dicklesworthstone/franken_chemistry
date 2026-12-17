# Which fixed split survives all the specified baths?

Run in the [private replay directory](CLEARING.md#replay) with CALC set to the absolute path of this
directory. Keep inputs and outputs outside Git. The synthetic tests also run from the checkout.

```sh
python3 -IB -Werror "$CALC/test_route_maximin.py"
python3 -IB -Werror "$CALC/route_maximin.py" --ideal
python3 -IB -Werror "$CALC/route_maximin.py" < panels.json
```

Use one object containing `panels`, a list of one to ten [terminal panels](ROUTE_ALLOCATION.md) on the
same charge and basis. All included baths and scenarios must apply to the same decision. No interpolation
in temperature, probability coverage, rate or actual device superiority is inferred. Results are Estimated.
The six exposed ideal checks give one optimizer, all 12,946 mg of carrier separate. The computed
85.61 J/g worst-bath uptake is conditional on that ideal model. The phase and calorimetry gates remain open.

## Reading the solution

Each row gives coefficients A, B, C and bound d for `A a + B b + C t <= d`. Here a and b are fractions
of the carrier, and t is the guaranteed equilibrium heat per gram of active fill under the stated
assumptions. Domain rows enforce every anchor triangle. Heat rows constrain t from above by each lower
surface, including differential work and interface bounds. A common multiplicative error is affine for
each allocation, so testing both gain limits suffices. Separate nonnegative barycentric weights put the
worst independent additive errors at their lower limits. Unsupported continuous uncertainty refuses.

The code enumerates exact intersections of three constraints and discards infeasible points. It reports
all optimal vertices. Their convex hull is the optimal set. A nonnegative weighted sum of rows with
left side (0,0,1) proves the upper bound. The weights on heat rows sum to one. Both objective bounds
refer to the optimum of the *lower* envelope. They do not enclose actual heat from above.
The first maximizer in lexicographic order supplies the reported comparison and worst panel indices.
Every panel shows the issued and three extreme splits, with unavailable comparisons marked separately.

The dispensing problem uses 12,946 carrier units in the CLI. For each possible integer M dose, intersect
the hulls with that line, round the allowed T interval inward and search its concave discrete lower
envelope for the first and last maximum. Count ties across lines and report the exact loss from the
continuous optimum. An empty grid leaves the continuous answer intact and asks for finer resolution.

For synthetic rows (4,0,0) and (0,4,0) the optimum is a=b=1/2 at 2 J/g. Three cyclic arrangements of
(3,0,0) require thirds at 1 J/g. The latter loses 1/12946 J/g when dispensed in milligrams and has
three equally good integer commands. These are arithmetic controls only.
