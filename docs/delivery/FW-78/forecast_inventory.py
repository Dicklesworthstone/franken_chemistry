"""FW-78 quantity identities shared by the inventory checks and comparison register."""

from __future__ import annotations

import re
from typing import Any

from seal import valid_lead_id, validate_unit_label

VALID_TARGET_CLASSES = frozenset({"IndependentEndpoint", "IndirectUnderModel"})
# Explicit method-axis tokens permitted in method_key (mirrors §8 / property_keys.toml / BD-561).
RECOGNIZED_METHOD_AXES = frozenset(
    {
        "dsc",
        "dma",
        "tma",
        "ftir",
        "solvent_extraction",
        "swelling",
        "flory_rehner",
        "gravimetric",
        "astm_d1621",
        "iso815_1",
        "iso7214",
        "iso1856",
        "astm_d3574_d",
        "iso8301",
        "sem",
        "heat_flux",
        "kd2pro",
        "tps",
        "reactivity",
        "thermocouple",
        "rheometer",
        "uniaxial_foam",
        "substrate_pull",
    }
)
# Bare / method-stripped keys that MUST be rejected even if non-empty.
FORBIDDEN_BARE_KEYS = frozenset(
    {
        "tg",
        "glass_transition_temperature",
        "e_prime",
        "storage_modulus",
        "loss_modulus",
        "loss_tangent",
        "tan_delta",
        "sol_fraction",
        "crosslink_density",
        "crosslink_density_effective",
        "nu_e",
        "ftir",
        "density",
        "bulk_density",
        "compressive_stress",
        "compressive_modulus",
        "compression",
        "cell_size",
        "latent_heat_fusion",
        "enthalpy",
        "melting_onset_temperature",
        "melting_point",
        "thermal_conductivity",
        "effective_k",
        "k",
        "start_time",
        "rise_time",
        "max_exotherm_temp",
        "viscosity",
        "tensile_strength",
        "adhesion_strength",
    }
)
SNAKE_CASE_RE = re.compile(r"^[a-z][a-z0-9_]*$")


def method_key_has_axis(method_key: str, declared_axis: str | None = None) -> tuple[bool, str]:
    """Check that method_key is valid snake_case and embeds a recognized method axis."""
    if not isinstance(method_key, str) or not method_key.strip():
        return False, "method_key is missing or blank"
    if method_key.startswith("fchem_") or method_key.startswith("varnish_"):
        return False, f"method_key '{method_key}' uses forbidden prefix (§8.1)"
    if not SNAKE_CASE_RE.fullmatch(method_key):
        return False, f"method_key '{method_key}' must be snake_case"
    if method_key in FORBIDDEN_BARE_KEYS:
        return False, f"method_key '{method_key}' lacks a method axis (bare property key)"

    matched_axes = [
        ax
        for ax in RECOGNIZED_METHOD_AXES
        if method_key == ax
        or method_key.endswith("_" + ax)
        or ("_" + ax + "_") in method_key
        or method_key.startswith(ax + "_")
    ]
    if not matched_axes:
        return (
            False,
            f"method_key '{method_key}' does not embed any recognized method axis",
        )
    # Reject a key consisting ONLY of a method axis with no quantity name.
    if method_key in RECOGNIZED_METHOD_AXES:
        return False, f"method_key '{method_key}' names only a method axis without a quantity"
    if declared_axis is not None:
        if not isinstance(declared_axis, str) or declared_axis not in RECOGNIZED_METHOD_AXES:
            return False, f"declared method_axis '{declared_axis}' is not recognized"
        if declared_axis not in matched_axes:
            return (
                False,
                f"method_key '{method_key}' does not embed declared method_axis '{declared_axis}'",
            )
    return True, ""


def index_quantities(inventory: dict[str, Any]) -> dict[str, dict[str, Any]]:
    """Index once, before a repeat can spend the same forecast pair twice."""
    entries = inventory.get("entry")
    leads = inventory.get("leads")
    if not isinstance(entries, list) or not entries or not isinstance(leads, dict):
        raise ValueError("inventory requires quantities and leads")
    index = {}
    for entry in entries:
        eid = entry.get("entry_id") if isinstance(entry, dict) else None
        if not valid_lead_id(eid):
            raise ValueError(f"invalid inventory entry_id {eid!r}")
        if eid in index:
            raise ValueError(f"duplicate inventory entry_id {eid!r}")
        lead = entry.get("lead_id")
        if not valid_lead_id(lead) or not isinstance(leads.get(lead), dict):
            raise ValueError(f"{eid}: unknown inventory lead_id {lead!r}")
        _, error = validate_unit_label(entry.get("unit"))
        if error:
            raise ValueError(f"{eid}: invalid inventory unit ({error})")
        target = entry.get("target_class")
        if not isinstance(target, str) or target not in VALID_TARGET_CLASSES:
            raise ValueError(f"{eid}: invalid target_class {target!r}")
        axis = entry.get("method_axis")
        ok, why = method_key_has_axis(entry.get("method_key", ""), axis)
        if not ok or not isinstance(axis, str):
            raise ValueError(f"{eid}: invalid method_key or method_axis ({why or 'missing axis'})")
        index[eid] = entry
    return index


def check_forecast_identity(body: dict[str, Any], entries: dict[str, dict[str, Any]]) -> None:
    """Require a single inventory quantity for every arm, including unpaired arms."""
    eid = body["entry_id"]
    if eid not in entries:
        raise ValueError(f"orphan forecast entry_id {eid!r}")
    entry = entries[eid]
    if entry.get("model") == "none" or entry.get("model_kind") == "none":
        raise ValueError(f"{eid}: sealed forecast for an inventory entry with no model")
    for section, keys in (
        ("resolution", ("lead_id", "method_key", "unit")),
        ("scoring_target", ("method_key", "target_class")),
        ("prediction", ("unit",)),
    ):
        fields = body.get(section)
        for key in keys:
            if not isinstance(fields, dict) or fields.get(key) != entry[key]:
                raise ValueError(f"{eid}: {section}.{key} disagrees with inventory")
