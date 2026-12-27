#!/usr/bin/env python3
"""FW-78.03: Content-hash seal generator and verifier for docs/delivery/FW-78/forecasts/*.json.

Reads:
- docs/delivery/FW-78/forecasts/*.json (FW-78.02 canonical bodies)
- data/chemreg/leads/requests.toml (BD-561.05 author-request log)

Produces / verifies:
- docs/delivery/FW-78/SEAL.toml: one row per body (file, blake3, family, lead_id, entry_id, arm,
  status = "pre-access" | "post-access"), plus root_digest = BLAKE3 over sorted canonical row lines,
  witness_status ("unwitnessed" unless an external timestamp receipt is explicitly provided).
- §56.0 JSONL seal log line (bead = "BD-561", fw_bead = "FW-78.03", stage = "FW-78.03/seal").
"""

from __future__ import annotations

import argparse
import datetime as dt
from fractions import Fraction
import json
import re
import subprocess
import time
import tomllib
from pathlib import Path
from typing import Any

_EPOCH_UTC = dt.datetime(1970, 1, 1, tzinfo=dt.timezone.utc)
_DATE_ONLY_RE = re.compile(r"^(\d{4})-(\d{2})-(\d{2})$")
_ZONED_DT_RE = re.compile(
    r"^(\d{4})-(\d{2})-(\d{2})[Tt](\d{2}):(\d{2}):(\d{2})(?:\.(\d+))?"
    r"(?:([Zz])|([+-])(\d{2}):(\d{2})(?::(\d{2}))?)$"
)

REPO_ROOT = Path(__file__).resolve().parents[3]
FW78_DIR = Path(__file__).resolve().parent
FORECASTS_DIR = FW78_DIR / "forecasts"
SEAL_PATH = FW78_DIR / "SEAL.toml"
REQUESTS_PATH = REPO_ROOT / "data/chemreg/leads/requests.toml"
SEAL_LOG_PATH = FW78_DIR / "seal_log.jsonl"
# FW-78.03 has no external time witness (INVENTORY.md §4, owner ruling bixl3).
# A command-line string alone cannot upgrade a seal.
UNWITNESSED_LABEL = "Estimated, sealed-scored (unwitnessed)"

# Some printable code points add no visible unit symbol. The joiners, fillers,
# blank cell and variation selectors below can hide a suffix on every arm.
INVISIBLE_UNIT_CHAR = re.compile(
    r"[\u034f\u115f\u1160\u17b4\u17b5\u180b-\u180d\u180f\u2800\u3164"
    r"\ufe00-\ufe0f\uffa0\U000e0100-\U000e01ef]"
)


def label_error(val: Any) -> str | None:
    """A unit or witness reference must be visible as supplied. Never normalize its identity."""
    if not isinstance(val, str) or not val:
        return "missing_or_empty"
    if val != val.strip():
        return "padded_whitespace"
    # An interior no-break space is visible spacing. Keep the original text.
    if not val.replace("\u00a0", " ").isprintable() or INVISIBLE_UNIT_CHAR.search(val):
        return "nonprinting_character"
    return None


def validate_unit_label(val: Any) -> tuple[str | None, str | None]:
    """Return `(unit, None)` for a non-empty unpadded unit string, else `(None, reason)`."""
    problem = label_error(val)
    return (None, problem) if problem else (val, None)


def valid_lead_id(value: Any) -> bool:
    """A reply and its forecast must share one visible, whitespace-free lookup key."""
    return (isinstance(value, str) and bool(value) and value.isprintable()
            and not any(c.isspace() for c in value) and not INVISIBLE_UNIT_CHAR.search(value))


