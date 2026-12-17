"""Post-reveal limits on rescuing published pressure predictions with pure-component changes."""
from collections import defaultdict
from decimal import Decimal
from fractions import Fraction
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_compression as replication
import solvent_density as density
from thermal_activity import _strip_ceiling
from thermal_entropy import _line_radius
from thermal_estimates import check, report


def ceiling(residuals):
    """Exact best hit count and minimax error, optimized separately at each pressure."""
    check(len(residuals) >= 3, "need three distinct feeds to test an affine correction")
    points = [(Fraction(str(x)), Fraction(r)) for x, r in residuals.items()]
    boxes = [(x, x, r, r) for x, r in points]
    # A pure correction interpolates the two endpoint shifts: s + sign*h*x.
    # For each nonnegative h, a hit constrains the common intercept s.
    def hits(sign):
        return _strip_ceiling([(r-1, -sign*x, r+1, -sign*x, Fraction(0), None) for x, r in points])

    return dict(n=len(points), hits=sum(abs(r) <= 1 for _, r in points),
                ceiling=max(hits(1), hits(-1)),
                minimax=float(min(_line_radius(boxes, s) for s in (1, -1))))


def summarize(rows, residuals):
    groups = defaultdict(dict)
    for row, r in zip(rows, residuals, strict=True):
        series = groups[row["pressure_Pa"]]
        x = row["x_first"]
        check(x not in series, "duplicate residual")
        series[x] = r
    check(groups and all(len(group) == 9 for group in groups.values()), "incomplete pressure slice")
    slices = {str(p): ceiling(group) for p, group in sorted(groups.items())}
    return dict(slices=slices, **{k: sum(s[k] for s in slices.values()) for k in ("n", "hits", "ceiling")})


def diagnostic():
    doc = density.source()
    out = {}
    for second in (False, True):
        data = density.project(doc, second=second)
        if second:
            forecast, lock = density.second_predict(data), density.SECOND_FORECAST
            levels, arm = density.TARGETS[1:], "excess"
        else:
            forecast, lock = density.predict(data), density.FORECAST
            levels, arm = density.TARGETS, "density"
        for key, rows in density.study.locked(forecast, lock)["predictions"].items():
            errors = density.compare(doc, key, rows, [arm], levels)
            out[key] = summarize(rows, [e[arm] for _, e in errors])

    doc = replication.source()
    frozen = density.study.locked(replication.predict(replication.project(doc)), replication.FORECAST)
    obs = {(str(t), float(x), p*1000): v for (x, t, p), (v, _) in replication.panel(doc, 6, reveal=True).items()}
    for t, rows in frozen["predictions"].items():
        errors = [Decimal(str(r["excess"]))-obs.pop((t, r["x_first"], r["pressure_Pa"])) for r in rows]
        out[t] = summarize(rows, errors)
    check(not obs, "unscored replication cells")
    return report(panels=out, basis="Exposed diagnostic only. Give each system and pressure its own arbitrary "
                  "pair of pure Cp shifts. Ceiling counts residuals within 1 J/mol/K of a line. Minimax "
                  "is the smallest possible maximum absolute residual. Published centers, no band variation.")


if __name__ == "__main__":
    sys.stdout.buffer.write(density.study.trial.encode(diagnostic()))
