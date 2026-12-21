"""Opt-in 56-design A/B/C replay with independently supplied study inputs.

The fixed roster is a cohort identifier. It contains no device parameters
or comparison targets. Read g173.md before using this script.
"""

import argparse
from collections import defaultdict
import csv
from hashlib import sha256
import json
import math
from pathlib import Path
from statistics import mean

import numpy as np
import solarx
from g173 import cases, compare, illuminate, inputs
from report import KEYS

EXTRA = (
    "X02-PCBM",
    "X02-TiO2",
    "X02-ZnO",
    "X02-C60",
    "X02-IGZO",
    "X02-WS2",
    "X03-PCBM",
    "X03-TiO2",
    "X03-ZnO",
    "X03-C60",
    "X03-IGZO",
    "X03-WS2",
    "X03-SnO2",
    "X03-CeO2",
    "E01-D-A-200",
    "E01-D-A-165",
    "E01-D-B-200",
    "E01-D-B-165",
    "E01-D-C-200",
    "E01-D-C-165",
    "P06-base",
    "P06-ZnTe",
    "P06-Sb2Te3",
    "P06-As2Te3",
    "P06-Cu2Te",
    "L12-bare",
    "L12-ZnO",
    "L13-bare",
    "L13-ZnO",
    "L13-SnO2",
    "C13-CIGS",
    "P02-CdS",
    "Z23-C3",
    "S22-p15",
    "S22-p17",
    "W22-CdS",
    "W22-TiO2",
    "W22-ZnO",
    "W22-SnO2",
    "W22-SnO2-BSF",
)
CDTE = "8f955418452a2414783287b7067eec685675ea4e3de04a98945d0e2d5cf68612"
WSE2 = "19ebef504f414941bd6f62d2327a72fc423a0fb7547632f8d2c66f9e14db9c60"


def constants(file, digest):
    raw = file.read_bytes()
    if sha256(raw).hexdigest() != digest:
        raise ValueError(f"optical table checksum mismatch for {file}")
    x, n, k = np.loadtxt(raw.decode("utf8").split("data: |")[1].splitlines()).T
    x = x * 1000
    return x, 4 * np.pi * k * 1e7 / x


def expanded(key, device, mode, source, cdte, wse2):
    if key not in EXTRA:
        return illuminate(key, device, mode, source)
    from copy import deepcopy

    d = deepcopy(device)
    active = [i for i, layer in enumerate(d["layers"]) if any(layer["absorption_cm1"])]
    if len(active) != 1 or any(
        layer["generation_cm3_s"] or layer.get("parasitic") for layer in d["layers"]
    ):
        raise ValueError("expect one absorbing layer on the legacy spectrum")
    if d.get("physics") and any(
        d["physics"].get(k) for k in ("coherent", "optics", "transient")
    ):
        raise ValueError("unexpected optics or transient mode")
    if mode == "A":
        return d
    bins = source[0]
    trans = 0.9 if key.startswith("W22") else 1.0
    d["spectrum"] = [dict(b, power_w_m2=b["power_w_m2"] * trans) for b in bins]
    d["source"] = (
        d["source"].split(" · synthetic")[0]
        + " · G173-03 DOE/NLR/ALLIANCE · "
        + mode
        + " · see benchmarks/g173.md"
    )
    x = np.array([b["wavelength_nm"] for b in bins])
    energy = 1239.841984 / x
    for i, layer in enumerate(d["layers"]):
        alpha = np.zeros_like(x)
        if i == active[0]:
            gap = layer["gap_ev"]
            alpha = 1e5 * np.sqrt(np.maximum(energy - gap, 0))
            if mode == "C" and key[:3] in ("P06", "L12", "L13", "W22"):
                w, a = wse2 if key.startswith("W22") else cdte
                mask = (x >= w[0]) & (x <= w[-1])
                alpha[mask] = np.where(
                    energy[mask] >= gap, np.interp(x[mask], w, a), 0.0
                )
        layer["absorption_cm1"] = alpha.tolist()
    return d