def resolution_error(body: Any) -> str | None:
    """A digest binds the supplied unit even when an invisible suffix changes its identity."""
    res = body.get("resolution") if isinstance(body, dict) else None
    if not isinstance(res, dict) or not isinstance(res.get("lead_id"), str) or not res["lead_id"].strip():
        return "missing resolution.lead_id"
    if not valid_lead_id(res["lead_id"]):
        return "invalid resolution.lead_id"
    # A minimal timing record can omit the unit. A v1 forecast cannot.
    if "unit" in res or body.get("schema") == "fchem.forecast-registration.v1":
        _, reason = validate_unit_label(res.get("unit"))
        if reason:
            return f"invalid resolution.unit ({reason})"
    return None


# The v1 registration has closed arm shapes. Custom weights apply only to
# separately declared paired designs. Registration and both seal paths agree.
_SCHEMA = json.loads((FW78_DIR / "forecast_schema.json").read_text(encoding="utf-8"))
_PREDICTIONS = {
    variant["properties"]["kind"]["const"]: variant
    for variant in _SCHEMA["properties"]["prediction"]["oneOf"]
}


def prediction_error(body: dict[str, Any]) -> str | None:
    pred = body.get("prediction")
    # Timing-only fixtures make no scoring claim and at most name a unit.
    if "schema" not in body and "scoring_rule" not in body and (
        "prediction" not in body or isinstance(pred, dict) and set(pred) == {"unit"}
    ):
        return None
    kind = pred.get("kind") if isinstance(pred, dict) else None
    if not isinstance(kind, str) or kind not in _PREDICTIONS:
        return "invalid prediction.kind"
    shape = _PREDICTIONS[kind]
    fields = shape["properties"]
    if unknown := pred.keys() - fields.keys():
        return f"unexpected {kind} prediction fields: {sorted(unknown)}"
    if missing := set(shape["required"]) - pred.keys():
        return f"missing {kind} prediction fields: {sorted(missing)}"
    if "unit" in fields:
        resolution = body.get("resolution")
        if (label_error(pred["unit"]) or not isinstance(resolution, dict)
                or pred["unit"] != resolution.get("unit")):
            return "invalid prediction.unit or mismatch with resolution.unit"
    if kind == "QuantileGrid":
        if pred["repair"] not in fields["repair"]["enum"]:
            return "invalid prediction.repair"
        levels, values = pred["levels"], pred["values"]
        if (not isinstance(levels, list) or not isinstance(values, list)
                or len(levels) != len(values) or len(levels) < fields["levels"]["minItems"]):
            return "prediction levels and values must be matching lists with at least two points"
    return None


def b3_bytes(payload: bytes) -> str:
    proc = subprocess.run(
        ["b3sum", "--no-names", "-"],
        input=payload,
        capture_output=True,
        check=True,
    )
    return f"b3:{proc.stdout.decode().strip()}"


def b3_file(path: Path) -> str:
    out = subprocess.check_output(["b3sum", "--no-names", str(path)], text=True).strip()
    return f"b3:{out}"


def git_rev(repo_root: Path = REPO_ROOT) -> str:
    return subprocess.check_output(
        ["git", "-C", str(repo_root), "rev-parse", "HEAD"], text=True
    ).strip()


def compute_root_digest(rows: list[dict[str, Any]]) -> str:
    """BLAKE3 over sorted canonical row lines (file, blake3, family, lead_id, status)."""
    ordered = sorted(rows, key=lambda r: r["file"])
    payload_lines = [
        f"{r['file']}\t{r['blake3']}\t{r['family']}\t{r['lead_id']}\t{r['status']}"
        for r in ordered
    ]
    payload = ("\n".join(payload_lines) + "\n").encode("utf-8")
    return b3_bytes(payload)


def _coerce_timestamp_text(val: Any) -> str:
    """Normalize string or TOML date/datetime values to ISO text without adding a timezone."""
    if val is None or isinstance(val, bool):
        return ""
    if isinstance(val, (dt.datetime, dt.date)):
        return val.isoformat()
    return str(val).strip()


