"""Run DD-001 on independently transcribed study designs.

CC BY 4.0 case parameters and reference facts, with adaptations and credit
in protocol.md. Resolution, optical surrogate and lifetime assumptions were
selected before running these cases. No published answer is used as input.
"""

from __future__ import annotations

import argparse
import json
import math
import os
from pathlib import Path
import subprocess
from typing import NamedTuple

ROOT = Path(__file__).resolve().parents[1]
BINARY = ROOT / "target" / "release" / ("solarx.exe" if os.name == "nt" else "solarx")
PAPERS = {"E04": "10.1016/j.heliyon.2024.e31193", "X01": "10.1038/s41598-023-28506-2"}


def sun():
    centers = range(285, 4000, 10)
    powers = [x**-5 / math.expm1(1.4387768775e7 / (5778 * x)) for x in centers]
    return [
        dict(wavelength_nm=x, power_w_m2=1000 * w / sum(powers))
        for x, w in zip(centers, powers)
    ]


SPECTRUM = sun()
ENERGY = [1239.841984 / b["wavelength_nm"] for b in SPECTRUM]


class Material(NamedTuple):
    gap: float
    affinity: float
    permittivity: float
    nc: float
    nv: float
    electron: float
    hole: float


def layer(name, material, thickness, doping, cells, tau, alpha, sink=None):
    m = material
    return dict(
        id=name,
        thickness_nm=thickness,
        cells=cells,
        gap_ev=m.gap,
        affinity_ev=m.affinity,
        epsilon_r=m.permittivity,
        nc_cm3=m.nc,
        nv_cm3=m.nv,
        mu_n_cm2_vs=m.electron,
        mu_p_cm2_vs=m.hole,
        doping_cm3=doping,
        srh=dict(tau_n_ns=tau, tau_p_ns=tau, offset_ev=0),
        absorption_cm1=alpha,
        right_sink=sink,
    )


def device(study, name, layers, end):
    return dict(
        schema_version=1,
        name=name,
        source=f"Reconstruction of doi:{PAPERS[study]} · CC BY 4.0 · modified per benchmarks/protocol.md · synthetic 5778 K",
        temperature_k=300,
        spectrum=SPECTRUM,
        layers=layers,
        scan=dict(start_v=0, end_v=end, points=round(end / 0.01) + 1),
    )


def silicon(factor=1, mesh=1, nd=9e15):
    # Mohamad et al., Tables 1 and 4. The first 2 µm of the uniform base
    # are refined separately to resolve the space charge near the junction.
    si = Material(1.124, 4.05, 11.9, 2.85e19, 1.04e19, 1350, 450)
    alpha = [1e4 * max(e - si.gap, 0) ** 2 for e in ENERGY]
    layers = [
        layer(name, si, t, n, num * mesh, 1e4 * factor, alpha)
        for name, t, n, num in [
            ("Emitter", 1000, nd, 80),
            ("Base edge", 2000, -1e16, 128),
            ("Base", 623000, -1e16, 512),
            ("Back field", 20000, -1e18, 80),
        ]
    ]
    return device("E04", "E04 · n/p/p+ silicon", layers, 0.75)


# Hossain et al., selected ETLs (Tables 2 and 5), with thickness and donors.
ETL = {
    "PCBM": (Material(2, 3.9, 3.9, 2.5e21, 2.5e21, 0.2, 0.2), 50, 2.93e17),
    "TiO2": (Material(3.2, 4, 9, 2e18, 1e19, 20, 10), 30, 9e16),
    "ZnO": (Material(3.3, 4, 9, 3.7e18, 1.8e19, 100, 25), 50, 1e18),
    "C60": (Material(1.7, 3.9, 4.2, 8e19, 8e19, 0.08, 0.0035), 50, 1e17),
    "IGZO": (Material(3.05, 4.16, 10, 5e18, 5e18, 15, 0.1), 30, 1e17),
    "WS2": (Material(1.8, 3.95, 13.6, 1e18, 2.4e19, 100, 100), 100, 1e18),
}


def perovskite(etl, factor=1, mesh=1):
    m, t, nd = ETL[etl]
    absorber = Material(1.52, 3.90, 29.4, 1e19, 1e19, 2, 2)
    cbts = Material(1.9, 3.6, 5.4, 2.2e18, 1.8e19, 30, 10)
    alpha = [1e5 * math.sqrt(max(e - absorber.gap, 0)) for e in ENERGY]
    clear = [0.0] * len(alpha)

    def sheet(e, h):
        return dict(electron_cm_s=e, hole_cm_s=h, offset_ev=0)

    tau = 100 * factor
    return device(
        "X01",
        f"X01 · {etl} / CsSnCl3 / CBTS",
        [
            layer(etl, m, t, nd, 32 * mesh, tau, clear, sheet(1, 0.1)),
            layer(
                "CsSnCl3",
                absorber,
                800,
                -1e15,
                128 * mesh,
                tau,
                alpha,
                sheet(0.1, 0.01),
            ),
            layer("CBTS", cbts, 100, -1e18, 48 * mesh, tau, clear),
        ],
        1.3,
    )


def cases():
    for name in ["Si", *ETL]:
        for factor, mesh in [(1, 1), (0.1, 1), (10, 1), (1, 2)]:
            d = (
                silicon(factor, mesh)
                if name == "Si"
                else perovskite(name, factor, mesh)
            )
            yield f"{name}-t{factor}-m{mesh}", d
    for nd in range(1, 9):
        yield f"Si-nd{nd}", silicon(nd=nd * 1e15)


def solve_all(folder, jobs=None):
    folder.mkdir(parents=True, exist_ok=True)
    results = {}
    for key, d in cases() if jobs is None else jobs:
        path = folder / f"{key}.json"
        path.write_text(json.dumps(d, indent=2), encoding="utf-8")
        try:
            out = subprocess.run(
                [BINARY, "run", path],
                capture_output=True,
                text=True,
                timeout=120,
                encoding="utf8",
            )
        except subprocess.TimeoutExpired:
            results[key] = {"error": "time limit exceeded"}
            continue
        if out.returncode:
            results[key] = {"error": out.stderr.strip()}
        else:
            run = json.loads(out.stdout)
            results[key] = run["metrics"]
            (folder / f"{key}.result.json").write_text(out.stdout, encoding="utf-8")
        print(key, results[key], flush=True)
    (folder / "summary.json").write_text(
        json.dumps(results, indent=2), encoding="utf-8"
    )
    return results


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--out", type=Path, default=ROOT / "outputs" / "papers")
    args = p.parse_args()
    solve_all(args.out)
