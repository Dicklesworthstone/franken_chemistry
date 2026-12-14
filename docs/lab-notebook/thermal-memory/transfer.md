# Second freeze, after the first three papers were scored

The new targets are alcoholic binaries (10.1016/j.tca.2014.05.022), another set of six fatty acid
pairs (10.1016/j.tca.2017.03.015) and alcohol mixtures at different pressures (10.1021/acs.jced.5b00330).
Selection by masked metadata, direct SLE temperatures, pressure availability and coverage by the first
three studies' pure inputs. Skip 10.1016/j.jct.2018.01.008 (no diacid cards) and
10.1016/j.fluid.2005.06.027 (no direct SLE). No new mixture temperatures or abstracts inspected.
The acid pairs recur from the first round, making this a replication check only. There may be method,
measurement and lab overlap across articles. Run all matched rows, disclose repeats, never count
these as independent draws. No octanol card in the first round. Abstain on those 13 rows and one
eutectic, and exclude 81 pure endpoints across the three papers.

1. Full atmospheric transfer. Use the unchanged first model and thresholds in protocol.md.
   Match InChIKey in order 2016 acids, 2019 tripalmitin paper, then 2014 acid/alcohol paper.
   No pure data from the test paper for this prediction. Test 42 acid and 41 alcohol mixture
   rows, 6 and 3 eutectics respectively, and the pressure paper's 66 rows at 100 or 101 kPa.
2. Pressure exercise. This separate model also receives pure-component Tm at 0.1 and 20 MPa
   for the four alcohols, with no access to pure values above that. Freeze each pure fusion
   entropy H/T0 and volume increment (H/T0) times its two-point melting slope b. With zero
   heat-capacity and compressibility corrections the fusion free energy is
   H(1 - T/T0) + (H/T0)b(P-P0). Thus use Tm(P) = T0 + b(P-P0) and H(P) = H Tm(P)/T0
   inside the existing liquidus function. Predict all compositions, including absolute T and
   shifts relative to each identical mole fraction at 0.1 MPa. No mixture measurement enters
   the predictor. Compare to no pressure change and to the mean of all four pure slopes applied
   to every mixture. The latter can predict almost parallel motion without resolving any chemistry.
3. Primary pressure decision at 40, 60 and 80 MPa pooled (117 rows). Require absolute MAE ≤3 K
   with ≥75% within 3 K, shift MAE ≤1 K and lower shift MAE than both controls. Report 20 MPa
   separately as an interpolation boundary, plus the 12 unseen high-pressure pure temperatures.
   This calculation tests equilibrium response only. No pressure apparatus or application claims.
4. Save transfer-lock.json and put its SHA256 in the original Bead before unmasking. Leave the
   first lock and outcomes unchanged. All predictions Estimated. No post-reveal adjustments.
