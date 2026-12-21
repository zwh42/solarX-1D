"""Generate the project banner and paired X01 chart from local runs."""

import argparse
import json
import subprocess
from html import escape

from report import REFS, report
from reproduce import ROOT, BINARY

DIR = ROOT / "docs" / "figures"
INK = "#15243a"
GREY = "#536780"
LIGHT = "#bed2df"
WARM = "#ff8847"
WHITE = "#ffffff"


def start(title, height, background):
    return [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="{height}" viewBox="0 0 1200 {height}" role="img" font-family="Arial, sans-serif">',
        f"<title>{escape(title)}</title>",
        f'<rect width="1200" height="{height}" rx="22" fill="{background}"/>',
    ]


def label(x, y, text, size=17, color=INK, weight=400, anchor="start"):
    return (
        f'<text x="{x}" y="{y}" font-size="{size}" fill="{color}" '
        f'font-weight="{weight}" text-anchor="{anchor}">{escape(text)}</text>'
    )


def path(d, color, width=1, fill="none"):
    return f'<path d="{d}" fill="{fill}" stroke="{color}" stroke-width="{width}"/>'


def banner():
    run = json.loads(
        subprocess.check_output([BINARY, "run", ROOT / "examples/junction.yaml"])
    )
    m = run["metrics"]
    voc = m["voc_v"]
    vm = m["vmpp_v"]
    p = m["pmax_mw_cm2"]
    z = start(
        "SolarX-1D · synthetic junction · J–V curve and maximum power point", 360, INK
    )
    z += [
        '<defs><linearGradient id="sun" x2="0" y2="1"><stop stop-color="#ff8a42" stop-opacity=".35"/><stop offset="1" stop-color="#ff8a42" stop-opacity=".02"/></linearGradient></defs>',
        '<g transform="translate(32 41) scale(.225)">',
        *(DIR / "mark.svg").read_text().splitlines()[3:-1],
        "</g>",
        label(165, 123, "SolarX-1D", 71, WHITE, 700),
        label(56, 197, "Drift–diffusion for solar cells", 31, WHITE),
        label(
            57, 244, "Rust solver    /    Python    /    Desktop    /    Web", 21, LIGHT
        ),
        path("M57 280H505", "#3b5065"),
        label(
            57, 318, "Synthetic junction   ·   650 nm   ·   1,000 W/m²", 20, "#ffbf8d"
        ),
        label(632, 42, "J  (mA/cm²)", 18, LIGHT),
        label(1138, 331, "V", 18, LIGHT, anchor="end"),
    ]

    def x(v):
        return round(632 + 835 * v, 2)

    def y(j):
        return round(290 - 5.5 * j, 2)

    for i in range(0, 41, 10):
        z += [
            path(f"M632 {y(i)}H1133", "#34475c"),
            label(615, y(i) + 6, str(i), 16, LIGHT, anchor="end"),
        ]
    for i in range(7):
        pos = x(i / 10)
        z += [
            path(f"M{pos} 70V290", "#34475c"),
            label(pos, 313, f"{i / 10:.1f}", 16, LIGHT, anchor="middle"),
        ]
    points = [
        (row["voltage_v"], row["current_ma_cm2"])
        for row in run["curve"]
        if 0 <= row["voltage_v"] < voc
    ]
    points.append((voc, 0))
    trace = "M" + "L".join(f"{x(v)} {y(j)}" for v, j in points)
    xm, ym = x(vm), y(p / vm)
    z += [
        path(trace + "H632Z", "none", 0, "url(#sun)"),
        path(trace, WARM, 4),
        f'<path d="M632 {ym}H{xm}V290" fill="none" stroke="#f9ca9a" stroke-dasharray="5 6"/>',
        f'<circle cx="{xm}" cy="{ym}" r="8" fill="{WHITE}" stroke="{WARM}" stroke-width="4"/>',
        label(xm - 22, ym + 46, "MPP", 16, "#f9ca9a", 700, "end"),
        label(
            xm - 22, ym + 78, f"{vm:.3f} V   ·   {p:.2f} mW/cm²", 22, WHITE, 700, "end"
        ),
    ]
    return z


def comparison():
    data = json.loads((ROOT / "outputs/papers/summary.json").read_text())
    report(data)
    z = start(
        "X01 · Reconstructed and published simulated efficiencies by transport layer",
        460,
        "#f6f8f9",
    )
    z += [
        label(44, 50, "X01   /   Conversion efficiency (%)", 29, INK, 700),
        label(
            44,
            83,
            "CsSnCl₃   ·   300 K   ·   Six transport layers   ·   Simulated values",
            20,
            GREY,
        ),
    ]

    def x(value):
        return round(175 + (value - 12) * 86, 2)

    def symbol(kind, a, b):
        if kind == 0:
            return f'<circle cx="{a}" cy="{b}" r="7" fill="#de531b"/>'
        if kind == 1:
            return (
                f'<rect x="{a - 6}" y="{b - 6}" width="12" height="12" fill="#107676"/>'
            )
        return path(f"M{a} {b - 8}l8 14h-16Z", INK, 1, INK)

    for index, (pos, name) in enumerate(
        [(696, "SolarX-1D"), (862, "SCAPS"), (1007, "wxAMPS")]
    ):
        z += [symbol(index, pos, 44), label(pos + 15, 50, name, 18, INK, 700)]
    for j in range(12, 24):
        pos = x(j)
        z += [
            path(f"M{pos} 123V396", "#dce4ea"),
            label(pos, 117, str(j), 17, GREY, anchor="middle"),
        ]
    for i, (name, refs) in enumerate(list(REFS.items())[1:]):
        y = 150 + 45 * i
        z += [label(45, y + 6, name, 20, INK, 600), path(f"M175 {y}H1121", "#dce4ea")]
        values = [
            data[name + "-t1-m1"]["pce_pct"],
            refs["SCAPS"][-1],
            refs["wxAMPS"][-1],
        ]
        for k, v in enumerate(values):
            z.append(symbol(k, x(v), y + [0, -10, 10][k]))
    z += [
        label(
            44,
            433,
            "Published points adapted from M. K. Hossain et al. (2023), Table 6   ·   CC BY 4.0   ·   DOI 10.1038/s41598-023-28506-2",
            17,
            GREY,
        )
    ]
    return z


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--check", action="store_true")
    for name, generate in [("solarx", banner), ("x01", comparison)]:
        target = DIR / (name + ".svg")
        text = "\n".join(generate() + ["</svg>", ""])
        if cli.parse_args().check:
            if text != target.read_text():
                raise SystemExit(f"Out of date: {name}")
        else:
            target.write_text(text, encoding="utf-8")
