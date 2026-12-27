"""Dependency-free field checks for the frozen FW-51 and FW-53 fixtures.

Only the shape and scalar constraints in these schemas are handled here.
Verb payloads can switch between object layouts with if/then/else.
The callers own FW-51's allOf and scientific checks.
"""
import json
import math
import re


def load_json(path):
    return parse_json(path.read_text(encoding="utf-8"), path.name)


def parse_json(text, source):
    """Use the same finite-number and unique-key rules for fixtures and streams."""
    def unique(pairs):
        result = {}
        for key, value in pairs:
            if key in result:
                raise ValueError(f"duplicate JSON key {key!r} in {source}")
            result[key] = value
        return result

    def finite(token):
        value = float(token)
        if not math.isfinite(value):
            raise ValueError(f"non-finite JSON number in {source}")
        return value

    return json.loads(text, object_pairs_hook=unique, parse_float=finite, parse_constant=finite)


def number(value):
    # Python booleans are integers. JSON booleans are never measurements.
    return type(value) is int or (type(value) is float and math.isfinite(value))


def field_errors(schema, value, path):
    """Yield errors at the offending fields without dereferencing malformed children."""
    if schema is True:
        return
    if schema is False:
        yield f"{path} is not allowed"
        return
    if "not" in schema and not any(field_errors(schema["not"], value, path)):
        yield f"{path} has a forbidden combination of fields"
    if "const" in schema:
        expected = schema["const"]
        if type(value) is not type(expected) or value != expected:
            yield f"{path} must equal {expected!r}"
    if "enum" in schema:
        if value not in schema["enum"]:
            yield f"{path} must be one of {schema['enum']}"
    if "anyOf" in schema:
        # One kind has to fit. The nearest one says what is wrong.
        yield from min((list(field_errors(kind, value, path)) for kind in schema["anyOf"]), key=len)
    # Selectors often specify only required/properties or items. The
    # enclosing layout checks the type, the selector adds constraints.
    types = schema.get("type", ())
    if isinstance(types, str):
        types = [types]
    if value is None and "null" in types:
        return
    if types and not any({
        "string": isinstance(value, str), "boolean": isinstance(value, bool),
        "array": isinstance(value, list), "object": isinstance(value, dict),
        "number": number(value), "integer": type(value) is int, "null": False,
    }[t] for t in types):
        yield f"{path} must have type {types}"
        return

    if "if" in schema:
        branch = "else" if any(field_errors(schema["if"], value, path)) else "then"
        if branch in schema:
            yield from field_errors(schema[branch], value, path)
    if isinstance(value, dict):
        if len(value) < schema.get("minProperties", 0):
            yield f"{path} has too few entries"
        for key in schema.get("required", ()):
            if key not in value:
                yield f"{path} missing {key!r}"
        fields = schema.get("properties", {})
        for key, child in value.items():
            rule = fields.get(key, schema.get("additionalProperties", True))
            if rule is False:
                yield f"{path} unexpected field {key!r}"
            elif rule is not True:
                yield from field_errors(rule, child, f"{path}.{key}")
    elif isinstance(value, list):
        if not schema.get("minItems", 0) <= len(value) <= schema.get("maxItems", len(value)):
            yield f"{path} has invalid length {len(value)}"
        if "items" in schema:
            for index, child in enumerate(value):
                yield from field_errors(schema["items"], child, f"{path}[{index}]")
    elif isinstance(value, str):
        if len(value) < schema.get("minLength", 0):
            yield f"{path} is too short"
        if "pattern" in schema and not re.fullmatch(schema["pattern"], value):
            yield f"{path} has invalid format"
    elif number(value):
        if (value < schema.get("minimum", value) or value > schema.get("maximum", value)
                or ("exclusiveMinimum" in schema and value <= schema["exclusiveMinimum"])
                or ("exclusiveMaximum" in schema and value >= schema["exclusiveMaximum"])):
            yield f"{path} outside allowed range"
