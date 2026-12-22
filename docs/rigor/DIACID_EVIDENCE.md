# The missing diacid mixture and the heat it would require

**Estimated, retrospective.** BD-554, `fc-bd-001-t1jkw`, 21 December 2026. The locked calculation passes
both screens under two readings of the previously missing mixture. The readings disagree, and the printed
mole column fails a basic check. Retain the earlier 5/10 joint score. A separate diagnostic now puts a
stronger constraint on a model with 20 adjustable coefficients. It concerns the heat of another mixture.

Here A means adipic acid, L glutaric, N azelaic and T sebacic. Letters in a system name also give the order
of the mole fractions. The historical [forecast](../delivery/BD-554/isomer/transfer/FOUR.md) and
[earlier replay](../delivery/BD-554/isomer/transfer/mechanism/README.md) remain unchanged. Neither primary
miss, LNT or ALNT, is reversed. The studies share authors, data and exposure. There is no validation grant.

## What the source supports

The [2016 abstract](https://doi.org/10.1134/S0036024416060091) supplied no numerical ALT endpoint. The
[2018 dissertation transcription, appendices A and Б](https://www.dissercat.com/content/fazovye-ravnovesiya-v-sistemakh-iz-dvukhosnovnykh-karbonovykh-kislot-hooc-ch2n-cooh-n3-4-7)
supplies a candidate. Table А1.12 has a positive three-component row with coincident thermal effects.
The label near heating curve Б2.8 gives the same temperature, but its caption gives a different composition.
Both mass compositions sum to 100%. The printed table mole values sum to 100.9%. Keep the printed values
flagged. Compute each composition afresh as the normalized amounts wᵢ/Mᵢ using the original molar masses.
For the damaged formulae in Б2.8 use the visible chain indices 3, 4 and 8. A facsimile is needed.

| Provisional reading | Path ΔT, K | Path max abs Δx | Constant-heat ΔT, K | Constant-heat max abs Δx |
|---|---:|---:|---:|---:|
| А1.12 | −1.147597 | 0.020536 | +0.762979 | 0.024313 |
| Б2.8 | −1.147597 | 0.021223 | +0.762979 | 0.029208 |

ΔT is forecast minus reading. The limits were 3 K and 0.05 in **mole** fraction. Counting either reading
once would move the temperature, composition and joint scores from 9/10, 5/10 and 5/10 to 10/11, 6/11
and 6/11. The [2017 ALN abstract](https://doi.org/10.1134/S0036024417110097) and
[2018 ALNT abstract](https://doi.org/10.1134/S0036024418050199) remain separate sources. A search of the
Russian and English titles, authors, proceedings, thesis records and corrections found no usable ALT or
ALNT heat with uncertainty. They remain unscored. There is no evidence here for independent lots, last
solid identities, or a match between the loaded mass and the equilibrated liquid.

### Why the basis matters

[endpoint.py](../delivery/BD-554/isomer/transfer/mechanism/endpoint.py) checks 93 rows in 14 tables.
Allow half of the last displayed unit on either side of each number, including whole percentages, clip at
0 and 100, and require an exact 100 g batch. For every mole interval [lᵢ, uᵢ] require
`lᵢ Σ(wⱼ/Mⱼ) ≤ 100 wᵢ/Mᵢ ≤ uᵢ Σ(wⱼ/Mⱼ)`. These are linear inequalities. The implementation checks
vertices with rational arithmetic after mass closure. An independent test intersects the allowed ranges
of total moles. Both methods agree on all 93 rows. The display rule is a sensitivity check, without an
assumed statistical interpretation. It cannot assign a fault to the author, printer or transcription.

* **14 inconsistent rows.** Two mass sums and seven mole sums are outside their display intervals,
  with one row in both groups. Six other rows have incompatible conversions. All five interior rows of
  А1.2 are in this last group. Locations in the output give the table suffix and one-based data row.
* **Ten coincident points.** Compare the nine with prior coordinates separately. Only AT flips a
  pass/fail decision. Using the column labels in А1.2 changes the path composition error from 0.04346
  to 0.13945. Its heading and column orders differ. The caption Б2.2 agrees with the prior mass
  composition. Do not repair it by switching columns. The ANT table and caption differ by 0.01239 in
  maximum mole fraction. The LT and AN caption indices are damaged or inconsistent.
* **AN remains unresolved.** А1.6 agrees with [Table 2 of the 2020 paper](https://sciencejournals.ru/view-article/?a=FizKhim2002002Alenova&j=fizkhim&n=3&v=94&y=2020).
  The [2015 report](https://ctj-isuct.ru/public/journals/2/2015/v58_n12_2015_full.pdf#page=21) differs by
  0.14141 mole fraction and 0.4 K. The mass gap is at least 12.5 percentage points at the printed
  resolutions. Even treating either displayed percentage as a mole percentage leaves at least 7.3565
  mass points across all four interpretations. This tests basis confusion only. Five of the six 2020
  binary temperatures exceed the stated 353.15 K measurement ceiling. Recover scan logs and definitions.

## A check on the liquid model

This is a post-reveal calculation on the same pure reference path as the
[earlier inverse model](../delivery/BD-554/isomer/transfer/mechanism/README.md). The extension uses
the previous 20-parameter diagnostic. For temperature θ and binary anchor θᵢⱼ, the excess molar Gibbs
energy in kJ/mol is

```text
Σᵢ<ⱼ xᵢxⱼ { Rθ [aᵢⱼ + bᵢⱼ(xᵢ−xⱼ)] + [Ωᵢⱼ + Ψᵢⱼ(xᵢ−xⱼ)] (1−θ/θᵢⱼ) }
 + Σᵢ<ⱼ<ₖ xᵢxⱼxₖ { αᵢⱼₖ θ/(350 K) + βᵢⱼₖ (1−θ/(350 K)) }.
```

Fix a and b by simultaneous coexistence at each binary coordinate. Vary the six Ω, six Ψ, four α
and four β. Compute partial energies by differentiating extensive energy with respect to amounts.
At the claimed equilibrium all present liquid components must have zero chemical potential difference
from their pure solids. At fixed composition the temperature derivative of that difference there is
−Lᵢ/θ. A negative partial heat Lᵢ therefore favors solid on initial warming, contrary to simple
clearing. A nonnegative Lᵢ is only a necessary condition in this model.

Use all 12 combinations of AN, AT and NT sources. The three digits in the output refer to these pairs
in that order. Zero uses the 2020 table, one uses [JCED](https://trc.nist.gov/ThermoML/10.1021/acs.jced.6b00628.html)
and two uses 2015 for AN only. The objective is the larger absolute discrepancy in the two reported heats,
each divided by its quoted half-width. A value at most one would put both inside their intervals.

| Coordinates held fixed | Equations including two heat centers, rank | Liquid tests | Signs | Best to worst minima |
|---|---:|---:|---:|---:|
| Prior sources | 15 | 387 | 25 | 1.03548–6.33353 |
| Add ALT table | 18 | 450 | 28 | 6.08319–10.74589 |
| Add ALT caption | 18 | 450 | 28 | 6.23940–11.55731 |
| Add table and shift LNT by −0.04 K | 18 | 450 | 28 | 5.94954–10.50031 |
| Add caption and shift LNT by −0.04 K | 18 | 450 | 28 | 6.10313–11.31960 |

Without the signs, all 60 cases can fit both heat centers while clearing the sampled liquid tests.
The grid covers binary and ternary alternatives in tenths at each higher-order temperature. It leaves
unsampled compositions. Adding either ALT reading rules out the earlier free perturbation proportional
to x_A x_L x_T (1−θ/θ_ALNT) at ALT. Yet the two missing heat rows increase rank from 18 to 20.
Thus both heats can still vary independently under the equalities alone. This does not establish any
physically stable continuation.

### The decisive contradiction under fixed coordinates

The heat of **ANT alone** is sufficient. For each of the 48 cases with ALT, start with the 16 coexistence
equations. Require nonnegative partial heat for A in AN, T in NT and A in ALT. Add one more sign, T in
LNT or T in ALNT. Express the ANT heat functional as a linear combination of these rows. The equality
weights are free and the weights on the four nonnegative heats must be nonnegative. This directly bounds
ANT heat from below without supplying either observed mixture heat or sampling any alternative liquid.

Both four-sign choices give bounds in all 48 cases. Using both necessary conditions, the smaller of the
24 nominal case bounds is **284.998 J/g**, rounded down. The corresponding minimum after the LNT stress
is **283.394 J/g**. Even using only the LNT fourth sign gives at least 282.176 and 279.634 J/g respectively.
The [2015 ANT interval](https://ctj-isuct.ru/public/journals/2/2015/v58_n12_2015_full.pdf#page=22) ends at
224 J/g. The [2016 LNT heat](https://ichbe.sgu.ru/en/node/756) plays no role in this direct bound.

[coexistence.py](../delivery/BD-554/isomer/transfer/mechanism/coexistence.py) checks rational dual
weights on the rounded matrices. Its output rounds these lower bounds down to integer mJ/g. A separate
linear program checks the full signs and liquid grid with a 10⁻⁷ numerical residual ceiling. In the baseline
a direction with zero multiplier at floating-point precision needed an additional row for the exact dual.
The 12 previous objectives agree within 10⁻⁷. Complex differentiation of independently assembled extensive
energies agrees at 156 input combinations, including repeats. Rank uses a relative 10⁻¹⁰ singular-value
cutoff. Exact arithmetic starts after matrix construction. These are conditional **Estimated** calculations.

The single LNT shift repeats a prior sensitivity example. It does not cover joint errors in compositions,
pure transitions, heats, pressure or experimental assignments. The next test needs a legible ALT source
and independently held matched specimens. Check AN and AT liquid compositions, assign the phases at
ALT and ANT, then measure ANT fusion heat separately from solid transitions. Freeze the
[matched-lot panel](../delivery/BD-554/isomer/transfer/mechanism/PANEL.md) and the joint uncertainty
rule with the custodian before opening results. Do not select an OCR reading by fit.

## Reproduce without importing source records

Use the original off-repository work directory with `lock/` and `quarantine/` and a separate private
supplement directory with the [ALN abstract](https://www.pleiades.online/cgi-perl/search.pl?name=physcha&number=11&page=2065&type=abstract&year=17)
as `aln.html` and the dissertation page as `alenova-page.html`. The normalized appendix digest covers
every paragraph from Приложение А through Рисунок Б2.10, inclusive. HTML entities are decoded, internal
whitespace collapsed and paragraph lines joined with LF. The digest is
`ce31344c5ff08bd13d13f6703d6eb652f3e38c02a713eadc1bf8562e55ad617c`. Require the original author, date,
title, locks and source pins. Review drift before any substitution. There is no new measured corpus.

```sh
M=docs/delivery/BD-554/isomer/transfer/mechanism
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
rch exec -- python3 -IB -Werror "$M/test_endpoint.py"
rch exec -- python3 -IB -Werror "$M/test_coexistence.py"
rch exec -- python3 -IB -Werror "$M/endpoint.py" "$work" "$supplement"
rch exec -- python3 -IB -Werror "$M/coexistence.py" "$work" "$supplement"
rch exec -- python3 -IB -Werror "$M/test_endpoint.py" --work "$work" --supplement "$supplement"
rch exec -- python3 -IB -Werror "$M/test_coexistence.py" --work "$work" --supplement "$supplement"
```
