# FW-67 close-out

2026-12-21, bead FW-67.05. Every check was rerun in a fresh clone of `df2d523`, without the cached papers.

## Children

| Child | Done when | Evidence | Status |
| --- | --- | --- | --- |
| FW-67.01 | Every citation is listed with file and line | `docs/rigor/citations/inventory.json`: 299 DOIs, 784 URLs and 57 author-year references. RoseDuck wrote it; SilverValley searched separately, found one folder it skipped, and fixed that | closed |
| FW-67.02 | Every DOI is resolved or classified, and mismatches are published | `doi-resolution.md`: 112 match, 1 mismatch, 3 unresolved, 183 with nothing to compare. RoseDuck wrote it; SilverValley checked it with a separate script | closed |
| FW-67.03 | Every cited numeric input is located, not retrieved, or a bug | `located-numbers.md`: 528 table values located, constants and pinned files compared with fresh originals, 4 sources not retrieved, 1 bug. SilverValley wrote and checked it; nobody else has | closed |
| FW-67.04 | No bad citation stands uncorrected on public pages, and a new one fails the build | `docs/rigor/citations/errata.toml` and the DOI check in `web/src/check.ts`, tested with an invented DOI at `a49beac` | closed |

## Reruns

| Command, from the root unless it says otherwise | Exit | Result |
| --- | --- | --- |
| `python3 -IB planning/tools/check_citations.py inventory` | 0 | same citations; only the count of files read changed |
| `python3 -IB planning/tools/check_citations.py resolve --offline` | 0 | same classes; 72 of 72 shifted years caught |
| `python3 -IB planning/tools/test_check_citations.py` | 0 | 4 passed |
| `python3 -IB planning/tools/check_cited_numbers.py` | 0 | 528 of 528 located, from the recorded cells |
| `python3 -IB planning/tools/test_check_cited_numbers.py` | 0 | 4 passed |
| `bun src/build.ts`, then `pagefind`, then `bun src/check.ts`, in `web/` | 0 | cited numbers and page DOIs pass |
| `cargo xtask check-log docs/delivery/FW-67/log.jsonl` | 0 | 8 rows |

## Limits

- A matching title shows that the paper exists, and a located number that we copied it correctly. Neither shows that the
  paper is right or supports how we use it.
- 183 DOIs are cited with no author, year or title nearby, so there was nothing to compare.

`CLOSEOUT.b3` lists the evidence files. Check it from the repository root with
`b3sum --check docs/delivery/FW-67/CLOSEOUT.b3`.
