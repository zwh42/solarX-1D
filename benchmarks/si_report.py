"""Score frozen Si inputs. No reference information used by silicon.py."""

import argparse
from itertools import product
import json
from pathlib import Path
from statistics import mean
from math import sqrt
from comparisons import KEYS, distance, differences
from atlas_report import table, fmt, span, triplet, export
from silicon import DESIGNS, ROOT, variants, nominal, build
from si_contacts import controls


# Numeric comparisons only. See silicon.md for Table IDs and limitations.
def references():
    # S23 means from three specimens per group. mV converted to V.
    def avg(mv, jsc, ff, pce):
        return (mean(mv) / 1000, mean(jsc), mean(ff), mean(pce))

    return {
        "S16-Cz-Al": (0.641, 9120 / 238.95, 79.92, 19.55),
        "S16-Cz-PERC": (0.650, 9520 / 238.95, 78.81, 20.41),
        "S16-Mc-Al": (0.629, 8980 / 243.36, 79.54, 18.46),
        "S16-Mc-PERC": (0.633, 9240 / 243.36, 77.45, 18.61),
        "S20-Double": (0.66185, 40.2, 81.50, 21.72),
        "S20-Triple": (0.66134, 40.5, 81.75, 21.87),
        "S23-Al": avg(
            [580.09, 580.10, 570.04],
            [37.53, 37.19, 37.54],
            [75.1, 76.3, 74.8],
            [16.36, 16.46, 16],
        ),
        "S23-PERC-A": avg(
            [580.07, 590.05, 590.10],
            [39.43, 38.79, 38.71],
            [74.1, 74.6, 75],
            [16.95, 17.07, 17.13],
        ),
        "S23-PERC-B": avg(
            [580.04, 580.08, 590.06],
            [38.90, 38.73, 37.66],
            [73.6, 74.4, 74.1],
            [16.62, 16.73, 16.47],
        ),
    }


def find(rows, v, params=None):
    return next(
        r
        for r in rows
        if r["variant"] == v and (params is None or tuple(r["params"]) == params)
    )


def contact(rows, x=1, y=1, d=1, v="test"):
    return next(r for r in rows if r["settings"] == [v, x, y, d])


def select(data, refs):
    def params(key, p):
        rho, tau, path_factor, s = p
        return rho, tau, path_factor + int(not key.endswith("Al")), s

    def score(p):
        return sqrt(
            mean(
                distance(find(data[k], "grid", params(k, p))["metrics"], refs[k]) ** 2
                for k in ("S16-Cz-Al", "S16-Cz-PERC")
            )
        )

    grid = product([1, 2, 3], [15, 150, 1500], [1, 2], [0.1, 1, 10])
    ranked = sorted(((score(p), p) for p in grid), key=lambda x: x[0])
    best = ranked[0][1]
    return {k: params(k, best) for k in data if not k.startswith("S20")}, ranked


