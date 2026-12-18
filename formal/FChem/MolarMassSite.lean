import FChem.Interval

/-!
# The five site formulas against K-VER's exact endpoints (`molar-mass-enclosure`, FW-59.02)

The admission figure (`web/src/chapters.ts`, `ADMIT_FORMULAS`) submits five formulas. K-VER recomputes each one through
`molar_mass::molar_mass` over the pinned pack (`crates/fchem-admit/src/enclosure.rs`, `Definition::MolarMass`). The
endpoints below are `recomputed.exact_lo` and `exact_hi` from the compiled engine's `admit` answer. Each theorem says
the Lean model of the exact path computes the same interval, and the kernel checks it by evaluation (`decide`).

The weights are the pack's rows as printed (`crates/fchem-elements/data/ciaaw-2024.tsv`, CIAAW 2024). `63.546(3)`
is `[63.543, 63.549]`. `M_u` is CODATA 2022's `1.00000000105(31)` g/mol, widened by the pack's `m_u_coverage_k` of 5.
Terms are in atomic-number order, as Rust's `BTreeMap<Element, _>` iterates them.
-/

namespace FChem.Interval.Site

open FChem.Interval

/-- `molar-mass-enclosure`: H, `[1.00784, 1.00811]`. -/
def H : QI := ⟨1.00784, 1.00811⟩
/-- `molar-mass-enclosure`: C, `[12.0096, 12.0116]`. -/
def C : QI := ⟨12.0096, 12.0116⟩
/-- `molar-mass-enclosure`: N, `[14.00643, 14.00728]`. -/
def N : QI := ⟨14.00643, 14.00728⟩
/-- `molar-mass-enclosure`: O, `[15.99903, 15.99977]`. -/
def O : QI := ⟨15.99903, 15.99977⟩
/-- `molar-mass-enclosure`: S, `[32.059, 32.076]`. -/
def S : QI := ⟨32.059, 32.076⟩
/-- `molar-mass-enclosure`: Cu, `63.546(3)`. -/
def Cu : QI := ⟨63.546 - 0.003, 63.546 + 0.003⟩
/-- `molar-mass-enclosure`: `M_u`, `1.00000000105 ± 5 × 0.00000000031` g/mol. -/
def Mu : QI := ⟨1.00000000105 - 5 * 0.00000000031, 1.00000000105 + 5 * 0.00000000031⟩

/-- `molar-mass-enclosure`: TDI, C9H6N2O2, matches K-VER exactly. -/
theorem tdi_matches_kver :
    molarMass [(6, H), (9, C), (2, N), (2, O)] Mu =
      ⟨8707217995646391 / 50000000000000, 21770895056604327 / 125000000000000⟩ := by decide +kernel

/-- `molar-mass-enclosure`: water, H2O, matches K-VER exactly. -/
theorem water_matches_kver :
    molarMass [(2, H), (1, O)] Mu =
      ⟨3602941998198529 / 200000000000000, 9007995023420787 / 500000000000000⟩ := by decide +kernel

/-- `molar-mass-enclosure`: glucose, C6H12O6, matches K-VER exactly. -/
theorem glucose_matches_kver :
    molarMass [(12, H), (6, C), (6, O)] Mu =
      ⟨18014585990992707 / 100000000000000, 45041385117107601 / 250000000000000⟩ := by decide +kernel

/-- `molar-mass-enclosure`: ethylene glycol, C2H6O2, matches K-VER exactly. -/
theorem glycol_matches_kver :
    molarMass [(6, H), (2, C), (2, O)] Mu =
      ⟨1241285999379357 / 20000000000000, 1551785004034641 / 25000000000000⟩ := by decide +kernel

/-- `molar-mass-enclosure`: blue vitriol, CuSO4·5H2O, matches K-VER exactly. -/
theorem vitriol_matches_kver :
    molarMass [(10, H), (9, O), (1, S), (1, Cu)] Mu =
      ⟨49934333975032833 / 200000000000000, 124852015324615239 / 500000000000000⟩ := by decide +kernel

/-- `molar-mass-enclosure`: the comparison is exact. TDI's upper endpoint one unit higher in its last digit is not
the model's result. -/
theorem tdi_off_by_one_differs :
    molarMass [(6, H), (9, C), (2, N), (2, O)] Mu ≠
      ⟨8707217995646391 / 50000000000000, 21770895056604328 / 125000000000000⟩ := by decide +kernel

end FChem.Interval.Site
