# Chemistry standards and supported inputs

Use the reader for the intended task. A formula identifies a composition. A molecular graph adds connectivity.
A molar mass needs a composition to which the selected atomic weights apply. None of these operations establishes
the identity of a physical specimen. The [plan](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md) describes
the scope in §§13 and 19, the refusal catalogue in §29.6 and future readers in Appendix I and D-009.

## Available operations

| Name | Edition or profile | Implemented clauses | Refusals and limits |
|---|---|---|---|
| OpenSMILES | [1.0, 2016](https://opensmiles.org/opensmiles.html) | [Reader and writer](../../crates/fchem-molgraph/src/smiles/mod.rs) cover organic and bracket atoms, isotopes, H counts, charges, bonds, branches, ring closures, components, aromaticity, tetrahedral and alkene stereo. | `FCHEM-IO-SMILES-SYNTAX` for malformed text, atom classes, isotope zero, extended ring numbers, titles and unsupported stereo classes. `FCHEM-IO-SMILES-VALENCE` for absent or incompatible [valence rows](../../crates/fchem-molgraph/src/valence_table.txt) or failure to kekulize. `FCHEM-IO-SMILES-STEREO-AMBIG` for conflicting marks, chirality without four ligands or direction marks spanning consecutive double bonds. Canonicalization can return `FCHEM-IO-GRAPH-SIZE-CAP`. |
| SMARTS | [Daylight chapter 4](https://www.daylight.com/dayhtml/doc/theory/theory.smarts.html), `fchem.smarts-subset.v1` | [Queries](../../crates/fchem-molgraph/src/smarts/mod.rs) include element and isotope, H, degree, connectivity, valence, ring tests, charge, aromaticity, tetrahedral parity, Boolean expressions, bond tests and recursion. | `FCHEM-IO-SMARTS-UNSUPPORTED` for unsupported constructs, recursion past depth 8 or more than 200 query atoms. Unspecified stereo cannot satisfy a stereo-specific test. |
| BigSMILES | [Line notation 1.1](https://olsenlabmit.github.io/BigSMILES/docs/line_notation.html) | [One stochastic object](../../crates/fchem-polymer/src/bigsmiles.rs) with positional terminals, repeat units and optional ends, single-bond paired descriptors. | `FCHEM-IO-BIGSMILES-DESC` for nested objects, omitted terminals, indexed, ladder or unmatched descriptors. Unit parsing retains SMILES errors. Distribution and history require separate inputs. |
| PSMILES | [Project head-to-tail profile](../../crates/fchem-polymer/src/spec.rs), §13.4 | Two stars in text order identify head and tail. | `FCHEM-IO-BIGSMILES-DESC` for the wrong number of attachment sites or attachment other than one single bond to one atom. |
| Hill | [Hill system, 1900](https://web.cas.org/marketing/pdf/RTECS_guide.pdf#page=8) | [Browser](../../web/src/figures/shared.ts) and [uses page](../../web/src/uses.ts) list C then H then alphabetical symbols when carbon occurs. Otherwise all symbols sort alphabetically. Isotopes stay with their element and charge stays last by project convention. | Display only. The [formula reader](../../crates/fchem-formula/src/lib.rs) flattens groups and adducts, preserves isotope labels and charge, and orders by atomic number. Invalid syntax returns `FCHEM-ID-FORMULA-SYNTAX`, an unknown symbol `FCHEM-ID-UNKNOWN-ELEMENT` and count overflow `FCHEM-NUM-OVERFLOW`. |
| CIAAW | [Standard atomic weights 2024](https://ciaaw.org/atomic-weights.htm) | The [pack](../../crates/fchem-elements/data/ciaaw-2024.tsv) distinguishes 84 weights from 34 absences. Intervals and uncertainties use the normal-material scope. | `FCHEM-ID-UNKNOWN-ELEMENT` on the standard-weight path for missing weights or isotope labels. A charged composition needs an electron term and returns `FCHEM-ID-COMPOSITION-UNCLOSED` on this path. |
| CODATA | [2022 molar mass constant](https://physics.nist.gov/cgi-bin/cuu/Value?mu) | [Molar mass](../../crates/fchem-elements/src/molar_mass.rs) uses the pack's molar mass constant and uncertainty in g/mol. | No general constants service. The count conversion can return `FCHEM-NUM-OVERFLOW`. |

The SMILES reader treats a wildcard as an attachment site. A query wildcard belongs in SMARTS. The reader
uses the project's perception rules and the canonical writer chooses its own spelling. A supported spelling
does not promise preservation of the input text. No reader is authorized to discard an unsupported field.
Report any observed silent loss as a defect. This inventory describes the source contract. Installed builds
can differ, especially for stereo on ring closures.

## Planned or external formats

No production reader is claimed for the following entries. The codes here are planned failure modes from the
catalogue. An absent reader cannot emit a typed rejection. No input fields are accepted for silent omission.

| Name | Edition or profile | Intended use | Limitation |
|---|---|---|---|
| CTfile | V2000 / V3000, mol and SDF | Molecule and record exchange | Planned `FCHEM-IO-SDF-V2000-OVERFLOW`, `FCHEM-IO-SDF-QUERY-FEATURE`, `FCHEM-IO-SDF-SGROUP-UNMAPPED`. |
| CIF | 1.1 / 2.0 | Cells, symmetry, fractional positions and occupancy | Planned `FCHEM-IO-CIF-DISORDER`, `FCHEM-IO-CIF-MISSING-SYMOPS`, `FCHEM-IO-CIF-CELL-INVALID`. |
| XYZ | Plain XYZ and ASE extXYZ, no pinned edition | Coordinates, units, lattice, periodicity and properties | Planned `FCHEM-IO-XYZ-UNIT-AMBIG`, `FCHEM-IO-XYZ-COLUMN-MISMATCH`, `FCHEM-IO-XYZ-PBC-MISMATCH`. |
| OPTIMADE | Offline profile, no pinned edition | Licensed provider records | Planned `FCHEM-IO-OPTIMADE-LIC` and `FCHEM-IO-OPTIMADE-DISORDER`. |
| SMIRNOFF | OpenFF Sage, no pinned interchange edition | Ordered SMARTS typing | Query support alone supplies no .offxml reader or parameter validation. |
| Cantera | YAML mechanisms, no pinned general importer | Thermochemistry bridge | Fixed mechanisms in research probes do not provide general import. Planned `FCHEM-IO-CANTERA-UNSUPPORTED`. |
| InChI | No pinned edition | External tautomer audit | No native reader or identity conversion. |
| SELFIES | No pinned edition | Excluded as the primary representation | No reader or conversion. |

Run `python3 -IB planning/tools/check_standards.py` from the repository root to check coverage and record
the source hashes. Add `--hill` to compare both web displays with an independent writer using the installed
module, the element pack, formula fixtures and the C1–C12 alkane census. Coverage does not establish conformance.

## Replaying OpenSMILES examples

Use the byte-exact [specification](https://github.com/opensmiles/OpenSMILES/blob/9240a2887158699503605bc838e1de9a9f7883f4/opensmiles.asciidoc)
and [supplementary molecules](https://github.com/opensmiles/OpenSMILES/blob/9240a2887158699503605bc838e1de9a9f7883f4/dy_arom_examples.smi)
from the same revision. Keep the two files outside the checkout, with their original names. Run
`python3 -IB planning/tools/check_opensmiles.py --source "$EXAMPLE_DIR"` with Bun and b3sum available.
The checker pins both SHA-256 digests and records BLAKE3 hashes, counts and failing locations in the
[run log](../delivery/FW-66/log.jsonl). A location such as `421.2` means the second example on line 421.

The selection covers 241 inputs in the specification, including both columns of the optional error recovery
table, and 32 supplementary molecules. We apply strict syntax to the original text even when a repair is
suggested. Grammar fragments, future proposals, illustrations without input strings and the atom-environment
patterns in `dy_arom.smi` are outside this comparison.

Line 186 requires a stable identity for a single neutral helium atom under the
[zero-valence rule](../../crates/fchem-molgraph/CONTRACT.md). The [original FW-66 run](../delivery/FW-66/CLOSEOUT.md)
predates this rule. Uranium and lead on lines 184 and 185 still require a valence refusal.

Each successful reading must reproduce its identity on canonical replay. The checker compares composition,
atom labels, connectivity, bracket hydrogen counts, bond orders outside resonance alternatives and specified
stereo counts. It compares identity across equivalent spellings and checks that distinct groups stay distinct.
Each refusal needs its exact declared code. The check does not independently assign absolute stereochemistry,
determine aromaticity or establish full conformance.

Hydrogen atoms cannot themselves carry a hydrogen count. Write molecular hydrogen as `[H][H]`. The browser
also refuses end-to-end directional marks on cumulenes because v1 cannot represent that configuration.
Older raw modules can accept illegal hydrogen counts and give opposite configurations the same identity.
Keep the original stereo record. The checker reports the browser and raw module separately and exits with
failure if either disagrees. Installation tests exercise replacement bytes directly.

The reader accepts one ASCII record. A trailing space, tab, carriage return, line feed or form feed can
terminate it. Leading blanks, text after a terminator and non-ASCII characters are syntax errors. The
[shared boundary table](../../crates/fchem-elements/tests/data/edges.toml) exercises these cases along
with explicit hydrogen and cumulene records.

### Testing a replacement before installation

For the examples alone, add `--candidate "$MODULE" --sha256 "$SHA256"` to the Python command above.
Use the digest of the intended build. The driver checks the digest again before instantiating the module.
To include the identity witnesses, input boundaries, weighing certificates and censuses, run the following
from `web/` with absolute paths. It does not compile or install anything.

```sh
FCHEM_OPENSMILES_DIR="$EXAMPLE_DIR" bun run check:wasm "$MODULE" "$SHA256"
```

The same checks run in `bun run wasm` before installation. The installer also runs the locked native
bridge tests, which belong to a separate Cargo workspace. Both commands report when the external examples
were omitted because `FCHEM_OPENSMILES_DIR` was unset. An empty or invalid directory setting fails the check.
The historical module is a negative control and cannot qualify as a replacement.
