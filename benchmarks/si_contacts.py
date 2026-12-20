"""Exploratory contact perturbations. See 04b before interpreting."""

from concurrent.futures import ThreadPoolExecutor
from itertools import product
from pathlib import Path
import argparse
import json
import solarx
from silicon import DESIGNS, ROOT, SPECTRUM, build, nominal
from physics import K, Q, diagnose
from run_atlas import dump, metrics


def controls():
    for x, y in product([None, 0.1, 1, 10], repeat=2):
        yield "test", x, y, 1
    for width in [0.25, 2]:
        yield "test", 1, 1, width
    yield "split", None, None, 1
    yield "mesh4", 1, 1, 1
    yield "tight", 1, 1, 1


def device(key, settings):
    variant, front, back, width = settings
    d = build(key, variant if variant in ("mesh4", "tight") else "grid", nominal(key))
    if front is None and back is None and variant != "split":
        return d
    d["source"] += f" · silicon.md 04b diagnostic {tuple(settings)}"
    vt = K * d["temperature_k"] / Q
    layers = d["layers"]
    for start, scale, speed in [
        (True, front, 6e4),
        (False, back, 5e4 if key.endswith("Al") else 3e3),
    ]:
        if scale is None and variant != "split":
            continue
        parent = layers[0 if start else -1]
        skin = dict(
            parent,
            id="Contact L" if start else "Contact R",
            thickness_nm=width,
            cells=1,
        )
        parent["thickness_nm"] -= width
        if scale is not None:
            skin["mu_p_cm2_vs" if start else "mu_n_cm2_vs"] = (
                speed * scale * width * 1e-7 / vt
            )
        layers.insert(0 if start else len(layers), skin)
    return d


def run(task):
    k, settings = task
    d = device(k, settings)
    try:
        v = solarx.simulate(d)
    except ValueError as e:
        return dict(settings=settings, error=str(e), metrics=None)
    faces = v["profile"]["faces"]
    return dict(
        settings=settings,
        error=None,
        digest=v["digest"],
        metrics=metrics(v["metrics"]),
        audit=diagnose(v, 1.124, SPECTRUM),
        front_loss=-faces[0]["jp_a_m2"] / 10,
        back_loss=-faces[-1]["jn_a_m2"] / 10,
        jzero=v["curve"][0]["current_ma_cm2"],
    )


def compute(folder, workers):
    ledger = json.loads((folder / "ledger.json").read_text(encoding="utf8"))
    out = {}
    with ThreadPoolExecutor(max_workers=workers) as pool:
        for k in DESIGNS:
            rows = list(pool.map(run, ((k, v) for v in controls())))
            ref = next(
                r
                for r in ledger[k]
                if r["variant"] == "grid" and tuple(r["params"]) == nominal(k)
            )
            if (
                rows[0]["metrics"] != ref["metrics"]
                or rows[0].get("digest") != ref["digest"]
            ):
                raise ValueError("no-change control " + k)
            out[k] = rows
            dump(folder / (k + ".contacts.json"), device(k, ("test", 1, 1, 1)))
            print(
                k, len(rows), sum(bool(r["error"]) for r in rows), "failed", flush=True
            )
    dump(folder / "contacts.json", out)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--out", type=Path, default=ROOT / "outputs" / "silicon")
    cli.add_argument("--workers", type=int, default=4, choices=range(1, 65))
    args = cli.parse_args()
    compute(args.out, args.workers)
