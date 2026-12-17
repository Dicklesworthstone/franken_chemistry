# Comparing frozen predictions by family

Run `python3 -IB -Werror route_scoring.py < release.json` in this directory.
The synthetic example in `test_route_scoring.example()` supplies the [request and
forecast](ROUTE_BASELINE.md), receipt and outcomes. Add `view` set to `public` for
aggregate counts and losses or `private` for the event ledger and commitments too.
Use null for both receipt and outcomes to exercise the no-holder refusal.

The scorer regenerates the exact forecast, checks each publication, lot, preparation,
family and event, then checks a digest of all responses in event order. Only synthetic
replay is supported. Changing the order does not add replicates. A cooperative digest
cannot authenticate a real release or independently establish blinding.

The phase loss is 0 or 1. Temperature and heat losses are absolute errors in K or J/g
active. Compare with the reference on exactly the same observed events within each
family. A positive paired delta favors the reference. The reported leave-one-family-out
range measures sensitivity to dropping a family. It is undefined below two paired
families and carries no coverage guarantee. Every miss, unavailable observation and
abstention is counted, even for a model with zero scorable cases.

In the planted 28 + 1 example the ideal predictor beats linear interpolation on pooled
error (1.07 versus 14.29 K) but loses by 8.10 K under equal family weighting. Selection
and missingness limit interpretation in both strata. Keep private material out of Git.
