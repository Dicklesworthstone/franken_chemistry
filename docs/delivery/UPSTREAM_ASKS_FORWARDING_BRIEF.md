# Upstream Asks Forwarding Brief (`UPSTREAM_ASKS.toml` vs `/dp/frankensim`)

Dated 2026-12-06. Read-only diff prepared for owner routing under **ADR-019** (`OPEN-OWN-14`; FrankenChemistry agents never file directly against upstream repos or edit `frankensim/`).

- **Pinned FrankenSim rev (`franken-stack.lock`):** `dca8bbb841e4f1303660983800cd6b8f6343fa16`
- **Local sibling `/dp/frankensim` `HEAD` inspected:** `b35ffaef6c39` (`477` commits ahead of pin)
- **Asks ledger:** `docs/delivery/UPSTREAM_ASKS.toml` (`26` asks; `forwarded = ""` pending owner)
- **KILL-SUB-05 checkpoint clock (6 asks: `UA-01, -05, -06, -09, -10, -11`):** filed `2026-11-30`, checkpoint **`2027-05-30`** (`docs/delivery/BD-140/kill_sub_05_checkpoints.toml`).

## 1. Status Summary at `HEAD` (`b35ffaef6c39`)

**All 26 filed asks remain open at `/dp/frankensim` `HEAD`.** Direct spot-checks confirm none of the requested schema/API additions landed in the 477 commits since `dca8bbb841e4`:

| Ask | Priority | Needed | Target | Verified still open at `b35ffaef6c39` |
|---|---|---|---|---|
| **UA-01** *(K-SUB-05)* | **P0** | **M0** | `fs-matdb` | `crates/fs-matdb/src/lib.rs:786` is still `pub method: String` (no `{Measured, Computed, Derived, LiteratureCompiled}` enum). |
| **UA-03** | **P1** | **M0** | `fs-matdb` | No `ThermalTransitionTestContext` in `crates/fs-matdb/src/`. |
| **UA-26** | P2 | **M0** | `fs-matdb` | No SPDX / `LicenseRef-*` id or tier field in `fs-matdb` pack manifests. |
| **UA-02** | **P1** | M1 | `fs-matdb` | No `ProtocolId` field on `ObservationDataset` or `protocol-v1` pack kind. |
| **UA-12** | **P1** | M1 | `xtask, fs-matdb` | No DMA master-curve, DSC `h(T)`, or compression-set pack families (`performance.rs` grid added, not DMA/DSC). |
| **UA-22** | **P1** | M1 | `fs-material` | `crates/fs-material/src/thermovisco.rs:20` still explicitly excludes glass-transition plateau. |
| **UA-04** | P2 | M1 | `fs-material` | `crates/fs-material/src/coating.rs:21–25` still uses `varnish_e0/einf/alpha/beta/tau`. |
| **UA-11** *(K-SUB-05)* | P2 | M1 | `fs-matdb` | `crates/fs-matdb/src/cards.rs:62–67` `LawParameter` is still `{ value: f64, dims: Dims }` (no uncertainty/covariance). |
| **UA-15** | P2 | M1 | `fs-evidence` | No canonical binary `Evidence<T>` envelope codec. |
| **UA-24** | P2 | M1 | `fs-vvreg` | No chemistry seeding / fixed-partition replay class / cross-ISA chemistry goldens. |
| **UA-28** | P2 | M1 | `frankensim` | `data/matdb/` holds `ashrae205-rs0001-example`, `kitchen-v1`, `seed-v1`, `textile-examples` — no `fchem-v1/`. |
| **UA-06** *(K-SUB-05)* | **P1** | M2 | `xtask, fs-matdb, fs-thermochem` | No `kinetics-v2` pack kind. |
| **UA-07** | **P1** | M2 | `fs-thermochem` | No condensed-phase autocatalytic hydrolysis rate law (only mineral aqueous stoichiometry tests). |
| **UA-08** | **P1** | M2 | `fs-thermochem` | No Flory–Huggins / chain-length-asymmetric `μ_mix` + `∂μ_mix/∂φ`. |
| **UA-17** | **P1** | M2 | `fs-evidence` | No CRPS/interval/Brier scoring or hierarchical lab random effects. |
| **UA-23** | **P1** | M2 | `frankensim` | No 1-D solid-film diffusion crate with partition and surface accumulation. |
| **UA-40** | **P1** | M2 | `fs-thermochem` | No `PseudoCondensed` species / fractional-order Kamal–Sourour cure kinetics. |
| **UA-05, -09, -10** *(K-SUB-05)* | P2 | M2 | `xtask, fs-matdb, store` | No `species-v2`, `formulation-v1`, or `polymer-v1` pack families. |
| **UA-14** | P2 | M2 | `fs-evidence` | Only cinematic `RingConeRanking`; no `RelativeContrast`/`Ranking` claim class. |
| **UA-19** | P2 | M2 | `fastmcp_rust` + siblings | `fastmcp_rust` still pinned to `asupersync =0.6.2` (ADR-008 isolated workspace governs). |
| **UA-27** | P2 | M2 | `frankensim` | Flexible-PU-foam acquisition coordination (`frankensim-7sga6.4.11`) not yet executed. |
| **UA-16** | **P1** | M4 | `fs-vvreg / fs-evidence` | No typed held-out-evidence binding / registered-before witness (note: `level_c_receipts.rs` added in `fs-vvreg`). |
| **UA-41** | P2 | M4 | `fs-flux` | `crates/fs-flux/src/cavitation.rs:57` still has dilute `EvolvingBubblePopulation`. |
| **UA-13** | P2 | RECONV | `fs-matdb-store` | `crates/fs-matdb-store/Cargo.toml:16` still unconditionally depends on `fs-material`. |

