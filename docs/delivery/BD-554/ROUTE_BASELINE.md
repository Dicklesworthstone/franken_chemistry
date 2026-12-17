# Can a model beat a simple baseline on fresh families?

Run from this directory. All examples are synthetic and private. Preserve the input and output
of each stage before proceeding. The first command takes an object with only `intake`. The second
takes `intake`, `pre` (the first commitment) and `grid`. The reader takes no response fields.
See `test_route_baseline.request()` for a full synthetic request.

```sh
python3 -IB -Werror route_baseline.py < cards.json
python3 -IB -Werror route_baseline.py < coordinates.json
python3 -IB -Werror test_route_baseline.py
```

Give each pair one unique synthetic label and two [melting temperature in K, molar fusion heat
in J/mol] integer cards in the ranges 270–340 and 10,000–30,000. The program derives a distinct
family, lot, publication and preparation from each label. These are rehearsal identities only.
The interaction family must be `fixed-regular-500`, disjoint from the test families. The parameter
is illustrative and fixed before either stage. There is no fitted parameter or literature claim.

Before releasing coordinates, freeze both pure-crystal crossing temperatures and coordinates.
The grid permits only a registered unit and integer `x_A_mol_pct` from 1 to 99, unique per pair.
Use the [two crystal branches](ROUTE_CUSTODY.md) at 101 kPa with Ω = 0 and 500 J/mol.
Compare liquidus temperature against linear interpolation and crystal labels against mole majority.
At equal fractions use the higher melting temperature. An unresolved exact tie is an abstention.
The synthetic heat examples use fixed sensible-only and pooled baselines in J/g of active fill.
They do not predict performance per gram of device.

A coordinate joins the difficult subset when the predicted phase labels differ or the temperature
spread reaches 15 K. Report every coordinate separately in the full panel, even if the subset
is empty. A synthetic 28-point majority-only panel has zero disagreements. Such a panel cannot
demonstrate that a physical phase model improves on the majority rule. The two-stage hashes
bind the method, parameters, losses, schedule and selections. They do not establish when the
outcomes were first seen. Independent acquisition and timing remain pending.