def _parse_utc_bounds(ts: str) -> tuple[tuple[int, Fraction], tuple[int, Fraction], bool] | None:
    """Parse an ISO-8601/RFC 3339 zoned instant or UTC date-only string into exact UTC bounds.

    Returns `((earliest_sec, earliest_subsec), (latest_sec, latest_subsec), end_inclusive)`, or
    `None` for unknown, malformed, or naive (no-zone) datetime strings (which fail closed).
    """
    s = ts.strip()
    if not s or not s.isascii() or s.lower() == "unknown":
        return None
    m_date = _DATE_ONLY_RE.match(s)
    if m_date is not None:
        year, month, day = (int(m_date.group(i)) for i in (1, 2, 3))
        try:
            start_dt = dt.datetime(year, month, day, 0, 0, 0, tzinfo=dt.timezone.utc)
        except ValueError:
            return None
        start_sec = (start_dt - _EPOCH_UTC).days * 86400
        end_sec = start_sec + 86400  # The upper bound may lie outside datetime's year range.
        return (start_sec, Fraction(0)), (end_sec, Fraction(0)), False

    m_dt = _ZONED_DT_RE.match(s)
    if m_dt is None:
        return None
    year, month, day, hour, minute, second = (int(m_dt.group(i)) for i in range(1, 7))
    frac_str = m_dt.group(7)
    if m_dt.group(8) is not None:
        tz = dt.timezone.utc
    else:
        sign = 1 if m_dt.group(9) == "+" else -1
        oh = int(m_dt.group(10))
        om = int(m_dt.group(11))
        os_sec = int(m_dt.group(12) or "0")
        if not (0 <= oh <= 23 and 0 <= om <= 59 and 0 <= os_sec <= 59):
            return None
        tz = dt.timezone(dt.timedelta(seconds=sign * (oh * 3600 + om * 60 + os_sec)))
    try:
        parsed = dt.datetime(year, month, day, hour, minute, second, tzinfo=tz)
    except ValueError:
        return None
    try:
        delta = parsed.astimezone(dt.timezone.utc) - _EPOCH_UTC
        subsec = Fraction(int(frac_str), 10 ** len(frac_str)) if frac_str else Fraction(0)
    except (OverflowError, ValueError):
        return None
    epoch_sec = delta.days * 86400 + delta.seconds
    instant = (epoch_sec, subsec)
    return instant, instant, True


def _reply_priority_key(ts: str) -> tuple[int, int, Fraction, str]:
    """Order candidate reply timestamps earliest/most-conservative first; unknown/no-zone dominates."""
    bounds = _parse_utc_bounds(ts)
    if bounds is None:
        return (0, 0, Fraction(0), ts)
    (r_lo_sec, r_lo_sub), _, _ = bounds
    return (1, r_lo_sec, r_lo_sub, ts)


def parse_reply_dates(requests_doc: dict[str, Any]) -> dict[str, str]:
    """Map each requested lead to its earliest reply, or the empty string while waiting."""
    replied: dict[str, str] = {}
    rows = requests_doc.get("request", [])
    if not isinstance(rows, list):
        raise ValueError("request must be an array of tables")
    for req in rows:
        if not isinstance(req, dict):
            raise ValueError("invalid request row")
        lead_id = req.get("lead_id")
        if not valid_lead_id(lead_id):
            raise ValueError("invalid request lead_id")
        status = req.get("status")
        # BD-561 logs a decline as a response. Keep the older reply spellings
        # readable, but never turn an unknown state into an outstanding request.
        if status not in ("QUEUED", "SENT", "REPLIED", "RECEIVED", "DATA_RECEIVED", "DECLINED"):
            raise ValueError(f"invalid request status for {lead_id}")
        candidates: list[str] = []
        for key in ("reply_received_on", "replied_on"):
            if key not in req:
                continue
            if not isinstance(req[key], (str, dt.date)):
                raise ValueError(f"invalid request {key} for {lead_id}")
            ts_val = _coerce_timestamp_text(req[key])
            if ts_val:
                candidates.append(ts_val)
        if not candidates and status not in ("QUEUED", "SENT"):
            sent_val = _coerce_timestamp_text(req.get("sent_on"))
            candidates.append(sent_val or "unknown")
        replied.setdefault(lead_id, "")
        for cand in candidates:
            prev = replied[lead_id]
            if not prev or _reply_priority_key(cand) < _reply_priority_key(prev):
                replied[lead_id] = cand
    return replied


