# A carbon-13 probe for the first ester cleavage

**Estimated · computational study · fc-bd-001-3rlcb.** Can a small molecule reveal which
of two esters hydrolyzes first, even with acetate already present? The proposed probe is
methyl acetoxyacetate with **one** enriched carbonyl. It is a model of competing ester
reactions. There is no measured sample, demonstrated synthesis, polymer lifetime claim or
validation grant. Independent testing is tracked in fc-bd-001-0osnw.

## Screen a molecule

From the project root, use the prebuilt Rust engine in `web/wasm/pkg/engine.wasm`.
The first command only needs Bun. The second also needs the [Python wheels](REPLAY.md).
Use a fresh directory on the build SSD for temporary solver files.

```sh
C=docs/delivery/BD-554/isotope
bun "$C/sites.ts" 'CC(=O)COC=O'
export TMPDIR="$(mktemp -d "$BUILD_SSD/scratch/carbonyl.XXXXXXXX")"
export PYSCF_TMPDIR="$TMPDIR"
uv run --no-project --no-build --python 3.13 --with pyscf==2.15.0 --with rdkit==2026.9.3 \
  --with numpy==2.5.5 --with scipy==1.18.1 python -IB "$C/screen.py" 'CC(=O)COC=O'
```

Use a single neutral, open-chain molecule with two distinct C=O sites, at most nine heavy
atoms and 17 atoms in total. Use C, O, branches and single or carbonyl double bonds.
The screen excludes peroxide bonds, explicit stereo and pre-existing labels. The engine
reparses its canonical SMILES, applies one label per graph and checks every atom, attached
hydrogen and bond. A molecular symmetry can make two apparent choices identical.
For example, `O=CC=O` returns a refusal before any quantum calculation.

Read `selected.canonical` for the labeled SMILES. The zero-based `index` refers to the
**canonical parent graph**, not the input string. `runs` contains both starts, the
unlabeled comparison, both substitutions, relative strengths, energy, gradient and
solver versions. Frequencies and gaps are in cm⁻¹. The method uses the MMFF starting
metric from the first optimization step. Two separate single-threaded processes can
take several minutes. The solver checks the optimized connectivity before scoring.

The screen requires two distinct MMFF starting energies. Each labeled mode must be
lower than its partner with at least 80% localization for each stretch. Both starts
must clear 30 cm⁻¹ in both the original and gradient-based gap calculations.
If both sites qualify, their worst-case gaps must rank them in the same order under
both calculations. This extra sensitivity test belongs to the new command. It does
not change the locked study below. A refusal returns JSON and exits with code 2.
The `imaginary_modes` flag warns that a stationary structure may be unstable or the
integration grid inadequate. Two starting geometries need not be different minima.
The screen reads no experimental spectra, and a selection grants no scientific authority.

### Worked example with no winner

The command above produced [this full report](formate-screen.json) for
`CH₃COCH₂OCHO`. It completed both geometries, then returned **exit 2** with
`selected: null`. Both sites met the cutoffs, but the ranking changed.

| Carbon-13 site | Minimum gap over starts | Minimum with responsive gradients |
|---|---:|---:|
| Ketone | 44.79 cm⁻¹ | 44.60 cm⁻¹ |
| Formate | 46.02 cm⁻¹ | 44.00 cm⁻¹ |

The unlabeled gaps were 19.19 and 18.92 cm⁻¹. Both geometries had imaginary modes.
These are model outputs only. Measure both position-specific spectra before choosing a label.
The [decision tests](../test_isotope_screen.py) replay the disagreement without a quantum solve.
Run `bun test docs/delivery/BD-554/isotope/sites.test.ts` to check the Rust graph path separately.

## Which site won

The **acetyl carbonyl** was the only placement to clear the predeclared 30 cm⁻¹
separation and 80% assignment thresholds at both starts. Gaps are in cm⁻¹.

| Label site | First geometry | Second geometry | Responsive-gradient check, first / second |
|---|---:|---:|---:|
| No label | 14.53 | 24.65 | 14.23 / 23.57 |
| Acetyl | **56.30** | **69.37** | **54.47 / 66.70** |
| Glycolyl | 38.54 | 24.73 | 37.63 / 24.40 |

With the acetyl label the lower mode follows the labeled site, and the higher mode
follows the other site. Each accounts for at least 99% of its mode's squared projection
onto the two carbonyl stretches. A [dipole derivative check](dipole.py) puts the weaker
band at 93% and 78% of the stronger one in the two structures. Projection and intensity
measure different things. Neither accounts for linewidth or an aqueous environment.

