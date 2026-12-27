"""Journey evidence checks shared by CLI replay, the CLI / xtask comparison and the M0 exit reader.

Check log bindings against the original receipt. Validate resource counters on fresh
receipts before masking host readings. Historical baselines can lack these counters.
"""
from datetime import datetime
import re

# runner::runtime_profile opens RuntimeProfile::m0 before any stages. ProfileReservations::open
# registers the current thread, no blocking pool, two control tasks and both capture buffers.
WORKERS = 1
CONTROL_TASKS = 2
RETAINED_BYTES = (1 << 20) + (64 << 10)


def uint(number):
    if type(number) is not int or not 0 <= number < 2**64:
        raise ValueError("invalid resource counter")
    return number


def check_log_bindings(receipt, lines, receipt_digest):
    """Bind an entry::execute log before masking. The caller hashes the exact emitted receipt bytes."""
    try:
        _check_log(receipt, lines, receipt_digest)
    except (KeyError, TypeError, ValueError, IndexError, AttributeError) as error:
        raise ValueError(f"invalid journey log: {error}") from error


def _check_log(receipt, lines, receipt_digest):
    stages = receipt["stages"]
    if (not isinstance(stages, list) or not stages or not isinstance(lines, list)
            or len(lines) != 2 + 3 * len(stages)):
        raise ValueError("expected a header, one result/reach/no-stub triple per stage and a receipt")
    journey, revision, profile = receipt["journey"], receipt["git_rev"], receipt["profile"]
    run = lines[0]["run"]
    spec = "b3:" + receipt["spec_hash"]
    verdict = receipt["verdict"]["colour"]
    if (not journey.strip() or not re.fullmatch(r"[0-9a-f]{40}|unrecorded", revision)
            or not re.fullmatch(r"[^\s\x00-\x1f\x7f]+", run)
            or not all(re.fullmatch("b3:[0-9a-f]{64}", d) for d in (spec, receipt_digest))
            or (profile is not None and not profile.strip()) or verdict not in ("green", "neither", "red")):
        raise ValueError("invalid run identity, address or verdict")
    common = dict(journey=journey, git_rev=revision, run=run)
    ends = dict(**common, profile=profile, outcome="Evaluated")
    _log_row(lines[0], "spec-hash", {"spec_hash": spec}, **ends)
    _log_row(lines[-1], "receipt", {"spec_hash": spec, "receipt": receipt_digest}, verdict=verdict, **ends)

    exercised = receipt["crates_exercised"]
    if not isinstance(exercised, list) or not all(isinstance(c, str) for c in exercised):
        raise ValueError("invalid crates_exercised")
    exercised = set(exercised)
    seen = set()
    for i, stage in enumerate(stages):
        name = stage["name"]
        if (not name.strip() or name in seen or name in ("spec-hash", "receipt")
                or name.startswith(("reach/", "no-stub/"))):
            raise ValueError(f"invalid or duplicate stage {name}")
        seen.add(name)
        row, reach, stub = lines[1 + 3 * i:4 + 3 * i]
        # Rust recomputes the debug representation of StageRecord. Here we can independently
        # check that all three rows refer to the same stage and agree with the receipt.
        digest = row["inputs"]["stage_record"]
        if not re.fullmatch("b3:[0-9a-f]{64}", digest):
            raise ValueError(f"invalid stage record for {name}")
        kind = stage["outcome"]["kind"]
        code = stage["outcome"].get("code")
        decision = stage["verdict"]["colour"]
        if (kind not in ("Evaluated", "Refused", "Indeterminate", "Absent", "Failed")
                or decision not in ("green", "neither", "red")
                or (kind == "Refused") != (code is not None)
                or code is not None and not re.fullmatch(r"FCHEM-[A-Z0-9]+(?:-[A-Z0-9]+)+", code)):
            raise ValueError(f"invalid stage outcome for {name}")
        _log_row(row, name, dict(spec_hash=spec, stage_record=digest), **common,
                 crate=stage["owner_crate"], outcome=kind, refusal=code, colour=stage["claim_colour"],
                 policy=stage["admission_policy"], verdict=decision, attempts=uint(stage["attempts"]))

        # Count repeated uses, exactly as in entry::execute, not distinct crates.
        used = stage["consumed"]
        if not isinstance(used, list) or not all(isinstance(op["crate"], str) for op in used):
            raise ValueError(f"invalid consumed operations for {name}")
        counted = sum(op["crate"] in exercised for op in used)
        control = dict(git_rev=revision, run=run, journey=None, journey_id=journey)
        _log_row(reach, "reach/" + name, dict(stage_record=digest), **control,
                 outcome="PASS", consumed=len(used), counted=counted)
        result = "Unavailable" if kind in ("Absent", "Failed") else "PASS"
        if result == "PASS" and stub["outcome"] == "FAIL" and decision == verdict == "red":
            result = "FAIL"
        _log_row(stub, "no-stub/" + name, dict(stage_record=digest), **control, outcome=result)


