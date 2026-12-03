# Staged Milestone Annex (`annex/`)

`annex/` is excluded from the root Cargo workspace (`Cargo.toml` `exclude = [..., "annex"]`) while M0 closes and M1/M2 remain gated under `registries/schedule.toml`.

Contains accretive crates harmonized from `origin/main` (`2f66c09`) ahead of their scheduled milestone opening:
- `fchem-rung-network/`: M1 (`G-WEDGE-00` opens M1; minimal closed-form step-growth network statistics, gel point, Miller–Macosko recursion, scission, DiBenedetto Tg, plateau shear, `j0_network`).
- `fchem-rung-meso/`: M2 (`G-WEDGE-01` opens M2; two-phase conductivity bounds, thermal contact effusivity diagnostics, cellular scaling, foam thermal diagnostics, isothermal & multi-stage capsule PCM recharge).

Note: M0 accretive capabilities from `origin/main` (`fchem-formula` exact rational reaction solver & isotope conservation; `fchem-molgraph` `Molecule::formula` projection; `fchem-formulation` foam/PCM/bound-PU kernels) live directly inside the active M0 crates under `crates/`.
