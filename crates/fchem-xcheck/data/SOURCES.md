# Sources for the FW-58.01 clean-room transcription

This directory holds a second, independent transcription of the CIAAW standard atomic weights and of the CODATA
2022 molar mass constant:

- `ciaaw-2024-second.tsv`: 84 elements, 14 `interval` and 70 `value`.
- `codata-2022-mu.tsv`: M_u.

The source pages are IUPAC/CIAAW, De Gruyter and NIST material with their own terms. Byte-exact copies were kept
outside the repository, in a session scratch directory that is not durable, so anyone who needs the bytes later
must fetch the pages again and compare the hashes. The NIST page will not match
(see S4).

## Sources

| Tag | URL | Retrieved (UTC) | Saved file (scratchpad `fw58-sources/`) | Bytes | BLAKE3 (b3sum 1.8.7) |
|---|---|---|---|---|---|
| S1 | https://www.ciaaw.org/atomic-weights.htm | 2026-12-15T15:12:24Z | `ciaaw-atomic-weights.htm` | 21501 | `8d867196de03df41c1e753f97a0816a9ceb096a8f85450509ef60ebeba36d2e2` |
| S2 | https://www.ciaaw.org/abridged-atomic-weights.htm | 2026-12-15T15:12:25Z | `ciaaw-abridged-atomic-weights.htm` | 18489 | `34aa87a11fc6aeacd18150f622e1aa8f2cf3dd155c65e13e434d3bd2741b85fd` |
| S3 | https://opus4.kobv.de/opus4-bam/files/54844/Prohaska-et-al_TSAW-2021-PAC-2022.pdf | 2026-12-15T15:13:35Z | `iupac-tr-2021-pac-2019-0603-bam-opus4.pdf` | 2230814 | `3b1fed9c545e53921b16842607de351a469ea627e7bc970b3921e44678f14a9a` |
| S4 | https://physics.nist.gov/cgi-bin/cuu/Value?mu | 2026-12-15T15:14:09Z | `nist-cuu-Value-mu.html` | 8171 | `6d59d8500eb6b28a8277a4431a4297b4382a1030fa5c01d64a6bef399621c3fc` |

SHA-256 of the same files, for tools that lack BLAKE3:

- S1: `b48282594b1fb01eee3cbc9d469ce5e3483b628157ea1b09ede33e3476895cf2`
- S2: `f9e9554471749c55a624aec55151922470a7f4104c62811eb194fed9731b907d`
- S3: `d99a07546330ae4f64597e69bca9f050a4d07d01db571e361bc7ebc2a3ba2e2f`
- S4: `d1ed94ed677bba259929a7a50ea60c5c44d18b10b01acf7d332da197cce06fbb`

Notes on each source:

- **S1 and S2** were fetched with `curl` (HTTP 200). The pages are titled "Standard Atomic Weights 2024" and
  "Abridged Standard Atomic Weights 2024".
- **S3** is the latest IUPAC technical report: T. Prohaska et al., "Standard atomic weights of the elements 2021
  (IUPAC Technical Report)", Pure Appl. Chem. 94(5), 573–600 (2022), https://doi.org/10.1515/pac-2019-0603. It
  carries a CC BY-NC-ND 4.0 licence.
  - The publisher's URLs (`degruyterbrill.com/.../pdf` and `/html`) returned HTTP 202 with an empty body to curl,
    and HTTP 405 to the web-fetch tool.
  - The BAM repository returned an "Anubis" bot-check page to curl. It was not bypassed.
  - The PDF was then retrieved through Claude Code's web-fetch tool, which saved the server's raw binary bytes.
    That file was copied byte for byte (`cp -p`), and the retrieval time is the saved file's mtime. pdfinfo reports
    28 pages, matching the stated file size of 2230814 bytes.
  - S3 is not a transcription source. Its Table 1 digits use a font with no Unicode mapping, so `pdftotext` drops
    them. S3 was used only for judgement call 2 and for the visual cross-check described below.
- **S4** was fetched with `curl` (HTTP 200). The page embeds a per-request Cloudflare script with a ray id, so a
  new fetch will have different bytes and a different hash, even though the values are the same.
