# Why temperature alone failed the diacid test

**One previously missing forecast hit temperature and missed composition.** The second
[locked calculation](../FOUR.md) predicted 70.014 °C for adipic, glutaric and azelaic acids
(ALN). The [2017 publisher abstract](https://www.pleiades.online/cgi-perl/search.pl?name=physcha&number=11&page=2065&type=abstract&year=17)
reports 70 °C to whole degrees. The calculated adipic mole fraction was 0.0937. The reported
mass percentages convert to 0.2042, taking the last percentage on the same basis as the first
two. That 0.1105 error exceeds the prespecified 0.05 limit. The displayed temperature precision
cannot establish hundredth-degree accuracy.

The new comparison extends the [previous replay](../README.md) to ten of eleven systems.
Nine passed the ±3 K screen, five passed composition and five passed both. The
[ALT abstract](https://www.pleiades.online/cgi-perl/search.pl?name=physcha&number=6&page=1293&type=abstract&year=16)
gives no numerical result. Both original primary failures stand. Papers overlap, several
endpoints were already exposed, and there was no independent custodian. All calculations
here are **Estimated**. No new substance, preparation route, physical validation or cooling
recommendation follows. [The next experiments and scoring instructions](PANEL.md) include
the letter key and the three most informative binary tests.

## Can a different pure saturation curve fix it?

In a homogeneous ideal liquid at fixed pressure with positive fusion enthalpy, the saturation
fraction of a particular pure solid rises with temperature. A partner-independent transfer
curve has the same restriction. Suppose two mixtures in the same paper report the same last
crystal, yet the one with less of it clears at a higher temperature. Even after allowing
each row its compiler-expanded temperature uncertainty, an additional symmetric allowance
of at least half the remaining gap is necessary to fit both.

| Source and comparison | Temperature reversal | Sum of expanded radii | Extra allowance per row |
|---|---:|---:|---:|
| [Adipic in AB and AL](https://trc.nist.gov/ThermoML/10.1021/je100749m.html) | 10.51 K | 1.94 K | 4.285 K |
| [Suberic in OS and HO](https://trc.nist.gov/ThermoML/10.1021/je400686f.html) | 7.99 K | 4.06 K | 1.965 K |
| [2,2-dimethylsuccinic in DG and DP](https://trc.nist.gov/ThermoML/10.1021/je200800f.json) | 6.00 K | 4.07 K | 0.965 K |

Here O is suberic, S is 2,3-dimethylsuccinic and H is 3-methylheptanedioic. The algorithm
scans all 513 interiors, retaining the largest remaining gap per pair of diagrams.
At assumed mole-fraction radii of 0, 0.001, 0.0025 and 0.005 it finds 14, 10, 5 and 2 such
diagram comparisons. The three displayed witnesses persist at 0.001. These are sensitivity
checks. Per-row 95% compiler estimates do not yield simultaneous coverage, and solid labels
in an archive cannot establish form identity.

The same order test at multicomponent coexistence finds six reversals on the 2020 binary
basis. In [ALNT](https://doi.org/10.1134/S0036024418050199) versus
[LNT](https://ichbe.sgu.ru/en/node/756), the sebacic ordering survives independent
temperature perturbations below 3.70 K and mass-percentage perturbations below 1.478 points
per component. Even allowing one point, the required cold/warm activity-coefficient ratio
is below 0.932 with the same pure solid. In ALN versus ANT the adipic reversal survives
8.85 K and 2.135 points respectively. `closure.py` evaluates the vertices of each mass
box intersected with the 100% constraint, where the fractional-linear mole ratios reach
their extrema. These thresholds describe what would erase the ordering. They are sensitivity limits.

## What one measured binary point buys

[branches.py](branches.py) takes one published eutectic temperature and composition per
pair. It does not use the interior observations to fit that pair. Eutectics may themselves
have been inferred from the published curves. This is retrospective interpolation with
extra information. The transfer calibration excludes the entire target paper as before.

For first mole fraction x with eutectic e, set u = ln a₁(e) − ln e and
v = ln a₂(e) − ln(1−e) using the solid reference at the observed temperature. Take
c = u/(1−e)² to the right and c = v/e² to the left. Use

```text
ln a₁ = ln x     + u + c [(1−x)² − (1−e)²]
ln a₂ = ln(1−x) + v + c [x² − e²].
```

Both partials join continuously, obey Gibbs–Duhem and recover the pure endpoints.
The dimensionless mixing Gibbs energy has curvature 1/[x(1−x)] − 2c. Check each side at
its minimum and refuse nonpositive curvature. The curvature can jump at the join. The
joined model is empirical and does not explain the latent heat.

| Abstract coordinates | Rows scored | MAE | Within 3 K | Reported last crystal |
|---|---:|---:|---:|---:|
| Pure path without mixture anchor | 513 | 2.44 K | 379 | 511 |
| Transfer without mixture anchor | 513 | 1.67 K | 439 | 510 |
| Redlich–Kister, pure path | 481 | 2.51 K | 334 | 480 |
| Joined, pure path | 513 | 1.88 K | 409 | 512 |
| Joined, transfer | 513 | 1.52 K | 451 | 512 |

The Redlich–Kister screen refused OS and ST. Transfer on those same 481 scored rows had
1.66 K MAE. Joined transfer improved 19/33 pair means. The structured-record variant
reversed the aggregate gain, with 2.51 K against 1.91 K on the same 373 rows. Nine diagrams
lack structured compositions and one more failed curvature. Keep both readings. AP and LP
in the archive place the switch outside the observed gap. The DN abstract lies 0.0003
outside its gap. No point was flipped or rejected on the basis of the measured phase labels.

## Why one temperature-dependent coefficient per pair also fails

Keep the [previous binary potential](../excess.py) and pure paths. For each pair ij at
its binary eutectic temperature Tᵢⱼ, determine a and b from the two chemical potentials.
Let only the symmetric coefficient vary with reciprocal temperature.

```text
gᴱ/(RT) = Σᵢ<ⱼ xᵢ xⱼ [aᵢⱼ + bᵢⱼ(xᵢ − xⱼ) + dᵢⱼ]
dᵢⱼ = Ωᵢⱼ/R (1/T − 1/Tᵢⱼ)
hᴱ = Σᵢ<ⱼ xᵢ xⱼ Ωᵢⱼ
```

The enthalpy follows by differentiation at fixed composition. At each ternary observation
let rᵢ be the missing log activity after the binary terms, and F = Σ xᵢrᵢ. The partial
molar equations imply xᵢ xⱼ dᵢⱼ = F − xₖ(rₖ + F) for the remaining component k.
All three coefficients are determined without the calorimetry. Adding the excess heat
to the pure fusion path at the **observed** composition gives a separate check.

| Ternary | Implied Ω for NT, kJ/mol | Implied heat, J/g | Published heat, J/g |
|---|---:|---:|---:|
| [LNT](https://ichbe.sgu.ru/en/node/756) | +21.7 | 143.5 | 82 ± 10 |
| [ANT](https://ctj-isuct.ru/public/journals/2/2015/v58_n12_2015_full.pdf#page=22) | −80.8 | 131.0 | 212 ± 12 |

These use the [2020 binary table](https://sciencejournals.ru/view-article/?a=FizKhim2002002Alenova&j=fizkhim&n=3&v=94&y=2020).
The quantities are model implications at nominal conditions. They are neither measured
interactions nor new blind predictions. The inversion can be ill-conditioned near a binary
temperature. We refuse an unresolved denominator.

* Across the 3 AN × 2 AT × 2 NT choices from 2020, the
  [2015 report](https://ctj-isuct.ru/public/journals/2/2015/v58_n12_2015_full.pdf#page=21)
  and [JCED abstracts](https://trc.nist.gov/ThermoML/10.1021/acs.jced.6b00628.html),
  11 nominal sets passed the liquid curvature screen. All 11 missed both nominal heat
  intervals. With AN from 2015 and AT and NT from JCED, stability remained unresolved.
  The 12 substitutions share data and have no independent statistical weight.
* [stress.py](stress.py) tests the necessary equations before requiring stability. With
  ternary temperatures allowed ±3 K and each ternary mass percentage ±0.5 points subject
  to mass balance, all 12 choices still require Ω for NT below −14 kJ/mol in ANT and
  above −14 kJ/mol in LNT. This separator was selected after examining the inversions.
  Every retained box is checked by interval arithmetic with subdivision, including log
  activities, compositions and inverse temperature. Floating-point bounds are approximate.
  The pressure, selected binary data, pure paths and reference crystal forms stay fixed.
  Those uncertainties could change the decision. The heat comparison uses nominal points.

This rules against repairing this model by adjusting one shared NT coefficient under
the stated assumptions. It cannot distinguish more complex interactions from incorrect
pure properties, a different solid, specimen effects or a different experimental endpoint.
Measure the phases and heat together before fitting another term.

## Replay

Run the [parent replay](../REPLAY.md) through the locked forecasts first, retaining
`$work` with the private sources and `lock` folder. In a fresh copy include the original
`before.sha256` and `four.sha256` manifests in the parent directory. From this directory
run the following with new destinations. The extra publisher file stays in quarantine.

```sh
set -eu
q="$work/quarantine"
curl --no-clobber -fsSL --max-time 35 'https://www.pleiades.online/cgi-perl/search.pl?name=physcha&number=11&page=2065&type=abstract&year=17' -o "$q/aln.html"
rch exec -- python3 -IB -Werror investigate.py "$work" "$q" "$work/analysis.json"
rch exec -- python3 -IB -Werror test_mechanism.py --work "$work" --supplement "$q" -v
rch exec -- python3 -IB -Werror ../test_transfer.py --work "$work" -v
uvx --offline ruff check --no-cache *.py
```

Without the papers run `rch exec -- python3 -IB -Werror test_mechanism.py` for 12 synthetic
checks. Four more tests require the pinned sources. The complete output separates
`locked_extension`, `binary`, `diagnostic_only` and `source_grid`. Keep the output
private because it references individual observations. The ALT abstract was checked
manually. No outcome was imported for it.

Research record `fc-bd-001-6k3qy` is linked to the two physical follow-ups
`fc-bd-001-8igr0` and `fc-bd-001-t1jkw` in the project investigation history.
