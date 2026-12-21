"""Shared presentation helpers and selected-input replay."""

import json

import solarx
from comparisons import KEYS, differences
from run_atlas import dump, metrics

PCE = KEYS[-1]


def table(lines, columns, rows):
    lines.extend(
        [
            "",
            "| " + " | ".join(columns.split()) + " |",
            "|" + "---|" * len(columns.split()),
        ]
    )
    for row in rows:
        if len(row) != len(columns.split()):
            raise ValueError(row)
        lines.append("| " + " | ".join(map(str, row)) + " |")
    lines.append("")


def fmt(x, n=3):
    if x is None:
        return "—"
    if abs(x) < 0.5 * 10 ** (-n):
        x = 0
    return f"{x:.{n}f}"


def triplet(m, ref=None):
    values = differences(m, ref) if ref else [m[k] for k in KEYS]
    return " / ".join(fmt(v) for v in values)


def span(rows):
    z = [
        r["metrics"][PCE]
        for r in rows
        if r["metrics"] and r["metrics"][PCE] is not None
    ]
    return f"{min(z):.3f}–{max(z):.3f}" if z else "—"


def export(folder, key, tag, d, row):
    # Save the original input representation, including its exact source string.
    dest = folder / "selected" / (key + "-" + tag + ".json")
    dest.parent.mkdir(exist_ok=True)
    dump(dest, d)
    result = solarx.simulate(json.loads(dest.read_text(encoding="utf8")))
    if (
        result["digest"] != row["digest"]
        or metrics(result["metrics"]) != row["metrics"]
    ):
        raise ValueError("selected input replay differs " + str(dest))
