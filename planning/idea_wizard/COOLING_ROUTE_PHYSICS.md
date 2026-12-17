# Finding useful cooling routes when the ternary liquid is unknown

**Research proposal • 17 December 2026 • BD-554 • fc-bd-001-h3sqd**

**Decision.** Test whether physically separating the carrier until activation can improve useful cooling
during the first minute. The present two-premix recipe has no equilibrium advantage over the best endpoint
allocation at a given bath under the assumptions below. Keep it as a matched kinetic comparator. At the same
time, challenge the equilibrium phase state near a known cocrystal composition. These two questions can be
answered before investing in a full liquid free-energy model.

[The previous study](../../docs/delivery/BD-554/CLEARING.md) reports a masked historical comparison. Both
selected binary clearing temperatures passed their 3 K tolerance, yet the ideal model overstated the
initial mass of crystal in all three baths. Across 158 temperatures it missed by 7.72 K on average. The
second challenge's 28 correct crystal assignments tied a simple abundance rule. The computations below are
**post-reveal and Estimated**. They grant no scientific authority. No new data were unmasked or fitted.

## 1. Turn a continuum of preparations into three measurements

Per 100 g, fix 51.412 g L-menthol (M), 35.642 g thymol (T) and 12.946 g 1-decanol (C). Distribute fractions
\(a,b,1-a-b\) of **the carrier** into the M bed, the T bed and an isolated reservoir. The three vertices
are all C in M, all C in T, and all C separate. Define \(q\) as blank- and work-corrected heat absorbed per
gram of active fill, between equilibrated states at the same bath temperature and pressure.

