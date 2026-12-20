"""In-memory API to the same solver as the SolarX CLI and desktop app."""

from __future__ import annotations

from itertools import islice
import json
from os import PathLike
from pathlib import Path
from typing import Any, Iterable, Iterator, TYPE_CHECKING

if TYPE_CHECKING:
    import numpy as np

from . import _native

Device = dict[str, Any]


def _encode(device: Device) -> str:
    return json.dumps(device, allow_nan=False, ensure_ascii=False)


def loads(text: str) -> Device:
    """Parse and validate YAML or JSON without resolving any file references."""
    return json.loads(_native.validate(text))


def load(path: str | PathLike[str]) -> Device:
    """Read a local UTF-8 device file."""
    with Path(path).open("rb") as file:
        return loads(file.read(1048577).decode("utf-8"))


def simulate(device: Device, profile_index: int = 0) -> dict[str, Any]:
    """Return terminal curve, summary, provenance and one spatial profile."""
    return json.loads(_native.run(_encode(device), profile_index))


def eqe(device: Device, probe_w_m2: float = 1.0) -> list[dict[str, Any]]:
    """Return monochromatic EQE relative to the dark short circuit."""
    return json.loads(_native.response(_encode(device), probe_w_m2))


def sweep(
    devices: Iterable[Device], *, workers: int = 1, chunk: int = 64
) -> Iterator[dict[str, Any]]:
    """Bound memory, preserve input order and keep solver failures in the stream.

    A malformed document raises ValueError before dispatch of its chunk.
    Nonconvergence of a valid device instead produces a record with an error.
    """
    if not 1 <= chunk <= 10000 or not 1 <= workers <= 64:
        raise ValueError("expected 1–10000 cases per chunk and 1–64 workers")
    it = iter(devices)
    offset = 0
    while group := list(islice(it, chunk)):
        rows = json.loads(_native.many([_encode(item) for item in group], workers))
        for row in rows:
            row["index"] += offset
            yield row
        offset += len(rows)


def arrays(result: dict[str, Any], section: str = "curve") -> dict[str, np.ndarray]:
    """Convert numeric columns from curve, cells or faces into NumPy arrays."""
    import numpy as np

    if section not in ("curve", "cells", "faces"):
        raise ValueError("expected curve, cells or faces")
    rows = result["curve"] if section == "curve" else result["profile"][section]
    return {
        key: np.asarray([row[key] for row in rows])
        for key, value in rows[0].items()
        if isinstance(value, (float, int))
    }

from .optics import (  # noqa: E402
    illuminate as illuminate,
    read_nk as read_nk,
    coherent_stack as coherent_stack,
    integrated_current as integrated_current,
    read_absorption as read_absorption,
    read_g173 as read_g173,
)