| Electronic reaction energy, kJ/mol | PBE, first / second | PBE0, first / second |
|---|---:|---:|
| Vinyl acetate transfer with acetaldehyde coproduct | −53.41 / −44.89 | −46.85 / −40.53 |
| Direct esterification with acetic acid, releasing water | +23.86 / +32.38 | +13.19 / +19.51 |

The [second calculation](energy_check.py) used PBE0/def2-TZVP single points at the
same PBE geometries. The shared product and methyl glycolate cancel from the contrast.
The donor advantage is therefore identical across starts within each method. Carbon
mass does not enter these electronic energies. They provide no free energy, rate,
selectivity, isolated yield or proof of a feasible route.

**Numerical limitation.** Both reporter starts and methyl glycolate needed the
[optimizer retry](retry.py). Six of ten infrared cases and both reporters had
imaginary modes with the fixed integration grid. Three carbonyl curvature checks
differed from grid-responsive derivatives by 0.81–0.91%. The lowest reporter
directions changed from imaginary to real under [direct force differences](curvature.py).
This also happened for methyl acetate and ethyl formate. The last column above
uses [a new two-dimensional force matrix](mixing.py) in the original carbonyl
subspace. The site decision survives, but these checks do not establish a full
positive Hessian or equilibrium populations. Zero-point corrections were withheld.

## What to make and what to measure

The proposed route transfers the acetyl group of vinyl [1-¹³C]acetate onto the alcohol
of methyl glycolate. The leaving vinyl alcohol can rearrange to acetaldehyde. This
uses a labeled acyl donor without producing free labeled acetate as an obligatory
coproduct. The positional control instead starts with methyl [1-¹³C]glycolate and
unlabeled vinyl acetate.

| Candidate | Structure | After acetyl cleavage | After methyl ester cleavage |
|---|---|---|---|
| Acetyl label | `COC(=O)CO[13C](C)=O` | Heavy acetate and methyl glycolate | Heavy acetoxyacetic acid and methanol |
| Glycolyl label | `CO[13C](=O)COC(C)=O` | Acetate and heavy methyl glycolate | Heavy acetoxyacetic acid and methanol |

The two heavy acids in the right column carry their label at different positions.
Molecular mass alone cannot distinguish them. Hydrolysis is written using neutral
acid formulas for accounting. Solution speciation depends on pH.

