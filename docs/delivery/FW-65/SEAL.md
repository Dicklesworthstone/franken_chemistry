# FW-65.01 · PubChem identity holdout v1

`pubchem.tsv` is the frozen input to the FW-65.02 and FW-65.03 hunts. It contains 4096 data rows
(392607 bytes including header). The digest covers every byte, including the final LF.

```text
86a2582768ec782a2141295cfd8dbed438cf00070c89c100a2926af371d8c92e  pubchem.tsv
6b9bd0557ff58def7ecd806d88bb31793130c8895a1bdc4b2b456f64d083e11a  source-csv-concatenation
```

Both digests use BLAKE3. Require the committed seal and corpus together before the first hunt. Check the
working files against that revision as well as the digest. Keep failures in the evaluation record. Develop
and debug using the separate [BD-039 discovery inputs](../../../crates/fchem-molgraph/tests/fixtures/pubchem_nih_smoke.tsv)
and independently constructed cases. Never regenerate the holdout from a later response.

## Selection fixed before acquisition

Beads `fc-bd-001-sbgb6.1` comment 1266 recorded the rule at 2026-12-16T01:06:46Z.
The source CSVs arrived during 01:07:13–01:07:33 UTC on the same day.

1. For zero-based `i`, hash the ASCII seed `fchem-fw65-v1`, a slash and the decimal index without
   padding using SHA-256. Read the first eight digest bytes as a big-endian unsigned integer.
   The CID is one plus that integer modulo 50000000.
2. Query PubChem in blocks of 128. Keep candidate order. Skip repeated CIDs, unavailable or incomplete
   records, repeated source InChIKeys or SMILES, and all 20 discovery CIDs and their source keys and
   strings. Exclude SMILES appearing as literal byte substrings in tracked `crates/fchem-molgraph`
   blobs at `79b3e959a4e5b25add579ebd8185100a1704b545`. Do not consult the engine.
3. Stop at 4096 retained records once all five lexical markers below occur, with a cap of 16384
   candidates. Here the first 4096 candidates all qualified. Encode ASCII with tab separators, no quoting
   or escapes and one LF per line. Preserve the source SMILES and InChIKey exactly.

| Marker | Rows |
| --- | ---: |
| Ring digit outside square brackets | 3992 |
| Alternating six-carbon ring spelling `C([0-9])=CC=CC=C\1` | 1527 |
| Bracket charge sign | 710 |
| Bracket isotope prefix | 11 |
| Explicit `@` | 1274 |

Counts overlap. These are spelling checks only. They establish neither aromaticity nor correct stereochemistry.
The exclusions cannot rule out earlier encounters under other spellings. This sample tests the stated
selection only. It carries no population accuracy, independent custody or experimental validation claim.

## Source and offline checks

[PubChem, NIH-origin fields](https://pubchem.ncbi.nlm.nih.gov/), via
[PUG REST](https://pubchem.ncbi.nlm.nih.gov/pug_rest/PUG_REST.html)
`compound/cid/{comma-separated CIDs}/property/SMILES,InChIKey/CSV`.
Only CID and NIH-computed SMILES and InChIKey are retained. Depositor fields are excluded.
See the [T-OPEN source register](../../../data/chemreg/source-register.toml) and
[attribution record](../../../data/chemreg/rights/pubchem-nih.toml). InChIKeys are source identifiers,
with no authority to decide the project's identity semantics.

From the repository root, run `python3 -IB docs/delivery/FW-65/check_seal.py` with `b3sum` on PATH.
It also tests a single-byte mutation in memory. The optional `--raw cache/raw/pubchem/fw65-v1` checks
all source fields and exclusions offline against the original snapshot and Git history. The second digest
covers the concatenation of `discovery.csv` then `0.csv`, `128.csv`, …, `3968.csv` in numeric order,
without added separators. These raw files stay outside version control. Neither check invokes a molecule parser.