- **Not retrieved:**
  - The IUPAC news item "Standard atomic weights of three technology critical elements revised"
    (https://iupac.org/standard-atomic-weights-of-three-technology-critical-elements-revised/) returned HTTP 403
    to curl, so it is not used.
  - No Pure and Applied Chemistry technical report for the 2024 revisions of Gd, Lu and Zr was found. S1 is the
    only source for those three values.

## Transcription convention

- **Digits are copied verbatim.** The only change is that the digit-grouping spaces inside a number are removed.
  These are `&nbsp;` (U+00A0) on S1/S2, except for one plain U+0020 (judgement call 4). Nothing is rounded, and
  trailing zeros are kept (`72.630`, `118.710`, `162.500`, `196.966570`, `208.98040`).
- **`kind`:**
  - `interval` when S1 writes `[a, b]`. Then `low` = a and `high` = b.
  - `value` when S1 writes `v(u)`. Then `value` = v, and `unc_paren` = the digits of u verbatim (Yb: `10`).
- **`uncertainty`** is derived, not copied. It is `unc_paren` placed at the decimal place of the last digit of
  `value`, which is the meaning of concise notation. Examples:
  - 4.002602(2) gives `0.000002`.
  - 173.045(10) gives `0.010`.

  It is the CIAAW-published uncertainty of the standard atomic weight, not a CODATA-style standard uncertainty
  (judgement call 3).
- **`abridged`, `abridged_pm`:** the S2 value and its ± value, verbatim, for all 84 elements.
- **`conventional`:** filled for interval rows only, with the S2 abridged value (judgement call 2). It is empty for
  value rows.
- **`notes`:** the S1 footnote letters (g, m, r), space-separated.
- **`source`:** `S1;S2` (S1 for low/high/value/unc_paren/notes; S2 for abridged/abridged_pm/conventional).
- **Empty fields** mean "not applicable".
- **M_u** is written with grouping spaces removed, and the page's "x 10^-3" is written as `e-3`. The unit is
  copied as `kg mol^-1`.

## Judgement calls

1. **Edition.** The task asks for the "2024 or latest" table, so I used S1 as published, including the 2024
   revisions. S1 says: "The most recent Standard Atomic Weights are presented in this Table and they are based on
   the "Atomic Weights 2021" report. Standard Atomic Weights of gadolinium, lutetium, and zirconium have been
   revised by the CIAAW in 2024 and these revisions are included in this table."
2. **Conventional values are the abridged values of the interval elements.** CIAAW no longer publishes a separate
   conventional table. S3 (p. 581) says: "The "conventional atomic weights" of previous reports for interval
   elements were included in this column in order to provide a single table for further usage. The previous
   "conventional atomic weights" can be extracted from this column except that for hydrogen, which was 1.008, and
   has been expanded to 1.0080 to provide a lower uncertainty value in column 8."

   The same page adds: "For these elements, a single value is provided in column 7, replacing the former
   conventional atomic weights for education, trade and commerce published in a "Table of Conventional Atomic
   Weights" in previous reports [2, 18, 19]."

   So `conventional` for H is `1.0080`, not the former `1.008`.
3. **Meaning of the uncertainty.**
   - S1 says: "The reported uncertainties of the standard atomic weights are such that the atomic-weight values of
     normal materials are expected to lie in the given interval with great certitude", and gives "Ar°(Ir) =
     192.217 ± 0.002". That matches the table entry `192.217(2)` and confirms the concise-notation expansion.
   - S3 (p. 580) adds that "an atomic-weight uncertainty is a consensus based on expert judgement".
   - Do not treat `uncertainty` as a standard uncertainty.
4. **Cobalt's grouping space.** S1 writes `58.933 194(3)` with a plain space, where every other entry uses
   `&nbsp;`. I treated both as grouping spaces: value `58.933194`.
5. **Omitted elements.** 34 elements have `&mdash;` in S1 and are left out: Tc, Pm, Po, At, Rn, Fr, Ra, Ac and
   Np–Og. Th, Pa and U have values and are included.
6. **Footnote disagreement.** S1 marks hafnium `g`, but S2 gives hafnium no footnote. S3's 2021 table also marks
   hafnium `g`. `notes` follows S1. All other footnote sets agree between S1 and S2.
7. **Values that differ from what I expected.** Zr `91.222(3)`, Gd `157.249(2)` and Lu `174.96669(5)` differ
   from S3's 2021 table, which on visual inspection of pp. 582–583 gives Zr 91.224 ± 0.002, Gd 157.25 ± 0.03 and
   Lu 174.9668 ± 0.0001. These are the 2024 revisions named in S1, and S1 wins. The S2 abridged values for Zr
   (`91.222 ± 0.003`) and Gd (`157.25 ± 0.01`) also differ from S3's column 7–8.

## Self-check (scratchpad `fw58-check/`)

- **`check_fw58.py`** (BLAKE3 `79d9fc034fa05b998d26fa96052be217a2c9205fa85e8d4fefc49541763136b8`) re-parses S1,
  S2 and S4 from the saved HTML bytes with regular expressions. It recomputes every TSV column, including the
  derived `uncertainty` and `conventional`, and compares field by field.
  - Result: 84/84 rows, 1008/1008 fields and 5/5 M_u fields agree. Exit 0.
  - The 84 rows are 14 interval and 70 value.
  - The first run failed: my hand-typed draft had one extra empty field in each of the 14 interval rows. I fixed
    this by removing the extra tab. No values changed.
- **`mutate_and_check.py`** (BLAKE3 `430f522e167fb37ddcae49ea79bfb49dda0df971b184ec9e81df0a8088b36b10`) writes
  mutated copies to the scratchpad `fw58-mutants/`:
  - In the CIAAW copy, Fe `55.845` becomes `55.846`. The checker exits 1 with `Fe.value: tsv='55.846'
    source='55.845'`.
  - In the CODATA copy, M_u `...105e-3` becomes `...106e-3`. The checker also exits 1.
- **Visual cross-check against S3** (pp. 581–583): all 14 intervals and their column 7/8 values match S1/S2.
- No comparison was made with the project's existing pack, which the transcriber has not seen.

Output hashes at hand-off (BLAKE3):

- `ciaaw-2024-second.tsv`: `152920c3dea42afd8ace86bb17092a08fee7821b73aacee6499dd790ab8a91b9`
- `codata-2022-mu.tsv`: `7c811d5bc7ccd4904ee4cf01ade333be51fe7470830ddea77435300eaecc5769`

## Statement

The transcriber did not open or search the project's existing atomic-weight pack or any file derived from it.

The only repository file read was `AGENTS.md`, for process rules. The files in this directory were written from
the saved sources alone. — Claude (Opus 5.5), clean-room transcriber for FW-58.01, 2026-12-15
