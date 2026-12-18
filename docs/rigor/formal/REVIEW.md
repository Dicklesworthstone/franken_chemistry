# Blind audit of the Lean theorem statements (FW-59.04)

A proof shows only what its statement says. This audit checks that the Lean statements say what the FW-56.01 entries
and plan rows say.

## Method

The packet built by `formal/review_packet.py` for this review held:
- the Lean definitions and theorem statements of `Weighing`, `WeighingElim`, `WeighingSite`, `Interval`, `Simplex`
  and `Order`, with every proof, comment and docstring removed;
- the three entries `composition-closure`, `molar-mass-enclosure` and `weighing-command-match`, as
  `docs/rigor/STATEMENTS.md` renders them, without the "Proved in Lean" line;
- the plan rows `IR-2` and `G-DATA-90`, without their pointers to the proofs.

A second agent with fresh context read only the packet: no repository, no build, no web. It was given no narrative.
For each entry it checked quantifiers, boxes and closedness, domain conditions, units and strength. It listed every
binary64, overflow and Rust-behaviour claim as out of scope for the original models.

There were three rounds:

| Round | Packet sha256 (prefix) | Content |
|---|---|---|
| 1 | `6b052b925b499b11` | the statements as committed in `ea28f30` |
| 2 | `fa78ff592d417282` | after the dispositions below |
| 3 | `bcf91aff292e56f9` | round 2 with three `WeighingSite` statements no longer cut short (an extractor bug, below) |

After round 3, the `IR-2` row gained the assumption the reviewer had used to recompute its figures: independent
Gaussian errors with ±1 K = 1.96σ. The packet built from the committed tree (sha256 prefix `de5ba6270071df36`)
differs from round 3's only in that clause.

## Findings and dispositions

