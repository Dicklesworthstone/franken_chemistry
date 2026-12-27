"""One real signed coupling K/(r+i f) across both directions and every frequency.

Under inversion a complex error disc avoiding zero is a disc again. In common
coordinates u=r/|K| and v=1/|K| it constrains (u, f v). We accept a witness
only by substitution. We exclude only by empty outer bounds. No float solver.
"""
from dataclasses import dataclass
from fractions import Fraction as F

MAX_CUTS = 48
GRID = 1 << 96


@dataclass(frozen=True)
class Reading:
    hz: F
    channel: str
    real: F
    imag: F
    radius: F

    @property
    def label(self):
        return f"{float(self.hz)} Hz {self.channel}"

    def inverse(self, sign):
        d = self.real**2+self.imag**2-self.radius**2
        if d <= 0:
            return None
        return (sign*self.real/d, -sign*self.imag/d, self.radius/d)

    def matches(self, corner, strength):
        factor = strength/(corner**2+self.hz**2)
        return (factor*corner-self.real)**2+(factor*self.hz+self.imag)**2 <= self.radius**2


def measured(records):
    """Only reduce_frequency's common complex radii may be used as discs."""
    readings = []
    for row, _ in records:
        c = row["coefficients"]
        f = F(str(row["frequency_Hz"]))
        for name in ("direct_C_m2", "converse_Pa_m_V"):
            a, b = c["absolute_bounds"][name]
            if a != b:
                return []  # Independent component limits do not state a circular bound.
            x, y = c["values"][name]
            readings.append(Reading(f, name, F(str(x)), F(str(y)), F(str(a))))
    return sorted(readings, key=lambda r: (r.hz, r.channel))


def middle(polygon):
    """Choose a rational point on the central vertical section, including a segment or singleton."""
    x = (min(polygon)[0]+max(polygon)[0])/2
    heights = [b for a, b in polygon if a == x]
    for (a, b), (c, d) in zip(polygon[-1:]+polygon[:-1], polygon, strict=True):
        if min(a, c) < x < max(a, c):
            heights.append(b+(d-b)*(x-a)/(c-a))
    return x, (max(heights)+min(heights))/2


def witness(readings, sign, u, v, squared):
    """Report compact fractions where possible, after checking them on the original complex discs."""
    if min(u, v) <= 0:
        return None
    r, k = u/v, sign/v
    for digits in (6, 12, 24, None):
        a, b = (r, k) if digits is None else (r.limit_denominator(10**digits), k.limit_denominator(10**digits))
        if (sign*b > 0 and squared[0] <= a*a <= squared[1] and a > 0
                and all(row.matches(a, b) for row in readings)):
            if max(max(q.numerator.bit_length(), q.denominator.bit_length()) for q in (a, b)) > 4096:
                return None
            return dict(corner_Hz_exact=str(a), strength_Hz_C_m2_exact=str(b))
    return None


def separate(polygon, discs, readings, sign, squared, clip):
    """Intersect supporting half-planes. Quantize normals only, never a radius or a measurement."""
    for step in range(MAX_CUTS+1):
        u, v = middle(polygon)
        match = witness(readings, sign, u, v, squared)
        if match:
            return dict(result="witness", cuts=step, witness=match)
        worst = F(1)
        outside = None
        for row, (a, b, radius) in discs:
            if not radius:
                continue  # Zero-radius discs already fixed both coordinates.
            x, y = (u-a)/radius, (row.hz*v-b)/radius
            distance = x*x+y*y
            if distance > worst:
                worst, outside = distance, (row, a, b, radius, x, y)
        if not outside or step == MAX_CUTS:
            break
        row, a, b, radius, x, y = outside
        nx, ny = F(round(x*GRID), GRID), F(round(y*GRID), GRID)

        # For ANY n and unit-disc point p, 2 n.p <= 1+|n|² by |p-n|² >= 0.
        # The cut is valid even if the rounded direction fails to separate the trial point.
        def slack(s, t):
            return radius*(1+nx*nx+ny*ny)-2*(nx*(s-a)+ny*(row.hz*t-b))

        if slack(u, v) >= 0:
            break
        polygon = clip(polygon, slack)
        if not polygon:
            return dict(result="excluded", cuts=step+1,
                        reason=f"No common complex coupling survives the constraint from {row.label}.")
    return dict(result="unresolved", cuts=step,
                reason="Resolve the tight complex disc or corner bounds with a more precise phase and gain calibration.")


def solve(readings, sign, squared, corner, clip):
    if not readings:
        return dict(result="unresolved", reason="Supply calibrated complex radii in both directions.")
    discs = []
    horizontal, vertical = [], []
    for row in readings:
        inverse = row.inverse(sign)
        if inverse is None:
            return dict(result="unresolved", reason=f"The {row.label} disc includes zero. Resolve its phase and gain.")
        a, b, radius = inverse
        discs.append((row, inverse))
        horizontal.append((a-radius, a+radius, row.label))
        vertical.append(((b-radius)/row.hz, (b+radius)/row.hz, row.label))

    bounds = []
    for name, spans in (("corner / |strength|", horizontal), ("1 / |strength|", vertical)):
        low, _, source = max(spans)
        _, high, other = min(spans, key=lambda t: t[1])
        if low > high:
            return dict(result="excluded", reason=f"{source} and {other} require disjoint {name} intervals.",
                        lower_exact=str(low), upper_exact=str(high))
        if low <= 0:
            return dict(result="unresolved", reason="Resolve a common nonzero sign and phase before inversion.")
        bounds.append((low, high))
    (west, east), (south, north) = bounds
    points = [(west, south), (east, south), (east, north), (west, north)]
    left, right = corner
    points = clip(clip(points, lambda u, v: u-left*v), lambda u, v: right*v-u)
    if not points:
        return dict(result="excluded", reason="The inverse coupling disagrees with the shared corner range.")
    return separate(points, discs, readings, sign, squared, clip)
