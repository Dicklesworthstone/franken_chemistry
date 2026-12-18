# Can a faster stack beat the best simple device?

Use `python3 -IB -Werror route_comparison.py` with private JSON on standard input.
See `test_route_comparison.design()` and `panel()` for synthetic inputs.
Each pilot unit must match the corresponding device's whole mass at every bath.
Equal specific energy alone cannot establish transfer of the pilot variance.
Freeze the [pilot and load](ROUTE_POWER.md), pitch (8 or 4 mm) and ballast before opening
any device. The selected stack always carries 30 g of hardware. Simpler comparators can
have 14–30 g including the frame. All fills weigh 100 g, including the negative dummy.
The matched instrument blank for each device is separate from that dummy.

1. Send just the request for the private assignments. Send `{"masked_request": request}`
   for an order containing only masked IDs and the commitment or a refusal.
2. Send `request`, `commitment` and `release`. Every assignment requires an explicit record.
   Mark a missing or censored device with null trace and the corresponding state. This
   implementation conservatively withholds inference for any incomplete paired panel.
3. Compare the same signed [corrected trace](ROUTE_TRACE.md) on both mass bases. At
   60 s and the assumed 120 s endpoint compute D = issued − a all_M − b all_T −
   (1 − a − b) isolated. Use the issued command fractions, zero differential work and
   a common liquid endpoint. Require both late residuals and both dummy contrasts to
   contain zero within a total width of 0.05 J/g active. The terminal cutoff includes
   the supplied tail bound. A finite cutoff alone cannot establish equilibration.
4. Keep the worst endpoint of every paired difference per gram of device. Apply the
   frozen simultaneous test across 24 comparisons. The absolute bound and contrast
   against the dummy must exceed zero. Every commercial contrast must exceed the
   application margin strictly. The dry binary has no carrier fraction. Limiting
   controls use conservative slack, including all ties. The exact squared comparison
   decides strict passage even when the displayed rounded lower bound touches zero.

A positive early D can lose to all_M. Zero D can coexist with a faster stack. Neither
outcome identifies diffusion. `gain_clear` describes only the simultaneous test.
`all_clear` also requires terminal and background checks. Measured performance,
independent custody and manufacturing feasibility remain open.

The session ledger binds the exposed lots, preparations, devices and pitch to the
release even after a malformed observation or mismatched commitment. For a verified lock,
replaying the identical payload is idempotent. A conflict also spends any newly disclosed units. A new
process has no durable holder state. Every receipt forbids independent reuse, including
on the CLI. Timing devices have a disjoint namespace and the fine pitch stays sealed.
Use the same holder for [selection](ROUTE_SELECTION.md) and [transport](ROUTE_TRANSPORT.md).
The holder checks nested records and reserved device labels throughout the submitted packet,
including a response in the request or commitment field. An exact timing, performance or
blank identifier as a positional value also counts, even if a field name swaps device and
blank. This check covers structured fields and whole identifiers. It cannot identify unlabeled
specimens or recover identifiers embedded in prose, and the ledger is local to this process.