def is_reply_before_seal(reply_ts: str, seal_ts: str) -> bool:
    """Return True if a reply timestamp/date is not proved strictly after the seal timestamp.

    Compares exact UTC bounds for RFC 3339 / ISO-8601 zoned timestamps (Z or ±HH:MM[:SS], with
    optional fractional seconds) and UTC date-only strings (YYYY-MM-DD). Unknown, malformed, or
    naive (no-zone) datetime strings fail closed (return True -> post-access).
    """
    reply_clean = _coerce_timestamp_text(reply_ts)
    if not reply_clean:
        return False
    r_bounds = _parse_utc_bounds(reply_clean)
    if r_bounds is None:
        return True  # Fail closed: unknown, malformed, or no-zone datetime treated as pre-seal (post-access).
    s_bounds = _parse_utc_bounds(_coerce_timestamp_text(seal_ts))
    if s_bounds is None:
        return True  # Fail closed: cannot prove reply postdates an invalid or no-zone seal timestamp.
    r_lo, _, _ = r_bounds
    _, s_hi, s_end_inc = s_bounds
    return r_lo <= s_hi if s_end_inc else r_lo < s_hi


def _valid_seal_time(value: Any) -> bool:
    if not isinstance(value, str) or value != value.strip():
        return False
    bounds = _parse_utc_bounds(value)
    return bounds is not None and bounds[2]  # An instant, unlike a date-only reply.


def commitment_error(body: dict[str, Any], witness: str | None = None) -> str | None:
    """Check a declared commitment, including when the body and root were resealed together."""
    commitment = body.get("commitment")
    if not isinstance(commitment, dict):
        return "commitment must be an object"
    status = commitment.get("witness_status")
    if witness is not None and status != witness:
        return "commitment.witness_status mismatch"
    if status not in ("unwitnessed", "external_timestamp"):
        return "invalid commitment.witness_status"
    mode = commitment.get("mode")
    if mode not in ("PreAccessRegistration", "ExternalTimeWitness", "BlindedHoldout"):
        return "invalid commitment.mode"
    if mode == "ExternalTimeWitness" and status != "external_timestamp":
        return "commitment.mode ExternalTimeWitness requires an external_timestamp witness"
    if commitment.get("requests_status_at_forecast") not in ("QUEUED", "SENT"):
        return "commitment.requests_status_at_forecast must be QUEUED or SENT"
    if commitment.get("label") != UNWITNESSED_LABEL:
        return "unexpected commitment.label"
    if set(commitment) != {"mode", "witness_status", "requests_status_at_forecast", "label"}:
        return "unexpected commitment fields"
    return None


def forecast_slot_error(rows: list[dict[str, Any]]) -> str | None:
    """Require visible identities, one lead per entry and only one file for each arm."""
    leads: dict[str, str] = {}
    files: dict[tuple[str, str], str] = {}
    for row in rows:
        entry, arm, lead = row["entry_id"], row["arm"], row["lead_id"]
        if label_error(row.get("family")):
            return f"invalid family for {row['file']}"
        if label_error(entry):
            return f"invalid entry_id for {row['file']}"
        if arm not in ("model", "NULL-0", "NULL-1"):
            return f"invalid arm for {row['file']}"
        if leads.setdefault(entry, lead) != lead:
            return f"conflicting leads for entry {entry!r}: {leads[entry]} and {lead}"
        key = (entry, arm)
        if key in files:
            return f"duplicate arm {arm} for entry {entry!r}: {files[key]} and {row['file']}"
        files[key] = row["file"]
    return None


