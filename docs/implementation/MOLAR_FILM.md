# Declared chemistry followed by molar film transport

`migrant_film` executes a user-authored reaction and transfer history, then uses
its accepted checkpoint as the exact starting inventory of a passive finite-film
transport scenario. Remaining reactants, reaction products and water travel in
**moles**. The numerical model never obtains moles from a nominal molecular
weight or from the mass-bin migration API.

This closes a concrete gap between the exact durability ledger and the finite
film solver. It is a terminal sequence: the caller declares that reaction and
binding stop during the transport segment. It supplies no continuing hydrolysis
or oxidation law, no simultaneous reaction-diffusion prediction, and no route
from a numerical endpoint back into the exact reaction ledger. Physical results
remain **Estimated, unadmitted**, with no scientific grants.

## Run the supplied control

From the repository root, using the pinned Rust toolchain:

```sh
cargo run --locked --manifest-path annex/Cargo.toml \
  -p fchem-durability --example migrant_film -- \
  --ledger annex/fchem-durability/examples/inputs/hydrolysis.ledger \
  --transport annex/fchem-durability/examples/inputs/hydrolysis-film.transport
```

Either file can be replaced by `-` to read it from stdin. Both cannot consume the
same stdin stream. `--help` describes the complete transport grammar. Each input
is bounded to 256 KiB; the transport document also permits at most 4096 lines and
8192 bytes per line.

The original ledger declares 1 mmol ester and 0.5 mmol water. It books 0.2 mmol
of balanced ester hydrolysis, then moves 0.05 mmol of acid to a used wipe. The
transport input binds the resulting amounts:

| Species | Mobile film amount | Retained amount |
|---|---:|---:|
| Ester | 0.8 mmol (`4/5000` mol) | 0 |
| Water | 0.3 mmol (`3/10000` mol) | 0 |
| Acid | 0.15 mmol (`3/20000` mol) | 0.05 mmol in the used wipe |
| Alcohol | 0.2 mmol (`1/5000` mol) | 0 |

The 1-hour synthetic transport segment uses a 100 µm, 1 m² fixed film with
16 cells and a 0.0001 m³ clean medium at the top face. The backing is sealed.
Each molecular species has an explicitly supplied constant mutual diffusivity,
positive Gamma support, partition coefficient and film-side transfer
coefficient. These values are illustrative inputs, not measured coating data.
The used wipe stays outside the active contact and cannot return its acid.

The output is JSON Lines. The unchanged `migrant_ledger` records come first,
including its exact balances and completed checkpoint. A successful terminal
record has schema `fchem.migrant-film.v1` and stage `molar-transport`. Any refused
reaction, extent query, topology query or plateau query prevents transport from
starting. A transport refusal returns exit code 2 and no accepted partial
transport profile; the preceding completed reaction checkpoint remains a valid
reported input.

## Supply a different scenario

The separate transport document uses `|`-delimited rows. Fields cannot contain
`|`; blank lines and whole-line `#` comments are ignored. Numeric physical inputs
are exact integers, decimals or fractions. Numerical time controls accept finite
floating-point values.

All scenarios declare their geometry, fixed-domain kinematics, duration,
numerical controls and physical premises:

```text
schema | fchem.molar-film.v1
run | my-terminal-transport
source | source of this conditional scenario
geometry | AREA_M2 | THICKNESS_M | CELLS | TEMPERATURE_K | STATE | SOURCE
fixed-domain | INITIAL_J | J_LOW | J_HIGH | MAX_RELATIVE_STRAIN | SOURCE
duration | SECONDS
control | INITIAL_STEP_S | MAX_STEP_S | MIN_STEP_S | RTOL | ATOL_MOL | BALANCE_RTOL | MAX_ATTEMPTS
nonreacting | premise supporting no continuing reaction or binding
independent-transport | premise supporting independent passive neutral diffusion
```

There are no physical defaults. Geometry requires 2–256 cells, positive area,
thickness and temperature. The kinematic declaration checks the full supplied
volume-ratio support and retains the fixed-domain dilution error floor. The
attempt budget is shared across species, bounded at 100000, and conservation
tolerance cannot exceed `1e-12` relative.

Each mobile species must be present in the checkpoint as a neutral molecular
species. It requires one exact spatial profile, a sourced diffusion declaration,
a sourced positive thermodynamic-factor support and both faces:

```text
mobile | SPECIES | uniform | EXACT_BULK_MOL | SELECTION_SOURCE
diffusion | SPECIES | fick-mutual | polymer | moles-per-current-volume | D_LOW | D_HIGH | D_SELECTED | T_LOW | T_HIGH | C_LOW_MOL_M3 | C_HIGH_MOL_M3 | KIND | D_SOURCE | CONSTANT_MODEL_SOURCE
gamma | SPECIES | LOW | HIGH | KIND | SOURCE
sealed | SPECIES | substrate | SOURCE
partition | SPECIES | top | medium | VOLUME_M3 | INITIAL_RECEIVER_MOL | K | H_M_S | KIND | SOURCE
```

`KIND` is `specification`, `measurement` or `illustrative`. These remain caller
declarations, with their sources; the command performs no admission. The D
selection must lie within its original support. Its declared constancy applies
throughout the full temperature, molar concentration and material-state domain,
including depletion and incoming receiver concentrations. A self/tracer D, mass
concentration basis, unsupported flux frame or unstable Gamma refuses. Gamma is
not multiplied into a supplied mutual D again.