def _log_row(row, name, inputs, *, crate="fchem-vv", refusal=None, colour=None, policy=None, **fields):
    """The runner emits no grants. A missing null field differs from an explicit null."""
    expected = dict(stage=name, crate=crate, inputs=inputs, refusal=refusal, colour=colour, policy=policy,
                    grants=[], **fields)
    for key, value in expected.items():
        if key not in row or type(row[key]) is not type(value) or row[key] != value:
            raise ValueError(f"{name} differs at {key}")
    for key in ("journey_id", "profile", "attempts", "consumed", "counted", "verdict"):
        if key in row and key not in expected:
            raise ValueError(f"unexpected {key} at {name}")
    if (not re.fullmatch(r"BD-[0-9]+(?:\.[0-9]+)?", row["bead"])
            or not re.fullmatch(r"[a-z][a-z0-9_-]*", crate)
            or colour is not None and not re.fullmatch(r"Verified|Estimated|Validated(?:\(.+\))?", colour)
            or policy is not None and not re.fullmatch(r"b3:[0-9a-f]{64}", policy)):
        raise ValueError(f"invalid bead, crate or claim at {name}")
    stamp = row["ts"]
    if not re.fullmatch(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d+)?(?:Z|[+-]\d\d:\d\d)", stamp):
        raise ValueError(f"invalid timestamp at {name}")
    datetime.fromisoformat(stamp.replace("Z", "+00:00"))
    uint(row["elapsed_ms"])
    budget = row["budget"]
    if (not 1 <= uint(budget["cores"]) <= 8
            or any(type(budget[k]) not in (int, float) or not 0 <= budget[k] <= cap
                   for k, cap in (("wall_s", 3600), ("rss_mib", 16384)))):
        raise ValueError(f"invalid budget at {name}")


def check_resources(receipt):
    """Reconcile the journey runner's counters before excluding observations from repeat comparison (BD-075.07)."""
    budget = receipt["budget_used"]
    resources = receipt["resources"]
    contract = resources["contract"]
    caps = contract["caps"]
    spec = receipt["spec_hash"]
    if (not re.fullmatch("[0-9a-f]{64}", spec) or contract["lineage"] != "b3:" + spec
            or uint(contract["tick_nanos"]) != 1_000_000 or budget["retries_charged"] is not True
            or uint(caps["wall_ticks"]) != 1000 * uint(budget["total_wall_s"])
            or not 0 < caps["wall_ticks"] <= 3_600_000 or not 0 < uint(caps["cores"]) <= 8
            or not 0 < uint(caps["mem_bytes"]) <= 16 * 2**30):
        raise ValueError("journey resource contract disagrees with the lineage, clock or budget")
    check_charges(resources, caps)
    check_attempts(receipt, resources, budget, caps)


def check_charges(resources, caps):
    units = dict(elapsed_wall="ticks", cpu_seconds="cpu_ticks", cpu_entitlement="cores", cpu_bandwidth="cpu_ticks",
                 threads="threads", logical_partitions="partitions", processes="processes", kernel_tasks="tasks",
                 charged_memory="bytes", storage_bytes="bytes", campaign_budget="units")
    limits = dict(elapsed_wall=caps["wall_ticks"], cpu_entitlement=caps["cores"], threads=caps["cores"],
                  charged_memory=caps["mem_bytes"])
    charges = resources["charges"]
    if not isinstance(charges, dict):
        raise ValueError("resources.charges must list the journey currencies")
    if charges.keys() != units.keys():
        missing = sorted(units.keys() - charges.keys())
        extra = sorted(charges.keys() - units.keys())
        raise ValueError(f"journey currencies changed (missing {missing}, extra {extra})")
    if resources["unmetered"] != ["cpu_bandwidth", "logical_partitions", "storage_bytes"]:
        raise ValueError("journey unmetered fields changed")
    for name, charge in charges.items():
        if not isinstance(charge, dict) or "value" not in charge:
            raise ValueError(f"no charge for {name}")
        value = uint(charge["value"])
        limit = limits.get(name)
        if (charge["unit"] != units[name] or charge["breach"] is not None or charge["period_ticks"] is not None
                or charge["cap"] != limit or (limit is not None and value > uint(charge["cap"]))
                or (name in resources["unmetered"] and value)):
            raise ValueError(f"invalid journey charge for {name}")
        estimate = uint(charge["estimated"])
        if estimate > value or (estimate and name not in ("cpu_seconds", "charged_memory")):
            raise ValueError(f"invalid journey estimate for {name}")
        cooperative = name in ("elapsed_wall", "cpu_entitlement", "threads", "campaign_budget")
        if charge["enforcement"] != ("cooperative" if cooperative else "not-enforced"):
            raise ValueError(f"unexpected journey enforcement for {name}")
        if name != "cpu_seconds" and (charge["source"] != "declared" or charge["diagnostic"] is not False):
            raise ValueError(f"invalid journey source for {name}")


