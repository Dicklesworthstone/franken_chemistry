import sys
t = open(sys.argv[1], encoding='utf-8').read()
present = [
    "R = N_A·k_B = 8.31446261815324 J·mol⁻¹·K⁻¹, exact in the 2019 SI (CODATA 2018), is the plan's constant of",
    "stores 8.314_462_618 (`crates/fsci-constants/src/lib.rs:98`), 1.8×10⁻¹¹ relative low",
    "α_T·T·V·dp/dt + Ẇ_mix − Σᵢ ṅ_out,i·(h̄_i,out − h̄ᵢ)",
    "gas (α_T·T = 1) and vanishes for an incompressible phase (R7 review).",
    "vessel's state at the positive molar rate ṅ_out = −dn/dt: n·c̄_v·dT/dt = −ṅ_out·R·T",
    "(f) A closed liquid compressed adiabatically and reversibly by Δp = 10 MPa",
    "ideal-gas term V·dp/dt gives 305.051 K, and α_T = 0 keeps 300 K (R7 review).",
    "initial + generated − consumed = retained + escaped closes within 1e-9",
    "GF-77's six known answers to 10⁻³ K",
    "per-species initial + generated − consumed = retained + escaped within 1e-9 relative (R7 review)",
    "as does the ideal-gas V·dp/dt kept for GF-77 (f)'s compressed liquid (R7 review)",
    "reaction 385.909 and 480.272 K, compressed liquid 300.910 K",
    "under one declared incremental protocol (R7 review): an undrained increment",
    "recorded in the fixture at full binary64 precision, and App. E's R",
    "G₀/J = 0.0812793 MPa for every shear of the constrained film",
    "under §12.7's undrained simple-shear protocol (∂uᵢ/∂xⱼ = γ, Gᵢⱼ = ∂σᵢⱼ/∂γ",
    "under the declared undrained simple-shear protocol, each modulus to 1e-6 relative against its closed form",
    "unit tests on GF-70's stress and tangent conversions under §12.7's undrained simple-shear protocol",
    "(ii) For every cycle vector w of an exact integer basis of ker N (N·w = 0), two checks",
    "PD-505 (reaction-level Δ_rG° declared for A ⇌ B ⇌ C ⇌ A as 0, 0 and RT ln 1.5",
    "| PD-505 | reaction-level Δ_rG° that break Hess closure on a cycle",
    "# of the rates alone; Hess closure is a separate check (PD-505)",
    "PD-505 (Hess-violating reaction-level Δ_rG° with rates derived from them) passes (i)",
    "Wegscheider cycle affinity with Hess closure of declared Δ_rG° checked apart",
    "pub amount: InventoryAmount,",
    "A mass never closes the molar ledger",
    "vapour): moles where a booked reaction or binding touches it (§16.4)",
    "every transfer, binding or reaction, with its own rate law and reversibility",
    "a species booked in moles (§16.4) uses its molar",
    "moles where a booked reaction or binding touches it, mass only otherwise (R7 review)",
    "Three results, recorded separately (R5 review; (iii) R6X review, S14).",
    "a step ξ = 0.99·ξ_eq → 0.995·ξ_eq (17.79241 → 17.88227 mol",
    "has ΔG = −5.18667 J and ΔA = +271.969 J and passes with G; the steps are the exact fractions",
    "can hide or invent a change below their 1.2e-4 J spacing at 1e12 J",
]
absent = [
    "appendix. R = 8.314 J·mol⁻¹·K⁻¹.",
    "+ Q̇ + V·dp/dt + Ẇ_mix",
    "m·c_v·dT/dt = −ṁ·R·T",
    "generated = retained + escaped closes within 1e-9 relative for every",
    "per-species generated = retained + escaped",
    "GF-77's five known answers",
    "G₁₂ = G₃₁ = 0.08128 MPa",
    "\\|Σν ln(k_f/k_r) + Σν ΔG°/RT\\|",
    "pub mass: Interval,",
    "per species, mass in each reservoir",
    "Two results, recorded separately",
    "has ΔA = −4.28994 J",
    "has ΔG = −5.18668 J",
]
bad = 0
for s in present:
    n = t.count(s)
    if n != 1:
        bad += 1; print("PRESENT x", n, ":", s[:90])
for s in absent:
    n = t.count(s)
    if n:
        bad += 1; print("RESIDUE x", n, ":", s[:90])
print("checked", len(present), "present and", len(absent), "absent; problems:", bad)
