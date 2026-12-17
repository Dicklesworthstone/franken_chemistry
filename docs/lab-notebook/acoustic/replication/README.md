# Clean-room replication of the primary acoustic test

FW-61.05, 17 December 2026. A separate agent recomputed the "Estimates and scoring" test in
[protocol.md](../protocol.md) from the protocol and the source documents alone.

## What the replicator received

- [protocol.md](../protocol.md), the frozen protocol, with the SHA-256 that [frozen.sha256](../frozen.sha256) records.
- [CLAIM.md](CLAIM.md), which lists the six ThermoML documents and states the claim without its numbers.

It was told to read nothing else. That excluded the rest of the repository and the original programs:
`split.py`, the predictor, the scorer and the surface optics routine. It also excluded these results, the
website, and any web discussion of the papers. It downloaded only the six documents from NIST ThermoML.
Independence rests on those instructions. The agent's file access was not technically restricted.
`code/explore/` holds two scripts it used to inspect document metadata.

The replication shares only the protocol text and the six source documents with the original. An error in
those documents would affect both alike. Its dependency set is CPython 3.15 and the standard library. Its
atomic weights, matching rules and every interpretation it made are in [out/REPORT.md](out/REPORT.md).

## Result

[compare.py](compare.py) was written after the replicator reported. It compares 363 values with
[scores.json](../scores.json). For density, refractive index and sound speed, and for every method and control,
it compares:

- the count, MAE, signed mean, worst error and number within tolerance, by paper and pooled;
- the equal-paper MAE;
- the protocol's three verdicts.

All 363 agree. The largest relative difference is 1e-11. The design trial was outside the replication's scope.

The replicator noted two binaries whose recorded densities trend away from a labelled pure component:

- ethyl lactate with 1-propanol, in je900481e;
- ethyl acetate with isobutanol, in je030218b.

Both analyses score these rows as recorded. The replicator checked separately that dropping them leaves
every verdict unchanged.

## Rerun

```bash
bash docs/lab-notebook/acoustic/replication/run.sh "$BUILD_SSD/scratch/fchem-acoustic-replication"
```

- **Work directory:** it must be outside any git checkout, and its parent must exist. The raw documents are
  licence-restricted and stay there.
- **What runs:** the wrapper copies `code/`, the replicator's program unchanged, and runs it. It then runs
  `compare.py`.
- **Pinned downloads:** `code/raw_sha256.txt` pins the downloads, so a changed document stops the run.
- **Outputs:** `out/` holds the replicator's aggregates. It contains no measured or predicted row values.
