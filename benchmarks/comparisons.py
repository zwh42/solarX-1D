"""Post-run scalar checks and ranking of candidate inputs."""

from math import sqrt

from report import KEYS


def discrepancy(ref):
    v, j, ff, pce = ref
    return None if None in ref else v * abs(j) * ff / 100 - pce


def differences(m, ref):
    return [
        m[k] - value if m and m[k] is not None and value is not None else None
        for k, value in zip(KEYS, ref)
    ]


def distance(m, ref):
    delta = differences(m, ref)
    return (
        None
        if None in delta[:3]
        else sqrt(sum((x / u) ** 2 for x, u in zip(delta, [0.05, 2, 5])) / 3)
    )


def usable(row):
    return (
        not row.get("error")
        and row["metrics"]
        and all(row["metrics"][k] is not None for k in KEYS)
        and 0.1 <= row["params"][2] <= 10
    )


def ranked(case, ref):
    if case["stress"] or abs(discrepancy(ref) or 0) > 0.5 or None in ref[:3]:
        return []
    candidates = [
        (distance(row["metrics"], ref), row) for row in case["grid"] if usable(row)
    ]
    return sorted(candidates, key=lambda pair: pair[0])
