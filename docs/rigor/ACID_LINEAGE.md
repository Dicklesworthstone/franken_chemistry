# Why two C22 records agree

**The two low entries are consistent with the centers of two published ranges.** We found no lot or
thermal protocol for either entry. The [original test](../lab-notebook/thermal-memory/extension/CRYSTAL.md)
still misses the Bradley median by **4.88 K**. The separate C6 miss of 5.03 K also stands.

This is a retrospective audit for `fc-bd-001-ghp1f`. Both failures and the independent compilation
comparisons were known before the archive search. All model results are **Estimated**, with no admission
or grants. Nothing here supplies a pure melting point from a molecular structure.

[The follow-up](ACID_COMPARISON.md) tests closer reference measurements against peaks in two more studies
and onset in one of them. It keeps the historical records intact.

## What the sources actually record

The [2011 ONS index](https://web.archive.org/web/20111103061157id_/http://lxsrv7.oru.edu/~alang/meltingpoints/download.php)
links a source file and a curated file for each collection. The six recovered copies date from April 2012.
The [2011 book, PDF page 505](https://www.nature.com/articles/npre.2011.6229.1.pdf#page=505)
already lists the three values. All three [Bradley v2](https://doi.org/10.6084/m9.figshare.1031637.v2)
records have ChemSpider ID 7923. The two directions of the acid SMILES differ.

| Bradley key | Evidence before the v2 aggregation | What remains unknown |
|---|---|---|
| 6406 | [Processed supplier file](https://web.archive.org/web/20120403225917id_/http://lxsrv7.oru.edu/~alang/meltingpoints/AlfaAesar_AllSimpleMPSingleNumbers.xlsx) row 7735 places A12850, technical 85%, CAS 112-85-6, the 74–78 °C range and 76 °C side by side. [Curated row 6407](https://web.archive.org/web/20120403225814id_/http://lxsrv7.oru.edu/~alang/meltingpoints/AlfaAesarCurated.xlsx) preserves the stock number, CAS, link and value. | The grade label supplies neither a lot assay nor the definition of the range. |
| 15763 | [Oxford PTCL in 2008](https://web.archive.org/web/20080527015609id_/http://msds.chem.ox.ac.uk/BE/behenic_acid.html) and [2010](https://web.archive.org/web/20100814075451id_/http://msds.chem.ox.ac.uk/BE/behenic_acid.html) are byte-identical. The page, dated August 2006, lists the same range and CAS. [Original row 292](https://web.archive.org/web/20120403225808id_/http://lxsrv7.oru.edu/~alang/meltingpoints/OxfordMSDSOriginal.csv) has internal record 318. [Curated row 1036](https://web.archive.org/web/20120403225936id_/http://lxsrv7.oru.edu/~alang/meltingpoints/OxfordMSDSCurated.csv) has **key 15766** and the midpoint. | PTCL disclaims verification. The [site description](https://web.archive.org/web/20100814075451id_/http://msds.chem.ox.ac.uk/) describes safety summaries. No supplier, specimen, experiment or underlying citation is identified. |
| 20339 | [Original PHYSPROP row 2423](https://web.archive.org/web/20120403225958id_/http://lxsrv7.oru.edu/~alang/meltingpoints/PhysPropMPOriginal.xlsx) and [curated row 2192](https://web.archive.org/web/20120403225947id_/http://lxsrv7.oru.edu/~alang/meltingpoints/PhysPropMPCurated.xlsx) retain the higher 81 °C entry and agree through the CAS, structure, old InChIKey and CSID. | Both `MP_Ref` fields are empty. A matching number elsewhere cannot establish the experimental source. |

Rows above are one-based with the header in row 1. The join checks source and chemical fields before
comparing values. Reusing Oxford's earlier row key in the later workbook would select the wrong record.

[Bradley's account](https://usefulchem.blogspot.com/2011/02/alfa-aesar-melting-point-data-now.html)
describes the supplier donation and reduction to single values. The file called original on the index
already contains processed numbers. There is no live spreadsheet formula in the target cell.
The [2012 Alfa page](https://web.archive.org/web/20121023192108id_/http://www.alfa.com/en/GP100W.pgm?DSSTK=A12850)
prefills the item number and leaves a separate lot field blank for certificate lookup.
The [modern specification](https://assets.thermofisher.com/chem-specs-pdf/retrievePdf?rootSku=A12850&sku=A12850.0B)
gives a different clear-melt interval. Applying that definition or today's assay to the earlier record would
require independent historical documentation.

The [Alfa Aesar Bio catalogue, p. 118](https://documents.thermofisher.com/TFS-Assets/LCD/brochures/alfa-aesar-biochemicals-brochure.pdf#page=132)
lists A12850, CAS 112-85-6, technical 85% and 74–78 °C together. Its
[grade table and notes, p. VI](https://documents.thermofisher.com/TFS-Assets/LCD/brochures/alfa-aesar-biochemicals-brochure.pdf#page=8)
give a general assay threshold above 83.0% for the technical 85% grade. They describe
catalogue purities and melting points as typical values. The specification may
omit a listed physical property. The supplier directs readers to the certificate
for an individual lot. The [catalogue copy dates from 2012](../lab-notebook/thermal-memory/extension/ACIDS.md#docosanoic-acid-c22),
after the compilation. Neither 85% nor the general threshold supplies a composition
bound for the historical sample. The listing assigns no onset, peak or clear melt
to either endpoint. It contributes no additional measurement to the comparison.

The arithmetic is clear. The two 76 °C entries could both arise by midpoint reduction. Earlier publication
of the Oxford page establishes chronology only. It leaves common sourcing, copying, rounding and genuinely
separate observations unresolved. Neither independence nor permanent loss of the historical lot is established.

Two other publications print this range. [Wandrey et al., PDF p. 38](https://www.nottingham.ac.uk/ncmh/documents/papers/Paper329.pdf#page=38)
cite [Beyer's 1968 textbook](https://www.nottingham.ac.uk/ncmh/documents/papers/Paper329.pdf#page=62).
The citation is verified in their bibliography. The textbook entry itself remains unchecked.
A [Bologna thesis, Table 2](https://amsdottorato.unibo.it/2145/1/CHATGILIALOGLU_ALEXANDROS_TESI.pdf#page=34)
also lists the range. Neither source establishes a chain of custody for the rows.

### A named lot elsewhere in a dossier can mislead

The [OECD melting sheet, p. 47](https://hpvchemicals.oecd.org/UI/handler.axd?id=59b97359-1315-439e-8dc5-93dc38926853#page=47)
gives 79.95 °C and cites the 13th edition of the Merck Index (2001). It leaves the material source and
method unspecified. A [separate material description, p. 58](https://hpvchemicals.oecd.org/UI/handler.axd?id=59b97359-1315-439e-8dc5-93dc38926853#page=58)
identifies Tokyo Kasei Kogyo lot FBW01, purity 96.5%, with **79.5** °C. Assigning that lot to the
melting sheet would conflate two distinct numbers. Neither has a documented link to the Bradley rows.

[Tvrzicka et al., Table 1, p. 119](https://biomed.papers.upol.cz/pdfs/bio/2011/02/03.pdf#page=3)
give 79.9–80.0 °C and, in parentheses, 74–78 °C for C22. The first range centers on 79.95 °C.
The [table introduction](https://biomed.papers.upol.cz/pdfs/bio/2011/02/03.pdf#page=2) cites
[reference 8](https://biomed.papers.upol.cz/pdfs/bio/2011/02/03.pdf#page=13), the **14th** edition.
No row citation identifies the origin or endpoint of either range. This arithmetic cannot tell us what
either handbook edition actually printed.

A follow-up search of 30 public queries plus linked pages found no publication before August 2006
that we could verify with both low endpoints and an identified source or procedure. That forecast
**failed**. As forecast, the search yielded neither a linked historical lot with protocol nor a
matched pair. The search leaves older editions and the original files open to further investigation.

## How often does this happen?

The [source replay](../delivery/BD-554/acid_lineage.py) omits the target from every control.
It compares exact decimal temperatures. For ranges, accept only increasing unsigned integer endpoints
separated by an ASCII hyphen, with optional spaces, an optional degree symbol for Alfa and a required C
suffix for Oxford. Widening the grammar after seeing results would change the population.

* **Processed Alfa.** Of 12,986 rows, one is A12850 and 3,578 fail the range grammar. All 9,407 eligible
  entries equal their midpoints. This exceeds the forecast of at least 90% on at least 100 rows.
* **Curated Alfa.** Of 8,739 unique CSIDs, omit 7923, 237 failed CAS or link checks and 1,460 other
  range formats. Require an unambiguous original stock number. Of 7,041 retained entries, 6,997 still
  equal the center. Only 13 of the 44 discrepancies are within 0.5 K, **missing** the later forecast
  of at least half. Eight lie outside the range, as anticipated for at least one. The cause is unresolved.
* **Oxford.** The source CSV has 29 three-field and 23 four-field rows. Skip these without guessing
  missing columns. Of 3,165 complete rows, 33 lack a usable ID and 18 belong to repeated IDs. Among
  1,481 curated rows, drop six with duplicate IDs, one target, two missing unique originals and 1,004
  other range formats. All 468 retained entries equal their midpoints, above the 90% forecast.
* **Both ranges.** The two collections share 252 eligible CSIDs, exceeding the forecast of 20.
  The endpoints agree for 55 (21.8%, forecast at least 10%). Of 78 with equal centers, only 55 have
  identical endpoints (70.5%, later forecast at least 60%). Even an exact midpoint match loses information.

### The result depends on the matching key

Use the Oxford hostname `msds.chem.ox.ac.uk` and the Alfa Aesar and PHYSPROP source fields.
Exclude either exclusion flag, all target ID or structure aliases, blank keys and every repeated
key within a source. Require one usable row per participating source. Preserve pairs even when
the third source is unavailable. A common ID is a registry match, with no assurance of specimen equivalence.

| Source | v2 rows | Flagged | After also removing C22 | Unique literal SMILES | Unique positive CSID |
|---|---:|---:|---:|---:|---:|
| Alfa | 8,785 | 17 | 8,767 | 8,753 | 8,701 |
| Oxford | 1,496 | 23 | 1,472 | 1,454 | 1,440 |
| PHYSPROP | 9,687 | 109 | 9,577 | 9,106 | 9,114 |

The last four columns below split triples by which other source agrees exactly with Oxford.
The overlap is defined by identical Bradley row IDs, separately for pairs and triples.

| Matching rule | Equal Alfa/Oxford pairs | Triples | Alfa only | PHYSPROP only | Both | Neither |
|---|---:|---:|---:|---:|---:|---:|
| Literal SMILES | 94/183 | 163 | 60 | 20 | 24 | 59 |
| CSID | 311/831 | 702 | 191 | 106 | 77 | 328 |
| Same rows under both | 92/177 | 162 | 60 | 20 | 24 | 58 |
| Literal only | 2/6 | 1 | 0 | 0 | 0 | 1 |
| CSID only | 219/654 | 540 | 131 | 86 | 53 | 270 |

The literal forecast met the minimums of 25 pairs and ten triples. **Two predictions failed.**
Equality was 51.4% against a forecast below 50%. The single-source ties split 3:1 against a forecast
of at most 2:1. The separately specified CSID comparison more than doubled both populations and met
both ratio forecasts. The later row-overlap checks held. 177/183 literal pairs recur (forecast at least 90%),
and 219/654 additional pairs agree (forecast below 50%). Changing the selection changed the result.
These descriptive counts cannot establish common origin, significance or independence.

## Why the observable matters

The frozen estimate is 354.03359 K, or 80.88359 °C. The acceptance window starts at 77.88359 °C
on its lower side. Three different questions give different answers.

| Question | Signed forecast error | Within 3 K? |
|---|---:|---|
| Median over the three Bradley rows, as originally scored | +4.88359 K | No |
| Median if the two low rows count once and the high row once | +2.38359 K | Yes, conditional |
| Comparison anywhere in the reported low range | +6.88359 to +2.88359 K | Only the top 0.11641 K overlaps |

There are five partitions of three records. If each putative event must have identical recorded
temperatures, only two partitions survive. These are the first two rows above. Equal weight per event
would change the decision in one scenario. This assumption is deliberately restrictive. Neither partition
is privileged. The reported range has no known sampling distribution, confidence level or physical endpoints.

### A real same-trace comparison

[Vervaeck's Ghent thesis](https://biblio.ugent.be/publication/6935174) identifies
[Oleon Radiacid 0560 with 89% C22](https://backoffice.biblio.ugent.be/download/6935174/6935175#page=53).
The [Chapter 1 method](https://backoffice.biblio.ugent.be/download/6935174/6935175#page=56)
reports onset. [Chapter 3](https://backoffice.biblio.ugent.be/download/6935174/6935175#page=114)
reports peak. Both use a Q2000, modulated DSC at an underlying 2 K/min, a 60 s period and 0.318 °C
amplitude. Each of the following control traces has both annotations on the same curve.

| Unblended control | Error at onset | Error at peak | Consequence |
|---|---:|---:|---|
| [Ch. 1 Fig. 4C](https://backoffice.biblio.ugent.be/download/6935174/6935175#page=65) | +6.19 K | +3.46 K | Both miss |
| [Ch. 2 Fig. 7C](https://backoffice.biblio.ugent.be/download/6935174/6935175#page=96) | +6.20 K | +3.46 K | Both miss |
| [Ch. 3 Fig. 6](https://backoffice.biblio.ugent.be/download/6935174/6935175#page=125), [Fig. 11C](https://backoffice.biblio.ugent.be/download/6935174/6935175#page=129), [Ch. 4 Fig. 9](https://backoffice.biblio.ugent.be/download/6935174/6935175#page=153) and [Fig. 22](https://backoffice.biblio.ugent.be/download/6935174/6935175#page=167) | +6.17 K | +2.93 K | Switching to peak crosses the cutoff by 0.066 K |

Six displayed controls contain three distinct triples of onset, peak and integrated heat at printed
precision. The same decision change appears four times, with **one distinct set of labels**. The extra
panels met the forecasts of a repeated triple and an additional appearance of the switch. Matching
labels cannot establish a shared scan or independent replication. The result is specific to the controls
identified in these figures. Blends, drug-containing prills and PEG formulations are excluded.

For a separate visual cross-check on the first two figures inspected (PDF pp. 65 and 125), the tick spans
0 to 140 °C were approximately x = 132 to 1258 and 116 to 1256 pixels in the original embedded images.
Peak markers at x ≈ 755 and 751 put both within 1 K of the anticipated 78 °C. Allowing three pixels at
the marker and one at each tick gives roughly 0.50 K reading sensitivity. The printed annotations determine
the calculation. No second solid peak is clearly resolved in either unblended curve. The authors discuss
[form C and the absence of a detected earlier transition](https://backoffice.biblio.ugent.be/download/6935174/6935175#page=64)
and [powder diffraction](https://backoffice.biblio.ugent.be/download/6935174/6935175#page=66).
This supplies no crystal assignment for either Bradley row.

### Cooling history and purity

[Chapter 4, pp. 166–167](https://backoffice.biblio.ugent.be/download/6935174/6935175#page=166) compares
the unprocessed grade with a quench, a tower and fluidized bed, and two vibrating nozzle sizes.
The four processed traces span **0.81 K at onset and 0.15 K at peak**. The latter meets the forecast
of under 2 K. The smallest onset-to-peak gap among all ten traces is 2.13 K. All four processed
peaks miss the cutoff. The unprocessed and tower peaks are just 0.066 K inside and 0.054 K outside.
A 0.1 K adverse shift reverses each decision. This illustrative stress is separate from calibration
uncertainty. The nozzle and cooling arrangements vary together, so these data cannot isolate cooling rate.

[Wilson and Chickos, Tables 1–2 and Fig. 2](https://web.archive.org/web/20170810100314id_/http://www.umsl.edu/~chickosj/JSCPUBS/JChemEngData%202013%20322.pdf#page=2)
identify commercial Supelco C22, reported mass fraction 0.991 by GC. They used a DSC-7 at 5 K/min with
sealed aluminum pans. Fusion is explicitly an **onset**. The three runs give a mean of 352.3 K, 1.73 K
below the frozen forecast and 4.44–4.47 K above the unprocessed Ghent onsets. The grades, suppliers,
apparatus, rates and histories differ. Common specimen pressure is unconfirmed. No clear-melt reading
is linked to these traces. None of these differences identifies an impurity correction.

The [ThermoML record](https://trc.nist.gov/ThermoML/10.1021/je300902c.json) agrees with all four Table 2
central values. Its expanded uncertainties differ from the table's run standard deviations. The paper
integrates two overlapping pre-fusion effects. The prose near Table 2 refers to a peak around 338 K,
the later table note calls it a shoulder and the tabulated transition temperature is 340.9 K.
Use the latter only for the existing reduced model. The two crystal labels in the record do not
determine a crystallographic structure.

### Conditional equilibrium test

Under the [existing constant-enthalpy model](../lab-notebook/thermal-memory/extension/ACIDS.md#docosanoic-acid-c22)
at one atmosphere, every point of the historical range is above the highest stressed solid transition
(341.4 K) and below the lowest stressed fusion temperature (351.9 K). The same high-temperature solid
wins at both endpoints and the center for all 16 input corners. On this branch,

`ln a = −ΔHfus (1/T − 1/Tfus) / R`.

For positive heat of fusion, this increases with temperature. The endpoint envelope covers the full
range under those assumptions. Required activity runs from 0.691 to 0.954 overall and 0.791 to 0.840
at the midpoint. The higher PHYSPROP value requires 1.095–1.158. The latter conflicts with stable
equilibrium against the assumed pure solid and pure-liquid standard state. The former leaves multiple
compositions and mechanisms possible. No transition assignment follows. This is an inverse use of measured
inputs with a rectangular stress test, without joint coverage or a structure-only prediction.

### Can an 85% label settle the midpoint?

**The answer depends on the basis.** A separate commercial example shows why. NOF lists
[74–78 °C for NAA-222S BEADS](https://www.nof.co.jp/files/business/oleo/english/comprehensive.pdf#page=6).
In the [composition table](https://www.nof.co.jp/files/business/oleo/english/comprehensive.pdf#page=7)
(November 2024, revision 19), **one** 13% cell spans C14, C16, C18 and C20. Text extraction initially
missed C14. The next two cells give 85% C22 and 2% C24. The values are representative and the table
does not establish the percentage basis. NOF also [led the ICCA work in the dossier](https://hpvchemicals.oecd.org/UI/handler.axd?id=59b97359-1315-439e-8dc5-93dc38926853#page=2).
This provides no link to a particular specimen.

Use these proportions as an **exact hypothetical recipe** of normal saturated acids. Ask only whether
pure C22 could be the last crystal in equilibrium with a single ideal liquid of the overall composition.
The necessary condition is `a22 = x22`. Allow an extra 0.001 on each side of the displayed midpoint
envelope for rounding, giving 0.790–0.841.

| Interpretation | Mole fraction of C22 | Necessary condition at 76 °C |
|---|---:|---|
| Mole percentages | 0.850 | Excluded |
| Mass percentages | 0.800109–0.841462 (rounded) | Some splits remain possible |
| Uncalibrated peak areas or unknown basis | Undetermined | Withhold comparison |

On a 100 g mass basis, divide `85/M22` by `85/M22 + 2/M24 + Σ(wᵢ/Mᵢ)`, with `Σwᵢ = 13` g.
For `CₙH₂ₙO₂`, use `Mₙ = 14.027 n + 31.998` g/mol. The denominator is linear in the four unknown
masses. All C14 gives the smallest fraction, all C20 the largest. The midpoint exclusion for the
mole recipe is sensitive to nonideality. An illustrative activity coefficient of 0.96 gives 0.816,
inside the stress envelope. It is neither a fit nor evidence of a stable mixture.

**Both endpoints fail this ideal C22-last test** on either specified basis. On the same solid branch
`ln a(T) = ln a76 + u ln(a81/a76)`, with `u = (T − 349.15) × 354.15 / (5 T)` for T in kelvin.
The extrapolated 81 °C activity supplies a slope bound even though it exceeds one.
At both endpoints `|u| > 2/5`, and `(1.094/0.841)² > 1.11⁵` using the padded lower bound at 81 °C.
So `a74 < 0.841/1.11 < 0.758` and `a78 > 0.790 × 1.11 > 0.876`. These inequalities say nothing about
another last solid, solid solutions, an onset or an arbitrary catalogue interval.

**Measure two quantities on the same sample** to bypass the unknown split. Let `w` be the C22 mass
fraction and `q` the total acid equivalents (mol/g). If each molecule supplies exactly one measured
equivalent, `x22 = w/(M22 q)`. In a further hypothetical stress let `161 ≤ 56100 q ≤ 169` (mg of
base per gram at 56.1 g per equivalent). With `w = 0.85` this raises the lower limit to about 0.82844.
It excludes the central estimate 0.815 but leaves overlap with the input stress. This assumes neither
a measured titration nor a particular method for the catalogue. Neutral material, polyacids or
incomplete response would break the identity.

The [public controls](../delivery/BD-554/test_acid_lineage.py) check the bounds and recover the
same mole fractions for all 1,771 ways to distribute twenty equal shares. Of 356 splits passing the
hypothetical assay, 355 remain inside the padded midpoint envelope. Grid counts are not probabilities.
The archive test checks the rounding allowances against the original corners. No historical row,
score, phase assignment or provenance changes.

For other recipes, [check the required activity coefficient](../implementation/WEIGHED_ACTIVITY.md)
using weighed groups and optional bounds on the total moles of the same liquid.

### Can inert dilution explain the integrated heats?

**No, under a deliberately simple transfer assumption.** After seeing the traces we tested whether
any mass fraction from zero to one of active C22, with an inert remainder, could explain the apparent
heats. Give every gram the benefit of complete fusion and all pre-fusion heat, both at the upper
end of their ThermoML stress ranges. With the [nominal mass convention](../lab-notebook/thermal-memory/predict.py)
for C22H44O2 (340.592 g/mol), the maximum is

`1000 × (Hfus + Ufus + Hsolid + Usolid) / 340.592` J/g, with heats and expanded widths in kJ/mol.

In the second scenario also divide that maximum by the reference's reported GC mass fraction, as if
its entire balance had been inert. Neither scenario uses the technical material's stated percentage.
Subtract 0.05 J/g from each integrated area for the displayed rounding step before comparing.

| Assumption | Upper value (J/g) | Distinct control triples above | Cooled traces above | Still above after a further 5% reduction |
|---|---:|---:|---:|---:|
| Reported molar basis | 211.07 | 1/3 | 4/4 | 4/4 |
| Inert remainder in reference too | 212.99 | 0/3 | 4/4 | 4/4 |

As anticipated for this exposed check, the control conclusion changes under the second assumption.
Even the smallest processed area would have to fall by another 6.11% from the rounding-adjusted value
to meet that more generous limit. After the illustrative 5% stress its excess is still 2.52 J/g.
These limits assume comparable baselines, calibration, phase enthalpies and pressure, with no heat
from other constituents, mixing or heat capacity terms. The studies do not establish those conditions.
The calculation rejects a transfer rule under its assumptions. It cannot identify the cause or purity.

### A separate instrument comparison

[Stiller, Fig. 20](https://opendata.uni-halle.de/bitstream/1981185920/81538/1/StillerTony_Reaktorgest%C3%BCtzte%20Herstellung%20hochschmelzender%20PCM.pdf#page=34)
reports an onset and end of melting for an Axiotherm material at 1 K/min. We had expected the DSC
description to use a different endpoint. That forecast **failed** for the onset. The
[two-calorimeter comparison, Table 7](https://opendata.uni-halle.de/bitstream/1981185920/81538/1/StillerTony_Reaktorgest%C3%BCtzte%20Herstellung%20hochschmelzender%20PCM.pdf#page=41)
gives two nominal melting points a kelvin apart for behenic acid. The 76 °C entry does not identify
the Oxford or Alfa specimen. This source was checked in indexed text only. The PDF host returned an
access challenge, so it is outside the pinned comparisons.

## What would settle it?

A search bounded at 45 public queries plus linked pages and archive checks recovered source documents and
contrasting experiments. As forecast, the search identified no lots for the low records and no
experiment pair meeting all matching conditions. The original investigators or suppliers could
still have records.

1. Seek the historical lot or catalog range protocol for A12850, the PTCL compiler's underlying
   reference for this entry, and the missing PHYSPROP citation separately. A catalog acceptance
   range may never have described one experiment. Establish that from records before assigning an event.
2. Compare traceable lots of technical and high-purity C22 at the same measured pressure. Record
   composition with basis, impurity profile, instrument and calibration. Split each lot across matched
   as-received, slow-cooled and quenched histories with recorded time and temperature.
3. On matched aliquots record phase-resolved diffraction across each solid event, calibrated heating
   traces at common rates, onset, peak, integrated heat and the optical disappearance of the last
   crystal. Keep all definitions and replicate identities. A DSC peak or integration limit alone
   cannot establish the clear point.
4. Preserve the existing scores regardless of outcome. A prospective evaluation needs its own
   frozen specimen, observable, uncertainty rule and score before any new results are retrieved.

## Replay

Use Python 3.11+ and keep all inputs under `quarantine/` in a directory outside the repository.
Both calorimetry replays need Poppler's `pdftotext`. The scripts are offline. A changed file,
missing input, disabled assertions or failed identity check stops the comparison.

The grade and equivalent controls run without archives. To repeat the manual source checks, compare
PDF page numbers above and inspect the cell boundaries visually. These files are outside the scored
replays. The reviewed copies have the following SHA-256 digests.

| Document | SHA-256 |
|---|---|
| OECD dossier | `442f71a5959d057286acbc7a016bd73d7c80301ecd82056a228d54d553638fd5` |
| Tvrzicka et al. | `96800e9c3a63b8bee607c83b846b80339e889f437cac38577203ba8db73006b7` |
| NOF, revision 19 | `f38ff30bc2dda64786b873a9cacaf2e064e373b5b63b962a4e0f39e5447e968a` |

`acid-lineage` and `acid-endpoints` recompute the
[original transfer forecast](../lab-notebook/thermal-memory/extension/crystal_transfer.py)
from [2014](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2014.01.004.json)
and [2019](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2019.05.020.json)
and require its original SHA-256 digest. Use the final URL components as local names for these
two files and for [je300902c.json](https://trc.nist.gov/ThermoML/10.1021/je300902c.json).

* `acid-lineage` also needs [BradleyMeltingPointDataset.xlsx](https://ndownloader.figshare.com/files/1503990),
  the six linked ONS tables with their original filenames, the linked 2011 index as `download.php`
  and the two linked behenic acid pages as `Oxford2008.html` and `Oxford2010.html`. Use raw Wayback
  `id_` responses. [The script](../delivery/BD-554/acid_lineage.py) pins these bytes. The later Alfa
  certificate form and PTCL site description are supporting context outside the replay.
* `acid-endpoints` also needs the
  [2017 paper capture](https://web.archive.org/web/20170810100314id_/http://www.umsl.edu/~chickosj/JSCPUBS/JChemEngData%202013%20322.pdf)
  as `wilson-2017.pdf`, the [thesis PDF](https://backoffice.biblio.ugent.be/download/6935174/6935175)
  as `ghent-6935175.pdf` and `vervaeck-checked.tsv`. The [script](../delivery/BD-554/acid_endpoints.py)
  checks the study text, grade, scan rates, captions, Table 2 and the transcription digest.
  The raster labels require human review. A digest identifies the reviewed transcription and cannot
  prove its accuracy.
* `acid-heat` uses the two PDFs, `je300902c.json` and the same transcription. It needs no transfer forecast.

To reconstruct the latter file, use ASCII, tabs, LF and one final newline. The header fields are
`page`, `trace`, `onset_C`, `peak_C`, `heat_J_g`. Take the printed tangent temperature and peak to
two decimals and integrated heat to one decimal, without units. Read just the unblended acid on PDF
pages 65, 96, 125, 129 and 153, with trace IDs `C`, `C`, `BA`, `C`, `BA` in that order. Then take
all five traces on PDF page 167 from top to bottom, with IDs `unprocessed`, `quench`, `tower`,
`nozzle250`, `nozzle400`. The tower peak label sits close to the next onset annotation.
Rechecking the graph corrected a 0.05 K transcription error in the 250 µm row before locking the file.
The corrected SHA-256 is `330ef4dd06a5888fea2688dd1a9d2d3655da3231748d8207a2504ed1aebd3d13`.

From the repository root, with `C22_DIR` pointing to the directory containing `quarantine/`, run

```sh
B="$PWD/docs/delivery/BD-554"
python3 -IB -Werror "$B/test_acid_lineage.py"
(
  cd "${C22_DIR:?}" || exit 1
  python3 -IB -Werror "$B/test_acid_lineage.py" --archive &&
  python3 -IB -Werror "$B/acid_lineage.py" &&
  python3 -IB -Werror "$B/acid_endpoints.py" &&
  python3 -IB -Werror "$B/acid_endpoints.py" --heat
)
python3 -IB -Werror planning/tools/check_research_suite.py \
  --replay "acid-lineage=$C22_DIR" --replay "acid-endpoints=$C22_DIR" --replay "acid-heat=$C22_DIR"
```

The runner checks full reports against separate post-exposure locks. The [earlier checks](../lab-notebook/thermal-memory/extension/ACIDS.md#replay)
remain independently runnable. Pass their original directory to `acid` and `acid-sources`.
