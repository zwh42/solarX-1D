"""Evaluate EXT-001 contacts on frozen protocol 04 inputs. No fitting."""

from statistics import mean

import solarx
from silicon import DESIGNS, nominal, build


def finite(key, variant="grid"):
    device = build(key, variant, nominal(key))
    device["physics"] = {
        "front": dict(electron_cm_s=1e7, hole_cm_s=6e4),
        "rear": dict(electron_cm_s=5e4 if key.endswith("Al") else 3e3, hole_cm_s=1e7),
    }
    return device


def main():
    from si_report import references

    rows = []
    for key in DESIGNS:
        results = []
        for variant in ["grid", "mesh4", "tight"]:
            m = solarx.simulate(finite(key, variant))["metrics"]
            results.append([m[k] for k in ("voc_v", "jsc_ma_cm2", "ff_pct", "pce_pct")])
        rows.append((key, *results))
    targets = references()
    print("case Voc Jsc FF PCE")
    for key, base, *_ in rows:
        print(key, *[round(x, 5) for x in base])
    for i, label in enumerate(["MAE", "Max mesh change", "Max tighter change"]):
        reduce_values = max if i else mean
        print(
            label,
            *[
                round(
                    reduce_values(
                        abs(r[1][j] - (targets[r[0]] if not i else r[i + 1])[j])
                        for r in rows
                    ),
                    7,
                )
                for j in range(4)
            ],
        )


if __name__ == "__main__":
    main()
