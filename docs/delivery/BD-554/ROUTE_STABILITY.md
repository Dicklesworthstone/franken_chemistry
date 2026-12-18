# Can another phase or a distant split beat the liquid?

Run `python3 -IB -Werror route_stability.py` here. The physical [register](ROUTE_PHASES.md)
returns missing inputs. The seven synthetic examples use a separate ternary challenge
at X = (1/4, 1/4, 1/2) and 281.15 K, 101 kPa. Each uses energies in J/mol constituents
after subtraction of the target tangent plane. They make no prediction for the actual charge.

For the liquid use the following tangent-plane distance. The polynomial and its
gradient vanish at X. The entropy sum is a relative entropy, continuous on the faces.

```text
q = (x_M − x_T)²
D = RT Σ x_i ln(x_i/X_i) + a q + b q² + c q³
```

Bound each term x ln(x/X) − x + X by clamping its minimum to the triangle's coordinate
interval. Use X at x = 0. The logarithm uses outward decimal rounding. For contact at X,
the entropy Hessian has diagonal entries 1/x_i ≥ 1, so its relative entropy is at least
‖x−X‖²/2 ≥ q/4. Combine both lower estimates before subdividing an unresolved triangle
into four. For the solid solutions minimize the quadratic Bernstein curve on the declared
segment, including the stationary point when appropriate. The callable `assess` takes
rational synthetic cards and coefficients as illustrated by `example`.

A negative tangent distance prompts a second liquid composition balancing all three
species. Report a lower alternative only when its **total** upper energy is negative.
The remote example mixes 1/8 at (0, 1/2, 1/2) with 7/8 at (2/7, 3/14, 1/2).
It lowers the energy by at least 0.57 J/mol despite local positive curvature and
nonnegative vertex tests. At one cell the result is unresolved. Other challenges
cover a mixed crystal, a substituted solid, exact tangent contact and an omitted host.

A linear program and independent enumeration of all lever triangles must agree on the
finite hull using upper energies. That hull only gives an upper bound. The lower bound
covers pending cells and included solids. A missing phase precludes positive support.
A tangent tie does not by itself imply a finite amount of a second phase. The solver
provides no assurance that a physical phase list is complete.
