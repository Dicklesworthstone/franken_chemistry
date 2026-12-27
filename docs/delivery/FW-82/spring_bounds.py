"""What can the whole sweep say about the permanent shear spring?

Write x = 1/tau and put the spring at x=0. Weight each strength by
1 / product(1 + (x/w_i)^2). Its first 2n moments follow from n complex
readings by interpolation. See DMA.md for the positivity and endpoint tests.
"""
from fractions import Fraction as F
from itertools import combinations
from math import prod

# Bound exact elimination independently of input size. All readings still
# constrain the listed-time fit and every pair contributes its own bound.
MAX_ANCHORS = 8


def pair_cap(first, second):
    """A necessary upper bound for any positive relaxation times. None proves a contradiction.

    For r = w2/w1 and x = w1*tau use moments m_i = sum W*x^i/((1+x^2)(1+r^2*x^2)).
    Then y=m2=(S2-S1)/(r^2-1), k=r*m3=(r*L1-L2)/(r^2-1). Cauchy gives
    G_inf <= min(S1-y, S2-r^2*y) - k^2/y. See DMA.md for the zero case.
    """
    w, a, b, c, d = first
    v, e, f, g, h = second
    r = v / w
    factor = r*r - 1
    low, high = max(F(0), (e-b)/factor), (f-a)/factor
    k = max(F(0), (r*c-h)/factor)
    max_m1, max_m3 = (r*h-c)/factor, (d-g/r)/factor
    if high < low or min(max_m1, max_m3) < 0 or low*low > max_m1*max_m3:
        return None
    if min(high, max_m1, max_m3, b, f, d, h) == 0:
        # Any positive finite mode makes all these quantities strictly positive.
        return None if low or c or g else min(b, f)

    # Relax the joint boxes to independent bounds for y and k. Each branch
    # has only one stationary point. Include both endpoints and their join.
    bounds = []
    for y in (low, high, k, k/r, (f-b)/factor):
        if low <= y <= high and (y or not k):
            bounds.append(min(b-y, f-r*r*y) - (k*k/y if y else 0))
    limit = max(bounds)
    return limit if limit >= 0 else None


def arbitrary_cap(rows):
    """A ceiling is not a claim that any spectrum reaches it."""
    tightest = limiting = None
    for first, second in combinations(rows, 2):
        cap = pair_cap(first, second)
        pair = [str(first[0]), str(second[0])]
        if cap is None:
            return dict(status="inconsistent", pair_rad_s=pair)
        if tightest is None or cap < tightest:
            tightest, limiting = cap, pair
    return dict(status="necessary_only", upper_Pa=str(tightest), pair_rad_s=limiting)


