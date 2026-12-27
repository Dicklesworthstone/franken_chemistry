"""Exact simultaneous contact-heat and melting differences for contact_balance.py."""
from fractions import Fraction as F
from itertools import product


def chain(points):
    """Lower hull of sorted points, retaining just the ends of a flat edge."""
    out = []
    for x, y in points:
        while len(out) >= 2:
            (a, b), (c, d) = out[-2:]
            if (c-a)*(y-b) > (d-b)*(x-a):
                break
            out.pop()
        out.append((x, y))
    return out


def profile(pairs):
    """Domain and lower/upper lines of reference heat at a fixed difference."""
    points = sorted({(b-a, a) for a, b in pairs})
    domain = points[0][0], points[-1][0]
    if domain[0] == domain[1]:
        return domain, [(F(0), points[0][1])], [(F(0), points[-1][1])]

    def lines(vertices):
        for (x, y), (s, t) in zip(vertices, vertices[1:]):
            if s != x:
                m = (t-y)/(s-x)
                yield m, y-m*x

    return domain, list(lines(chain(points))), list(lines(chain(reversed(points))))


def meter_pairs(meter):
    # With gain g > 0 use g*zero and g*signal as coordinates. Their bounds
    # are linear in g, so the image is the convex hull of these endpoint pairs.
    gains, zeros, signals = meter
    for g, z, a, b in product(gains, zeros, *signals):
        yield g*(a-z), g*(b-z)


def clip(vertices, a, b, c):
    """Closed half-plane a*x + b*y + c <= 0, including segments and points."""
    if not vertices:
        return []
    out = []
    u, v = vertices[-1]
    end = a*u + b*v + c
    for x, y in vertices:
        value = a*x + b*y + c
        if end*value < 0:
            t = end/(end-value)
            out.append((u+t*(x-u), v+t*(y-v)))
        if value <= 0:
            out.append((x, y))
        u, v, end = x, y, value
    return list(dict.fromkeys(out))


def region(front, latent, other):
    """Project F=L+B for both cuts onto changes x in F and y in L."""
    (x0, x1), flo, fhi = front
    (y0, y1), llo, lhi = latent
    (z0, z1), blo, bhi = other
    p = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    p = clip(clip(p, -1, 1, z0), 1, -1, -z1)
    # At the three fixed differences x, y, x-y, the reference intervals
    # must overlap: lower F <= upper L + upper B and vice versa.
    for sign, left, mid, right in [(1, flo, lhi, bhi), (-1, fhi, llo, blo)]:
        for (a, b), (c, d), (e, f) in product(left, mid, right):
            p = clip(p, sign*(a-e), sign*(e-c), sign*(b-d-f))
            if not p:
                return []
    return p


def at(profile, x):
    _, lo, hi = profile
    return max(a*x+b for a, b in lo), min(a*x+b for a, b in hi)


def settings(meter, targets):
    """Recover a single gain and zero that place both heats within targets."""
    (low, high), (z0, z1), signals = meter
    lower, upper = [(z0, F(0))], [(z1, F(0))]
    for (a, b), (u, v) in zip(signals, targets, strict=True):
        # For required u <= g*(signal-zero) <= v, eliminate g*zero.
        lower.append((a, -v))
        upper.append((b, -u))
    for (a, b), (c, d) in product(lower, upper):
        if a > c:
            high = min(high, (d-b)/(a-c))
        elif a < c:
            low = max(low, (d-b)/(a-c))
    g = low
    w = max(a*g+b for a, b in lower)
    if g > high or w > min(c*g+d for c, d in upper):
        raise ArithmeticError("unattainable heat pair")
    indicated = [max(s[0], (t[0]+w)/g) for s, t in zip(signals, targets, strict=True)]
    return g, w/g, indicated


def transition(row, heat):
    mass = max(row["melted_kg_m2"][0], heat/row["transition_J_kg"][1])
    return mass, heat/mass if mass else row["transition_J_kg"][0]


