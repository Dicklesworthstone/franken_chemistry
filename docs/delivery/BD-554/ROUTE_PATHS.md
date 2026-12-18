# Where can measured chemical potentials determine Gibbs energy?

Run `python3 -IB -Werror route_paths.py --example`. Without flags supply one private JSON
request as in `example()`. Use a homogeneous liquid, 101 kPa, one of the three baths and
excess potentials relative to the same pure liquid references. This is a conditional estimate.

With z = x_C, r = x_M/(x_M+x_T), and F = g/(1−z), the differential is

```text
dF = (μ_M − μ_T) dr + μ_C dz/(1−z)²
```

At fixed z the change in g contains a factor of 1−z. It cancels in F.
Record oriented legs AB, BC, CD, DA on a rectangle inside the simplex. Supply
the two endpoint readings in J/mol for each leg, the phase declaration, and a
bound on the integrated error of the transformed trapezoid in J/mol. Equilibrium,
continuity and those error bounds must be supported independently. The example uses
the analytic local surface F = r z, for which the transformation makes both
integrands constant along their respective legs.

Use an independent energy at A to set the absolute reference. Supply each reading
as a center and signed effects with the same [meaning as the path sums](ROUTE_REFERENCE.md).
Use a distinct event for each integrated track. If two tracks reuse an endpoint,
name its error consistently. Every shared source takes a single value between −1
and 1. The rational optimization requires exact loop closure and gives a separate
range at each vertex under that joint constraint. Endpoints of different ranges
need not be simultaneously attainable.

The target C at r = 0.6, z = 0.2 has predicted g = 0.096 J/mol in either orientation.
The direct Gibbs measurement at C remains held and unscored. The other potential
measurements can include C. A closed loop leaves infinitely many possible interiors.
In particular a term proportional to (x_M−x_T)² x_M x_T x_C hides from the entire
r = 0.5 line. Measure μ_M−μ_T at r = 0.55, z = 0.2 to challenge that ambiguity.
