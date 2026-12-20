"""Protocol 04, only inputs and computation. No published output targets."""

from bisect import bisect_right
from itertools import product
import math
import argparse
from pathlib import Path

import solarx
from physics import Q, K, diagnose
from reproduce import ROOT, SPECTRUM, ENERGY, Material, layer
from run_atlas import dump, metrics

# Thickness in nm, junction depth in nm, baseline long-wave path.
DESIGNS = {
    "S16-Cz-Al": (195000, 400, 1),
    "S16-Cz-PERC": (195000, 400, 2),
    "S16-Mc-Al": (195000, 400, 1),
    "S16-Mc-PERC": (195000, 400, 2),
    "S20-Double": (170000, 320, 2),
    "S20-Triple": (170000, 320, 3),
    "S23-Al": (200000, 400, 1),
    "S23-PERC-A": (200000, 400, 2),
    "S23-PERC-B": (200000, 400, 2),
}
DOIS = {
    "S16": "10.1155/2016/8982376",
    "S20": "10.1016/j.solmat.2019.110202",
    "S23": "10.1155/2023/3312619",
}
# Table values in ohms for reuse controls only. Areas are cm².
RESISTORS = {
    "S16-Cz-Al": (0.0021, 450.3, 238.95),
    "S16-Cz-PERC": (0.0029, 637.5, 238.95),
    "S16-Mc-Al": (0.0022, 318.5, 243.36),
    "S16-Mc-PERC": (0.0036, 87.9, 243.36),
}
WAVE = (300, 400, 500, 600, 700, 800, 900, 1000, 1050, 1100)
ALPHA = (1.7e6, 9.5e4, 1.1e4, 4100, 1900, 850, 310, 64, 16, 3.5)


def absorption(nm):
    w = max(WAVE[0], min(WAVE[-1], nm))
    i = min(len(WAVE) - 2, bisect_right(WAVE, w) - 1)
    return ALPHA[i] * (ALPHA[i + 1] / ALPHA[i]) ** (
        (w - WAVE[i]) / (WAVE[i + 1] - WAVE[i])
    )


def nominal(key):
    a = (0.83, 150) if key.startswith("S20") else (2, 150)
    return (*a, DESIGNS[key][2], 1)


def variants(key):
    locked = key.startswith("S20")
    for p in product(
        [0.83] if locked else [1, 2, 3],
        [150] if locked else [15, 150, 1500],
        [1, 2, 3],
        [0.1, 1, 10],
    ):
        yield "grid", p
    for v in [
        "mesh2",
        "mesh4",
        "tight",
        "noCircuit",
        "noAuger",
        "dos",
        "life10",
        "flat",
    ]:
        yield v, nominal(key)
    if key in RESISTORS:
        yield "reuse", nominal(key)


def build(key, kind, params):
    thickness, depth, base_path = DESIGNS[key]
    al = base_path == 1
    back = 4500 if al else 800
    rho, tau, length, speed = params
    doping = 1 / (Q * 450 * rho)
    cells = int(kind[-1]) if kind.startswith("mesh") else 1
    alpha = [
        absorption(b["wavelength_nm"]) * (length if b["wavelength_nm"] >= 900 else 1)
        if e >= 1.124
        else 0
        for b, e in zip(SPECTRUM, ENERGY, strict=True)
    ]
    if kind == "flat":
        alpha = []
    ref_ni = math.sqrt(2.85e19 * 1.04e19) * math.exp(-Q * 1.124 / (2 * K * 300))
    scale = 9.7e9 / ref_ni if kind == "dos" else 1
    si = Material(1.124, 4.05, 11.9, 2.85e19 * scale, 1.04e19 * scale, 1350, 450)
    layers = []
    for i, (name, w, n, count) in enumerate(
        [
            ("Emitter", depth, 1e19, 48),
            ("Front base", 2000, -doping, 80),
            ("Bulk", thickness - 4000 - depth - back, -doping, 192),
            ("Rear base", 2000, -doping, 48),
            ("Back field", back, -1e18, 64),
        ]
    ):
        life = 10 if i in (0, 4) or kind == "life10" else tau
        region = layer(name, si, w, n, count * cells, life * 1e3, alpha)
        if i == 0:
            region["mu_n_cm2_vs"] = 200
        if i == 3:
            v = speed * (500 if al else 50)
            region["right_sink"] = dict(electron_cm_s=v, hole_cm_s=v, offset_ev=0)
        region.update(
            radiative_cm3_s=4.73e-15,
            auger_n_cm6_s=0 if kind == "noAuger" else 2.8e-31,
            auger_p_cm6_s=0 if kind == "noAuger" else 9.9e-32,
        )
        if kind == "flat":
            region["generation_cm3_s"] = 0.040 / (Q * thickness * 1e-7)
        layers.append(region)
    d = dict(
        schema_version=1,
        name=key,
        source=f"doi:{DOIS[key[:3]]} · synthetic light · silicon.md {kind} {tuple(params)}",
        layers=layers,
        temperature_k=298.15,
        spectrum=[] if kind == "flat" else SPECTRUM,
        scan=dict(start_v=0, end_v=0.8, points=161),
    )
    if kind == "reuse":
        rs, rsh, area = RESISTORS[key]
        d["circuit"] = dict(series_ohm_cm2=rs * area, shunt_ohm_cm2=rsh * area)
    elif kind != "noCircuit":
        d["circuit"] = dict(series_ohm_cm2=0.5 if al else 0.7)
    if kind == "tight":
        d["solver"] = dict(tightening=10)
    return d


def compute(folder, workers):
    folder.mkdir(exist_ok=True, parents=True)
    ledger = {}
    for k in DESIGNS:
        tasks = list(variants(k))
        gen = (build(k, v, p) for v, p in tasks)
        rows = []
        for (v, p), r in zip(
            tasks, solarx.sweep(gen, workers=workers, chunk=48), strict=True
        ):
            row = dict(
                variant=v,
                params=p,
                error=r["error"],
                metrics=metrics(r["metrics"]),
                digest=r.get("digest"),
            )
            if v == "grid" and p == nominal(k):
                device = build(k, v, p)
                dump(folder / (k + ".json"), device)
                if not r["error"]:
                    run = solarx.simulate(device)
                    if (
                        run["digest"] != row["digest"]
                        or metrics(run["metrics"].copy()) != row["metrics"]
                    ):
                        raise ValueError(k)
                    row["audit"] = diagnose(run, 1.124, SPECTRUM)
                    dump(folder / (k + ".result.json"), run)
            rows.append(row)
        print(k, len(rows), sum(bool(r["error"]) for r in rows), "failed", flush=True)
        ledger[k] = rows
        dump(folder / (k + ".grid.json"), rows)
    dump(folder / "ledger.json", ledger)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--out", type=Path, default=ROOT / "outputs" / "silicon")
    cli.add_argument("--workers", type=int, default=4, choices=range(1, 65))
    args = cli.parse_args()
    compute(args.out, args.workers)
