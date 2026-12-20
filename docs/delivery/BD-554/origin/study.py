"""Shared input and error handling for the off-graph phase study."""

import json
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from thermal_estimates import DomainError, check, report

__all__ = ["DomainError", "check", "number", "read_json", "refusal", "report"]


def number(value):
    return type(value) in (float, int) and math.isfinite(value)


def read_json(blob):
    """Reject ambiguous object keys and nonfinite numbers before interpreting the structure."""

    def unique(pairs):
        result = dict(pairs)
        check(
            len(result) == len(pairs),
            "duplicate JSON key",
            "Provide each graph, energy, parameter and publication key once.",
        )
        return result

    def real(token):
        value = float(token)
        check(math.isfinite(value), "nonfinite JSON value")
        return value

    return json.loads(blob, object_pairs_hook=unique, parse_constant=real, parse_float=real)


def refusal(exc, cause, fix):
    detail = exc.detail if isinstance(exc, DomainError) else DomainError(cause, fix).detail
    print(json.dumps(detail, allow_nan=False), file=sys.stderr)
    raise SystemExit(2)
