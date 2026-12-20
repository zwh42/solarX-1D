"""Local replay of public study builders, separated from post-run scoring.

Inputs stay local. No network or automatic acceptance of data terms.
Run from repository root. See g173.md for provenance and exclusions.
"""

import argparse
from copy import deepcopy
from hashlib import sha256
import json
from pathlib import Path
import math
import csv
import numpy as np
import solarx
import silicon
import reproduce
from finite import finite

SUN = "b48a6635ce398f7e0fa392150d68b5793ed7f2a65d9e2406bec7e6be9fb20954"
GREEN = "4b785ec47ca9a5ac71626dc90194115fba00575689a52c2baf1e78676c752ce4"


def inputs(sun, green):
    for file, expected in [(sun, SUN), (green, GREEN)]:
        if sha256(file.read_bytes()).hexdigest() != expected:
            raise ValueError(f"protocol requires exact reference bytes for {file}")
    g = solarx.read_g173(sun)
    if (
        len(g) != 2002
        or abs(math.fsum(v["power_w_m2"] for v in g) - 1000.3706555734421) > 1e-7
    ):
        raise ValueError("G173 sampling/integral mismatch")
    # Consume only numeric rows of the pinned table. Never execute YAML tags.
    block = green.read_text(encoding="utf8").split("data: |")[1].split("CONDITIONS:")[0]
    w, n, k = np.loadtxt(block.splitlines()).T
    w = w * 1000
    return g, w, n, 4 * np.pi * k * 1e7 / w


def cases():
    yield "E04-Si", reproduce.silicon()
    for etl in reproduce.ETL:
        yield "X01-" + etl, reproduce.perovskite(etl)
    for k in silicon.DESIGNS:
        yield k, silicon.build(k, "grid", silicon.nominal(k))
        yield k + "/finite", finite(k)


def illuminate(k, d, mode, source):
    device = deepcopy(d)
    if mode == "A":
        return device
    key = k.split("/")[0]
    g, w, n, a = source
    if mode in ("bare", "coated"):
        g = [b for b in g if w[0] <= b["wavelength_nm"] <= w[-1]]
        device.setdefault("physics", {})["coherent"] = dict(incident_n=1, exit_n=1)
    if mode == "coated":
        device["physics"]["coating"] = dict(index_n=2, thickness_nm=75)
    device["spectrum"] = g
    device["source"] = (
        device["source"].split(" · synthetic")[0]
        + " · ASTM G173-03 DOE/NLR/ALLIANCE · "
        + mode
        + " · see benchmarks/g173.md"
    )
    x = np.array([b["wavelength_nm"] for b in g])
    e = 1239.841984 / x
    path = silicon.nominal(key)[2] if key in silicon.DESIGNS else 1
    for i, layer in enumerate(device["layers"]):
        if key.startswith("X01"):
            alpha = (
                1e5 * np.sqrt(np.maximum(0, e - layer["gap_ev"]))
                if i == 1
                else np.zeros_like(e)
            )
        elif mode == "B":
            if key == "E04-Si":
                alpha = 1e4 * np.maximum(0, e - layer["gap_ev"]) ** 2
            else:
                alpha = (
                    np.array([silicon.absorption(v) for v in x])
                    * np.where(x >= 900, path, 1)
                    * (e >= 1.124)
                )
        else:
            # Outside the measured band all remaining G173 samples are
            # below the old Si cutoff. No extrapolated optical constants.
            alpha = np.interp(x, w, a, left=0, right=0)
            if mode in ("bare", "coated"):
                layer["index_n"] = np.interp(x, w, n).tolist()
            else:
                alpha *= np.where(x >= 900, path, 1)
        layer["absorption_cm1"] = alpha.tolist()
    return device


def run(source, with_probes=False):
    full = math.fsum(b["power_w_m2"] for b in source[0])
    rows = []
    for key, device in cases():
        modes = ["A", "B", "C"]
        if key.startswith("S") or key == "E04-Si":
            modes.extend(["bare", "coated"])
        for mode in modes:
            row = dict(case=key, mode=mode)
            rows.append(row)
            try:
                test = illuminate(key, device, mode, source)
                result = solarx.simulate(test)
                p = result["metrics"].copy()
                # Full unfiltered incident power even for the truncated bare slab.
                if p["pmax_mw_cm2"] is not None:
                    p["pce_pct"] = (
                        p["pmax_mw_cm2"] * 1000 / (full if mode != "A" else 1000)
                    )
                row.update(
                    metrics=p,
                    digest=result["digest"],
                    power_used_w_m2=result["incident_w_m2"],
                    generated=result["generated_ma_cm2"],
                    version=result["version"],
                )
                if (
                    with_probes
                    and mode in ("bare", "coated")
                    and key == "S16-Cz-Al/finite"
                ):
                    # One-bin dark probes. Use the unchanged terminal circuit.
                    x = deepcopy(test)
                    indices = [
                        i
                        for i, b in enumerate(test["spectrum"])
                        if b["wavelength_nm"] in range(350, 1151, 50)
                    ]
                    x["spectrum"] = [x["spectrum"][i] for i in indices]
                    for layer in x["layers"]:
                        for name in ["index_n", "absorption_cm1"]:
                            layer[name] = [layer[name][i] for i in indices]
                    row["probes"] = solarx.eqe(x, 1.0)
            except ValueError as error:
                row["error"] = str(error)
    return rows


def compare(rows):
    from report import REFS, KEYS
    from si_report import references

    measured = references()
    for row in rows:
        key = row["case"].split("/")[0]
        sources = (
            {"Experiment": measured[key]}
            if key in measured
            else REFS[key.split("-")[1]]
        )
        for source, ref in sources.items():
            for i, h in enumerate(KEYS):
                y = row.get("metrics", {}).get(h)
                yield [
                    row["case"],
                    row["mode"],
                    source,
                    h,
                    ref[i],
                    y,
                    None if y is None else y - ref[i],
                    row.get("error", ""),
                ]


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("g173", type=Path)
    cli.add_argument("green", type=Path)
    cli.add_argument("--out", type=Path, default=Path("outputs/solar-replay"))
    cli.add_argument("--probes", action="store_true")
    args = cli.parse_args()
    rows = run(inputs(args.g173, args.green), args.probes)
    args.out.mkdir(parents=True, exist_ok=True)
    (args.out / "runs.json").write_text(
        json.dumps(dict(g173=SUN, green=GREEN, runs=rows), allow_nan=False, indent=2),
        encoding="utf8",
    )
    with (args.out / "differences.csv").open("w", encoding="utf8", newline="") as file:
        writer = csv.writer(file)
        writer.writerow(
            [
                "case",
                "mode",
                "source",
                "quantity",
                "reference",
                "prediction",
                "delta",
                "error",
            ]
        )
        writer.writerows(compare(rows))
    errors = sum("error" in v for v in rows)
    print(len(rows), "runs,", errors, "failures")
    if errors:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