def build_seal(
    forecasts_dir: Path = FORECASTS_DIR,
    requests_path: Path = REQUESTS_PATH,
    seal_ts: str | None = None,
    witness_status: str = "unwitnessed",
    commit_id: str | None = None,
) -> dict[str, Any]:
    ts = seal_ts if seal_ts is not None else dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    if not _valid_seal_time(ts):
        raise ValueError("sealed_at must be a zoned instant")
    if witness_status != "unwitnessed":
        raise ValueError("FW-78.03 requires witness_status = unwitnessed")
    request_bytes = requests_path.read_bytes()
    replied = parse_reply_dates(tomllib.loads(request_bytes.decode("utf-8")))
    req_digest = b3_bytes(request_bytes)

    rows: list[dict[str, Any]] = []
    for path in sorted(forecasts_dir.glob("*.json")):
        raw = path.read_bytes()
        body = json.loads(raw.decode("utf-8"))
        if error := resolution_error(body) or prediction_error(body) or commitment_error(body, witness_status):
            raise ValueError(f"{error} for {path.name}")
        lead_id = body["resolution"]["lead_id"]
        if lead_id not in replied:
            raise ValueError(f"{path.name}: no request for lead_id {lead_id!r}")
        digest = b3_bytes(raw)
        reply_ts = replied[lead_id]
        if reply_ts and is_reply_before_seal(reply_ts, ts):
            status = "post-access"
            excluded = True
        else:
            status = "pre-access"
            excluded = False
        rows.append(
            {
                "file": path.name,
                "blake3": digest,
                "family": body.get("family"),
                "lead_id": lead_id,
                "entry_id": body.get("entry_id"),
                "arm": body.get("arm"),
                "status": status,
                "excluded_from_sealed_scoring": excluded,
            }
        )
    if error := forecast_slot_error(rows):
        raise ValueError(error)

    rows.sort(key=lambda r: r["file"])
    root = compute_root_digest(rows)
    return {
        "schema": "fchem.fw78-forecast-seal.v1",
        "bead": "FW-78.03",
        "sealed_at": ts,
        "commit_id": commit_id or git_rev(),
        "witness_status": witness_status,
        "label": UNWITNESSED_LABEL,
        "requests_log_digest": req_digest,
        "body_count": len(rows),
        "post_access_count": sum(1 for r in rows if r["status"] == "post-access"),
        "root_digest": root,
        "row": rows,
    }


def render_seal_toml(doc: dict[str, Any]) -> str:
    def q(s: str) -> str:
        return json.dumps(s, ensure_ascii=False)

    lines = [
        "# FW-78.03: Content-hash seal of canonical FW-78.02 forecast bodies.",
        "# Label: Estimated, sealed-scored (unwitnessed) (§27.3, UA-16).",
        f"schema = {q(doc['schema'])}",
        f"bead = {q(doc['bead'])}",
        f"sealed_at = {q(doc['sealed_at'])}",
        f"commit_id = {q(doc['commit_id'])}",
        f"witness_status = {q(doc['witness_status'])}",
        f"label = {q(doc['label'])}",
        f"requests_log_digest = {q(doc['requests_log_digest'])}",
        f"body_count = {doc['body_count']}",
        f"post_access_count = {doc['post_access_count']}",
        f"root_digest = {q(doc['root_digest'])}",
        "",
    ]
    for r in doc["row"]:
        lines.extend(
            [
                "[[row]]",
                f"file = {q(r['file'])}",
                f"blake3 = {q(r['blake3'])}",
                f"family = {q(r['family'])}",
                f"lead_id = {q(r['lead_id'])}",
                f"entry_id = {q(r['entry_id'])}",
                f"arm = {q(r['arm'])}",
                f"status = {q(r['status'])}",
                f"excluded_from_sealed_scoring = {'true' if r['excluded_from_sealed_scoring'] else 'false'}",
                "",
            ]
        )
    return "\n".join(lines)


