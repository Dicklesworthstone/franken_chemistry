# Prior work and open questions

No chemical, process or software priority is claimed. The comparisons below are a limited literature search
on 2026-12-15. They say what these sources cover. A missing match would establish neither priority nor
experimental performance. No result here is a patent search, a blind test or a validation grant.

## Study comparisons

### surface

[Published inkjet tests, Figure 4 and Table 3](https://ceramics.onlinelibrary.wiley.com/doi/full/10.1111/jace.70654) already combined water, isopropanol and propylene glycol. The paper uses volume fractions. Our two feeds are specified by mass. We chose the mixing line after seeing results. Holding both density and surface tension nearly fixed along that line remains a proposal to test.

Search via web index, Wiley journal full text. Query `"propylene glycol" "isopropanol" water ternary surface tension density 298.15 inkjet droplet measurements`.

### acoustic

[Published measurements of lactates with alcohols](https://trc.nist.gov/ThermoML/10.1016/j.jct.2018.07.013.html) supply the two binary stocks. These data helped select the pair. They cannot tell us whether three separate cells, including the ternary midpoint, will have equally spaced delays at nearly constant impedance.

Search via web index, NIST ThermoML. Query `"ethyl lactate" "1-butanol" ethanol speed of sound acoustic impedance liquid mixtures time of flight`.

### thermal-memory

[Earlier heat storage work](https://www.sciencedirect.com/science/article/pii/S1359431111000172) studied lauric acid with 1-tetradecanol. [Phase equilibrium measurements](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2014.01.004.html) also cover the pair. Neither comparison tests whether the proposed split cells produce a visible signal after mixing, cooling and reheating.

Search via web index, ScienceDirect and NIST ThermoML. Queries `lauric acid 1-tetradecanol solid liquid equilibrium phase diagram latent heat thermal history indicator mixtures`
and `lauric acid 1-tetradecanol irreversible time temperature indicator mixing separate compartments phase change patent`.

## Software comparison

[AiiDA](https://www.nature.com/articles/s41597-020-00638-4) records workflow provenance.
[OpenFF Evaluator](https://docs.openforcefield.org/projects/evaluator/en/property-documentation/datasets/physicalproperties.html)
represents physical property data with state and uncertainty.
[HELAO](https://onlinelibrary.wiley.com/doi/full/10.1002/admi.202101987) links laboratory operation,
analysis and provenance. The plan’s §1.2 comparison concerns a proposed integration of capabilities.
BET-180 could test whether that integration improves decisions at equal budgets. Even a successful test
would leave historical priority undecided. The planning review labels in Appendix H describe ideas relative
to a plan draft.

Search via web index, Nature, OpenFF documentation and Wiley. Queries
- `materials formulation manufacturing route specimen provenance workflow blind prediction physical property evaluation AiiDA OpenFF Evaluator`
- `AiiDA 1.0 scientific workflows provenance graph Huber Scientific Data 2020`
- `OpenFF Evaluator physical property data sets experimental measurements simulation workflows toolkit openff evaluator`
- `materials discovery autonomous experiment planning manufacturing recipe synthesis characterization closed loop platform materials data provenance orchestration`

## Wording review

In the archived protocols, “new” can mean a follow-up formulation or an input absent from a training set.
“First” often orders trials, contacts or calculations. In the FW-61.05 replication reports it names a
first-order comparator, the first component of a binary, the first download and a predicted first crystal.
The literature example and the material catalogue quote paper titles. In the catalogue, “Novel” belongs
to the title of Kordovan et al. (2022), DOI 10.3390/ijms23147904. In the README’s foam comparison,
“first” distinguishes the initial contact from the repeat after a rest. In the pad calculator,
the first melting scan supplies the heat used in the storage bound. The repeat has its own integral.
The two timing references in the partial melting calculation identify the initial heating from the
specified starting state and the earliest instant at which the face reaches its temperature ceiling.
On the uses page it describes two reaction sequences and the order of a charge sign and magnitude.
On both batch pages, “new” distinguishes a blank weighing or a revised recipe ID from an earlier record.
In the home page’s findings, “first” orders touches, forecasts, laboratories and dates, and “new” describes
bonds that form after heating, or measurements and materials that somebody still has to make.
In the README’s Try it section it identifies the line that locates the executable and orders the six
example commands. The fourth example demonstrates a refusal to predict service life.
In the foam examples, `--first-order` specifies transition bands. The first recovery reading is the
earliest recorded sample meeting a height threshold. On the measurements page, applying the meter
gain first specifies the order of corrections to heat totals.
In the binary phase calculator, “first” names a component of the pair, the row of a table and the limit
that ends dissolution.
The surface and acoustic proposals above have no priority finding. The other notebook studies also
carry no grant of novelty. Earlier wording in frozen records is preserved.

The review covers the text containing priority vocabulary, including disclaimers. Each fingerprint covers
the page paths and matching passages in order. Use `python3 -IB planning/tools/check_novelty.py --review`
to inspect them. Add `--site web/out` to include a rendered site. Check any changed wording against the
sources before updating a fingerprint. A positive assertion needs a separate dated entry with the exact
claim, queries, databases and closest prior work.

| Scope | Passages | SHA-256 |
| --- | ---: | --- |
| notebook | 266 | ba609ba4c9c1821d327df421721b83cc4d63c95bb9c1b357b340162a0e1b96b8 |
| readme | 31 | f18cd2067b933f65221ce8bdcca6700c6be0be04708a2788287ef1ba8cd7295c |
| website | 33 | d884d5c3fbda6248ed9ab886c96c83d7cbc53650958d7db3e386e20960e72aed |
| studies | 288 | 0335b4cdc320cc366188a9ac6735d8f43f46c4fa316e5fff4df4f2cae3182e52 |
| plan | 747 | 7af807bbb09288949bd4ed8f09b6ba32e8385260720624675859a9207e943fe6 |