| Entry | Finding (round 1) | Disposition | Round 2–3 |
|---|---|---|---|
| `molar-mass-enclosure` | Weights were a function of the term value `(n, W)`, so two identical terms had to take the same weight. "For every wₑ in Wₑ" allows independent choices. | Weights are now a list `ws` matched to the terms by position (`weightedSum`, `Allowed`). | RESOLVED |
| `molar-mass-enclosure` | `hw` and `hW` also constrained terms with count 0, but the entry asks only about present elements. | `Allowed` and every `hW` now apply only where `t.1 ≠ 0`. | RESOLVED |
| `molar-mass-enclosure` | No theorem covered the refused inference "a point at the midpoint of each interval, or treating Mᵤ as exactly 1 g/mol, suffices". | Added `molarMass_endpoints_attained` and `no_single_point_suffices`: when the result is not a point, every single value misses some allowed value. | RESOLVED (note: with interval weights, "Mᵤ exactly 1" is excluded only through the pinned Mᵤ data, which `MolarMassSite` fixes) |
| `molar-mass-enclosure` | No theorem stated the interval itself in kg/mol. | Added `toKgPerMol_eq`. | RESOLVED |
| `weighing-command-match` | No theorem covered the headline about 0.060 g and 0.061 g of water. | Added `WeighingSite.coating_water_headline`, with the exact programmed masses the engine's `weighed` answer reports. The verdicts (`[1,1]`, offset 0; crossing at 99/100 against 10/11 from catalyst and water) match the engine. | RESOLVED |
| `weighing-command-match` | No theorem covered the refused inference "if every mass separately lies in its corrected interval, the command must be jointly possible". | Added `each_possible_does_not_imply_jointly_possible`. | RESOLVED (note: it quantifies over all records; the coating counterexample lies inside the entry's domain) |
| `weighing-command-match` | The entry said "positive scale s in S" but did not say S is a closed interval. `Feasible` has no positivity condition. | The entry's domain now reads "a dimensionless scale s in the closed interval S, whose lower end is positive, and a single offset o in the closed interval O". The theorems hold for every record, so they cover that domain. | RESOLVED |
| `weighing-command-match` | No theorem links `Weighing` to `WeighingElim`. `FloorOK` and `CeilOK` appear in no stated theorem. | Kept as a note. The entry's text does not claim a separate checker for compatible verdicts; only a Rust test name does. | RESOLVED (note) |
| `G-DATA-90` | Lean scales every mass in the basis. The row said "every mass fraction weighed on that balance", which is false on a mixed basis (1 and 1 become 2/3 and 1/3). | The row now reads "on a basis whose masses were all weighed on that balance". | RESOLVED |
| `G-DATA-90` | The text read "(metamorphic;;". | The round-1 extractor caused this; the plan text was correct. | Withdrawn |
| `IR-2` | None. Touching closed intervals correctly give no order. `Valid` is needed only for completeness. | None. | MATCH WITH SCOPE NOTES |
| `composition-closure` | None. The Lean is more general: any nonzero total, any number of slots. | None. | MATCH WITH SCOPE NOTES |

Extractor bug, found in round 2: the extractor cut each statement at its last `:=`. Three `WeighingSite` statements
contain `{ r with slots := [x] }`, so they were cut short. It now cuts at the first `:=` outside brackets. Rounds 1 and
2 had no other statement containing `:=`.

## Outside the original review

The original packet left these claims to separate checks.
- binary64 outward rounding;
- `nₑ ≤ 2⁵³`;
- overflow, where "arithmetic failure leaves the question undecided";
- the 64-slot limit;
- the exact-sum acceptance rule of direct construction;
- `bind`'s recipe-identity check;
- the pinned weights.

Other routes cover some of them:
- `formal/site_endpoints.ts` matches the shipped K-VER endpoints to `MolarMassSite`.
- `formal/match_vs_rust.py` compares `match_command` with the Lean `matchCommand` on at least 10⁴ generated records.
- The `TRUST_MODEL.md` residuals name what is left trusted.

The probability figures in the `IR-2` row (union bound, 2.29 K, 0.445) are not formalized. The reviewer recomputed
them by hand, assuming the errors are independent Gaussians with ±1 K = 1.96σ; the row does not state that
assumption.

## Result

No open discrepancy. Every central rational claim of the five entries has a faithful Lean statement.

## Later addition to the packet

The packet now includes [Binary64.lean](../../../formal/FChem/Binary64.lean) and the water example from
`MolarMassSite`. The three review rounds above predate these additions. The new proof models finite bit patterns
as rationals and proves that rounding each exact endpoint outward gives the tightest enclosing binary64 pair.
Any finite pair passing the exact comparison includes that pair. This leaves the implementation of the Rust
conversions and intermediate fs-ivl arithmetic to separate checks. They were reviewed separately in two rounds.

## Binary64 review

The method was the same as above. A fresh agent read only the packet: the `Binary64` definitions and statements,
the water theorems in `MolarMassSite`, and `Interval` for meaning, all checked against `molar-mass-enclosure`. It was
given no repository, build, web access or narrative, and had not seen the proofs.

| Round | Packet sha256 (prefix) | Content |
|---|---|---|
| 1 | `31abac438dc58c70` | the packet built at `4d41e4d` |
| 2 | `8171bf0e362055b1` | after the two dispositions below |

The packet at `f10a857` (`d220f12c9159b045`) differs from round 2's only in the reviewer's two
wording suggestions, which are applied as worded.

| Finding (round 1) | Disposition | Round 2 |
|---|---|---|
| Every binary64 theorem assumes both exact endpoints are `Stored`: a numerator in [−2¹²⁷, 2¹²⁷) over a positive denominator. The entry neither stated nor derived this, so its containment claim said more than is proved. | The domain now says the exact endpoints are 128-bit rationals, each a signed 128-bit numerator over a positive denominator, and that a computation whose exact result would not fit is refused. That is how the Rust `Rational` is stored, and its checked arithmetic refuses on overflow. Fitting implies `Stored`. | Resolved |
| "In kg/mol both quantities scale by 1/1000" is wrong for the binary64 result, which is the scaled exact interval rounded outward. | The packet at `f10a857` said the exact result scales by 1/1000, and the binary64 result contains the scaled interval and is not computed by dividing the g/mol pair. | Containment resolved. See the Rust correction below. |

The reviewer listed these as scope, not findings. Lean models one outward rounding of the exact interval. The engine
instead rounds outward at each fs-ivl step, and its pair is checked separately: K-VER decodes both bounds exactly and
refuses unless they enclose the exact endpoints (`58402d8`). That is the `passes` comparison, so `mem_outward` then
gives every true value. The overflow refusal is engine behaviour that Rust tests check and Lean does not.
`water_rounding` states only `passes` facts about the water pair. It does not state that `outward` equals that pair.

Result: no unsupported inference or missing hypothesis in the binary64 statements or the water theorems, checked
against the entry's domain and proposition.

### Rust unit conversion after the review

The packet at `f10a857` incorrectly described how the engine computes the kg/mol pair. In
[`scale_by_molar_mass_constant` and `convert`](../../../crates/fchem-elements/src/molar_mass.rs), Rust computes
the g/mol interval first. It scales the exact interval by 1/1000 and divides the binary64 interval by the
point interval [1000, 1000] with outward rounding. [`enclosure_pair`](../../../crates/fchem-admit/src/enclosure.rs)
returns those bounds. The proposition retains the containment guarantee. The calculation convention now
describes this division separately. This source check falls outside the two review rounds above.