def verify_seal(
    seal_doc: dict[str, Any],
    forecasts_dir: Path = FORECASTS_DIR,
    requests_path: Path = REQUESTS_PATH,
) -> list[str]:
    """Recompute every file digest, root digest, and post-access status. Returns error list."""
    errors: list[str] = []
    if seal_doc.get("schema") != "fchem.fw78-forecast-seal.v1":
        errors.append(f"unexpected seal schema: {seal_doc.get('schema')!r}")

    seal_ts = seal_doc.get("sealed_at")
    if not _valid_seal_time(seal_ts):
        errors.append("sealed_at must be a zoned instant")
    if seal_doc.get("witness_status") != "unwitnessed":
        errors.append("FW-78.03 requires witness_status = unwitnessed")
    if seal_doc.get("label") != UNWITNESSED_LABEL:
        errors.append(f"label must be {UNWITNESSED_LABEL!r}")

    rows = seal_doc.get("row")
    if not isinstance(rows, list) or not rows:
        return errors + ["seal has no [[row]] entries"]
    for index, row in enumerate(rows):
        if not isinstance(row, dict):
            return errors + [f"row {index} must be a table"]
        for field in ("file", "blake3", "family", "lead_id", "entry_id", "arm", "status"):
            if not isinstance(row.get(field), str) or not row[field].strip():
                return errors + [f"row {index} needs a nonempty {field}"]
        if not valid_lead_id(row["lead_id"]):
            return errors + [f"row {index} has invalid lead_id"]
    if error := forecast_slot_error(rows):
        return errors + [error]

    try:
        with requests_path.open("rb") as fh:
            replied = parse_reply_dates(tomllib.load(fh))
    except ValueError as error:
        return errors + [str(error)]
    post_access = 0

    disk_files = sorted(p.name for p in forecasts_dir.glob("*.json"))
    sealed_files = sorted(r["file"] for r in rows)
    if disk_files != sealed_files:
        errors.append(
            f"file list mismatch: on_disk={len(disk_files)} vs sealed={len(sealed_files)}"
        )
        return errors

    for r in rows:
        fpath = forecasts_dir / r["file"]
        if not fpath.is_file():
            errors.append(f"sealed file missing on disk: {r['file']}")
            continue
        raw = fpath.read_bytes()
        actual_b3 = b3_bytes(raw)
        if actual_b3 != r["blake3"]:
            errors.append(
                f"digest mismatch for {r['file']}: expected {r['blake3']}, got {actual_b3}"
            )
            continue
        try:
            body = json.loads(raw.decode("utf-8"))
        except ValueError:
            errors.append(f"invalid JSON in {r['file']}")
            continue
        if error := resolution_error(body) or prediction_error(body):
            errors.append(f"{error} for {r['file']}")
            continue
        for field in ("family", "entry_id", "arm"):
            if body.get(field) != r[field]:
                errors.append(f"{field} mismatch for {r['file']}")
        if error := commitment_error(body, seal_doc.get("witness_status", "")):
            errors.append(f"{error} for {r['file']}")
        lead_id = body["resolution"].get("lead_id")
        if lead_id != r["lead_id"]:
            errors.append(f"lead_id mismatch for {r['file']}")
            continue

        if lead_id not in replied:
            errors.append(f"{r['file']}: no request for lead_id {lead_id!r}")
            continue
        reply_ts = replied[lead_id]
        expected_status = (
            "post-access" if (reply_ts and is_reply_before_seal(reply_ts, seal_ts)) else "pre-access"
        )
        if r["status"] != expected_status:
            errors.append(
                f"{r['file']}: status is {r['status']!r}, expected {expected_status!r} given requests.toml"
            )
        excluded = expected_status == "post-access"
        post_access += int(excluded)
        if r.get("excluded_from_sealed_scoring") is not excluded:
            errors.append(f"{r['file']}: expected excluded_from_sealed_scoring = {excluded} for {expected_status}")

    expected_root = compute_root_digest(rows)
    if seal_doc.get("root_digest") != expected_root:
        errors.append(
            f"root_digest mismatch: expected {expected_root}, recorded {seal_doc.get('root_digest')}"
        )
    for field, count in (("body_count", len(rows)), ("post_access_count", post_access)):
        if type(seal_doc.get(field)) is not int or seal_doc[field] != count:
            errors.append(f"{field} mismatch: {seal_doc.get(field)!r} != {count}")

    return errors


