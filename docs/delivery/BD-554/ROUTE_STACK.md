# Is there room for an interleaved cooling device?

This synthetic sizing study keeps the [issued inventory](route_inventory.py) and heat-flow distance
fixed. It compares two lateral pitches with six simpler controls and an actuation-only dummy. It
reserves a third pitch with **no readings** for a future test. No real dimensions, transport
coefficients, material densities, application load or hardware budget have been qualified.

## One possible cross-section

Assume a 160 × 200 mm footprint and a 5 mm deep chamber. Divide the width into repeats of M, sealed
carrier C, T and another sealed C lane. Use dry alternating deposits until activation. Each repeat
contains four full-height partitions. Allow the outer frame to supply the end closure. Put unused
volume at the repeat boundary. Assume simultaneous opening, complete drainage and wetting. Retained
liquid or a film on the wall would change the useful dose and invalidate this comparison.

Use synthetic densities of 1 g/cm³ for solid particles and partitions, 0.8 g/cm³ for C, a bed void
fraction of 0.2 and a maximum particle size of 0.1 mm. M and T require 108.8175 cm³ together. The
channels require 16.1825 cm³ plus 0.5 cm³ of unused capacity. Require each bed width to span at least
four particle diameters as an illustrative screen. Measure plugging and liquid fronts separately.

| Pitch | Repeats | Partition mass | External ballast | Free volume | Diffusive time ratio |
|---|---:|---:|---:|---:|---:|
| 8 mm | 20 | 4 g | 12 g | 30.5 cm³ | 1 |
| 4 mm | 40 | 8 g | 8 g | 26.5 cm³ | 1/4 |
| 2 mm, reserved | 80 | 16 g | 0 g | 18.5 cm³ | 1/16 |

With 0.05 mm partitions, the walls occupy 4 × 0.05 / pitch of the chamber. At 2 mm the full 16 g
allowance goes to walls. A gauge of 0.06 mm exceeds it even though the ingredients still fit.
Add a 14 g frame for a total of 130 g including the 100 g fill. Ballast matches mass only. It cannot
match thermal contact, wall storage or surface energy. Change wall conductance separately and bound
the residual. Diffusive timing assumes an unchanged diffusivity and similar boundary conditions.
Capillarity can give the same exponent. Measure tracer motion, front position, advection and
actuator delay independently before attributing any effect to diffusion.

## Rehearsal

Use a private JSON request with `bath` equal to "281.15", "285.15" or "293.15" and a private
16–128 character `nonce`. Supply only the masked order to the instrument reader. The normal output
contains the assignment key. In the synthetic release add the frozen `commitment` and `records`
keyed by the assigned codes. See `test_route_stack.example()` for complete fabricated inputs.

```sh
python3 -IB -Werror route_stack.py < request.json
python3 -IB -Werror route_stack.py --masked < request.json
python3 -IB -Werror route_stack.py < synthetic-release.json
python3 -IB -Werror test_route_stack.py
```

The register retains the archived IDs only on their original operations. Each hypothetical device
has a separate design digest. The dry binary scales the two solutes to 100 g at fixed ratio and
lies outside the ternary triangle. The actuation-only unit uses 100 g of inert dummy material.
Every device has its own matched [blank trace](ROUTE_TRACE.md) with the same design, 2 J commanded
activation work and zero residual differential work. The rehearsal requires one lot, matched
thermal histories and a declared unobstructed front. A mismatched state vetoes a benefit.
Both dummy windows, the terminal split residual and the terminal stack comparison with
isolated carrier must each include zero within a total width of 0.05 J/g of fill.
The [paired device comparison](ROUTE_COMPARISON.md) uses the same closure test.

With triangular pulses the early example gains 30 J over the strongest simpler device, or 0.30 J/g
of fill and 3/13 J/g of device. The issued split residual stays zero. In the reversal example the
stack loses 20 J to the isolated control at the late cutoff. The artifact example reads 240 J
against a simpler device's raw 120 J but has zero heat after blank subtraction. Keep both raw
powers and their hashes. The 120 s cutoff and declared common liquid only exercise the arithmetic.
A real study needs [phase assays](ROUTE_ENDPOINT.md) and a separately
[frozen load and sample budget](ROUTE_POWER.md). Physical use remains unresolved.
