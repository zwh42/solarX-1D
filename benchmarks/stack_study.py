"""Replay complete n,k stacks from local electrical inputs and optical tables.

Separate the calculation from reference scoring. See g173.md.
"""

import argparse
from copy import deepcopy
import csv
import json
from hashlib import sha256
from math import fsum
from pathlib import Path

import solarx


def study(device, active, tables, source, bins):
    if not active or not set(active) <= {layer["id"] for layer in device["layers"]}:
        raise ValueError("supply active layer IDs")
    d = deepcopy(device)
    if d.get("physics") and d["physics"].get("optics"):
        raise ValueError("remove scalar mirror model explicitly")
    limits = []
    for file in tables.values():
        with Path(file).open(encoding="utf-8-sig") as f:
            data = csv.DictReader(f)
            if data.fieldnames != ["wavelength_nm", "n", "k"]:
                raise ValueError("expected wavelength_nm,n,k")
            wave = [float(row["wavelength_nm"]) for row in data]
            limits.append((min(wave), max(wave)))
    shared = [
        b for b in bins if all(lo <= b["wavelength_nm"] <= hi for lo, hi in limits)
    ]
    if not shared:
        raise ValueError("no common optical coverage")
    d = solarx.coherent_stack(
        d,
        shared,
        tables,
        incident_n=1,
        exit_n=1,
        source=source
        + " · G173-03 DOE/NLR/ALLIANCE · active k cutoff at electrical Eg",
        parasitic=set(tables) - set(active),
    )
    for layer in d["layers"]:
        if layer["id"] in active:
            for i, b in enumerate(shared):
                if 1239.841984 / b["wavelength_nm"] < layer["gap_ev"]:
                    layer["absorption_cm1"][i] = 0.0
    power = fsum(b["power_w_m2"] for b in bins)
    results = {}
    for mode in ["matched_band", "coherent", "coated"]:
        case = deepcopy(d)
        if mode == "matched_band":
            case["physics"].pop("coherent")
            for layer in case["layers"]:
                layer.pop("index_n")
        if mode == "coated":
            case["physics"]["coating"] = dict(index_n=2, thickness_nm=75)
        try:
            r = solarx.simulate(case)
            m = r["metrics"]
            if m["pmax_mw_cm2"] is not None:
                m["pce_pct"] = m["pmax_mw_cm2"] * 1000 / power
            results[mode] = dict(
                digest=r["digest"],
                metrics=m,
                generated=r["generated_ma_cm2"],
                version=r["version"],
                covered_w_m2=r["incident_w_m2"],
            )
        except ValueError as error:
            results[mode] = dict(error=str(error))
    return dict(
        range_nm=[shared[0]["wavelength_nm"], shared[-1]["wavelength_nm"]],
        external_w_m2=power,
        runs=results,
    )


def local(base, path):
    resolved = (base / path).resolve()
    if not resolved.is_relative_to(base):
        raise ValueError("study files must stay in the manifest directory")
    return resolved


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("g173", type=Path)
    cli.add_argument("manifest", type=Path)
    cli.add_argument("out", type=Path)
    args = cli.parse_args()
    base = args.manifest.resolve().parent
    bins = solarx.read_g173(args.g173)
    results = {}
    failed = 0
    for case in json.loads(args.manifest.read_text(encoding="utf8")):
        key = case["case"]
        if key in results:
            raise ValueError("duplicate case ID")
        try:
            device = solarx.load(local(base, case["device"]))
            tables = {k: local(base, v) for k, v in case["tables"].items()}
            result = study(device, case["active"], tables, case["source"], bins)
            failed += sum("error" in r for r in result["runs"].values())
            results[key] = result
        except (OSError, ValueError) as e:
            results[key] = dict(error=str(e))
            failed += 1
    if not results:
        raise ValueError("empty cohort")
    log = dict(g173_sha256=sha256(args.g173.read_bytes()).hexdigest(), cases=results)
    args.out.write_text(json.dumps(log, indent=2, allow_nan=False), encoding="utf8")
    print(len(results), "cases,", failed, "errors")
    if failed:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