def emit_seal_log(seal_doc: dict[str, Any], seal_path: Path, log_path: Path) -> None:
    t0 = time.perf_counter_ns()
    seal_b3 = b3_file(seal_path)
    elapsed_ms = max(1, (time.perf_counter_ns() - t0) // 1_000_000)
    ts = dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    row = {
        "run": f"fw78-03-seal-{ts}",
        "ts": ts,
        "git_rev": seal_doc["commit_id"],
        "bead": "BD-561",
        "fw_bead": "FW-78.03",
        "stage": "FW-78.03/seal",
        "crate": None,
        "journey": None,
        "colour": None,
        "policy": None,
        "grants": [],
        "refusal": None,
        "budget": {"cores": 1, "rss_mib": 256, "wall_s": 60},
        "elapsed_ms": elapsed_ms,
        "inputs": {
            "seal_manifest": seal_b3,
            "root_digest": seal_doc["root_digest"],
            "requests_log": seal_doc["requests_log_digest"],
        },
        "outcome": "PASS",
        "body_count": seal_doc["body_count"],
        "post_access_count": seal_doc["post_access_count"],
        "witness_status": seal_doc["witness_status"],
        "sealed_at": seal_doc["sealed_at"],
    }
    log_path.write_text(json.dumps(row, sort_keys=True) + "\n", encoding="utf-8")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="cmd", required=True)
    p_gen = sub.add_parser("generate")
    p_gen.add_argument("--forecasts-dir", type=Path, default=FORECASTS_DIR)
    p_gen.add_argument("--requests", type=Path, default=REQUESTS_PATH)
    p_gen.add_argument("--out", type=Path, default=SEAL_PATH)
    p_gen.add_argument("--log", type=Path, default=SEAL_LOG_PATH)
    p_gen.add_argument("--witness-status", choices=("unwitnessed",), default="unwitnessed")

    p_ver = sub.add_parser("verify")
    p_ver.add_argument("--seal", type=Path, default=SEAL_PATH)
    p_ver.add_argument("--forecasts-dir", type=Path, default=FORECASTS_DIR)
    p_ver.add_argument("--requests", type=Path, default=REQUESTS_PATH)

    args = parser.parse_args()
    if args.cmd == "generate":
        try:
            doc = build_seal(args.forecasts_dir, args.requests, witness_status=args.witness_status)
        except ValueError as error:
            print(f"FAIL: {error}")
            return 1
        args.out.write_text(render_seal_toml(doc), encoding="utf-8")
        emit_seal_log(doc, args.out, args.log)
        print(f"SEALED {doc['body_count']} bodies -> root={doc['root_digest']} witness={doc['witness_status']}")
        return 0
    if args.cmd == "verify":
        with args.seal.open("rb") as fh:
            doc = tomllib.load(fh)
        errs = verify_seal(doc, args.forecasts_dir, args.requests)
        if errs:
            for e in errs:
                print(f"FAIL: {e}")
            return 1
        print(f"VERIFIED {doc['body_count']} bodies root={doc['root_digest']} witness={doc['witness_status']}")
        return 0
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
