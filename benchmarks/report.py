"""Score the frozen run, without changing inputs. See protocol.md for credit."""

from pathlib import Path
import argparse
import json
from statistics import mean
from math import isfinite

# Selected scalar reference facts, not experimental data. Units:
# Voc (V), Jsc (mA/cm²), FF (%), PCE (%). CC BY 4.0 per protocol.md.
# E04 Table 4 (Mohamad et al.) and X01 Table 6 (Hossain et al.)
REFS = {
    "Si": {"wxAMPS": (0.512, 35.05, 79.06, 14.18)},
    "PCBM": {
        "SCAPS": (1.01, 25.13, 80.90, 20.47),
        "wxAMPS": (0.99, 16.79, 80.92, 13.52),
    },
    "TiO2": {
        "SCAPS": (1.01, 26.22, 82.03, 21.75),
        "wxAMPS": (1.01, 21.25, 82.23, 17.68),
    },
    "ZnO": {"SCAPS": (1.01, 26.22, 81.93, 21.72), "wxAMPS": (1.0, 20.26, 80.83, 16.46)},
    "C60": {"SCAPS": (1.0, 23.16, 78.22, 18.17), "wxAMPS": (0.99, 17.15, 80.94, 13.84)},
    "IGZO": {
        "SCAPS": (1.02, 26.14, 78.69, 21.07),
        "wxAMPS": (1.02, 21.51, 79.84, 17.47),
    },
    "WS2": {
        "SCAPS": (1.01, 25.92, 81.33, 21.32),
        "wxAMPS": (1.01, 21.02, 80.93, 17.13),
    },
}
KEYS = ("voc_v", "jsc_ma_cm2", "ff_pct", "pce_pct")


def report(results):
    required = {
        f"{name}-t{t}-m{m}"
        for name in REFS
        for t, m in [(1, 1), (0.1, 1), (10, 1), (1, 2)]
    }
    required.update(f"Si-nd{i}" for i in range(1, 9))
    if set(results) != required:
        raise ValueError(f"Unexpected or missing jobs: {set(results) ^ required}")
    lines = [
        "# Paper reconstructions · 文献近似重建",
        "",
        "36 jobs · 7 baseline devices · 2 studies · [assumptions, attribution & licenses](protocol.md)",
        "",
        "Simulation-to-simulation comparisons under substituted optical and recombination assumptions. "
        "These are not measured errors. The devices in X01 share one study design. "
        "A small difference in efficiency alone cannot validate the physics.",
        "",
        "下表比较独立重建和论文模拟，采用合成光谱与假设的复合参数。偏差不代表实测误差。"
        "同一研究中的六种器件不能作为六篇独立证据。",
        "",
        "## Nominal SolarX results · 标称计算",
        "",
        "| Case | Voc (V) | Jsc (mA/cm²) | FF (%) | PCE (%) |",
        "|---|---:|---:|---:|---:|",
    ]

    def row(name):
        return results[f"{name}-t1-m1"]

    failed = [
        key
        for key, values in results.items()
        if any(values.get(k) is None or not isfinite(values[k]) for k in KEYS)
    ]
    if failed:
        raise ValueError(f"Unscoreable cases, see summary.json: {failed}")
    for name in REFS:
        label = "E04" if name == "Si" else "X01"
        lines.append(
            f"| {label} / {name} | "
            + " | ".join(f"{row(name)[k]:.4f}" for k in KEYS)
            + " |"
        )
    lines += [
        "",
        "## SolarX − published simulation · 相对论文模拟的有符号差",
        "",
        "pp = percentage points / 百分点. MAE rows are unweighted means of absolute differences for the six X01 structures only.",
        "",
        "| Case | Reference | ΔVoc (mV) | ΔJsc (mA/cm²) | ΔFF (pp) | ΔPCE (pp) |",
        "|---|---|---:|---:|---:|---:|",
    ]
    aggregate = {"SCAPS": [], "wxAMPS": []}
    for name, refs in REFS.items():
        for tool, baseline in refs.items():
            error = [
                (row(name)[k] - ref) * (1000 if k == "voc_v" else 1)
                for k, ref in zip(KEYS, baseline)
            ]
            lines.append(
                f"| {name} | {tool} | " + " | ".join(f"{e:+.3f}" for e in error) + " |"
            )
            if name != "Si":
                aggregate[tool].append(error)
    for tool, errors in aggregate.items():
        lines.append(
            f"| X01 MAE | {tool} | "
            + " | ".join(f"{mean(map(abs, col)):.3f}" for col in zip(*errors))
            + " |"
        )
    lines += [
        "",
        "## Sensitivity · 敏感性",
        "",
        "Lifetime multipliers refer to the assumed SRH lifetimes. The last column is the change from doubling cells in every layer. "
        "Near mesh convergence does not remove model error.",
        "",
        "前三列改变 SRH 寿命。末列为各层网格加倍后的效率变化，网格收敛不能消除模型误差。",
        "",
        "| Case | 0.1× PCE (%) | Nominal (%) | 10× PCE (%) | ΔPCE mesh (pp) |",
        "|---|---:|---:|---:|---:|",
    ]
    for name in REFS:
        efficiency = [results[f"{name}-t{f}-m1"]["pce_pct"] for f in (0.1, 1, 10)]
        delta = results[f"{name}-t1-m2"]["pce_pct"] - efficiency[1]
        lines.append(
            f"| {name} | "
            + " | ".join(f"{v:.3f}" for v in efficiency)
            + f" | {delta:+.5f} |"
        )
    lines += [
        "",
        "## E04 · emitter sweep / 发射区扫描",
        "",
        "| Nd (10¹⁵ cm⁻³) | Voc (V) | Jsc (mA/cm²) | FF (%) | PCE (%) |",
        "|---|---:|---:|---:|---:|",
    ]
    for i in range(1, 10):
        item = results[f"Si-nd{i}"] if i < 9 else row("Si")
        lines.append(f"| {i} | " + " | ".join(f"{item[k]:.4f}" for k in KEYS) + " |")
    lines += [
        "",
        "## Interpretation · 解读",
        "",
        "E04 underestimates the published simulated short-circuit current. X01 has much less ETL-dependent current variation than the paper. "
        "Transparent transport layers and the same approximate absorber optics constrain this reconstruction. "
        "The simplified model does not reproduce the paper’s ETL ranking. Test measured absorption, interfaces and contact models independently before attributing discrepancies.",
        "",
        "硅器件的短路电流低于原文模拟。X01 的短路电流随输运层改变的幅度远小于论文，效率排序也不一致。"
        "透明输运层、共同的近似吸收模型和理想接触限制了解释力。需要独立测量和分项验证才能判断偏差来源。",
        "",
        "Recompute from the repository root / 在仓库根目录重跑",
        "",
        "```sh",
        "cargo build --locked --release",
        "python3 benchmarks/reproduce.py",
        "python3 benchmarks/report.py --check",
        "```",
        "",
    ]
    return "\n".join(lines)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument(
        "--input", type=Path, default=Path("outputs/papers/summary.json")
    )
    args = parser.parse_args()
    text = report(json.loads(args.input.read_text(encoding="utf-8")))
    path = Path(__file__).with_name("results.md")
    if args.check:
        if text != path.read_text(encoding="utf-8"):
            raise SystemExit(
                "Comparison changed at reported precision. Inspect before updating."
            )
        print("All 36 jobs scored. Published report matches.")
    else:
        path.write_text(text, encoding="utf-8")