For each wet binary bed require one saturated liquid in equilibrium with excess pure crystal. Use the same
crystal form down to the dry endpoint. The [binary lever rule](https://chem.libretexts.org/Bookshelves/Physical_and_Theoretical_Chemistry_Textbook_Maps/DeVoes_Thermodynamics_and_Chemistry/13%3A_The_Phase_Rule_and_Phase_Diagrams/13.02%3A__Phase_Diagrams-_Binary_Systems)
then fixes the amount of dissolved solute per mole of C at \(x_i^{sat}/(1-x_i^{sat})\). Both phase molar
enthalpies are fixed along the tie line. For fixed solute amount the initial bed enthalpy is

\[
 H_i(n_C)=n_i h_i^s+n_C
 \frac{h_i^{\rm sat\,liquid}-x_i^{sat}h_i^s}{1-x_i^{sat}} .
\]

Here \(h_i^{\rm sat\,liquid}\) is per mole of binary liquid and \(h_i^s\) per mole of pure solute.
This equation admits nonideal mixing. Adding both beds and a separate pure carrier gives an affine
initial enthalpy. With a common final state, subtraction gives the same law for heat uptake

\[
 \boxed{q_\infty(a,b)=a q_M+b q_T+(1-a-b)q_0.}
\]

The final state could even be multiphase provided every arm reaches the **same** state, including fractions
and thermal history where relevant. The insert's single-liquid design requirement is a separate question.
No assumed ternary enthalpy survives this subtraction. For the issued split the coefficients of \(q_M,q_T\)
are exactly **794/6473 and 5679/6473** by commanded mass. Its equilibrium heat cannot beat the better
one-sided arm at that bath. Different baths could still favor different vertices. For a single robust
design across baths, maximize a common lower bound subject to one affine inequality per bath. An interior
split can win that different problem.

### Does the phase premise survive the existing data?

I re-read the [binary phase records](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2015.12.048.html)
through the existing score reader. At each bath use points whose reported expanded temperature intervals
are wholly on one side. Assume a rising, continuous saturation branch with the same crystal, the specified
pure solids and negligible vapor loss. Widen the saturation mole fraction brackets by ±0.01. This is a
sensitivity test, with no simultaneous probability interpretation or weighing uncertainty. Compute the
worst remaining mass of crystal in each bed when **all** C goes to that bed.

| Bath | M remaining in all-M arm, g | T remaining in all-T arm, g | Minimum extra total crystal in all-T versus all-M arm, g |
|---|---:|---:|---:|
| 8 °C | 32.06 | 21.98 | 2.49 |
| 12 °C | 27.24 | 19.56 | 3.28 |
| 20 °C | 18.50 | 16.35 | 5.13 |

The first two columns refer to different commands. The last column uses the **least** M dissolution minus
the **most** T dissolution, including the other dry bed in each total. Entries are rounded summaries.
Every partial allocation leaves more crystal in its wet bed than the respective full-carrier case.
This supports the excess-crystal premise conditionally at three baths. It establishes neither polymorph
identity nor the enthalpy sign. Directly assay the liquid and identify the solid in each extreme arm.
If a solid solution, additional phase, strong interface contribution, retained work, solvent loss or a
different final state appears, restrict the domain, budget the discrepancy or abandon the interpolation.

**Numerical check.** At 1 mg resolution the existing ideal solver agreed with this affine relation on
**38,841/38,841** split/bath combinations, largest residual \(2.85\,10^{-14}\) J/g or smaller.
These are arithmetic checks of an exposed model. They add zero independent specimens.

## 2. Predict a heat difference without making the ternary

The key observation is that the unknown final enthalpy cancels for any two allocations. At fixed pressure,
Euler's relation gives the initial Gibbs energy difference between the two one-sided arms as

\[
 G_{\rm pre,M}-G_{\rm pre,T}=n_C R T_{\rm bath}\ln r,\qquad
 r=\frac{f_C^{\rm sat\,over\,M}}{f_C^{\rm sat\,over\,T}} .
\]

The pure crystal terms cancel because each solute has the same chemical potential in its pure crystal and
saturated liquid. The two fugacities use a common standard state. This is an application of the
[chemical potential and activity relation](https://goldbook.iupac.org/terms/view/A00116).
Set \(u=1/T_{\rm bath}\), with \(u_h=1/293.15\) and \(u_c=1/281.15\) in inverse kelvin. Apply
[Gibbs–Helmholtz](https://chemistry.csueastbay.edu/~pfleming/chem/351/chap06/gibbs_helmholtz.htm)
to the **whole beds at fixed inventory**, allowing the internal phase fractions and compositions to move.
The order of the subtraction reverses for heat drawn from the bath.

\[
 \boxed{\frac{\int_{u_h}^{u_c}(q_T-q_M)\,du}{u_c-u_h}
 =\frac{n_C R}{m(u_c-u_h)}\ln\frac{r(u_c)}{r(u_h)}} .
\]

This requires consistent equilibrium states through the window for the heat interpretation. The endpoint
Gibbs expression requires supported endpoint tie lines. A discontinuous history-dependent branch invalidates
the substitution. The result is an average in reciprocal temperature. It gives neither a point value nor
a heat rate. Use the analogous comparison with pure C for the third vertex if its state is known.

* The coefficient is **46.7064 J/g** for this fill. A ratio of ratios of **1.02164** corresponds to 1 J/g.
  A shared multiplicative response factor cancels. A worst-case ±1% relative error on each of four fugacities
  permits about **±1.87 J/g** in the contrast. Resolving 1 J/g under that error model requires individual
  errors below about 0.535% or a demonstrably tighter shared-error model.
* As a sign and units check, ideal solution theory gives \(r=(1-x_M^{sat})/(1-x_T^{sat})\).
  The two-endpoint result is **+4.90054 J/g**. Composite Simpson integration of a separately expressed
  ideal dissolution heat gives the same answer within \(10^{-8}\) J/g. Both calculations assume the same
  ideal physics. A real measurement could give a different magnitude or sign.
* Pilot the carrier headspace signal first. Require component-specific calibration, pressure control,
  a vapor nonideality correction or bound, a depletion and sorption budget, water control and confirmed
  phase identity. Detector area alone cannot stand in for fugacity. If these checks fail, measure matched
  binary preparation heats directly. Use independent heat measurements to test the identity before relying
  on it. Reserve at least one absolute calorimetric anchor for absolute performance.

## 3. Give the route a chance to win on time

**Design hypothesis.** Put the same two dry crystal inventories in alternating strips, with a separately
metered carrier distributed by a third set of channels at activation. A common removal or opening mechanism
should bring liquid to many short interfaces at once. Before activation this approaches the all-separate
vertex, which had the largest conditional ideal heat of the three carrier-containing controls. Unknown
wetting, dead volume and heat capacity of walls could eliminate the benefit. A
[related study](https://doi.org/10.1021/acs.jced.5c00694) examines a preformed equimolar M/T liquid with C.
This proposal tests storage geometry, initial phases and contact order. It establishes no priority or novelty.

The test has two independent axes.

* **Carrier allocation.** Hold geometry, boundary area and activation work fixed. Compare the three vertices,
  the issued split, an already mixed blank, an actuation-only control and the carrier-free binary. Use one
  declared normalization per comparison. Account for any changes in footprint or hardware. The dry binary
  has a different composition and lies outside the triangle.
* **Transport length.** At fixed fill and allocation, halve and quarter the lateral pitch while keeping
  through-thickness thermal distance fixed. If diffusion controls in a geometrically similar regime,
  \(t_{50}\) should scale approximately as \(L^2/D\), giving relative times 1, 1/4 and 1/16.
  Capillary penetration and heat diffusion can also scale quadratically. Vary wall conductance separately,
  image the liquid front and compare against a non-melting tracer. A lag governed by the actuator could
  remain nearly constant. Fit no transport coefficient on the pitch held out for prediction.

Compare energy at 60 s with the **best matched simpler control**. Also measure

\[
 D(t)=q_{\rm split}(t)-a q_M(t)-b q_T(t)-(1-a-b)q_0(t).
\]

If the same-state premise holds then \(D(\infty)=0\). A transient departure that relaxes to zero directs
attention to transport, contact and instrumentation. A late departure calls the equilibrium premises or
energy accounting into question. Positive early \(D\) alone can still lose to a single control. For the
separate-carrier stack itself compare directly against the same ingredients in an ordinary three-cell device.

**Stop rule.** Define a useful 60 s advantage in joules per gram of the whole device from an actual heat-load
requirement before reveal. Require an uncertainty-adjusted gain over every eligible simpler comparator,
positive absolute heat uptake and a supported final state. Report active-fill results separately. With no
application threshold report a curve and an unresolved utility decision. Randomize arm and order, mask the
integration labels and preserve censored and failed units. Estimate variance in a separate pilot before
fixing replication for the confirmatory comparison. See the existing physical experiment fc-bd-001-jpuut.

## 4. Look directly for the crystal that could invalidate the design

The existing recipe has \(r=x_M/(x_M+x_T)=0.580999\). The
[L-menthol/thymol diffraction study](https://doi.org/10.1021/acs.cgd.1c00306) reports **3 M to 2 T**
and **1 M to 3 T** cocrystals as well as solid solutions. The former is at \(r=0.60\) in the binary.
Proximity alone establishes no ternary phase. At fixed carrier mole fraction 0.12620818, a small, explicit
challenge set follows from the same formula masses as the locked trial.

| M fraction among M+T | M g | T g | C g |
|---:|---:|---:|---:|
| 0.580000 | 51.3254 | 35.7282 | 12.9464 |
| Original 0.580999 | 51.4120 | 35.6420 | 12.9460 |
| 0.600000 | 53.0589 | 34.0036 | 12.9376 |
| 0.620000 | 54.7900 | 32.2813 | 12.9287 |

These are composition targets for a comparison, with displayed masses rounded. Recompute the realized
fractions from the measured masses. The original and 0.58 may be indistinguishable under actual assay
error. Prefer the original as the low-side arm if the two overlap. Include a separate 0.25 sentinel if
the 1:3 phase remains relevant. Approach the 8 °C bath from both sides. Use diffraction-confirmed seed,
unseeded and sham controls, correct for the seed mass and distinguish net growth from seed survival.
Track liquid composition, water, mass recovery, heat and diffraction together.

**Physical test.** For a candidate crystal with \(p\) M and \(q\) T units, compare
\(g_{\rm crystal}^{formula}-p\mu_M^\ell-q\mu_T^\ell\) with zero. A negative value favors precipitation.
A positive pure-crystal margin does not settle this inequality. A persistent second phase rejects the
specific single-liquid target. Disagreement between histories leaves equilibration unresolved.
No amount of matching the liquidus at the two selected feeds settles this test.

## 5. Prove which measurements can actually distinguish the theories

Here is a constructive stress test for the prediction engine. It uses the historical ideal baseline to
demonstrate non-identifiability. Both perturbations are hypothetical. Let \(T_*=281.15\) K,
\(\phi=x_M x_T x_C\) and \(g\) denote molar Gibbs energy of the homogeneous liquid. Keep the solid
reference states fixed. Consider two different perturbations to the same ideal liquid.

### A phase change hidden from homogeneous calorimetry

Take \(\delta g=K(T/T_*)\phi\). It vanishes on all binary faces. For a component present on a face
its chemical potential there is unchanged. The absent species' dilute insertion potential **can** change,
which suggests measuring a trace third component. Since \(h=g-T\partial_T g\), the homogeneous enthalpy
shift is identically zero. The shift in heat capacity and volume is also zero. A phase-changing scan may,
of course, reveal a new phase.

The new liquid is strictly convex everywhere for \(0<K<4RT_*\). To see why, for any composition
direction \(v\) with \(\sum_i v_i=0\), apply \(2uv\geq-u^2-v^2\) to each cross term.

\[
 D^2\phi[v,v]=2\sum_{i<j}x_k v_i v_j
 \geq-\sum_i(1-x_i)v_i^2
 \geq-\tfrac14\sum_i v_i^2/x_i ,
\]
where \(k\) is the third index. The last inequality uses \(x_i(1-x_i)\leq1/4\).
The ideal curvature is \(RT\sum_i v_i^2/x_i\). On each face the perturbation vanishes and the ideal
mixing term is strictly convex. Thus the liquid cannot lower its Gibbs energy by a liquid–liquid split.

At \(T_*\), differentiating \(n\delta g\) with respect to the moles of species \(i\) at fixed other amounts
gives \(\delta\mu_i=K x_j x_k(1-2x_i)\). At the issued composition,

| Conditional calculation | Value |
|---|---:|
| Ideal margin against pure thymol precipitation | +141.40 J/mol |
| Coefficient that consumes that margin | 8.242 kJ/mol |
| Sufficient upper limit from the preceding bound | 9.350 kJ/mol |
| Margin with the constructed coefficient of 9.000 kJ/mol | **−13.01 J/mol** |
| Margin with a coefficient of 18.000 kJ/mol | **−167.41 J/mol** |

**A sharp bound for this model.** There is more room for an invisible interaction. On the composition
simplex \(2v_i v_j=v_k^2-v_i^2-v_j^2\). Substitution gives

\[
D^2 g[v,v]=T\sum_i \frac{v_i^2}{x_i}
 \left[R-\frac{K}{T_*}x_i(1-2x_i)\right].
\]

Since \(x(1-2x)=1/8-2(x-1/4)^2\), every nonzero tangent has positive curvature for
\(0\le K<8RT_*\). At \(x=(1/4,1/4,1/2)\), \(v=(1,-1,0)\), the curvature reaches zero exactly
at **18.70089 kJ/mol** and becomes negative above it. This is the sharp positive-curvature
threshold for the ideal reference plus this cubic. Zero curvature at a point alone does not imply
phase separation. The two binary faces meeting each vertex retain their ideal values.

At the issued composition the 9 kJ/mol witness changes the liquid thymol chemical potential by
154.40 J/mol while preserving homogeneous heat. Two prediction bands with the same independent
half-width therefore separate on that observable only below 77.20 J/mol. This is a hypothetical
measurement requirement. A phase change could prevent access to the homogeneous liquid.

Consequently two liquids that agree on all binary thermodynamics of the present species and all homogeneous
mixing heats can make opposite predictions about **solid** precipitation even when each liquid is globally
stable against demixing. The coefficient is a mathematical witness. This construction neither establishes
that it applies to these chemicals nor repairs an ideal model already contradicted by the binary data.
A third-component activity, off-binary solubility or phase identification can see the missing information.

### A heat change hidden from the entire isothermal phase map

Conversely choose \(\delta g=\lambda(1-T/T_*)\phi\). At \(T_*\) the entire surface and every composition
derivative agree, yet \(\delta h=\lambda\phi\). At the issued composition a hypothetical
\(\lambda=10\) kJ/mol changes the all-liquid heat by **1.5202 J/g** of fill and leaves the initially
binary beds unchanged. This assumes the same final homogeneous liquid for both models. An isothermal
phase map alone cannot distinguish them. Add an independent heat measurement or a temperature contrast.

An extra warning for the published equimolar dilution line is the perturbation
\(\phi(x_M-x_T)^2\). Its value and first derivatives vanish on that line. Request at least one off-ratio
measurement before interpreting a dilution-line match as a transfer.

**The practical result** is a targeted measurement rule. If two models that satisfy the available evidence
would change the decision, construct an observation on which they disagree by more than the measurement
uncertainty. If the available instruments cannot do it, report the ambiguity and show the two alternatives.

## The next ten, in order

6. **Anchor one absolute heat by a different path.** Bring the three isolated ingredients to a reference
   temperature, mix there and return the pooled sample to the bath. For total enthalpies on matched inventories,
   `q₀(T) = q₀(ref) + [ΔH_separate(T→ref) − ΔH_pool(T→ref)]/m`. Account for every phase change, blank and
   irreversible work correction. Close against direct heat at one withheld temperature. A window average
   cannot supply a point correction.
7. **Measure in two composition directions.** With z = x_C and r = x_M/(x_M+x_T), the two derivatives of
   molar g are `∂[g/(1−z)]/∂z = μ_C/(1−z)²` at fixed r and `∂g/∂r = (1−z)(μ_M−μ_T)` at fixed z.
   Put both on the same potential before integrating around a rectangle. Require an anchor and a connected
   homogeneous domain. This directly challenges a hidden transverse interaction.
8. **Choose a genuinely hard blind panel.** Independent custody holds out preparations and publication
   families. Freeze minima before coordinates and all other predictions before responses. Compare a full
   panel with a separately reported subset selected by disagreement with simple baselines. Preserve every
   refusal and avoid counting repeated coordinates as independent decisions.
9. **Search for remote lower-energy phases.** Test a supporting plane against every declared solid and
   liquid composition with bounded subdivision. Return a violating decomposition or the unresolved gap.
   [Tangent-plane stability analysis](https://doi.org/10.1016/0378-3812(82)85001-2) motivates the search.
   A local curvature test can miss a distant split.
10. **Challenge history dependence.** Compare a single composition approached from both temperature directions,
    with independent preparation, confirmed seeds and time series of heat and phase identity. A shared plateau
    can be metastable. Require structural evidence and record detection limits.
11. **Design tests for decisions that disagree.** For a finite candidate catalog, find the least expensive
    observations whose error sets separate every pair of alternatives recommending opposite actions.
    Permit joint tests under common calibration. A surviving pair documents exactly what remains unknown.
12. **Simulate a tighter molecular target.** Transfer a tagged thymol between the two liquids at their own
    saturation concentrations. The existing ±0.01 scenario implies an excess chemical-potential difference
    of about 3.1–5.0 kJ/mol at 293.15 K on a common mole-fraction standard. Check the density conversion,
    finite-size effects and [alchemical overlap](https://pmc.ncbi.nlm.nih.gov/articles/PMC8388617/).
    A successful calculation here would address a solvent error without predicting a crystal lattice.
13. **Measure concentration fluctuations.** A two-coordinate composition covariance has three independent
    entries. Seek three independent scattering contrast dyads after eliminating density modes. Invert only
    with a specified ensemble, normalization and supported long-wavelength limit. Check
    [finite-volume sensitivity](https://www.sciencedirect.com/science/article/pii/S0378381218305302).
    This can constrain curvature even where calorimetry is blind.
14. **Predict the speed crossover.** Couple species transport driven by chemical potential gradients to
    heat flow and moving crystal interfaces. Test conservation, entropy production, mesh convergence and a
    held-out pitch. Stop if diffusion, wetting and thermal resistance remain interchangeable in the data.
15. **Try to falsify the hydrogen-bond explanation.** Compare a donor and a blocked analogue in an alcohol
    and a hydrocarbon. A balanced double difference cancels additive solute and solvent offsets. A steric or
    polarity effect can also survive. Require a matched control and independent structural evidence.

## What to do first

1. Verify the extreme binary beds, then test the original pooled composition at 8 °C from both directions.
   If a solid persists, identify it and challenge the 3:2 neighborhood before changing liquid parameters.
2. If the endpoint survives, measure the three allocation vertices with matched work. Predict the
   original split's terminal heat from those controls **before** seeing it. A failure redirects effort
   to phase identity, interface energy or unmeasured work. A pass licenses a conditional comparison only.
3. Hold out the finer pitch and test first-minute uptake against simpler controls. Run the carrier activity
   comparison if the precision pilot supports it. Keep the three endpoints and the rate decision separate.
4. Invest in molecular or field models when the preceding tests leave a decision-sensitive ambiguity.
   There is no assumption that a new molecular compound has been discovered.

## Implementation map and verification

The [working checklist](COOLING_ROUTE_TODO.md) maps the calculations, observation protocols and
failure tests to their individual issues. The early decision and its offline checks can run independently
of the expensive model comparisons.

The research work is grouped under `fc-bd-001-h3sqd`. The numbered ideas correspond to child issues
`.1` through `.15`. The four verification tasks cover the route and heat cycle (`.16`), phase and
entropy alternatives (`.17`), molecular and transport limits (`.18`) and custody and design selection
(`.19`). The final comparison (`.20`) depends on all four. The current specimen experiment stays with
`fc-bd-001-jpuut`. No new physical study has been run.

The overlap review inspected the open and closed issue inventory. The existing heat lever test
`fc-bd-001-01yjt` concerns a two-liquid tie line. Here the two **initial** beds each follow their own
solid–liquid tie line and the pooled state cancels. The existing activity and heat study
`fc-bd-001-44i1z` concerns different binaries. Use its measurement discipline without changing its
selection. Reuse the locked clearing inputs, the phase solver, BD-353 transport conventions and the
FW-53 experiment selection contracts. The software work stays off the admission path.

[Recompute the numerical examples](cooling_route_check.py) from the private working directory for
[the earlier replay](../../docs/delivery/BD-554/CLEARING.md#replay). It requires the two pure ThermoML
records and three WebBook pairs, the first binary archive
and `b3sum`. No measured values are returned. The calculation has no network access requirement.

```sh
python3 -IB -Werror "$W/planning/idea_wizard/cooling_route_check.py"
```

Set `W` to the absolute checkout path. The positive phase margin convention in the text is
solid minus liquid chemical potential. The script's positive `thymol_drive_J_mol` is the opposite sign,
liquid minus solid. Its `gap_min_g` refers to the difference in remaining crystal mass, never to heat.
Synthetic agreement, archived replay and independent experimental confirmation are separate outcomes.

For exact issued masses and hypothetical allocations, run
`python3 -IB -Werror docs/delivery/BD-554/route_inventory.py 1/3 1/6` from the checkout.
The optional arguments are fractions of total carrier going to M and T. The balance remains isolated.
For the [energy witnesses](../../docs/delivery/BD-554/route_twins.py), run
`python3 -IB -Werror "$W/docs/delivery/BD-554/route_twins.py"` in the private replay directory.
These calculations use the archived commands and pure inputs. The error half-widths in the example
are illustrative. Only the shifts and mathematical separation limits follow from the stated alternatives.

## The 30 candidates and the selection rule

These are design judgments. Each digit scores 1–5 in order of robustness, reliability, performance,
intuitiveness, ease of use, ergonomics, usefulness, appeal, incremental value and practicality. Usefulness
and practicality count twice, incremental value 1.5 times, other criteria once. A 1 anywhere or an unweighted
mean below 3 removes a candidate. Among the rest the first 15 by weighted score survived. The near-term
phase check takes precedence over the counterexample at equal score. Rows 16–30 retain their brainstorm
order and the reason for dropping them. Scores describe project priorities only.

| # | Candidate | Ratings | Score | Reason or decisive limitation |
|---|---|---|---:|---|
| 1 | Eliminate the unknown final enthalpy with three carrier allocations | 5555545555 | 4.92 | Cuts a continuum of equilibrium routes to three controls. A hidden phase or different endpoint breaks the reduction. |
| 2 | Predict a heat contrast from two carrier activity ratios | 5544445555 | 4.68 | An independent test in the two starting beds. Requires calibrated fugacity at low vapor abundance. |
| 3 | Test interleaved dry beds with a separately released carrier | 4545545554 | 4.60 | Pursues faster heat uptake while preserving crystal inventory. Wetting and wall losses could erase it. |
| 4 | Challenge the nearby 3:2 cocrystal by changing stoichiometry | 4545445554 | 4.52 | Find a missing solid before trusting a ternary solver. Seeding alone cannot establish equilibrium. |
| 5 | Construct indistinguishable free energies with different heat or phase predictions | 5554435554 | 4.52 | Demonstrates exactly which evidence is missing. A counterexample alone gives no physical prior. |
| 6 | Recover absolute heat with one independent reference cycle | 4544445454 | 4.36 | One measured contrast can anchor differential rankings. Every latent event along the cycle counts. |
| 7 | Map chemical potentials along two intersecting composition paths | 4444435554 | 4.28 | Tests integrability and off-ratio behavior. Requires an independent anchor and continuous single-phase paths. |
| 8 | Hold out the most discriminating mixtures under separate custody | 4544445444 | 4.24 | Prevents a repeat of the 28/28 majority-rule tie. Requires an independent source. |
| 9 | Bound global stability against crystals and distant liquid splits | 4444435454 | 4.20 | Supports a limited claim over specified competitors. Requires bounds between samples. |
| 10 | Use two temperature histories to distinguish kinetics from equilibrium | 4444445444 | 4.16 | Finds memory effects in the same composition. Slow paths can fool both histories. |
| 11 | Choose experiments that separate opposite decisions | 4444335454 | 4.12 | Spends observations where competing predictions disagree. Coverage depends on the declared alternatives. |
| 12 | Compute solvent exchange as a closed molecular free-energy cycle | 3434335554 | 4.04 | A falsifiable microscopic target cancels pure-crystal errors. Sampling overlap and molecule identity matter. |
| 13 | Reconstruct local concentration susceptibility with independent contrasts | 3433335553 | 3.80 | Checks free-energy curvature microscopically. Needs enough independent contrasts and a valid low-wavevector limit. |
| 14 | Predict the speed crossover with coupled species and heat transport | 3434335543 | 3.76 | Exposes the regime where deployment geometry wins. Boundary and transport data are essential. |
| 15 | Test directional association with a closed donor and acceptor swap | 3434334543 | 3.60 | A mechanism-specific interaction contrast. Chemical substitutions change more than one property. |
| 16 | Predict everything with a single atomistic trajectory | 2122223411 | 1.96 | An unequilibrated trajectory can miss slow crystals and the hardware budget. |
| 17 | Fit the most flexible ternary equation to binary data | 2233423323 | 2.72 | The likelihood is flat along interactions invisible on every binary face. |
| 18 | Scale a learned mixture embedding to the whole archive | 2233333332 | 2.68 | Related compositions and studies can leak through splits. No independent advantage yet. |
| 19 | Use a full molecular crystal-structure search as the first step | 2222324521 | 2.48 | Too expensive before testing the known competing forms. |
| 20 | Rank formulations by equilibrium melting point alone | 2255552215 | 3.32 | Melting order does not measure heat, rate or final phase fractions. |
| 21 | Make a single enthalpy correction from the selected feeds | 2354442224 | 3.12 | Those temperatures are exposed and do not measure ternary mixing heat. |
| 22 | Treat activity coefficients inferred from saturation as energy data | 2354432224 | 3.04 | An isothermal free-energy constraint does not determine its temperature derivative. |
| 23 | Assume ideal vapor and read abundance from detector area | 2254432224 | 2.96 | Unknown response, sorption, pressure and headspace depletion bias the ratio. |
| 24 | Select one visually clear batch as the phase standard | 2255442225 | 3.28 | Clear metastable liquid can hide delayed crystallization. |
| 25 | Search millions more carrier splits | 2254442225 | 3.20 | Redundant within a common coexistence region. Only geometry or regime changes merit more search. |
| 26 | Use a single local Hessian to certify complete stability | 2243333223 | 2.72 | A remote liquid split or a stoichiometric crystal can still win. |
| 27 | Adopt a universal hydrogen-bond energy | 2233333223 | 2.64 | Association depends on local environment, entropy, competing partners and temperature. |
| 28 | Infer the full transport matrix from tracer diffusion | 2233333223 | 2.64 | The thermodynamic factor and distinct correlations are missing. |
| 29 | Infer partial chemical potentials from one fixed-ratio dilution line | 2343433223 | 2.88 | The transverse derivative remains free. |
| 30 | Increase apparent precision by smoothing archived density curves | 2254432224 | 2.96 | Smoothing adds assumptions. Shared errors and nonidentifiability survive. |
