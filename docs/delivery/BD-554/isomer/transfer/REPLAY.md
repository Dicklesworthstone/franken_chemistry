# Run the diacid calculations

The [research report](README.md) explains the assumptions. Python 3.15.0 on arm64,
Poppler pdftotext 26.04.0, RCH and a cached Ruff 0.17.8 were used. No Rust build
is needed. All new files are written in a fresh scratch folder. The package
omits raw measurements, quarantined source files and the local EE store.

## Try new pure inputs

From this directory, run the synthetic example below. It accepts 2–32 distinct IDs,
positive mole fractions and a single ideal liquid. The default path estimates
ΔCp = Hm/Tm. Supply `delta_cp_J_mol_K` to override it within the supported range.
Optional `steps` are pairs of temperature in kelvins and heat in J/mol in descending
temperature order below fusion. The constant-heat reference ignores these steps.

```sh
rch exec -- python3 -IB -Werror predict.py <<'JSON'
{"components":[{"id":"sample-a","g_mol":140,"tm_K":370,"fusion_J_mol":28000},
               {"id":"sample-b","g_mol":155,"tm_K":380,"fusion_J_mol":32000}],"x":[0.35,0.65]}
JSON
rch exec -- python3 -IB -Werror test_transfer.py
```

The last-solid indices are zero-based. The full-system eutectic composition can differ
from the requested composition. The command prints a typed refusal and exits 2 if the
models disagree on the last crystal, differ by more than 3 K on disappearance, or inputs
are unsupported. Agreement does not imply accuracy. Without the private sources the test
runner only executes the eight synthetic tests.

## Reproduce the study

Start from the repository or extracted package root. This is a replay of exposed outcomes.
The predictor scripts never open the external result documents. The archive scores are
descriptive. For a fresh test, arrange independent custody and freeze before obtaining outcomes.

```sh
set -eu
export TMPDIR="$BUILD_SSD/scratch" RAYON_NUM_THREADS=2
work="$(mktemp -d "$BUILD_SSD/scratch/diacid-replay.XXXXXXXX")"
echo "$work"
q="$work/quarantine"
mkdir "$q"
for id in acs.jced.6b00628 je400686f je200681k je200800f je100749m je500684w; do
    curl --no-clobber -fsSL --max-time 35 "https://trc.nist.gov/ThermoML/10.1021/$id.json" -o "$q/$id.json"
done
for id in C110941 C111160 C505486; do
    curl --no-clobber -fsSL --max-time 35 "https://webbook.nist.gov/cgi/cbook.cgi?ID=$id&Mask=4" -o "$q/$id.html"
done
curl --no-clobber -fsSL --max-time 35 'https://ichbe.sgu.ru/sites/ichbe.sgu.ru/files/text-pdf/2022/04/3-2016_himiya.28-31.pdf' -o "$q/sgu.pdf"
curl --no-clobber -fsSL --max-time 35 'https://sciencejournals.ru/view-article/?a=FizKhim2002002Alenova&j=fizkhim&n=3&v=94&y=2020' -o "$q/binary.html"
curl --no-clobber -fsSL --max-time 35 'https://www.pleiades.online/cgi-perl/search.pl?name=physcha&number=5&page=896&type=abstract&year=18' -o "$q/paper4.html"
```

For the last source, use the local transcription `ant.json` from the study quarantine.
Place a copy in the new `$q` directory. The [2015 issue, pages 20–23](https://ctj-isuct.ru/public/journals/2/2015/v58_n12_2015_full.pdf#page=20)
was accessible through web retrieval. Direct download timed out. For independent
transcription, use this schema with one line of compact JSON and a trailing newline.

- `AN` is a list with the binary melting temperature in °C followed by adipic and azelaic
  mass percentages, all at one decimal place. See the paragraph continuing between columns.
- `ANT` has the ternary temperature followed by adipic, azelaic and sebacic mass percentages
  at one decimal place. `fusion_J_g` has the reported heat and its uncertainty as integers.
- Preserve key order AN, ANT, fusion_J_g. The scorer checks the SHA-256 of the transcription.
  Keep the payload outside Git. The first three computations and the diagram diagnostic
  can run without it. Review any change to the published material before reusing it.

```sh
set -eu
cd docs/delivery/BD-554/isomer/transfer
q="$work/quarantine"
l="$work/lock"
mkdir "$l"
uvx --offline ruff check --no-cache *.py
rch exec -- python3 -IB -Werror study.py "$q" "$q/scores.json"
rch exec -- python3 -IB -Werror external.py "$q" "$l/forecast.json"
rch exec -- python3 -IB -Werror pure.py "$q" "$l/four.json"
rch exec -- python3 -IB -Werror diagnose.py "$q" "$q/diagnosis.json"
rch exec -- python3 -IB -Werror audit.py "$q" "$l" "$q/reveal.json"
rch exec -- python3 -IB -Werror test_transfer.py --work "$work" -v
```

The two manifests refer to relative source paths and the two forecast files in
`$work/lock`. The scorer checks both hashes and regenerates the models. Platform-specific
rounding may change numerical file hashes. Investigate such differences before comparing.
The quarantine contains the six-paper scores, the source diagnostic and both external
comparisons. Keep it private. The transfer model can now be queried for a new fraction
of an existing pair, with that paper's mixture curves withheld.

```sh
rch exec -- python3 -IB -Werror predict.py --withheld "$q" je200800f DG 0.22914670605978654
```

This case deliberately returns exit 2 with both alternatives and the discriminating
measurement. D means 2,2-dimethylsuccinic acid and G means 3-methylglutaric acid.
The other codes in the first study are listed in [the original protocol](../PROTOCOL.md).
N and T denote azelaic and sebacic acid. No calibration is used by the stdin mode.
