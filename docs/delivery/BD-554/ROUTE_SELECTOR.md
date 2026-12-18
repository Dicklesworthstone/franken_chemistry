# Which subset rules out the opposing decisions?

Run `python3 -IB -Werror route_selector.py --example`. The same program without flags
accepts a private JSON object matching `example()`. Use integer cost units and wall
seconds. Omit a price or set it to null for unavailable work. No money or observation
is authorized. Inputs to this demonstration are synthetic.

The [observation table](ROUTE_OBSERVABLES.md) fixes all alternatives, support conditions
and shared error sources. The request assigns a positive loss to an unresolved phase,
heat or first-minute action. The selector uses the [FW-53 design space](../FW-53/OED_SCHEMAS.md)
and its schema checks for the available assays. Zero budget or no priced assays leaves
only the empty choice. Bounded simultaneous errors have no assigned distribution.
There is no posterior, information-gain or production qualification claim here.

Enumerate every subset of at most ten available assays within the batch, time and
cost limits, including no observations. Test each opposing pair with one common
calibration vector per hypothesis for the entire subset. A surviving vector is printed
for each unresolved pair. Minimize the largest single unresolved decision loss, then
the number of surviving decision pairs and finally the cost. Retain every tie.
Only a separating subset can have zero loss. The no-build action remains available.
Selection provides no physical authority.

With the example prices, 116 of 512 subsets fit the eight-unit budget. Two cost eight
and separate all 12 decision pairs. Both use the paired first-minute test, absolute
heat and matched blank. Add either the equimolar carrier reading or the off-axis
solute difference. A seven-unit budget leaves an opposing pair. The result depends
on these alternatives, their assumed precision and the example loss priorities.

The commitment binds the observation table, prices, limits, losses and selected
subsets using the [custody digest](ROUTE_CUSTODY.md). A change requires a new lock.
The program cannot attest to a real holder or unopened measurements.
