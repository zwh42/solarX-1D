"""Local-only ASTM G173 Global Tilt and layer absorption readers (EXT-001)."""

from bisect import bisect_left
from copy import deepcopy
import csv
from math import isfinite
from pathlib import Path


def _rows(file):
    with Path(file).open("r", encoding="utf-8-sig", newline="") as stream:
        for row in csv.reader(stream, strict=True):
            if any(v.strip() for v in row):
                yield [v.strip().lower() for v in row]


def _data(rows, column):
    x, y = [], []
    for row in rows:
        if len(row) <= column:
            raise ValueError("missing data column")
        w, p = float(row[0]), float(row[column])
        if not isfinite(w + p) or p < 0 or w <= 0 or (x and w <= x[-1]):
            raise ValueError(
                "require increasing positive wavelengths and nonnegative finite values"
            )
        x.append(w)
        y.append(p)
        if len(x) > 100000:
            raise ValueError("too many samples")
    if len(x) < 2:
        raise ValueError("need at least two samples")
    return x, y


def read_g173(file):
    """Read a CSV export, optionally with a title row. No renormalization."""
    rows = _rows(file)
    for _ in range(2):
        row = next(rows, [])
        if len(row) >= 4 and row[0].startswith(("wvlgth", "wavelength")):
            break
    else:
        raise ValueError("missing G173 wavelength header")
    if not (
        ("etr" in row[1] or "extraterrestrial" in row[1])
        and "global" in row[2]
        and "direct" in row[3]
        and ("tilt" in row[2] or row[2] == "global")
    ):
        raise ValueError("expected G173 ETR, Global Tilt, Direct column order")
    if any(bad in row[0] + row[2] for bad in ("µm", "μm", "um", "kw")):
        raise ValueError("expected nm and W/m²/nm")
    wave, irr = _data(rows, 2)
    if len(wave) > 4096 or wave[0] > 280 or wave[-1] < 4000:
        raise ValueError("G173 requires 280–4000 nm coverage and at most 4096 samples")
    return [
        dict(
            wavelength_nm=w,
            power_w_m2=irr[i]
            * (wave[min(i + 1, len(wave) - 1)] - wave[max(i - 1, 0)])
            / 2,
        )
        for i, w in enumerate(wave)
    ]


def read_absorption(file, spectrum):
    """Piecewise linear interpolation, with neither extrapolation nor clipping."""
    rows = _rows(file)
    if next(rows, None) != ["wavelength_nm", "absorption_cm1"]:
        raise ValueError("expected wavelength_nm,absorption_cm1")
    x, y = _data(rows, 1)

    def at(w):
        if not x[0] <= w <= x[-1]:
            raise ValueError(f"no absorption coverage at {w} nm")
        i = max(1, bisect_left(x, w))
        return y[i - 1] + (y[i] - y[i - 1]) * ((w - x[i - 1]) / (x[i] - x[i - 1]))

    return [at(b["wavelength_nm"]) for b in spectrum]


def illuminate(device, spectrum_file, absorbers, *, source):
    """Replace bins and α for every layer ID. Retain original device and provenance."""
    import json
    from . import loads

    if (
        set(absorbers) != {item["id"] for item in device["layers"]}
        or not source.strip()
    ):
        raise ValueError("supply data sources and exactly one file per layer ID")
    d = deepcopy(device)
    bins = d["spectrum"] = read_g173(spectrum_file)
    for layer in d["layers"]:
        if layer.get("generation_cm3_s", 0):
            raise ValueError("remove prescribed generation before adding illumination")
        layer["absorption_cm1"] = read_absorption(absorbers[layer["id"]], bins)
    d["source"] += " · G173 Global Tilt CSV · " + source
    return loads(json.dumps(d, ensure_ascii=False, allow_nan=False))


def read_nk(file, spectrum):
    """Return n and alpha in cm^-1 by interpolation within a local n,k table."""
    from math import pi

    rows = _rows(file)
    if next(rows, None) != ["wavelength_nm", "n", "k"]:
        raise ValueError("expected wavelength_nm,n,k")
    x, ns, absorption = [], [], []
    for row in rows:
        w, n, k = map(float, row)
        if (
            not isfinite(w + n + k)
            or w <= 0
            or not 0.01 <= n <= 100
            or k < 0
            or (x and w <= x[-1])
            or len(x) >= 100000
        ):
            raise ValueError("invalid optical sample or table size")
        x.append(w)
        ns.append(n)
        absorption.append(4 * pi * k * 1e7 / w)
    if len(x) < 2:
        raise ValueError("need at least two samples")
    result = ([], [])
    for b in spectrum:
        w = b["wavelength_nm"]
        if not x[0] <= w <= x[-1]:
            raise ValueError(f"no optical coverage at {w} nm")
        i = max(1, bisect_left(x, w))
        t = (w - x[i - 1]) / (x[i] - x[i - 1])
        for col, out in zip((ns, absorption), result):
            out.append((1 - t) * col[i - 1] + t * col[i])
    return result


def coherent_stack(
    device, spectrum, tables, *, incident_n, exit_n, source, parasitic=()
):
    """Assign one measured n,k CSV per layer. Never extrapolate or fetch data."""
    from . import loads
    import json

    d = deepcopy(device)
    ids = {layer["id"] for layer in d["layers"]}
    passive = set(parasitic)
    if not source.strip() or set(tables) != ids or not passive <= ids:
        raise ValueError("supply provenance, matching tables and known passive layers")
    d["spectrum"] = list(spectrum)
    if not 1 <= len(d["spectrum"]) <= 4096:
        raise ValueError("invalid spectrum size")
    d["physics"] = dict(
        d.get("physics") or {}, coherent=dict(incident_n=incident_n, exit_n=exit_n)
    )
    for layer in d["layers"]:
        if layer.get("generation_cm3_s", 0):
            raise ValueError("remove fixed generation before setting illumination")
        layer["index_n"], layer["absorption_cm1"] = read_nk(
            tables[layer["id"]], d["spectrum"]
        )
        layer["parasitic"] = layer["id"] in passive
    d["source"] += " · OPT-001 · " + source
    return loads(json.dumps(d, ensure_ascii=False, allow_nan=False))


def integrated_current(spectrum, response):
    """Integrate matched external QE fractions against weighted bins, mA/cm²."""
    from math import fsum

    currents = []
    last = 0.0
    for b, r in zip(spectrum, response, strict=True):
        w, p, q = b["wavelength_nm"], b["power_w_m2"], r["eqe"]
        if r["wavelength_nm"] != w or w <= last or p < 0 or not isfinite(p + w + q):
            raise ValueError("mismatched or invalid spectral response")
        currents.append(
            q * 1.602176634e-19 * p * w * 1e-9 / (6.62607015e-34 * 299792458 * 10)
        )
        last = w
    if not currents:
        raise ValueError("empty spectrum")
    return fsum(currents)
