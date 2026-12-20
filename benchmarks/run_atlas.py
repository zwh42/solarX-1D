"""Serialization and external irradiance conventions for study runs."""

import json


def metrics(m):
    # Efficiency on power before film or front-reflection losses. No rescaling
    # of voltage, current, or the internal terminal FF.
    if m and m["pce_pct"] is not None:
        m["pce_pct"] = m["pmax_mw_cm2"] * 1000 / 1000
    return m


def dump(path, value):
    path.write_text(
        json.dumps(value, ensure_ascii=False, allow_nan=False), encoding="utf8"
    )
