# Gel bounds from authored finite populations

`ambiguity_gel --input PATH|-` computes conditional ideal-network gel bounds from
two user-authored finite joint molar-mass/functionality supports. It keeps every
number-fraction distribution consistent with the supplied moment intervals and
exclusions. It does not select a distribution or fit a parametric family.

This is the finite-support subset of the ambiguity problem in plan §13.4 and
BD-562. Continuous support, general joint stoichiometric uncertainty, nonlinear
sol/strand extrema, and scientific admission require separate work.

## Run the authored control

From the repository root, using the repository's normal Cargo/rch setup:

```bash
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-network --example ambiguity_gel -- \
  --input annex/fchem-rung-network/examples/inputs/ambiguity-gel.input
```

Use `--input -` to read the same document from stdin. The command emits one JSON
record and exits 0 on success or 2 on a typed refusal. `--help` prints the complete
grammar. Authored input cannot be combined with the synthetic control flags.
The existing invocation without `--input` remains the built-in synthetic example.

The supplied fixture is explicitly illustrative. Family A admits the joint
states `(2000 g/mol, f=2)`, `(2000 g/mol, f=3)` and `(2000 g/mol, f=4)`. Its declared
number-average functionality is exactly 3; family B is exactly bifunctional and
the A/B group ratio is exactly 1. The unknown A number fractions are
`(t, 1−2t, t)` with `0 ≤ t ≤ 1/2`. The resulting group-average functionality is
`f_w,A ∈ [3, 10/3]` and the squared A-conversion gel threshold is `[3/7, 1/2]`.
At the declared A conversion `7/10`, only some members of that finite model have
strictly positive gel. The JSON query therefore reports `SomeMembers`.

Adding this independently sourced constraint narrows the squared threshold to
`[4/9, 1/2]`:

```text
moment | a | group-assay | group-functionality | 3 | 13/4 | measurement | independent group-functionality assay
```

Alternatively, adding the following exclusion retains the original three-state
support and records a zero fraction for the tetrol. It leaves only the triol
realization, with squared threshold `1/2` and `NoMember` having positive gel at
conversion `7/10`:

```text
exclude | a | tetrol | independently established tetrol absence
```

These calculations follow the declared ideal A–B network model. The words
`measurement` and the accompanying source labels are retained declarations;
they do not authenticate evidence or establish empirical accuracy.

## Document grammar

Fields are separated by `|`. They may contain quotes, backslashes, Unicode and
internal tabs, but cannot contain `|` or line breaks. Whitespace surrounding a
field is trimmed. Blank lines and whole-line `#` comments are ignored by the
model parser and retained in the original document. Rows may be reordered.

```text
schema | fchem.ambiguity-gel.input.v1
run | RUN_LABEL
family | a/b | FAMILY_LABEL | SOURCE
architecture | a/b | linear/branched/network-precursor | SOURCE
architecture | a/b | star | ARM_COUNT | SOURCE
support | a/b | SOURCE | EXHAUSTIVE_FINITE_JOINT_SUPPORT_PREMISE
population | a/b | POPULATION_ID | MOLAR_MASS_G_MOL | FUNCTIONALITY | SOURCE
moment | a/b | CONSTRAINT_ID | MOMENT | LOW | HIGH | KIND | SOURCE
exclude | a/b | POPULATION_ID | SOURCE
group-ratio | EXACT_N_A_OVER_N_B | KIND | SOURCE
family-product | independent-cartesian | SOURCE | CARTESIAN_FAMILY_PREMISE
conversion | EXACT_P_A | KIND | SOURCE
```

The schema, run, group ratio, family-product premise, and each family's family,
architecture and support declarations are required exactly once. Each family
needs at least one distinct joint population. Declare one architecture row for
each family; the star form additionally requires at least three arms. Structural
arms do not imply a reactive functionality. Family labels, population IDs,
constraint IDs and sources must be nonblank.

Each population row supplies a positive molar mass in g/mol and integer reactive
functionality in `0..=64`. Its number fraction remains unknown, nonnegative, and
part of an exact sum-to-one constraint. Separate molar-mass and functionality
marginals are never implicitly paired. The finite support must be authored and
justified as a joint support; the command does not discretize an unspecified
continuous distribution.

Moments and exclusions are optional. Repeated evidence on the same moment uses
distinct constraint IDs, so all supports are intersected. Every exclusion must
name an existing population and supply its own source. All constraints and
exclusions are assembled together before solving a family. This matters when
an excluded inert population would otherwise make group functionality undefined.
No intermediate family is substituted for the complete authored model.