def report(folder):
    data, extra = [
        json.loads((folder / file).read_text(encoding="utf8"))
        for file in ("ledger.json", "contacts.json")
    ]
    refs = references()
    if set(data) != set(extra) or set(data) != set(refs) or set(refs) != set(DESIGNS):
        raise ValueError("incomplete design set")
    for k in data:
        if [(r["variant"], tuple(r["params"])) for r in data[k]] != list(
            variants(k)
        ) or [tuple(r["settings"]) for r in extra[k]] != list(controls()):
            raise ValueError("incomplete design " + k)
        if any(
            r["error"]
            or (
                r.get("variant") != "flat"
                and any(r["metrics"][m] is None for m in KEYS)
            )
            for r in data[k] + extra[k]
        ):
            raise ValueError("incomplete run, see local ledger " + k)
    choices, ranked = select(data, refs)
    score, p = ranked[0]
    lines = [
        "# Crystalline Si / 传统晶硅实测对照",
        "",
        "[Inputs, sources & scope / 方案与来源](silicon.md) · [Interpretation / 解读](atlas-results.md) · [E04 wxAMPS](results.md)",
        "",
        f"04 · {sum(map(len, data.values()))} jobs. 04b · {sum(map(len, extra.values()))} jobs, including the nine repeated controls. Zero solver failures. Groups share inputs and are correlated. S23 A/B and S16 Cz/Mc are deliberate negative controls.",
        "",
        "04 使用原始欧姆边界。04b 在读完 04 结果后增加接触敏感性试验，保持材料层厚度总和不变。所有结果采用合成光谱。未用实测效率选择接触速度。多晶与单晶未区分晶界，S23 的 A、B 未区分钝化工艺。组间相关，不能当成独立预测。",
        "",
        "## Absolute results / 标称结果与接触诊断",
        "",
        "Voc (V) / Jsc (mA/cm²) / FF (%) / η (%). Δ is SolarX minus experimental reference in V, mA/cm² and percentage points. S20 current uses integrated EQE, other S20 measures are production averages. η04b uses the central two-sided contact perturbation. Only η is shown for the reference. Δ 为计算减实测，04b 取两端中间值。S20 的电流来自 EQE 积分，其他量为产线均值。",
    ]
    base = {k: find(data[k], "grid", nominal(k))["metrics"] for k in data}
    changed = {k: contact(extra[k])["metrics"] for k in data}
    rows = [
        [
            k,
            fmt(r[3]),
            triplet(base[k]),
            triplet(base[k], r),
            triplet(changed[k]),
            triplet(changed[k], r),
        ]
        for k, r in refs.items()
    ]
    table(lines, "ID ηref SolarX04 Δ04 SolarX04b Δ04b", rows)
    lines.append("Mean absolute differences / 各组平均绝对差")
    table(
        lines,
        "Study N 04 04b",
        [
            [
                group,
                len(ks),
                *[
                    " / ".join(
                        fmt(mean(map(abs, col)))
                        for col in zip(*(differences(result[k], refs[k]) for k in ks))
                    )
                    for result in (base, changed)
                ],
            ]
            for group in ("S16", "S20", "S23", "All")
            if (ks := [k for k in refs if k.startswith(group) or group == "All"])
        ],
    )
    lines.extend(
        [
            "## Paired changes / 同工艺对照",
            "",
            "Second minus first. All units as above. 同组后者减前者。",
        ]
    )
    rows = []
    for i, j in [(0, 1), (2, 3), (4, 5), (6, 7), (6, 8)]:
        a, b = list(refs)[i], list(refs)[j]
        rows.append(
            [
                a,
                b,
                *[
                    " / ".join(fmt(y - x) for x, y in zip(src[a], src[b]))
                    for src in (
                        refs,
                        *(
                            {
                                k: [m[field] for field in KEYS]
                                for k, m in dataset.items()
                            }
                            for dataset in (base, changed)
                        ),
                    )
                ],
            ]
        )
    table(lines, "First Second Observed 04 04b", rows)
    lines.extend(
        [
            "## Parameter transfer / 缺参扫描与迁移",
            "",
            f"Only the S16 Cz pair is used for retrospective selection. ρ = {p[0]} Ω cm, τ = {p[1]} µs, long-wave multipliers {p[2]} and {p[2] + 1}, sheet speed ×{p[3]}. Pooled RMS {score:.3f}. {sum(s <= score + 0.25 for s, _ in ranked)} of {len(ranked)} pairs within +0.25. The grid here keeps the original contacts.",
            "",
            "只用 S16 单晶配对选择参数。其余保留相同设置，S20 不参与。范围为扫描中最低和最高效率，非置信区间。",
        ]
    )
    rows = []
    for k, c in data.items():
        chosen = None
        if k in choices:
            chosen = find(c, "grid", choices[k])
            export(folder, k, "shared", build(k, "grid", choices[k]), chosen)
        rows.append(
            [
                k,
                span([r for r in c if r["variant"] == "grid"]),
                triplet(chosen["metrics"]) if chosen else "—",
                triplet(chosen["metrics"], refs[k]) if chosen else "—",
            ]
        )
    table(lines, "ID Range Shared Δshared", rows)
    lines.extend(
        [
            "## Current balance / 电流收支",
            "",
            "At Vj = 0, all currents in mA/cm². Jabs − JR − front hole loss − rear electron loss = J₀. J₀ can differ from terminal Jsc. The last two columns give the cell balance and closure errors in A/m². 零结压下按吸收、复合、前端空穴流失、背端电子流失逐项核算。",
        ]
    )
    rows = []
    for k, c in extra.items():
        for mode, r in [("04", c[0]), ("04b", contact(c))]:
            a = r["audit"]
            rows.append(
                [
                    k,
                    mode,
                    *(
                        fmt(y)
                        for y in [
                            a["step_ma_cm2"],
                            a["absorbed_ma_cm2"],
                            a["net_recomb_ma_cm2"],
                            r["front_loss"],
                            r["back_loss"],
                            r["jzero"],
                        ]
                    ),
                    f"{a['continuity_a_m2']:.2e}",
                    f"{a['closure_a_m2']:.2e}",
                ]
            )
    table(lines, "ID Run Jstep Jabs JR Front Rear J₀ Cell Closure", rows)
    lines.extend(
        [
            "## Controls / 控制试验",
            "",
            "Signed changes in η (pp) from 04. Reuse uses table-derived resistances. Flat is a current in mA/cm². 最后一列为固定均匀光生的短路电流密度，其他列为相对 04 的效率变化。",
        ]
    )
    rows = []
    for k, c in data.items():
        rows.append(
            [
                k,
                *(
                    fmt(r["metrics"]["pce_pct"] - base[k]["pce_pct"], 5)
                    for r in c
                    if r["variant"] not in ("flat", "grid")
                ),
                *([] if k.startswith("S16") else ["—"]),
                fmt(find(c, "flat")["metrics"]["jsc_ma_cm2"]),
            ]
        )
    table(lines, "ID mesh2 mesh4 Tight NoCircuit NoAuger DOS τ10 Reuse Flat", rows)
    lines.extend(
        [
            "04b. Efficiency in %, including range over the 16 contact settings. Split changes only discretization. 中间值仅前端、仅背端及两端分列。Split 只拆层，不改变迁移率。其余控制均在两端中间值上变动。"
        ]
    )
    rows = []
    for k, c in extra.items():
        rows.append(
            [
                k,
                span(c[:16]),
                *(
                    fmt(r["metrics"]["pce_pct"], 5)
                    for r in [
                        contact(c, 1, None),
                        contact(c, None, 1),
                        contact(c),
                        contact(c, None, None, v="split"),
                        contact(c, d=0.25),
                        contact(c, d=2),
                        contact(c, v="mesh4"),
                        contact(c, v="tight"),
                    ]
                ),
            ]
        )
    table(lines, "ID Range Front Rear Both Split 0.25nm 2nm Mesh4 Tight", rows)
    lines.extend(
        [
            "## Independent context / 独立认证参照",
            "",
            "[Efficiency tables v64, Table 2](https://doi.org/10.1002/pip.3831) lists p-type Si results of 25.0% (UNSW, Sandia, 4.00 cm² designated) and 24.0% (LONGi, ISFH, 244.59 cm² total). These devices have different areas and architectures. 未按这些效率标定或主张复现，两例不计入分母。",
        ]
    )
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--out", type=Path, default=ROOT / "outputs" / "silicon")
    cli.add_argument("--check", action="store_true")
    args = cli.parse_args()
    result = report(args.out)
    target = Path(__file__).with_name("silicon-results.md")
    if args.check:
        if target.read_text(encoding="utf8") != result:
            raise SystemExit("review changes to silicon-results.md")
    else:
        target.write_text(result, encoding="utf8")
    print(target)
