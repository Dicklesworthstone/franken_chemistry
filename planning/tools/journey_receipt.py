"""BD-075.07 checks shared by CLI replay and the CLI / xtask journey comparison.

Validate each fresh receipt before masking any host readings. All numbers here are
run counters. Historical baselines remain the responsibility of the ledger reader.
"""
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
    if (charges.keys() != units.keys()
            or resources["unmetered"] != ["cpu_bandwidth", "logical_partitions", "storage_bytes"]):
        raise ValueError("journey currencies or unmetered fields changed")
    for name, charge in charges.items():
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
    if (offset != len(attempts) or charges["elapsed_wall"]["value"] != wall or uint(budget["wall_ms"]) != wall
            or charges["cpu_entitlement"]["value"] != entitlement or charges["threads"]["value"] != WORKERS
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
