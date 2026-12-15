"""Bounded JSON helpers for local adapters."""
import json

MAX_MESSAGE = 2 * 1024 * 1024

def decode(raw):
    if len(raw) > MAX_MESSAGE:
        raise ValueError("message too large")
    def pairs(items):
        result = {}
        for k, v in items:
            if k in result:
                raise ValueError("duplicate key")
            result[k] = v
        return result
    def invalid(_):
        raise ValueError("nonfinite JSON")
    try:
        return json.loads(raw.decode("utf-8"), object_pairs_hook=pairs, parse_constant=invalid)
    except (UnicodeError, RecursionError, ValueError) as exc:
        raise ValueError("invalid JSON") from exc

def encode(value):
    return json.dumps(value, ensure_ascii=True, separators=(",", ":"), allow_nan=False).encode("utf-8")
