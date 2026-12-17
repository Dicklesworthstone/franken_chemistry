# Where does excess crystal survive?

`route_support.py` reuses the exposed binary measurements in [CLEARING.md](CLEARING.md) and the archived
[command inventory](route_inventory.py). Each bath has a separate conditional domain for each composition
stress. Every result is `Estimated`, `admitted=false`, `grants=[]`. The forecast locks are unchanged.

The offline [device decision](ROUTE_SELECTION.md) uses `illustration()` instead. It generates
two synthetic points per branch, carries a separate source digest and has no study DOI.
Only explicitly synthetic assays and heat panels may consume this packet. The ordinary
verifier regenerates the restricted input and rejects a synthetic certificate.

## Replay privately

Run `python3 -IB -Werror docs/delivery/BD-554/test_route_support.py` in the checkout for synthetic controls.
For the real replay, set `CALC` to the absolute path of this directory and run the following from an authorized
private study directory containing `quarantine/j.fluid.2015.12.048.json`. Keep stdout private. It includes the
individual anchor coordinates. Use a fresh output directory on the build SSD and retain the timing log beside it.

```sh
umask 077
out=$(mktemp -d "${BUILD_SSD:?}/scratch/bd554-support.XXXXXXXX") || exit 1
set -C
RAYON_NUM_THREADS=1 /usr/bin/time -l python3 -IB -Werror "$CALC/route_support.py" \
    > "$out/nominal.json" 2> "$out/nominal.time"
shasum -a 256 "$out/nominal.json"
```

On macOS the nominal replay took 0.20 s wall time and 32,145,408 bytes peak RSS in one local run.
These are sampled process figures. The deterministic stdout SHA-256 was
`fc609718e1313b6043446df195b710737ca53664b9efa17f1233b58346b99708`.
The source digest and compound keys come from [clearing_score.py](clearing_score.py).
The replay checks all six bed and bath pairs twice. A separate mg-basis calculation divided carrier mass by
carrier mass fraction in the saturated liquid, then subtracted that liquid from the entire wet charge. It agreed
exactly on 12/12 composition brackets, 24/24 retained-mass limits and 12/12 whole-charge difference limits.

## Interpret the certificate

At 101 kPa assume a continuous rising binary branch, a single unchanged pure solute crystal and all carrier in
the liquid. The reader checks the recorded crystal and liquid identities and rejects reversals. The solute's
crystal label does not identify a polymorph. For each bath use only points whose full expanded temperature
interval lies strictly below or above it. `clearing_score.bracket` widens their mole fractions by an absolute
0.001 or 0.01. These are sensitivity assumptions with no joint coverage probability.

Let `a,b` be fractions of total carrier C sent to the M and T beds. The remaining fraction `1-a-b` stays
isolated. For bed i with carrier dose c grams, use the signed residual
`r_i = m_i - c (W_i/W_C) x_i/(1-x_i)`, with formula weights in g/mol. A negative extension flags unsupported
coexistence. It cannot represent a negative physical mass. At zero dose the dry bed retains its entire charge,
conditional on the dry crystal assumption.

Each row reports the two strict limits `u,v` from the minimum of
`m_i W_C (1-x_hi)/(m_C W_i x_hi)` over the common charge scenarios. For positive total carrier these
linear-fractional functions attain their extrema at box corners. Within `a,b >= 0, a+b <= 1`, only
`a < u, b < v` has a positive reserve throughout. Equality on either limiting face is `boundary_only`
unless the other limit is exceeded. Points beyond a limit are `unsupported`. The listed vertices describe
the **closure**, so check membership even for a listed vertex. If either full arm fails, its anchor is refused
and the paired mass gap is withheld. A smaller eligible dose needs its own same-regime anchor.

The gap is all-T minus all-M total retained mass at the same charge. It includes the opposite dry bed in
each arm. At 293.15 K and the wider stress, the nominal lower limits are about 18.50 g M in all-M and
16.35 g T in all-T. The minimum total gap is about 5.13 g. These bounds establish no heat sign, final
state or finite-time behavior. Physical use still needs wet liquid assays, dry and wet crystal identification,
liquid carrier confirmation and a closed species balance.

For downstream use call `verify(packet, weighing=None)` from the private directory. This regenerates the
packet from the pinned sources and compares its canonical bytes. The SHA-256 binds source, phase IDs,
anchors, inventory, charge, assumptions and polygon. The digest alone provides no signer authentication.
For detached signatures, `verify_signed(packet, signature, pinned_key, weighing=None)` uses the optional
Python package `cryptography` to check raw Ed25519 bytes over `clearing_trial.encode(packet)` against a
separately supplied raw public key, then repeats the full source replay. No historical signature is assumed.
`membership(row, a, b)` expects a verified row and exact integers or fractions. For a specific branch call
`qualify(packet, bath_K, dx, a, b, phase_ids, weighing=None)` with decimal strings for the bath and stress,
the expected M and T phase IDs keyed by bed and the original charge panel if supplied. It refuses a mismatched
certificate, unsupported bath, changed phase or nonpositive reserve. The separate physical-use refusal remains.

## Weighing errors

The archive supplies exact commands only. The nominal packet records a typed refusal for absent weighing
evidence. With separately reported errors, repeat the private command with `--weighing < panel.json` and
a new output path. This **synthetic** example uses three events and one common scale effect.

```json
{
  "basis": "synthetic", "support": "simultaneous_box", "unit": "g", "loss_g": "0",
  "rows": {
    "M": {"event": "m1", "value": "20", "effects": {"scale": "2", "m": "1"}},
    "T": {"event": "t1", "value": "30", "effects": {"scale": "3"}},
    "C": {"event": "c1", "value": "10", "effects": {"scale": "1"}}
  }
}
```

Use `reported` for a supplied weighing panel. Each exact signed effect is in grams per unit nuisance
on [−1,1], following [the uncertainty ledger](ROUTE_UNCERTAINTY.md). Reuse an ID for a shared effect
and a unique ID for an individual error. Up to eight sources are enumerated jointly. A reported label is
caller-supplied. This model covers common inventory errors before an exact allocation. Separate dosing
errors require measured allocation fractions. Nonzero solvent loss, marginal-only errors and nonpositive
mass supports refuse. No heat measurement is an input.

On the private replay the synthetic example retained support for the full M arm only at the two colder baths.
At 293.15 K both stresses withheld the paired mass comparison. Changing only `loss_g` to `"0.001"` returned
`FCHEM-RUNG-OUT-OF-DOMAIN` with exit 2. These are diagnostic changes to the input, with no new specimens.
