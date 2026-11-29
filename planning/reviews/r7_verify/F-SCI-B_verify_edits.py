import sys

plan = open(sys.argv[1], encoding="utf-8").read()
snips = [
    "started at x₀ = −1, reflecting at x = −2.5",
    "the hyperdynamics clock, each biased step advancing physical time by Δt·e^{βV_b(x)}, has mean 37.088/D",
    "Each estimate is the mean of 40,000 independent first passages",
    "Per-balance reduction check on the J-B film (INV-RUNG-491; G-RUNG-491's M2 rule from BD-302)",
    "drying range and L the wet thickness, since the film thins as it dries (§16.4; R7 review)",
    "§31.5's route through SRP's film balances, each reduction admitted on its own balance",
    "SRP's film balances, each reduction admitted on its own balance (INV-RUNG-491; R3X review, S01, S13, A03; R6X review,",
    "`-md`, `-qm`, `-mlip`; `fchem-process`",
    "-PROCESS-SPATIAL (while only 0-D is admitted, a foam route outside the adiabatic-core domain",
    "0-D only: a foam route outside the adiabatic-core domain, or a film reduction outside its own balance criterion",
    "G-RUNG-41; G-RUNG-491's `UniformTSpatialSpecies` arm (R6X review, S11); runner-dependent",
    "the per-balance reduction refusals narrowed accordingly",
    "damage stays a hypothesis until an admitted orthogonal integrity observation (microscopy or tomography,",
    "an orthogonal integrity observation before/after mechanical vs thermal cycling decides, DSC reading only",
    "Fourier-spectral growth rates \\|D\\|(πN)² = 2,021",
    "SRM-PF's fs-flux consumer, §18.4; the arm is due when a phase claims that provider",
    "Nyquist mode with Fourier-spectral rates |D|(πN)² = 2,021, 8,085 and 32,341 (4|D|N² = 819, 3,277 and 13,107 in",
    "`fchem-rung-phasefield` for the GF-72 arm",
    "SRM-PF's square-gradient consumer carries G-RUNG-51's GF-72 arm, §18.4",
    "the branch and lane kills dated at this exit (KILL-RUNG-492, KILL-DUR-493, KILL-GYM-494, KILL-RUNG-495); KILL-PORT-100",
    "The branch and lane kills dated at this exit (KILL-RUNG-492, KILL-DUR-493, KILL-GYM-494, KILL-RUNG-495; R6X review",
    "the measured or physical arms of G-RUNG-492 (KILL-RUNG-492), G-DUR-493 (KILL-DUR-493)",
    "prospective tests on newly held-out challenges | WP-19, WP-20, WP-41 |",
    "(§37.6; R6X review, E19) | WP-26, WP-40, WP-41 |",
    "each sensitivity scope, A01's compiled constrained-swelling operators (X01) as first consumer and then A03/SRP",
    "the μ error scaled by max(\\|μ\\|, RT) and the s error in Frobenius norm",
    "\\|Π\\|·v₁/max(\\|μ\\|, RT) at each state, above 1e-8 wherever \\|Π\\| > 2 Pa",
    "over 200 states; R7 review), and misses the bath at the roots by Π·V₁/RT = 0.00382",
    "| WP-40 | BD-302, BD-190 | Per-balance reduction check on the J-B film",
    "| operator | 0-D only: a foam route outside the adiabatic-core domain, or a film reduction outside its own balance criterion (INV-RUNG-491), refuses `FCHEM-RUNG-PROCESS-SPATIAL` |",
    "over n_eff = 2,500: 50,000 samples at an autocorrelation length 2τ/Δt = 20",
]
gone = [
    "Lumped-film domain check (Bi and L²/α against the cure time",
    "time recovered by ⟨e^{βV_b}⟩ = 3.4933 gives 36.889",
    "by at least 1.5e-2 relative on the random states",
    "≥ 3.1e-2 relative",
    "SRP's lumped-film domain",
    "SRP's lumped-film balances",
    "a route outside the lumped-film and adiabatic-core domains",
    "routes outside the lumped-film and adiabatic-core domains",
    "the A03/SRP sensitivity scope passes",
    "until DSC before and after mechanical versus thermal cycling decides it",
    "DSC before/after mechanical vs thermal cycling decides (§9.3, §38.3) |",
]
bad = 0
for s in snips:
    n = plan.count(s)
    bad += n != 1
    print("present x%d  %s" % (n, s[:90]))
for s in gone:
    n = plan.count(s)
    bad += n != 0
    print("residue x%d  %s" % (n, s[:90]))
print("PROBLEMS", bad)