def anchors(rows):
    if len(rows) <= MAX_ANCHORS:
        return rows
    return [rows[i*(len(rows)-1)//(MAX_ANCHORS-1)] for i in range(MAX_ANCHORS)]


def moments(rows):
    """Integrate 1, x, ..., x^(2n-1) at the centre of the reading boxes."""
    weights = [1/prod(1-(w/v)**2 for v, *_ in rows if w != v) for w, *_ in rows]
    m = [F(0)] * (2*len(rows))
    for (w, a, b, c, d), h in zip(rows, weights, strict=True):
        for k in range(0, len(m), 2):
            m[k] += h*(a+b)/2
            m[k+1] += h*w*(c+d)/2
            h *= -w*w
    return m, weights


def image(m, p, offset):
    """Hankel matrix times polynomial coefficients in ascending order."""
    return [sum(a*m[i+j+offset] for j, a in enumerate(p) if a) for i in range(len(m)//2)]


def orthogonal(m, offset, *, basis=None):
    """Check positive semidefiniteness, returning the null space and the constant residual.

    Eliminate x, ..., x^(n-1) before 1. The last polynomial has constant
    coefficient one and minimizes its squared norm under that constraint.
    A zero-norm direction of a nonnegative form must annihilate its matrix.
    """
    n = len(m)//2
    active, null = [], []
    for i in (*range(1, n), 0):
        p = [F(int(i == j)) for j in range(n)]
        for q, hq, norm in active:
            if hq[i]:
                alpha = hq[i]/norm
                p = [a-alpha*b for a, b in zip(p, q, strict=True)]
        hp = image(m, p, offset)
        norm = hp[i]
        if norm < 0 or (norm == 0 and any(hp)):
            return None
        if norm:
            active.append((p, hp, norm))
        else:
            null.append(p)
    if basis is not None:
        basis.extend(active)
    return null, p, norm


def imaginary(p, w):
    """Return real and imaginary parts of p(i*w) without floating point."""
    u = v = F(0)
    for coefficient in reversed(p):
        u, v = coefficient-w*v, w*u
    return u, v


def determined(rows, p, target):
    """Continue a spectrum whose positive rates are all zeros of p.

    Its complex modulus times p(-z) is a polynomial in z of degree < len(rows).
    Interpolate its even and odd parts separately at z = i*w.
    """
    a = b = F(0)
    for w, s, _, l, _ in rows:
        u, v = imaginary(p, -w)
        weight = prod((target*target-t*t)/(w*w-t*t) for t, *_ in rows if w != t)
        a += weight*(s*u-l*v)
        b += weight*(l*u+s*v)*target/w
    u, v = imaginary(p, -target)
    d = u*u+v*v
    return (a*u+b*v)/d, (b*u-a*v)/d


def square_ceiling(rows, weights, polynomial):
    """Integrate p^2 with p(0)=1. Maximize the resulting linear form on the reported boxes."""
    bound = F(0)
    for (w, a, b, c, d), h in zip(rows, weights, strict=True):
        # Evaluate p(i*w) by exact real arithmetic. Its square splits into
        # the coefficients multiplying the storage and loss measurements.
        u, v = imaginary(polynomial, w)
        s, l = h*(u*u-v*v), 2*h*u*v
        bound += max(s*a, s*b) + max(l*c, l*d)
    return bound


def attainable(rows, low, high, closed):
    """An inner interval from a realizable centre, using the actual one-sided slack."""
    down = min((b-a)/2 for _, a, b, _, _ in rows)
    loss_room = min((d-c)/2 for _, _, _, c, d in rows)
    result = dict(lower_Pa=str(max(F(0), low-down)), upper_Pa=str(high+down), upper_included=closed)
    if low > down and min(down, loss_room) > 0:
        # Replace the entire central spring by a single positive rate.
        # Relative storage decrement and loss increment are at most x/w.
        rate = rows[0][0] * min(down, loss_room) / low
        result.update(lower_Pa="0", replacement_rate_per_s=str(rate), replaced_spring_Pa=str(low))
    return result


def zero_spring_move(rows, weights, q, basis_a, basis_b):
    """Move one uncertain reading until both moment forms are positive definite.

    A is definite, B has a single null direction q. For a signed unit move E of B
    with E[q,q] > 0, the Schur complement on its positive space changes by
    E[p,p] - E[p,q]^2/E[q,q]. Bound each term to choose a step, then verify it.
    """
    def norm2(poly, w):
        x, y = imaginary(poly, w)
        return x*x + y*y

    def evaluation_bound(basis, w):
        # Cauchy on the orthogonal basis bounds |p(iw)|^2 / form[p,p].
        return sum(norm2(poly, w)/norm for poly, _, norm in basis)

    for i, ((w, a, b, c, d), h) in enumerate(zip(rows, weights, strict=True)):
        x, y = imaginary(q, w)
        # The coefficients of S and L for the integral of rate * q(rate)^2.
        for name, room, slope in (("storage", (b-a)/2, -2*w*h*x*y),
                                  ("loss", (d-c)/2, w*h*(x*x-y*y))):
            if not room or not slope:
                continue
            bound_a = abs(h)*evaluation_bound(basis_a, w)
            bound_b = abs(w*h)*evaluation_bound(basis_b, w) * (1 + abs(w*h)*(x*x+y*y)/abs(slope))
            step = min(room, 1/(2*max(bound_a, bound_b)))
            # A power of two avoids introducing the norm bound's large denominator.
            power = step.numerator.bit_length() - step.denominator.bit_length()
            if F(2)**power > step:
                power -= 1
            sign = 1 if slope > 0 else -1
            delta = sign * F(2)**power
            s = (a+b)/2 + (delta if name == "storage" else 0)
            l = (c+d)/2 + (delta if name == "loss" else 0)
            trial = list(rows)
            trial[i] = (w, s, s, l, l)
            m, _ = moments(trial)
            if (a <= s <= b and c <= l <= d
                    and all((form := orthogonal(m, offset)) is not None and not form[0] for offset in (0, 1))):
                return dict(omega_rad_s=str(w), channel=name, sign=sign, power_of_two_Pa=power)
    return None


def trial_polynomial(rows):
    """Choose a squared residual from the centre. Its bound will use the entire box."""
    if len(rows) < 3:
        return None
    chosen = anchors(rows)
    m, weights = moments(chosen)
    form = orthogonal(m, 1)
    if form is None:
        return None
    p = form[1]
    return chosen, weights, p[:1 + max(i for i, a in enumerate(p) if a)]


def joint_reading(trial, w):
    """Bound both moduli at w by integrating a polynomial and one signed remainder.

    With R(x)=x*p(x)^2, C=D(-iw)/R(-iw), the function
    iw*(D(x)-C*R(x))/(x+iw) is a polynomial of degree <2n. Its integral is
    linear in the readings. The remainder C*R(x)*iw/(x+iw) lies on a scaled
    half-circle at each x. Keep its bound linear in those same readings.
    """
    rows, weights, p = trial
    d = prod(1-(w/f)**2 for f, *_ in rows)
    u, v = imaginary(p, w)
    radius = w*(u*u+v*v)
    if not d or not radius:
        return None
    a = -2*w*u*v*d/(radius*radius)
    b = w*(u*u-v*v)*d/(radius*radius)
    length = abs(d)/radius

    def endpoints(real, imag):
        # Minimum and maximum of real*S + imag*L on the upper half-circle
        # (S-1/2)^2 + L^2 = 1/4. The two axes have equal coefficient norm.
        return ((real-length)/2 if imag < 0 else min(0, real),
                (real+length)/2 if imag > 0 else max(0, real))

    limits = (*endpoints(a, -b), *endpoints(b, a))
    values = [F(0)]*4
    for (f, s0, s1, l0, l1), h in zip(rows, weights, strict=True):
        # At x = ±if, D vanishes. Even and odd parts of the quotient
        # give its storage and loss coefficients, respectively.
        u, v = imaginary(p, f)
        real, imag = -2*f*u*v, f*(u*u-v*v)
        mid, diff = w*w/(w*w-f*f), -w*f/(w*w-f*f)
        for r, x, y, low, high in ((real, mid*real, diff*imag, s0, s1),
                                    (imag, mid*imag, -diff*real, l0, l1)):
            q_re, q_im = b*y-a*x, -a*y-b*x
            for i, bound in enumerate(limits):
                k = h*((q_re if i < 2 else q_im)+bound*r)
                values[i] += (min if i % 2 == 0 else max)(k*low, k*high)
    return values


def pure_spring_witness(rows):
    """Every positive finite-rate contribution gives positive loss and strictly increasing storage."""
    for w, _, _, _, d in rows:
        if d == 0:
            return [w]
    # Compare each upper limit with the largest lower limit at earlier frequencies.
    prior = None
    for row in rows:
        if prior is not None and prior[1] >= row[2]:
            return [prior[0], row[0]]
        if prior is None or row[1] > prior[1]:
            prior = row
    return None


def only_spring(rows, pair):
    witness = pure_spring_witness(rows)
    if witness is None:
        return None
    witness = list(map(str, witness))
    low = max(a for _, a, *_ in rows)
    high = min(b for _, _, b, _, _ in rows)
    if low > high or any(c for _, _, _, c, _ in rows):
        return dict(status="inconsistent", anchors_rad_s=witness,
                    reason="Only a pure spring is possible here, but no common storage with zero loss fits all readings.")
    return dict(pair, status="exact_projection", lower_Pa=str(low), upper_Pa=str(high), upper_included=True,
                pure_spring_rad_s=witness, pair_upper_Pa=pair["upper_Pa"],
                attainable=dict(lower_Pa=str(low), upper_Pa=str(high), upper_included=True))


def assess(rows, pair=None):
    """Combine the pair bounds, a polynomial certificate, and an exact moment test.

    Exact anchors that determine the response must satisfy every other
    reading too. A failed central fit cannot rule out a fit in the boxes.
    """
    if pair is None:
        pair = arbitrary_cap(rows)
    if pair["status"] == "inconsistent":
        return pair
    if any(a != b or c != d for _, a, b, c, d in rows):
        pure = only_spring(rows, pair)
        if pure is not None:
            return pure
    chosen = anchors(rows)
    exact = all(a == b and c == d for _, a, b, c, d in chosen)
    subset = len(chosen) != len(rows)
    m, h = moments(chosen)
    result = dict(pair, pair_upper_Pa=pair["upper_Pa"], anchors_rad_s=[str(row[0]) for row in chosen])
    basis_a, basis_b = [], []
    a_form = orthogonal(m, 0, basis=basis_a)
    if a_form is not None:
        null, p, top = a_form
        # A lower-degree polynomial already annihilates a sparse spectrum.
        p = p[:1 + max(i for i, a in enumerate(p) if a)]
        bound = square_ceiling(chosen, h, p)
        if bound < F(pair["upper_Pa"]):
            result.update(upper_Pa=str(bound), square_coefficients=list(map(str, p)))
    b_form = orthogonal(m, 1, basis=basis_b)
    reason = None
    if a_form is None or b_form is None:
        reason = "A squared polynomial or its rate multiple would have negative integral."
    elif any(any(image(m, q, 1)) for q in null):
        reason = "A polynomial of zero squared norm does not vanish in the rate-weighted form."
    if reason:
        if exact:
            return dict(status="inconsistent", anchors_rad_s=result["anchors_rad_s"], reason=reason)
        return result

    # A and B are now nonnegative with ker A contained in ker B.
    # A larger kernel for B forces an atom at zero. With equal kernels
    # and top > 0, removing exactly top would make ker A too large.
    rate_null = b_form[0]
    forced = len(rate_null) > len(null)
    low = top if forced else F(0)
    closed = forced or top == 0
    if exact and rate_null:
        # Positive rates are zeros of the final polynomial. This identifies
        # the response even beyond the bounded set used for elimination.
        result["rate_polynomial"] = list(map(str, p))
        if subset:
            for w, a, b, c, d in rows:
                if str(w) in result["anchors_rad_s"]:
                    continue
                s, l = determined(chosen, p, w)
                if not (a <= s <= b and c <= l <= d):
                    return dict(status="inconsistent", anchors_rad_s=result["anchors_rad_s"]+[str(w)],
                                reason=f"The response forced by the anchors misses the reading at {w} rad/s.")
    if exact and (not subset or rate_null):
        result.update(status="exact_projection", lower_Pa=str(low), upper_Pa=str(top),
                      upper_included=closed, rank=len(chosen)-len(null), rate_rank=len(chosen)-len(rate_null))
    elif not subset:
        inside = attainable(chosen, low, top, closed)
        if inside["lower_Pa"] != "0" and not null and len(rate_null) == 1:
            move = zero_spring_move(chosen, h, rate_null[0], basis_a, basis_b)
            if move:
                inside.update(lower_Pa="0", zero_spring_move=move)
        result["attainable"] = inside
        # The set of fits is convex. If both universal bounds can be attained,
        # the entire interval is settled despite nonzero measurement widths.
        if inside["lower_Pa"] == "0" and inside["upper_included"] and inside["upper_Pa"] == result["upper_Pa"]:
            result.update(status="exact_projection", lower_Pa="0", upper_included=True)
    return result


def disjoint(lo, hi, region):
    end = F(region["upper_Pa"])
    return (hi < F(region.get("lower_Pa", "0")) or lo > end
            or (lo == end and not region.get("upper_included", True)))


def contains(lo, hi, region):
    end = F(region["upper_Pa"])
    return F(region["lower_Pa"]) <= lo and (hi < end or (hi == end and region["upper_included"]))


def membership(lo, hi, result):
    """Compare the *entire* numerical enclosure to outer and inner spring intervals."""
    if disjoint(lo, hi, result):
        return "excluded"
    if result["status"] == "exact_projection":
        return "compatible" if contains(lo, hi, result) else "partial_overlap"
    if "attainable" in result and contains(lo, hi, result["attainable"]):
        return "compatible"
    return "unresolved"