def check_attempts(receipt, resources, budget, caps):
    charges = resources["charges"]
    attempts = resources["attempts"]
    if (not isinstance(attempts, list) or len(attempts) != uint(budget["attempts"])
            or charges["campaign_budget"]["value"] != len(attempts)):
        raise ValueError("every journey attempt must consume one campaign unit")
    # The runner settles stages in order. Start ticks round down and end ticks
    # round up. Charge each stage only the new portion of the interval union.
    if not isinstance(receipt["stages"], list) or not receipt["stages"]:
        raise ValueError("missing journey stages")
    names = set()
    reserved = RETAINED_BYTES
    offset = wall = last_start = last_end = cpu = estimated = last_id = entitlement = 0
    for stage in receipt["stages"]:
        if not isinstance(stage["name"], str) or not stage["name"] or stage["name"] in names:
            raise ValueError("missing or repeated journey stage name")
        names.add(stage["name"])
        count = uint(stage["attempts"])
        before = wall
        if offset + count > len(attempts):
            raise ValueError("missing journey attempt")
        for i in range(count):
            attempt = attempts[offset]
            identity = uint(attempt["id"])
            if (identity <= last_id or attempt["stage"] != stage["name"]
                    or attempt["kind"] != ("retry" if i else "first")
                    or attempt["outcome"] not in ("completed", "failed", "refused", "cancelled")
                    or (i and attempts[offset - 1]["outcome"] != "failed")):
                raise ValueError("invalid journey attempt or retry")
            last_id = identity
            offset += 1
            start, end = map(uint, attempt["interval"])
            if (start < last_start or end < max(start, last_end) or attempt["basis"] != "Observed"
                    or attempt["overrun_ticks"] is not None):
                raise ValueError("invalid journey attempt interval")
            wall += end - max(last_end, start)
            last_start, last_end = start, end
            if attempt["rss_peak_diag"] is not None:
                uint(attempt["rss_peak_diag"])
            # In-process journeys reserve memory. A diagnostic RSS reading is never a group charge.
            if (attempt["memory_estimated"] is not True or uint(attempt["charged_memory"]) > caps["mem_bytes"]
                    or attempt["mechanism"] != "cooperative" or uint(attempt["processes"]) != 1):
                raise ValueError("unexpected accounting for an in-process journey")
            reserved = max(reserved, attempt["charged_memory"])
            ticks = uint(attempt["cpu_ticks"])
            cpu += ticks
            if type(attempt["cpu_estimated"]) is not bool or not 0 < uint(attempt["cores"]) <= caps["cores"]:
                raise ValueError("invalid journey CPU observation")
            # Each top-level grant ends before the next attempt, even where their rounded ticks overlap.
            entitlement = max(entitlement, attempt["cores"])
            if attempt["cpu_estimated"]:
                if ticks != attempt["cores"] * (end - start):
                    raise ValueError("incorrect CPU estimate for an unobserved attempt")
                estimated += ticks
        if uint(stage["charged_ms"]) != wall - before:
            raise ValueError("journey stage charge disagrees with attempt intervals")
    # The current runner samples /proc/self or estimates. Neither is an OS boundary.
    sampled = any(not attempt["cpu_estimated"] for attempt in attempts)
    if (charges["cpu_seconds"]["source"] != ("linux-proc-self" if sampled else "declared")
            or charges["cpu_seconds"]["diagnostic"] is not sampled):
        raise ValueError("invalid journey CPU provenance")
    if uint(budget["wall_ms"]) != wall:
        raise ValueError(f"journey totals disagree: budget_used.wall_ms is {budget['wall_ms']}, but the attempts cover {wall} ms")
    if charges["elapsed_wall"]["value"] != wall:
        raise ValueError(f"journey totals disagree: elapsed_wall is {charges['elapsed_wall']['value']}, but the attempts cover {wall} ms")
    if (offset != len(attempts) or charges["cpu_entitlement"]["value"] != entitlement or charges["threads"]["value"] != WORKERS
            or charges["kernel_tasks"]["value"] != WORKERS + CONTROL_TASKS
            or charges["cpu_seconds"]["value"] != cpu or charges["processes"]["value"] != int(bool(attempts))
            or charges["cpu_seconds"]["estimated"] != estimated
            or charges["charged_memory"]["value"] != reserved or charges["charged_memory"]["estimated"] != reserved):
        raise ValueError("journey resource totals disagree with attempts")


def mask_observations(receipt, marker):
    """Modify a comparison copy only. Retain caps, origins, enforcement, retry history and all model outputs."""
    receipt["budget_used"]["wall_ms"] = marker
    for stage in receipt["stages"]:
        stage["charged_ms"] = marker
    if "resources" not in receipt:
        return
    resources = receipt["resources"]
    for attempt in resources["attempts"]:
        attempt["interval"] = marker
        attempt["cpu_ticks"] = marker
        if attempt["rss_peak_diag"] is not None:
            attempt["rss_peak_diag"] = marker
    resources["charges"]["elapsed_wall"]["value"] = marker
    charges = resources["charges"]["cpu_seconds"]
    charges["value"] = charges["estimated"] = marker
