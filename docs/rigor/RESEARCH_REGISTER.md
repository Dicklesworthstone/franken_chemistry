# Replaying a local research register

The December 2026 register is a retrospective map of experiments, failure reports and handoffs in the
FrankenChemistry EE workspace. Search the offline viewer or run the following from the project root.

```sh
W="$PWD"
ee resume --workspace "$W" --json --max-output-tokens 150000
ee memory list --workspace "$W" --tag research-register --limit 1000 --json --max-output-tokens 600000
ee pack '6he10 6.70 hydrogen 38.131' --read-only --workspace "$W" --max-tokens 4000 --format markdown
br show fc-bd-001-v4llz
```

A file match establishes which bytes were checked. It cannot establish when an analyst first saw the outcomes.
Use the current Bead and the cited study for decisions. Keep original misses and follow-up diagnostics separate.
No entry or related link grants permission to use a model, claim a mechanism or run another campaign.

## Check a snapshot

Use Python 3.11 or newer. Set `R` to the extracted **reviewed** bundle on the build SSD and `SEAL` to the
SHA-256 of its `SHA256SUMS` from an independent receipt. The older six-member ZIP lacks `SUPPORT.json`.
Use the checker in the trusted checkout when verifying a bundle from another location.

```sh
W="$PWD"
T=$(mktemp -d "$BUILD_SSD/scratch/fchem-register.XXXXXXXX")
export TMPDIR="$T" EE_EMBED_DOWNLOAD=off RAYON_NUM_THREADS=2
rch exec -- python3 -IB -Werror planning/tools/test_check_research_register.py
rch exec -- python3 -IB -Werror planning/tools/check_research_register.py \
  --workspace "$W" --bundle "${R:?}" --seal "${SEAL:?}"
rch exec -- python3 -IB planning/tools/check_freezes.py --json --log "$T/history-log.json" > "$T/history.json"
rch exec -- python3 -IB -Werror planning/tools/check_research_register.py \
  --workspace "$W" --bundle "$R" --seal "$SEAL" --freeze-report "$T/history.json" --deep
rch exec -- python3 -IB -Werror planning/tools/test_check_research_register.py --bundle "$R"
```

* The default check compares the embedded HTML data, register, study files, active Bead inventory, public
  message receipts and all notebook trial and negative-result records. It reconstructs the text of each EE
  entry from its title, summary, original study revision, handoff references and verbatim excerpt. The
  excerpt may come from a different file from the first study file. Both must match.
* `--seal` checks the manifest against the supplied digest and then every listed file. A digest obtained
  solely from that same bundle cannot identify coordinated replacements. The viewer itself is covered by
  this check. The checker never runs its JavaScript.
* `--freeze-report` compares the history checker’s actual per-trial results and revision to the snapshot.
  Run it on the study revision with its corresponding inputs. Default offline mode compares the saved history.
  A digest-only prediction has a named checksum or a literal Python constant. The checker reads that constant
  without importing the archived code. A digest-only scorer in `sources.tsv` is counted separately.
* `--ee` compares the tagged list and its metadata. `--deep` also reads each full body, recorded path anchors
  and outgoing related links. New links can coexist with the original ones. Neither mode edits EE or reads
  session logs.

Exit 0 means the requested comparisons matched. Inspect `review_updates` for newer Bead states, titles,
new tagged entries or unlisted BD-554 reports and diagnostics. Exit 1 identifies an evidence mismatch.
Source drift stops reconstruction so the reviewer can compare the historical and current versions.
Exit 2 indicates malformed inputs, inconsistent records or an incomplete operation. Preserve both versions.

## How the evidence is divided

| File | Contents |
| --- | --- |
| `REGISTER.json` | Original v1 records, Bead snapshot, file digests and EE content fingerprints |
| `SUPPORT.json` | Original study revision phrases, per-trial history, public handoff coordinates and fingerprints, and the expected register and HTML digests |
| `CHECKS.json` | Output from the deep comparison before sealing the directory |
| `EVIDENCE.json` | Independent checks of the earlier packages and selected numeric comparisons |
| `RESEARCH.md` | Search examples, audit limits, and the procedure for recording the next experiment |

Keep these local exports outside version control. The portable checker can compare coordinates to the saved
audit. Only a separate check of the original public assistant messages can verify the fingerprints anew.
The register cannot find experiments absent from the surviving evidence. The optional bundle tests exercise
the fixed December inventory. A later scientific release needs its own reference data and review.
