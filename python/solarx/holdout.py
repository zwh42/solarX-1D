"""Separate a prospective, batch-disjoint freeze from later scoring.

Archive the returned digest independently before acquiring labels.
This module provides no timestamp, access control or experimental evidence.
"""

import hashlib
import json
from math import isfinite
from statistics import mean

METRICS = ("voc_v", "jsc_ma_cm2", "ff_pct", "pce_pct")


def _digest(obj):
    text = json.dumps(obj, allow_nan=False, sort_keys=True, separators=(",", ":"))
    return hashlib.sha256(text.encode()).hexdigest()


def _id(x):
    if not isinstance(x, str) or not x.strip() or x != x.strip():
        raise ValueError("expected an explicit trimmed identifier")
    return x


def freeze(samples, *, calibration_batches, revision):
    from . import simulate

    train = sorted({_id(k) for k in calibration_batches})
    rows = {}
    for sample in samples:
        if set(sample) != {"id", "batch", "conditions", "device"}:
            raise ValueError("expected unlabeled device metadata only")
        key = _id(sample["id"])
        batch = _id(sample["batch"])
        if key in rows or batch in train:
            raise ValueError("duplicate specimen or calibration batch leakage")
        row = rows[key] = dict(
            batch=batch,
            conditions=_id(sample["conditions"]),
            input_sha256=_digest(sample["device"]),
        )
        try:
            run = simulate(sample["device"])
            row["digest"] = run["digest"]
            row["predicted"] = {k: run["metrics"][k] for k in METRICS}
        except ValueError as exc:
            row["error"] = str(exc)
    if not rows:
        raise ValueError("empty holdout")
    manifest = dict(revision=_id(revision), calibration_batches=train, rows=rows)
    return manifest, _digest(manifest)


def score(manifest, expected_digest, measurements):
    if _digest(manifest) != expected_digest:
        raise ValueError("frozen predictions changed")
    seen = set()
    residuals = {k: [] for k in METRICS}
    details = {}
    for m in measurements:
        key = _id(m["id"])
        if key in seen or key not in manifest["rows"]:
            raise ValueError("duplicate or unexpected measurement")
        seen.add(key)
        row = manifest["rows"][key]
        if any(m[k] != row[k] for k in ("batch", "conditions")):
            raise ValueError("measurement batch or conditions changed")
        item = details[key] = dict(source=_id(m["source"]), error=row.get("error"))
        values = m["values"]
        if (
            not values
            or not set(values) <= set(METRICS)
            or values.keys() != m["uncertainty"].keys()
        ):
            raise ValueError("supply known metrics and matching uncertainties")
        for k, observed in values.items():
            u = m["uncertainty"][k]
            if (
                not all(type(x) in (int, float) and isfinite(x) for x in (observed, u))
                or u < 0
            ):
                raise ValueError("invalid observation or uncertainty")
            pred = row.get("predicted", {}).get(k)
            diff = None if pred is None else pred - observed
            item[k] = dict(observed=observed, uncertainty=u, delta=diff)
            if diff is not None:
                residuals[k].append(diff)
    if seen != manifest["rows"].keys():
        raise ValueError("missing holdout measurements")
    return dict(
        sha256=expected_digest,
        n=len(seen),
        failures=sum("error" in v for v in manifest["rows"].values()),
        metrics={
            k: dict(
                n=len(v),
                missing=len(seen) - len(v),
                mae=mean(map(abs, v)) if v else None,
            )
            for k, v in residuals.items()
        },
        details=details,
    )
