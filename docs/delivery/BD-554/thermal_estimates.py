"""BD-554 conditional estimates for straight-chain phase-change materials. Pressure input is MPa."""
from dataclasses import dataclass
from collections import Counter
from math import expm1, fsum, isfinite, log1p
from pathlib import Path
import re
from runpy import run_path
from statistics import mean, median

HERE = Path(__file__).resolve().parent
mw = run_path(str(HERE / "melt_window.py"))
Solid = mw["Solid"]
forecast = run_path(str(HERE / "liquidus.py"))["forecast"]
R = mw["R"]


def report(**values):
    return dict(colour="Estimated", admitted=False, grants=[], **values)


class DomainError(ValueError):
    def __init__(self, message, fix):
        self.detail = report(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", cause=message, fix=fix)
        super().__init__(message)


def check(ok, message, fix="Supply finite inputs inside the stated property and protocol ranges."):
    if not ok:
        raise DomainError(message, fix)


def bounded(v, lo, hi):
    return type(v) in (int, float) and lo <= v <= hi and isfinite(v)


def structure(smiles):
    """Narrow grammar. Count only saturated, unbranched, terminal alcohols and acids."""
    check(isinstance(smiles, str) and len(smiles) <= 30, "invalid chain")
    match = re.fullmatch(r"(C{8,20})(O|\(=O\)O)", smiles)
    check(match and len(match[1]) % 2 == 0, "unsupported chain or parity",
          "Use a pure melting and fusion measurement for the exact isomer and solid form.")
    n = len(match[1])
    acid = match[2] != "O"
    mass = 12.011 * n + 1.008 * (2 * n + (0 if acid else 2)) + 15.999 * (2 if acid else 1)
    return ("acid" if acid else "alcohol"), n, mass


def solid(p):
    check(isinstance(p, Solid) and bounded(p.tm_K, 150, 500) and bounded(p.fusion_J_mol, 1000, 500000)
          and bounded(p.g_mol, 50, 1000) and p.delta_cp_J_mol_K == 0, "invalid constant-heat pure card")


def fragments(smiles, anchor=None):
    """Joback groups 1, 2, 20 and 27. Optional one-homolog offset, never an observed card."""
    family, n, mass = structure(smiles)
    acid = family == "acid"
    methylenes = n - (2 if acid else 1)  # COOH includes its own carbon.
    tm = 122.5 - 5.10 + 11.27*methylenes + (155.50 if acid else 44.45)
    heat = 1000*(-.88 + .908 + 2.590*methylenes + (11.051 if acid else 2.406))
    reference = None
    if anchor is not None:
        check(isinstance(anchor, dict) and anchor.keys() == {"smiles", "card"},
              "supply one distinct homolog as smiles and card")
        reference = anchor["smiles"]
        group, count, molar = structure(reference)
        check(group == family and 0 < abs(n-count) <= 4, "unmatched or identical fragment reference",
              "Use a different even homolog within four carbons, or omit the anchor.")
        pure = Solid(**anchor["card"])
        solid(pure)
        check(abs(pure.g_mol - molar) < .02, "reference mass and structure disagree")
        tm = pure.tm_K + 11.27*(n-count)
        heat = pure.fusion_J_mol + 2590*(n-count)
    card = Solid(mass, tm, heat)
    solid(card)
    return report(card=vars(card), reference=reference, methylenes=methylenes,
                  origin="Joback first-order groups" if reference is None else "Joback increments from one homolog",
                  warning="Stress test only. Measure melting and fusion for the actual crystal form.")


def chain_card(smiles, library):
    """Estimate both pure constants using other chain lengths only. Never infer a measured origin."""
    family, n, mass = structure(smiles)
    check(isinstance(library, dict) and len(library) <= 32, "expected a small pure-card library")
    series = {}
    for key, card in library.items():
        if key == smiles:
            continue
        group, count, molar = structure(key)
        if family != group:
            continue
        solid(card)
        check(abs(card.g_mol - molar) < .02, "structure and molar mass disagree")
        series[count] = card
    check(len(series) >= 3 and min(series) - 2 <= n <= max(series) + 2 and
          min(abs(n - i) for i in series) <= 2, "insufficient neighboring chain lengths",
          "Measure fusion enthalpy and melting temperature of the requested even-chain homolog.")
    counts = sorted(series)
    center = mean(counts)
    norm = fsum((i - center) ** 2 for i in counts)
    weights = [1 / len(counts) + (n - center) * (i - center) / norm for i in counts]
    h = fsum(w * series[i].fusion_J_mol for w, i in zip(weights, counts))
    s = fsum(w * series[i].fusion_J_mol / series[i].tm_K for w, i in zip(weights, counts))
    check(s > 0 and h > 0, "nonpositive chain extrapolation")
    nearest = min(counts, key=lambda i: (abs(i - n), i))
    card = Solid(mass, h / s, h)
    solid(card)
    neighbor = series[nearest]
    outside = not min(counts) < n < max(counts)
    return report(card=vars(card), nearest=vars(Solid(mass, neighbor.tm_K, neighbor.fusion_J_mol)),
                  carbon=n, train=counts, nearest_n=nearest, weights=weights,
                  extrapolated=outside, warning="extrapolation, acquire pure DSC" if outside else None,
                  origin="affine homolog H and S, no target measurements")


def binary(cards, x):
    check(len(cards) == 2 and bounded(x, 0, 1), "binary mole fraction required")
    for p in cards:
        solid(p)
    if x in (0, 1):
        return cards[1 - int(x)].tm_K
    return forecast((x, 1 - x), [p.tm_K for p in cards],
                    [p.fusion_J_mol for p in cards], (50., 550.))["ideal_K"]


def invariant(cards):
    """Unique ideal eutectic. Each unsaturated mole fraction increases strictly with temperature."""
    binary(cards, .5)
    lo, hi = 50., min(p.tm_K for p in cards)
    for _ in range(60):
        t = (lo + hi) / 2
        if fsum(p.at(t)[0] for p in cards) < 1:
            lo = t
        else:
            hi = t
    fractions = [p.at(hi)[0] for p in cards]
    check(abs(sum(fractions) - 1) < 1e-10 and min(fractions) > 1e-8, "unresolved invariant composition")
    return hi, fractions[0]


def triglyceride(smiles):
    """One explicit glycerol triester spelling, three identical unbranched acyl chains."""
    if not isinstance(smiles, str) or not smiles.startswith("O=C(OCC("):
        return None
    match = re.fullmatch(r"O=C\(OCC\(OC\(=O\)(C{7,19}|C{1,16}/C=C\\C{1,16})\)COC\(=O\)\1\)\1", smiles)
    check(match and 7 <= match[1].count("C") <= 19, "unsupported triglyceride",
          "Use three identical C8–C20 acyl groups, saturated or with one explicit internal cis bond each.")
    tail = match[1].count("C")
    double = int("=" in match[1])
    # Each CH2COO includes the carbonyl and the adjacent methylene.
    groups = {"CH3": 3, "CH2": 2 + 3*(tail-2-2*double), "CH": 1, "CH2COO": 3}
    if double:
        groups["CH=CH"] = 3
    c = 3 + 3*(tail+1)
    h = 2*c - 4 - 6*double
    return {"g_mol": 12.011*c + 1.008*h + 15.999*6, "groups": groups}


def mixture(smiles, library, partner_smiles, partner, basis, target_fractions):
    """Predict an ideal binary curve with the missing molecule always in column one."""
    check(smiles not in library and partner_smiles != smiles, "target must be withheld",
          "Remove all records of the target and supply a different measured partner.")
    check(isinstance(partner_smiles, str) and len(partner_smiles) <= 96, "invalid partner")
    triester = triglyceride(partner_smiles)
    ester = re.fullmatch(r"(C{2,20})\(=O\)O(C{1,12})", partner_smiles)
    if triester:
        mass = triester["g_mol"]
    elif ester or re.fullmatch(r"C{8,20}", partner_smiles):
        n = partner_smiles.count("C")
        mass = 12.011*n + 1.008*(2*n + (0 if ester else 2)) + (31.998 if ester else 0.)
    else:
        mass = structure(partner_smiles)[2]
    solid(partner)
    check(abs(partner.g_mol-mass) < .02, "partner and molar mass disagree")
    check(partner_smiles not in library or library[partner_smiles] == partner,
          "inconsistent partner constants in the training library")
    check(basis in ("mass", "mole") and isinstance(target_fractions, list)
          and 1 <= len(target_fractions) <= 1024 and all(bounded(x, 0, 1) for x in target_fractions),
          "specify mass or mole basis and 1 to 1024 target fractions in [0,1]")
    result = chain_card(smiles, library)
    target_mass = result["card"]["g_mol"]
    fractions = [w if basis == "mole" else w*partner.g_mol / (w*partner.g_mol + (1-w)*target_mass)
                 for w in target_fractions]
    check(all(w in (0, 1) or 0 < x < 1 for w, x in zip(target_fractions, fractions)),
          "mass conversion lost an interior component",
          "Use directly resolved mole fractions or determine the pure endpoint separately.")
    curves = {}
    for name in ("card", "nearest"):
        pair = [Solid(**result[name]), partner]
        te, xe = invariant(pair)
        curves[name] = dict(eutectic_K=te, eutectic_target_x=xe,
                            liquidus_K=[binary(pair, x) for x in fractions])
    return report(target=smiles, partner=partner_smiles, pure=result, target_x=fractions,
                  curves=curves, basis="ideal liquid and separate pure crystals, constant fusion heats")


def _loss_weight(rows):
    """Minimize sum of pair-mean absolute errors on the closed unit interval."""
    counts = Counter(pair for pair, _, _ in rows)
    knots = sorted((residual / direction, abs(direction) / counts[pair])
                   for pair, residual, direction in rows if abs(direction) > 1e-12)
    if not knots:
        return 0.
    half = fsum(w for _, w in knots) / 2
    cumulative = 0.
    for ratio, w in knots:
        cumulative += w
        if cumulative >= half:
            return min(1., max(0., ratio))
    raise ArithmeticError("invalid median")


def pressure(cards, pair, x, p_MPa, anchors, *, family, reporters=None, family_cards=None,
             extrapolation="family"):
    """Family pool with an optional separate, leave-pair-out calibration. No automatic promotion."""
    check(family in ("fatty_alcohol", "ethyl_ester"), "untested pressure family",
          "Measure the pair at 0.1, 20 and the target MPa to test pressure transfer.")
    check(extrapolation in ("family", "log_pool"), "unsupported pressure extrapolation")
    check(isinstance(anchors, dict) and
          (all(isinstance(k, str) and k.strip() for k in anchors) or all(type(k) is int for k in anchors)),
          "use consistent pressure species identifiers")
    check(bounded(p_MPa, .1, 80) and isinstance(anchors, dict) and 2 <= len(anchors) <= 32,
          "need atmospheric and 20 MPa pure points, query in 0.1–80 MPa")
    check(len(pair) == 2 and pair[0] != pair[1] and all(k in anchors for k in pair) and
          bounded(x, 0, 1) and 0 < x < 1, "expected a known interior pressure mixture",
          "Specify a binary liquid mole fraction. Use pure transition measurements at pure endpoints.")
    binary(cards, x)
    slopes = {}
    for k, values in anchors.items():
        check(isinstance(values, (list, tuple)) and len(values) == 2 and all(bounded(t, 150, 500) for t in values)
              and 0 < values[1] - values[0] <= 20, "outside positive-slope family")
        slopes[k] = (values[1] - values[0]) / 19.9
    dp = p_MPa - .1

    def local(keys, props, fraction, delta):
        adjusted = []
        for k, c in zip(keys, props, strict=True):
            t0 = anchors[k][0]
            tm = t0 + delta * slopes[k]
            adjusted.append(Solid(c.g_mol, tm, c.fusion_J_mol * tm / t0))
        return binary(adjusted, fraction)

    base = local(pair, cards, x, 0)
    raw = local(pair, cards, x, dp)
    slope = mean(slopes.values())
    common = base + slope * dp
    # One nearest-to-equimolar observation per other pair, independent of query direction.
    selected, seen, losses = {}, set(), []
    if reporters is not None:
        check(isinstance(reporters, (list, tuple)) and len(reporters) <= 4096,
              "expected an array of at most 4096 pressure observations")
        for a, b, fraction, t0, t20 in reporters:
            check(a != b and a in slopes and b in slopes and bounded(fraction, 0, 1),
                  "invalid reporter pair")
            if {a, b} == set(pair):
                continue
            check(0 < fraction < 1 and bounded(t0, 150, 500) and bounded(t20, 150, 500)
                  and 0 < t20 - t0 <= 20, "invalid reporter shift")
            if a > b:
                a, b, fraction = b, a, 1 - fraction
            rank = (round(abs(fraction - .5), 12), fraction)
            prev = selected.get((a, b))
            key = (a, b, round(fraction, 12))
            check(key not in seen, "duplicate reporter condition",
                  "Resolve repeated conditions into one independent estimate per composition.")
            seen.add(key)
            if prev is None or rank < prev[0]:
                selected[a, b] = rank, (t20 - t0) / 19.9
            if family_cards is not None:
                check(a in family_cards and b in family_cards, "missing reporter cards")
                props = [family_cards[a], family_cards[b]]
                for c in props:
                    solid(c)
                delta = local((a, b), props, fraction, 19.9) - local((a, b), props, fraction, 0)
                losses.append(((a, b), t20 - t0 - slope * 19.9, delta - slope * 19.9))
    calibrated = None
    if len(selected) >= 2:
        calibrated = base + median(s for _, s in selected.values()) * dp
    fit = len(selected) >= 2 and bool(losses)
    weight = _loss_weight(losses) if fit else None
    # The 20 MPa loss minimizer failed to transfer uniformly. Keep it diagnostic only.
    pool = family == "fatty_alcohol"
    result = report(ambient_K=base, component_K=raw, pooled_K=common, reporter_K=calibrated,
                  estimate_K=common if pool else raw, component_weight=weight,
                  challenger_K=common + weight * (raw - common) if fit else None,
                  reporter_pairs=len(selected), slope_K_MPa=slope,
                  pure_spread_K=dp * (max(slopes.values()) - min(slopes.values())),
                  decision="pure pool" if pool else "component slopes", selection="retrospective by family",
                  diagnostic="paired calibration" if calibrated else "insufficient other pairs")
    if extrapolation == "log_pool":
        # Constant ΔV/ΔH along each pure melting line implies d ln(T)/dP = constant.
        # The additional common-shift assumption is separate from that identity.
        shifts = {k: t * expm1(log1p((u-t)/t) * (dp/19.9)) for k, (t, u) in anchors.items()}
        omit = {k: base + mean(v for j, v in shifts.items() if j != k) for k in shifts}
        result.update(estimate_K=base + mean(shifts.values()), decision="pooled log melting curves",
                      omitted_shift_anchor_K=omit,
                      selection="exposed sensitivity study, keep ester component baseline")
    return result


@dataclass(frozen=True)
class Scan:
    """An unfilled binary scan, acid first. Input identity includes protocol and alcohol."""
    acid: str
    alcohol: str
    acid_mass_fraction: float
    protocol: str
    J_g: float | None = None


def calorimetry(target, library, references=()):
    """Transfer only a scan residual. It never changes the coexistence calculation."""
    def features(sample):
        check(isinstance(sample, Scan) and isinstance(sample.protocol, str) and sample.protocol.strip()
              and bounded(sample.acid_mass_fraction, .001, .999), "specify a DSC protocol and two feed masses")
        check(structure(sample.acid)[0] == "acid" and structure(sample.alcohol)[0] == "alcohol",
              "expected acid followed by alcohol")
        check(sample.acid in library and sample.alcohol in library, "missing pure DSC input")
        cards = [library[sample.acid], library[sample.alcohol]]
        for name, p in zip((sample.acid, sample.alcohol), cards):
            solid(p)
            check(abs(p.g_mol - structure(name)[2]) < .02, "incorrect pure molar mass")
        na, nb = [w / c.g_mol for w, c in zip((sample.acid_mass_fraction, 1-sample.acid_mass_fraction), cards)]
        x = na / (na + nb)
        te, xe = invariant(cards)
        raw = na * cards[0].fusion_J_mol + nb * cards[1].fusion_J_mol
        # At the invariant there is no unique last solid. Never assign a
        # branch-specific empirical correction on the sign of rounding noise.
        branch = "eutectic" if abs(x-xe) <= 1e-10 else ("acid" if x > xe else "alcohol")
        return dict(ideal_J_g=raw, mol_g=na*nb/(na+nb), x=x, xe=xe, eutectic_K=te,
                    last_K=binary(cards, x), branch=branch)

    info = features(target)
    check(target.J_g is None and len(references) <= 64, "target heat must be withheld or too many references")
    corrections = []
    seen = set()
    for ref in references:
        if ref.acid == target.acid or ref.protocol != target.protocol or ref.alcohol != target.alcohol:
            continue
        row = features(ref)
        if row["branch"] == "eutectic" or row["branch"] != info["branch"]:
            continue
        check(bounded(ref.J_g, 1, 500) and ref.acid not in seen, "invalid or duplicate analogue",
              "Use one protocol-matched DSC estimate per distinct acid.")
        seen.add(ref.acid)
        corrections.append((ref.J_g - row["ideal_J_g"]) / row["mol_g"])
    corrected = None
    if corrections:
        corrected = info["ideal_J_g"] + info["mol_g"] * median(corrections)
        check(bounded(corrected, 1, 500), "nonphysical transferred heat", "Measure the intact mixture by DSC.")
    fallback = ("pure additive only, unresolved last solid" if info["branch"] == "eutectic"
                else "pure additive only, no matched analogue")
    return report(**info, analogue_count=len(seen), transferred_J_g=corrected,
                  estimate_J_g=corrected if corrections else info["ideal_J_g"],
                  basis="protocol-specific transfer" if corrections else fallback)
