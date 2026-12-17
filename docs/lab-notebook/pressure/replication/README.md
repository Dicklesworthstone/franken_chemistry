# Clean-room replication of the primary pressure test

FW-61.05, 17 December 2026. A separate agent recomputed the primary scored test in [PROTOCOL.md](../PROTOCOL.md)
from the protocol and the source documents alone.

## What the replicator received

- [PROTOCOL.md](../PROTOCOL.md), the frozen protocol, with the SHA-256 that [lock.sha256](../lock.sha256) records.
- [CLAIM.md](CLAIM.md), which names the six ThermoML documents and states the claim without its numbers.

It was told to read nothing else. That excluded the rest of the repository and the original programs:
`intake.py`, `mask.py`, `isolated/predict.py`, `score.py` and the BD-554 liquidus and melt-window programs.
It also excluded these results, the website, and any web discussion of the papers. It downloaded only the six
documents from NIST ThermoML. Independence rests on those instructions. The agent's file access was not
technically restricted.

The replication shares only the protocol text and the six source documents with the original. An error in
those documents would affect both alike. Its dependency set is CPython 3.15 and the standard library. Its
constants and every interpretation it made are in [out/REPORT.md](out/REPORT.md).

## Result

[compare.py](compare.py) was written after the replicator reported. It compares 57 values with
[scores.json](../scores.json):

- for each paper: row count, model and control MAE, bias, worst error and verdict;
- for the 36 true ternary rows: count, MAE and control;
- for each paper's eutectics: count, MAE and control;
- the 0.1 MPa ablation and the pressure-shift comparison.

All 57 agree. The largest numeric difference is 0.00005 K, which comes from the replication rounding to four
decimals. The two-compartment engineering decision was outside the replication's scope.

## Rerun

```bash
bash docs/lab-notebook/pressure/replication/run.sh "$BUILD_SSD/scratch/fchem-pressure-replication"
```

- **Work directory:** it must be outside any git checkout, and its parent must exist. The raw documents are
  licence-restricted and stay there.
- **What runs:** the wrapper copies `code/`, the replicator's program unchanged, and runs it. It then runs
  `compare.py`.
- **Pinned downloads:** `code/raw_sha256.txt` pins the downloads, so a changed document stops the run.
- **Outputs:** `out/` holds the replicator's aggregates. It contains no measured or predicted row values.