def score(rows, labels):
    # Do not read any labels until the solver archive has been written.
    panel = [
        dict(
            case=k,
            mode=m,
            source=s,
            metric=h,
            reference=v,
            prediction=y,
            delta=e,
            error=err,
        )
        for k, m, s, h, v, y, e, err in compare(
            [r for r in rows if r["case"] not in EXTRA]
        )
    ]
    targets = {}
    with labels.open(encoding="utf-8-sig", newline="") as stream:
        labels_list = list(csv.DictReader(stream))
    for r in labels_list:
        key = (r["case"], r["source"], r["metric"])
        if (
            key in targets
            or key[0] not in EXTRA
            or key[1] not in ("SCAPS", "wxAMPS", "Experiment", "AMPS-1D")
            or key[2] not in KEYS
        ):
            raise ValueError(f"invalid label identifier {key}")
        v = float(r["reference"]) if r["reference"] else None
        if v is not None and not math.isfinite(v):
            raise ValueError("nonfinite reference")
        targets[key] = v
    if (
        set(k for k, s, h in targets) != set(EXTRA)
        or len(targets) != 54 * 4
        or len(set((k, s) for k, s, h in targets)) != 54
    ):
        raise ValueError(
            "expect all 54 additional contrasts with four metric rows each"
        )
    for key in EXTRA:
        sources = {s for k, s, h in targets if k == key}
        if key.startswith(("X02", "X03")):
            expected = {"SCAPS"} if key == "X03-CeO2" else {"SCAPS", "wxAMPS"}
        elif key.startswith("C13"):
            expected = {"Experiment", "SCAPS"}
        elif key.startswith("P06"):
            expected = {"AMPS-1D"}
        elif key.startswith(("L12", "L13")) or key.endswith("-165"):
            expected = {"Experiment"}
        else:
            expected = {"SCAPS"}
        if sources != expected:
            raise ValueError(f"unexpected comparison sources for {key}")
    for (k, s, h), v in targets.items():
        missing = (k.startswith("S22") and h != "pce_pct") or (
            k == "C13-CIGS" and s == "Experiment" and h == "pce_pct"
        )
        if missing != (v is None):
            raise ValueError(f"unexpected coverage for {k} {s} {h}")
    for row in rows:
        for (k, s, h), v in targets.items():
            if row["case"] != k:
                continue
            y = row.get("metrics", {}).get(h)
            panel.append(
                dict(
                    case=k,
                    mode=row["mode"],
                    source=s,
                    metric=h,
                    reference=v,
                    prediction=y,
                    delta=y - v if y is not None and v is not None else None,
                    error=row.get("error", ""),
                )
            )
    return panel


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    for k in ["g173", "green", "cdte", "wse2", "devices", "labels", "out"]:
        cli.add_argument(k, type=Path)
    args = cli.parse_args()
    source = inputs(args.g173, args.green)
    cdte = constants(args.cdte, CDTE)
    wse2 = constants(args.wse2, WSE2)
    total = math.fsum(b["power_w_m2"] for b in source[0])
    defaults = {k: d for k, d in cases() if not k.endswith("/finite")}
    rows = []
    for k in [*defaults, *EXTRA]:
        for m in "ABC":
            row = dict(case=k, mode=m)
            rows.append(row)
            try:
                d = (
                    defaults[k]
                    if k in defaults
                    else solarx.load(args.devices / (k + ".json"))
                )
                result = solarx.simulate(expanded(k, d, m, source, cdte, wse2))
                metrics = result["metrics"]
                if metrics["pmax_mw_cm2"] is not None:
                    metrics["pce_pct"] = (
                        metrics["pmax_mw_cm2"] * 1000 / (1000 if m == "A" else total)
                    )
                row.update(
                    metrics=metrics, version=result["version"], digest=result["digest"]
                )
            except (ValueError, OSError) as error:
                row["error"] = str(error)
    args.out.mkdir(parents=True, exist_ok=True)
    (args.out / "predictions.json").write_text(
        json.dumps(rows, indent=2, allow_nan=False), encoding="utf8"
    )
    table = score(rows, args.labels)
    with (args.out / "comparisons.csv").open(
        "w", newline="", encoding="utf8"
    ) as stream:
        writer = csv.DictWriter(stream, fieldnames=list(table[0]))
        writer.writeheader()
        writer.writerows(table)
    groups = defaultdict(list)
    for r in table:
        groups[r["mode"], r["source"], r["metric"]].append(r["delta"])
    summary = []
    for (m, s, h), errors in sorted(groups.items()):
        valid = [abs(e) for e in errors if e is not None]
        summary.append(
            dict(
                mode=m,
                source=s,
                metric=h,
                n=len(valid),
                missing=len(errors) - len(valid),
                mae=mean(valid) if valid else None,
            )
        )
    (args.out / "summary.json").write_text(
        json.dumps(summary, indent=2, allow_nan=False), encoding="utf8"
    )
    failures = sum("error" in v for v in rows)
    print(
        len(rows),
        "predictions,",
        len(table),
        "metric comparisons,",
        failures,
        "failures",
    )
    if failures:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