def recover(front, rear, rows, phases, duration, t, profiles, x, y):
    """Realize the best joint margin on the two original, independently read cuts."""
    pf, pl, pb = profiles
    a, _ = at(pf, x)
    b, _ = at(pl, y)
    c, d = at(pb, x-y)
    f = max(a, b+c)
    l = max(b, f-d)
    fg, fz, fi = settings(front, [(f, f), (f+x, f+x)])
    targets = []
    for row, z in zip(rows, (f-l, f-l+x-y), strict=True):
        lo, hi = row["sensible_J_m2"]
        targets.append((z-hi-t, z-lo+t))
    rg, rz, ri = settings(rear, targets)
    samples = {}
    for role, row, u, v, melt in zip(("reference", "candidate"), rows, fi, ri, (l, l+y), strict=True):
        incoming, back = fg*(u-fz), rg*(v-rz)
        lo, hi = row["sensible_J_m2"]
        wanted = incoming-back-melt
        sensible = max(lo, min(hi, wanted))
        w = (sensible-lo)/(hi-lo) if hi > lo else F(0)
        parts = {k: row[k][0]+w*(row[k][1]-row[k][0]) for k in phases}
        mass, h = transition(row, melt)
        samples[role] = dict(coupon=row["coupon"], front_indicated_J_m2=u, rear_indicated_J_m2=v,
                             front_J_m2=incoming, rear_J_m2=back, **parts, latent_J_m2=melt,
                             melted_kg_m2=mass, transition_J_kg=h, residual_J_m2=wanted-sensible)
    return dict(front_gain=fg, front_zero_W_m2=fz/duration, rear_gain=rg, rear_zero_W_m2=rz/duration,
                samples=samples)


def hull(points):
    ordered = sorted(set(points))
    if len(ordered) < 3:
        return ordered
    return chain(ordered)[:-1] + chain(reversed(ordered))[:-1]


def axes(p):
    """Separating axes of an axis-aligned box and a convex polygon."""
    yield 1, 0
    yield 0, 1
    for (x, y), (u, v) in zip(p, p[1:]+p[:1], strict=True):
        if (x, y) != (u, v):
            yield y-v, u-x


def least_error(front, latent, other):
    """Smallest origin-centred square meeting the attainable residuals."""
    p = hull((a-c-e, b-d-f) for (a, b), (c, d), (e, f) in product(front, latent, other))
    t = F(0)
    for u, v in axes(p):
        values = [u*x+v*y for x, y in p]
        t = max(t, max(min(values), -max(values))/(abs(u)+abs(v)))
    return t


def contributions(rear, rows):
    melt = hull(product(*(row["latent_J_m2"] for row in rows)))
    sensible = [row["sensible_J_m2"] for row in rows]
    other = hull((a+s, b+t) for (a, b), s, t in product(meter_pairs(rear), *sensible))
    return melt, other


def allowance(other, tolerance):
    offsets = (-tolerance, tolerance)
    return ((a+x, b+y) for (a, b), x, y in product(other, offsets, offsets))


def support(front, latent, other, tolerance):
    return profile(front), profile(latent), profile(allowance(other, tolerance))


def meter_region(front, required):
    """Which (gain, gain × integrated zero) allow both front heats?

    At fixed g,w the possible front pair is a rectangle g*signals - w.
    It must meet the convex set of pairs required by the two balances.
    Check both projection inequalities along every separating axis, even
    for segments and points. Each is linear because the gain is positive.
    """
    gains, zeros, signals = front
    p = hull((g, g*z) for g, z in product(gains, zeros))
    for u, v in axes(required):
        raw = [u*a+v*b for a, b in product(*signals)]
        need = [u*a+v*b for a, b in required]
        p = clip(p, min(raw), -(u+v), -max(need))
        p = clip(p, -max(raw), u+v, min(need))
    return p


