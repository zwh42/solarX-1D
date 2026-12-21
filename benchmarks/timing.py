"""Measure local serial/parallel CLI batch execution, including process startup."""

import argparse
import json
import math
import platform
import statistics
import subprocess
import time
from reproduce import BINARY, ROOT


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--workers", type=int, default=4)
    p.add_argument("--count", type=int, default=16)
    p.add_argument("--repeat", type=int, default=30)
    a = p.parse_args()
    if not (2 <= a.workers <= 64 and 1 <= a.count <= 128 and 2 <= a.repeat <= 100):
        p.error("use 2–64 workers, 1–128 cases, 2–100 repeats")
    paths = [ROOT / "examples" / "junction.yaml"] * a.count
    reference = None

    def bench(n):
        nonlocal reference
        start = time.perf_counter()
        rows = json.loads(subprocess.check_output([BINARY, "batch", str(n), *paths]))
        elapsed = time.perf_counter() - start
        if len(rows) != a.count or any(r["error"] or not r["metrics"] for r in rows):
            raise RuntimeError("batch incomplete")
        if reference is None:
            reference = rows
        if rows != reference:
            raise RuntimeError("serial/parallel output mismatch")
        return elapsed

    samples = {1: [], a.workers: []}
    first = {n: bench(n) for n in samples}
    for _ in range(2):
        for n in samples:
            bench(n)
    for i in range(a.repeat):
        for n in reversed(samples) if i % 2 else samples:
            samples[n].append(bench(n))
    print(
        json.dumps(
            dict(
                system=platform.system(),
                machine=platform.machine(),
                revision=subprocess.check_output(
                    ["git", "rev-parse", "HEAD"], cwd=ROOT, text=True
                ).strip(),
                rust=subprocess.check_output(["rustc", "--version"], text=True).strip(),
                cases=a.count,
                warmups=3,
                digest=reference[0]["digest"],
                failures=0,
                first_s=first,
                samples_s=samples,
                median_s={n: statistics.median(v) for n, v in samples.items()},
                p95_s={
                    n: sorted(v)[math.ceil(0.95 * len(v)) - 1]
                    for n, v in samples.items()
                },
            ),
            indent=2,
        )
    )


if __name__ == "__main__":
    main()
