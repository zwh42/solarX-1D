"""Run after building and installing the wheel in a clean environment."""

from copy import deepcopy
import json
from pathlib import Path
import subprocess
import unittest

import solarx

DEVICE = Path("examples/junction.yaml")


class PythonAPI(unittest.TestCase):
    def test_cli_and_binding_agree(self):
        device = solarx.load(DEVICE)
        result = solarx.simulate(device, profile_index=5)
        cli = json.loads(
            subprocess.check_output(
                ["cargo", "run", "--locked", "--quiet", "--", "run", str(DEVICE), "5"]
            )
        )
        self.assertEqual(result["digest"], cli["digest"])
        for a, b in zip(result["curve"], cli["curve"], strict=True):
            self.assertAlmostEqual(a["current_ma_cm2"], b["current_ma_cm2"], places=6)
        self.assertEqual(solarx.arrays(result)["voltage_v"].shape, (41,))
        self.assertEqual(solarx.arrays(result, "cells")["n_cm3"].shape, (128,))
        self.assertTrue(0 < solarx.eqe(device)[0]["eqe"] < 1)

    def test_stream_order_and_failure(self):
        d = solarx.load(DEVICE)
        bad = deepcopy(d)
        bad["solver"]["iterations"] = 1
        cases = [d, bad, d]
        rows = list(solarx.sweep(cases, workers=2, chunk=2))
        self.assertEqual([r["index"] for r in rows], [0, 1, 2])
        self.assertIsNotNone(rows[1]["error"])
        self.assertIsNone(rows[1]["metrics"])
        self.assertEqual(rows[0]["metrics"], rows[2]["metrics"])

    def test_rejection(self):
        with self.assertRaises(ValueError):
            solarx.loads("{}")
        with self.assertRaises(ValueError):
            solarx.simulate(solarx.load(DEVICE), 9999)


if __name__ == "__main__":
    unittest.main()
