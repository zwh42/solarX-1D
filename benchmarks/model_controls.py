"""Retrospective EXT-001 sensitivity. See docs/physics.md for assumptions."""

from concurrent.futures import ThreadPoolExecutor
from statistics import median

import solarx
from reproduce import ETL, perovskite, silicon
from run_atlas import dump
from silicon import DESIGNS, nominal, build as si_build, ROOT


def simulate(case):
    name, device = case
    rows = {}
    for key, cfg in [
        ("baseline", {}),
        ("mesh", {"adaptive": {"passes": 3, "threshold_kt": 1}}),
        ("statistics", {"fermi_dirac": True}),
        ("both", {"adaptive": {"passes": 3, "threshold_kt": 1}, "fermi_dirac": True}),
    ]:
        d = {**device, "physics": cfg} if cfg else device
        try:
            run = solarx.simulate(d)
            m = run["metrics"]
            # External power convention of 1000 W/m² also for filtered input.
            rows[key] = dict(
                digest=run["digest"],
                cells=len(run["profile"]["cells"]),
                pce=m["pmax_mw_cm2"],
                voc=m["voc_v"],
                current=m["jsc_ma_cm2"],
                spread=max(p["diagnostics"]["spread_a_m2"] for p in run["curve"]),
            )
        except ValueError as e:
            rows[key] = dict(error=str(e))
    return name, rows


def audit(cases, filename):

    cases += [(k, si_build(k, "grid", nominal(k))) for k in DESIGNS]
    with ThreadPoolExecutor(max_workers=5) as pool:
        result = dict(pool.map(simulate, cases))
    path = ROOT / "outputs" / filename
    path.parent.mkdir(exist_ok=True)
    dump(path, result)
    for k in ("baseline", "mesh", "statistics", "both"):
        errors = [name for name, r in result.items() if "error" in r[k]]
        deltas = [
            (abs(r[k]["pce"] - r["baseline"]["pce"]), name)
            for name, r in result.items()
            if all(r[s].get("pce") is not None for s in (k, "baseline"))
        ]
        print(k, "solver failures", errors, "pairs", len(deltas))
        if deltas:
            print(
                "median, largest changes (pp)",
                median(x[0] for x in deltas),
                sorted(deltas, reverse=True)[:4],
            )


if __name__ == "__main__":
    cases = [("E04-Si", silicon())] + [("X01-" + k, perovskite(k)) for k in ETL]
    audit(cases, "model-controls-public.json")