def window_flux(front, rear, rows, phases, duration, tolerance, targets, indicated):
    """Attain both endpoints of a bin mean conditional on feasible heat trials."""
    melt, other = contributions(rear, rows)
    if targets is not None:
        melt = clip(melt, 1, -1, targets[1])
    expanded = hull(allowance(other, tolerance))
    required = hull((a+x, b+y) for (a, b), (x, y) in product(melt, expanded))
    if targets is not None:
        required = clip(required, 1, -1, targets[0])
    meters = meter_region(front, required)
    if not meters:
        raise ArithmeticError("feasible heat trial lost its front calibration")

    def flux(point):
        g, w = point
        return g*indicated-w/duration

    def witness(point):
        g, w = point
        fixed = ((g, g), (w/g, w/g), front[2])
        face = hull(meter_pairs(fixed))
        if targets is not None:
            face = clip(face, 1, -1, targets[0])
        profiles = support(face, melt, other, tolerance)
        pair = region(*profiles)[0]
        return recover(fixed, rear, rows, phases, duration, tolerance, profiles, *pair)

    ends = min(meters, key=flux), max(meters, key=flux)
    return tuple(map(flux, ends)), tuple(map(witness, ends))


def compare(front, rear, rows, phases, duration, tolerance, targets):
    """Conditional on the specified balance bound. Leave all raw ranges intact."""
    q, l = targets
    face = hull(meter_pairs(front))
    melt, other = contributions(rear, rows)

    # Sensitivity to the bound is a separate question. Impose each gain
    # on the original readings before taking any residual differences.
    floors = {"front": clip(face, 1, -1, q), "latent": clip(melt, 1, -1, l)}
    blocked = [k for k, value in floors.items() if not value]
    closest = dict(excluded_by=blocked, minimum_worst_J_m2=None)
    if not blocked:
        minimum = least_error(floors["front"], floors["latent"], other)
        bounded = support(floors["front"], floors["latent"], other, minimum)
        point = region(*bounded)[0]
        closest.update(minimum_worst_J_m2=minimum, pair_J_m2=point,
                       readings=recover(front, rear, rows, phases, duration, minimum, bounded, *point))

    result = dict(min_front_J_m2=q, min_latent_J_m2=l, absolute_tolerance_J_m2=tolerance,
                  closest_with_floors=closest)
    profiles = support(face, melt, other, tolerance)
    p = region(*profiles)
    if not p:
        return dict(result, status="inconsistent", vertices_J_m2=[], compatible=None)
    # The minimum of two affine margins is concave. Its lowest value is
    # at a vertex, its highest there or where the two margins tie on an edge.
    def slack(pair):
        x, y = pair
        return min(x-q, y-l)

    point = max(p + clip(p, 1, -1, l-q), key=slack)
    least, best = min(map(slack, p)), slack(point)
    status = "inside" if least > 0 else "outside" if best < 0 else "unresolved"
    return dict(result, status=status, compatible=best >= 0, vertices_J_m2=p,
                front_J_m2=(min(x for x, _ in p), max(x for x, _ in p)),
                latent_J_m2=(min(y for _, y in p), max(y for _, y in p)),
                minimum_margin_J_m2=(least, best), best_pair_J_m2=point,
                best_readings=recover(front, rear, rows, phases, duration, tolerance, profiles, *point))


def display(result, show):
    lines = [f"Paired gains at |residual| ≤ {result['absolute_tolerance_J_m2']} J/m² per cut · {result['status']}"]
    closest = result["closest_with_floors"]
    if closest["excluded_by"]:
        lines.append("  Readings alone exclude the requested gain in " + " and ".join(closest["excluded_by"]) + " heat.")
    else:
        lines.append(f"  Meeting both floors requires at least {closest['minimum_worst_J_m2']} J/m² "
                     "of residual allowance per cut.")
    if result["status"] == "inconsistent":
        return lines + ["No pair closes. Check both meters and storage readings before comparing gains."]
    lines.append(f"  Candidate minus reference, J/m² · front {show(result['front_J_m2'])}, "
                 f"latent {show(result['latent_J_m2'])}")
    x, y = result["best_pair_J_m2"]
    lines.append(f"  Floors {result['min_front_J_m2']} and {result['min_latent_J_m2']} J/m² · "
                 f"best common margin {result['minimum_margin_J_m2'][1]} J/m² at ({x}, {y})")
    lines.append("  Conditional on both balances. No readings corrected or product threshold set.")
    return lines