The [parent compound](https://pubchem.ncbi.nlm.nih.gov/compound/537910) is known.
[Vinyl carboxylate acetylation of alcohols](https://www.merckmillipore.com/deepweb/assets/sigmaaldrich/marketing/global/documents/107/257/acta-vol37.pdf#page=7)
also has precedent. On 2026-12-18 the PubChem exact InChIKey lookup found the parent
CID 537910 and returned no CID for the [acetyl](https://pubchem.ncbi.nlm.nih.gov/rest/pug/compound/inchikey/GOQRKXBLBLOWLQ-AZXPZELESA-N/cids/JSON)
or [glycolyl](https://pubchem.ncbi.nlm.nih.gov/rest/pug/compound/inchikey/GOQRKXBLBLOWLQ-HOSYLAQJSA-N/cids/JSON)
isotopomer. That limited search cannot establish priority for either compound or route.

**Decisive experiment.** Independently verify positional enrichment by carbon-13 NMR and
separate the product from the acyl donor. Include a donor-only blank, a time-zero sample,
an unlabeled standard, the reversed label and a matrix with background acetate.
[Residual vinyl acetate can itself release acetate](https://ndl.ethernet.edu.et/bitstream/123456789/76604/1/48.pdf#page=139).
Compare initial product appearance against authenticated standards by chromatography
with mass detection. Account for natural isotopes, detector response and total tracer
recovery. Test known mixtures of the two primary product sets with the identities masked.
Secondary cleavage can converge on the same end products. An endpoint alone cannot
identify the first cut. Drop the label if it adds no accuracy over the unlabeled assay.
Separately test whether spectra resolve both sites in solution, given broadening and
solvent effects. A resolved carbonyl pair alone does not prove a hydrolysis pathway.

## What actually ran

[graphs.ts](graphs.ts) used the existing FrankenChemistry Rust WASM for 23 structures
and six unit-coefficient isotope-aware balances. Dropping the heavy atom triggered
`FCHEM-ID-COMPOSITION-UNCLOSED`. Swapping the two product sites preserved both formula
balance certificates exactly, even though the molecule IDs differ. [swap.ts](swap.ts)
caught both swaps by checking the declared heavy-atom correspondence against the graphs.
The correspondence is a proposed atom map. Balance does not infer a mechanism.

[modes.py](modes.py) rebuilt each structure from those graphs, checked its InChIKey,
then used RDKit ETKDG and MMFF94 for starts and external PySCF for gas-phase restricted
PBE/def2-SVP electronic energies, gradients and fixed-grid Hessians. The mass-weighted
modes and one-mode anharmonic corrections used no measured peak or fitted frequency
scale. The functional, basis, starts and selection of carbonyl modes are modeling choices.
This is a hybrid experiment, with no native quantum solver or measured-corpus ingestion.

## Locked tests

The [protocol](PROTOCOL.md) and [isotope lock](isotope.sha256) preceded the isotope
literature lookup. The [panel lock](panel.sha256) preceded the first read of the ten
spectral series and retrieval of nine experimental rotor records. Bead comments 1607,
1609 and 1610 record the order and the optimization failure. The files were masked by
procedure. The same operator ran both steps, the literature is public and previous
exposure elsewhere cannot be ruled out. The committed digests support replay, not
independent custody. All targets here are now exposed.

### Gas infrared spectra

Index zero from the [NIST WebBook](https://webbook.nist.gov/chemistry/) for each
[listed CAS number](score.py). The observed endpoint is the strongest absorption
between 1650 and 1900 cm⁻¹, using the documented axes and transmittance or absorbance.
This can differ substantially from the vibrational band origin. See the
[formaldehyde](https://webbook.nist.gov/cgi/cbook.cgi?ID=C50000&Mask=80#IR-Spec)
and [methyl acetate](https://webbook.nist.gov/cgi/cbook.cgi?ID=C79209&Mask=80#IR-Spec)
source records.

| Mean absolute error in cm⁻¹ | Fixed 1750 | Harmonic | One-mode correction |
|---|---:|---:|---:|
| Nine complete first attempts | 18.80 | 23.42 | 10.03 |
| All ten including recovered ethyl acetate | 18.92 | 22.51 | 9.04 |
| Nine excluding the earlier isotope subject, including recovery | 18.65 | 21.24 | 8.40 |

The first run hit the 140-step cap on ethyl acetate, so both models got 9/10 inside
40 cm⁻¹ and neither received a ten-case pass. No error value was invented for the miss.
The fixed control got 10/10. A pre-reveal retry changed the initial optimizer metric
and iteration cap while keeping the same geometry seed and gradient requirement.
All ten then fell within 40 for both methods. Only the secondary calculation beat
the control on mean error. Both models ordered 34/42 pairs with distinct observed peaks.
The harmonic calculation overshot every peak.

**Post-reveal diagnostic.** Replacing all ten individual calculated corrections by
their common mean (−14.99 cm⁻¹) gives 9.58 cm⁻¹ error. Only 0.54 cm⁻¹ of the improvement
over this uniform shift remains. For the four aldehydes and ketones the corrected
error was 17.23 versus 15.31 for the constant. For the five esters and carbonate
together it was 3.59 versus 21.33. These small groups are exploratory. The test
does not establish transferable, molecule-specific anharmonic accuracy.

### Heavy carbon and molecular shape

The formaldehyde ν₂ shift was predicted separately before looking up the
[light](https://oulurepo.oulu.fi/server/api/core/bitstreams/e73938eb-c3e4-4b33-8f9d-c3f2cddf4915/content#page=16)
and [heavy](https://animorepository.dlsu.edu.ph/faculty_research/5779/) high-resolution
band origins. The mass substitution predicted a 40.78 cm⁻¹ downshift versus 38.03
observed. It met the 5 cm⁻¹ tolerance, but a two-body reduced-mass estimate at 40.24
was closer. The absolute harmonic origins missed by +59.34 and +56.59 cm⁻¹.

[rotor.py](rotor.py) independently predicted three principal rotational constants for
each of the other nine molecules. Five had matching complete experimental triples,
including [ethyl formate](https://cccbdb.nist.gov/exp2x.asp?casno=109944&charge=0)
and [butanone](https://cccbdb.nist.gov/exp2x.asp?casno=78933&charge=0).
Two acetate records lacked triples. Two requests for methyl propionate and dimethyl
carbonate returned formaldehyde and failed the InChIKey check. Across 15 constants
PBE averaged 1.18% absolute relative error with a 1.80% maximum. The simpler
MMFF94 geometry won all five molecule averages and scored 0.82% overall.
Equilibrium and experimental rotational constants need not coincide.

See [REPLAY.md](REPLAY.md) for the software, commands and data boundaries.
