# Offline Quantum Oracle Fixture Contract (`FW-54.01`)

> Applies to all frozen reference files under `probes/r004-abinitio/tests/oracles/`.
> Governs offline dev-only verification (`G-VV-CGO-01`, `NONGOAL-04`, `§18.1`, `ADR-125`, and `check-corpus-licenses` check 7).

## Licence Boundary (Fail-Closed)

- **Permitted offline reference tools (exact allow-list):**
  - `pyscf` (Apache-2.0)
  - `psi4` (BSD-3-Clause)
- **Hard-banned tools (`FCHEM-RUNG-LICENCE` — forbidden even as offline dev-only oracles):**
  - `orca` (proprietary academic EULA)
  - `xtb`, `dftb+`, `dftd3` (LGPL/GPL/restricted source)
  - `gaussian`, `qchem`, `molpro`, `turbomole` (proprietary)
- No oracle tool is ever invoked at runtime or linked via FFI/PyO3.
- Oracle values are strictly `epistemic_role = "offline_dev_oracle_only"` and MUST NEVER enter `data/chemdb/` (`NL-01`, `NL-05`).

## Required JSON Fields (`oracle_fixture_v1.schema.json`)

| Field | Type / Pattern | Purpose |
|---|---|---|
| `schema` | const `"fchem.r004.oracle_fixture.v1"` | Version pin |
| `epistemic_role` | const `"offline_dev_oracle_only"` | Blocks admission into measured corpus |
| `tool` | enum `["pyscf", "psi4"]` | Licence gate (ORCA hard-rejected) |
| `tool_version` | non-empty string | Exact installed version string |
| `tool_license` | enum `["Apache-2.0", "BSD-3-Clause"]` | Verbatim SPDX string |
| `basis` | non-empty string | Basis set identifier (e.g. `sto-3g`, `6-31g`, `def2-svp`) |
| `method` | non-empty string | Method (`rhf`, `uhf`, `rks-svwn`, `rks-pbe`, `rks-b3lyp`, etc.) |
| `charge` | integer | Total molecular charge |
| `spin_2s` | integer `>= 0` | `2S = N_alpha - N_beta` (`0` = closed-shell singlet) |
| `geometry_bohr` | array of `{"symbol": str, "xyz_bohr": [f64, f64, f64]}` | Atomic coordinates in **Bohr (`a_0`)** |
| `convention_vector` | object (`cart_or_sph`, `grid_level`, `scf_conv_tol_eh`, `integral_order`) | Prevents silent spherical (`5 d` / `7 f`) vs Cartesian (`6 d` / `10 f`) mismatch (`mol.cart = True/False`) |
| `input_blake3` | `^b3:[0-9a-f]{64}$` | BLAKE3 digest of exact generator input script/payload |
| `reference_values` | object | At least one of `total_energy_eh`, `nuclear_repulsion_eh`, `overlap_s`, `core_h`, `orbital_energies_eh`, `gradient_eh_per_bohr`, `harmonic_freqs_cm_inv` |

## Validation

Run locally without network:

```bash
python3 -I probes/r004-abinitio/tests/oracles/validate_oracle_fixture.py --self-test
```