For a nonuniform initial profile, use `mobile | SPECIES | cells | N0,N1,... |
SOURCE`, supplying one exact amount in mol per cell. The total must equal the
checkpoint's bulk amount exactly. A numerical profile from an earlier solver is
not silently converted into such an exact declaration.

### Boundaries and retained material

Each face is explicitly `substrate` or `top`. Supported boundary rows are:

```text
sealed | SPECIES | FACE | SOURCE
sink | SPECIES | FACE | RESERVOIR | INITIAL_RECEIVER_MOL | SOURCE
partition | SPECIES | FACE | RESERVOIR | VOLUME_M3 | INITIAL_RECEIVER_MOL | K | H_M_S | KIND | SOURCE
evaporating | SPECIES | FACE | INITIAL_VAPOUR_MOL | H_M_S | ZERO_AMBIENT_MOL_M3 | KIND | SOURCE
```

`RESERVOIR` names the checkpoint's `surface`, `counterface`, `medium` or `vapour`
entry. The face and reservoir are separate identities: substrate-side entry can
use a declared counterface or medium, without inventing a new checkpoint
reservoir. For each species, a single checkpoint location cannot be bound to two
face compartments. Every finite receiver with the same location has one physical
volume across all species.

Partition uses `K = c_receiver / c_film`, with concentrations in mol per m³ of
each current volume. `h` is the polymer-side coefficient in m/s. The conductance
includes both half-cell diffusion resistance and interface resistance:

\[
g = \frac{A}{\Delta x/(2D)+1/h}.
\]

Boundary K and h in this command are explicit sourced point coefficients; the
library also retains their `SelectedCoefficient` support and selection source.
Linear evaporation declares the effective film-side law `j = h c` into exactly
zero ambient concentration. It does not derive vapour pressure or convert a
gas-side coefficient. Sink and vapour collections stay in the closed accounting,
including any material already collected at the checkpoint.

Receiver charges must equal the checkpoint's exact moles. To introduce material,
declare it in the authoritative ledger first. Transport cannot silently charge
an extra bath or regenerate water.

Every positive entry outside the mobile film and its mapped receivers needs:

```text
retain | SPECIES | LOCATION | REASON
```

Locations include `bulk`, `surface`, `wipe`, `counterface`, `medium`, `vapour` and
`network:NAME`. The retained amount comes directly from the checkpoint. Opaque kg
bins, charged species and network-bound groups may be retained, but are refused
as mobile inputs in this neutral molar member. Retention declarations cannot
overlap transport or each other. Earlier structural residue remains in the
preserved checkpoint and is never used as a reservoir for missing material.

## Read the result

The terminal record keeps the complete transport document and refers to the
preceding completed checkpoint. It reports:

- Original exact cell amounts, original D support, the explicit D selection,
  Gamma, domain bounds, source strings, both boundaries and coefficient sources.
- Numerical final cell amounts in mol, concentrations in mol/current-m³, both
  receiver amounts and signed net transfers out of the film at each face.
- Explicit retained entries with their exact amount, original unit and reason.
- Full species conservation residuals and elemental/isotope conservation checks.
  Charge is exactly unchanged because mobile molecules are neutral; charged
  entries remain retained. Opaque kg bins remain exactly unchanged.
- Positivity, bound, local-error and conservation rejections; attempted and
  accepted steps; the accumulated local time-error estimate in mol; and the
  separate fixed-domain kinematic error floor.

The solver uses the same conservative Crank–Nicolson chain core as the existing
kg model, with typed molar controls and reports. Failed trials are rejected and
retried within the declared budget. Negative amounts are never clipped and
inventories are never renormalized.

The time-error estimate is not a certified global numerical enclosure or a
spatial-discretization bound. This selected scenario does not propagate all
source uncertainty. The exactness of the input reaction ledger does not make
the later numerical trajectory exact, measured or scientifically admitted.

## Library entry points and controls

The claim vocabulary includes `ConcentrationBasis::MolesPerCurrentVolume`.
`film_migration::molar` provides `MolarDiffusion`, `MolarProfile`,
`MolarBoundary`, `MolarSpeciesInput`, `MolarFilmProblem`, `MolarTimeControl` and
`evolve_molar`. Existing kg APIs retain their names and behavior.

Durability's `CheckpointTransport::new` binds a validated model to a complete
`MigrantState` plus explicit `RetainedLocation` declarations. `evolve` returns a
`CheckpointTransportEvolution` containing that unchanged binding, the numerical
transport and its complete-inventory audit. `water_amount_mol` reads the same
numerical inventory as `amount_mol`, using the checkpoint's unique water identity;
it maintains no additional water store.

Focused controls are in `molar_film`, `film_transport` and `migrant_film_cli`.
They compare against an independent sealed-film cosine solution and finite-bath
partition equilibrium, check molar dimensions and complete inventory accounting,
and exercise source preservation, domain refusals and the accepted-checkpoint
boundary. They support the executable requirements in plan §16.4 and §39.2,
BD-190 and BD-354. They do not close those admission gates or supply the missing
rate owner from D-007/§19.2.