| `MOMENT` | Meaning over the number fractions | Unit |
|---|---|---|
| `mn` | `E[M]` | g/mol |
| `mw` | `E[M²] / E[M]` | g/mol |
| `mz` | `E[M³] / E[M²]` | g/mol |
| `number-functionality` | `E[f]` | dimensionless |
| `group-functionality` | `E[f²] / E[f]` | dimensionless |

Every queried family must have strictly positive `E[f]` for every admissible
member. A possible zero denominator refuses; cross-multiplying a functionality
constraint does not silently remove an inert member. A sourced positive lower
bound on number functionality or a justified exclusion can establish the
required domain.

`KIND` is `specification`, `measurement`, `illustrative`, or `derived`. Each
quantity retains its whole declared interval. Numerical values use exact
integers, finite decimals, or integer ratios, such as `2000`, `0.7`, or `7/10`.
Exponent notation, `NaN`, infinities and zero denominators refuse. Inputs are
never widened, normalized into different fractions, or replaced by midpoints.

The group ratio is an exact `N_A/N_B` between 1/50 and 50, common to all realizations. An index of 105 is `1.05`, or
`100/105` if family B holds the isocyanate.
Conversion is optional and exact. It uses the original family A definition and
must satisfy `0 ≤ p_A ≤ min(1, N_B/N_A)`; `p_B=(N_A/N_B)p_A`. A conversion interval
or varying ratio needs a richer joint model and is not accepted as a point.

The Cartesian-family premise explicitly allows every admissible A distribution
to combine with every admissible B distribution. If that product is only an
outer relaxation of available evidence, state that in the premise. The
`EveryMember`, `SomeMembers`, and `NoMember` verdicts quantify over the declared
model set. A `SomeMembers` result for an outer relaxation need not identify a
realizable member of the more restricted physical family. Reaching the critical
threshold itself does not establish a positive gel fraction.

## Results, sources and identities

Successful output retains the existing `fchem.network.ambiguity.v1` schema and
adds `input_mode: "authored"`, the run label, and an `input` object containing the
complete original document and every parsed declaration. `synthetic` is `null`
for authored documents: using a file does not establish empirical or synthetic
status. The built-in control keeps `synthetic: true` and identifies its own
input mode. Every model result remains `colour: "Estimated"`, `admitted: false`,
with empty `grants`.

`family_a.id` and `family_b.id` identify the canonical core model declarations:
the numerical joint support, architecture, support source/premise, and sourced
moment/exclusion constraints. Authored labels, per-population sources,
architecture source labels, and quantity origin kinds are also preserved, but
some of those annotations are outside that core identity.

`input.document_id` identifies the complete original UTF-8 document under the
versioned domain `org.franken-chemistry.ambiguity-gel-document.v1`, using the
existing canonical field framing and full content ID. It includes all labels,
source kinds, population sources, comments, ordering and whitespace. Changing
only a population's source label or a moment's origin kind changes this document
identity while retaining the same mathematical family IDs and bounds. A source
change that is itself part of a core declaration also changes that family's ID.
No provenance is crammed into a model's source field or silently discarded.

For a refused bounded UTF-8 document, the single record retains
`input_document`, `input_document_id`, the original typed refusal code, its
reason and next actions. No partial threshold or accepted family result is
published. An unreadable, non-UTF-8 or oversized payload has no retained document
or document identity. Successful results are buffered until both families and
the optional conversion query have been accepted.

## Bounds and validation

Intake is limited to 64 KiB, 512 lines, 2048 bytes per line and 512 bytes per
field. Each family permits at most eight distinct joint populations and twelve
combined sourced moment/exclusion records. The exact solver additionally limits
complete active-set enumeration to 50,000 candidates per family. A bound failure
refuses without dropping records or returning partial extrema. File and stdin
readers consume at most the payload limit plus one byte.

`tests/ambiguity_gel_input_cli.rs` covers authored calculations, evidence-driven
bound changes, contradictory moments, atomic inert-state exclusion, source
escaping, document/model identity distinctions, missing/duplicate declarations,
schema/numeric failures, resource bounds, file/reader intake and preservation of
the existing synthetic command. These regression tests are supplied as code;
their presence is not evidence of execution.

After building the example in an environment with the pinned Rust toolchain,
the standard-library-only process harness accepts the path to that executable:

```bash
python3 annex/fchem-rung-network/tests/ambiguity_gel_input_process.py PATH_TO_BUILT_AMBIGUITY_GEL
```

It exercises native stdin and file input, non-UTF-8 and oversized payloads, one
record per result, strict finite JSON without duplicate keys, exact controls and
source-preserving identities. It never invokes Cargo; every native invocation has
a bounded timeout. Rust compilation and these native regression checks were unavailable in
the editing environment; source/lexical review and independent exact arithmetic
checks of the expected controls are separate from executed Rust validation.