## 2. Relevant Upstream Gains in `b35ffaef6c39` (+477 commits since pin)

Not asks closures, but worth tracking for a future coordinated §41.6 pin bump (never bump mid-M0 without `xtask upstream-audit`):

- **Contact & Stefan/phase components:** `97180f56c0` migrated cohesive, JKR adhesion, tribothermal, and impact contact onto `Component v1 + LoadLine`; `ec3533e0d3` / `e0d23f6060` lowered a Neumann Stefan front, Zener thermoelastic beam, and Luikov porous body onto the owner registry; `f208a21e04` brought `fs-material` `thermal_phase` fixtures to `220/0`.
- **Existing multi-cohort crystallization (`UA-62` future baseline):** `fs-thermal/src/crystallization/population.rs` (already present at pinned `dca8bbb841e4`) provides `CrystallizationPopulation` for shared-temperature Avrami cohorts; note it still assumes one shared kinetic law per population, whereas future M3 ask `UA-62` (`FW-29.03`) asks for per-cell vector population states with independent latent feedback.
- **`fs-thermochem` additions:** `psychrometrics.rs` (humidity/moist air), `gas_liquid/henry.rs`, and `peng_robinson/flash.rs` (useful later for blowing-agent/humidity solubility baselines).
- **Performance:** `f51280bf50` achieved zero warm-step heap allocations across 27 gallery assemblies.

## 3. Recommended Forwarding Order for Owner

1. **Batch A (Immediate — M0 + `KILL-SUB-05` clock `2027-05-30`):** `UA-01` (P0), `UA-03` (P1), `UA-05`, `UA-06`, `UA-09`, `UA-10`, `UA-11`, `UA-26`.
2. **Batch B (M1 wedge):** `UA-02` (P1), `UA-12` (P1), `UA-22` (P1), `UA-04`, `UA-15`, `UA-24`, `UA-28`.
3. **Batch C (M2 durability/kinetics/swelling):** `UA-07` (P1), `UA-08` (P1), `UA-40` (P1), `UA-17` (P1), `UA-23` (P1), `UA-14`, `UA-19`, `UA-27`.
4. **Batch D (Long-lead M4/RECONV):** `UA-16` (P1), `UA-41`, `UA-13`.

Once forwarded, set `forwarded = "<YYYY-MM-DD>"` in `docs/delivery/UPSTREAM_ASKS.toml` and record any upstream issue IDs. Note: **every ask already has an active local fallback**, so forwarding does not block running `probes/r002-tierb` or early `Estimated` virtual experiments.
