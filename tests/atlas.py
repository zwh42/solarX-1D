"""PH-001 acceptance checks. Run against an installed wheel from the root."""

from copy import deepcopy
from math import pi, expm1, isclose
from pathlib import Path
import sys
import unittest

import solarx

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "benchmarks"))
from physics import j0, step_current, check_balance, diagnose
from comparisons import KEYS, ranked, discrepancy

NOMINAL = (1, 0, 1, 0, None)


class Atlas(unittest.TestCase):
    def test_si_contacts(self):
        from silicon import absorption, nominal, build as si_build, DESIGNS, variants
        from si_contacts import device, controls
        from si_report import references as targets

        self.assertEqual(set(targets()), set(DESIGNS))
        self.assertEqual(absorption(1000), 64)
        self.assertAlmostEqual(targets()["S16-Cz-Al"][1] * 238.95 / 1000, 9.12)
        self.assertEqual(sum(len(list(variants(k))) for k in DESIGNS), 661)
        self.assertEqual(len(list(controls())), 21)
        for k, (width, depth, _) in DESIGNS.items():
            base = si_build(k, "grid", nominal(k))
            self.assertEqual(device(k, ("test", None, None, 1)), base)
            for settings in controls():
                d = device(k, settings)
                self.assertEqual(sum(x["thickness_nm"] for x in d["layers"]), width)
                self.assertEqual(d["layers"][0]["mu_n_cm2_vs"], 200)
                self.assertEqual(d["layers"][-1]["mu_p_cm2_vs"], 450)
                self.assertEqual(
                    sum(x["thickness_nm"] for x in d["layers"] if x["doping_cm3"] > 0),
                    depth,
                )
        v = solarx.simulate(device("S16-Cz-Al", ("test", 1, 1, 1)))
        a = diagnose(v, 1.124, v["device"]["spectrum"])
        self.assertLessEqual(a["absorption_error_ma_cm2"], 1e-9)
        self.assertLessEqual(a["closure_a_m2"], 1e-4)

    def test_photon(self):
        bins = [{"power_w_m2": 1000, "wavelength_nm": 500}]
        expected = 1.602176634e-19 * 1000 * 500e-9 / (6.62607015e-34 * 299792458) / 10
        self.assertTrue(
            isclose(step_current(2, bins), expected, rel_tol=1e-12, abs_tol=0)
        )
        self.assertEqual(step_current(3, bins), 0)

    def test_radiative(self):
        for gap in (1.12, 1.55, 2):
            q, h, c, kt = 1.602176634e-19, 6.62607015e-34, 299792458, 1.380649e-23 * 300
            a = q * gap / kt
            xs = [a + i / 100 for i in range(8001)]
            vals = [x * x / expm1(x) for x in xs]
            integral = (
                vals[0] + 4 * sum(vals[1::2]) + 2 * sum(vals[2:-1:2]) + vals[-1]
            ) / 300
            expected = 2 * pi * q * (kt / h) ** 3 / c**2 * integral
            self.assertTrue(isclose(j0(gap, 300), expected, rel_tol=1e-8, abs_tol=0))
            self.assertFalse(
                isclose(j0(gap, 300), expected / pi, rel_tol=1e-8, abs_tol=0)
            )
        with self.assertRaises(ValueError):
            j0(0.1, 300)

    def test_short_circuit(self):
        d = solarx.load("examples/junction.yaml")
        run = solarx.simulate(d)
        a = diagnose(run, 1.12, d["spectrum"])
        self.assertLessEqual(a["absorption_error_ma_cm2"], 1e-9)
        for k in ("continuity_a_m2", "closure_a_m2", "spread_a_m2"):
            self.assertLessEqual(a[k], 1e-4)
        run["profile"]["faces"][0]["jn_a_m2"] *= -1
        self.assertGreater(check_balance(run)["continuity_a_m2"], 1e-4)
        d["circuit"]["series_ohm_cm2"] = 2.5
        shifted = solarx.simulate(d)
        a = check_balance(shifted)
        self.assertLess(a["v_at_zero_vj"], 0)
        self.assertTrue(a["short_bracket"])
        self.assertIsNotNone(shifted["metrics"]["jsc_ma_cm2"])
        with self.assertRaises(ValueError):
            check_balance(solarx.simulate(d, 1))

    def test_selection(self):
        ref = (1, 20, 80, 16)
        metrics = dict(zip(KEYS, ref))
        good = dict(metrics=metrics, params=list(NOMINAL))
        case = dict(
            stress=False,
            grid=[
                dict(good, error="failed"),
                dict(good, metrics=None),
                dict(good, params=[1, 0, 100, 0, None]),
                good,
                deepcopy(good),
            ],
        )
        rows = ranked(case, ref)
        self.assertEqual(len(rows), 2)
        self.assertIs(rows[0][1], good)
        self.assertEqual(rows[0][0], 0)
        self.assertEqual(ranked(case, (1, 20, 80, 14)), [])
        self.assertEqual(ranked(case, (None, 20, 80, 16)), [])
        self.assertIsNone(discrepancy((1, 20, 80, None)))
        self.assertEqual(len(ranked(case, (1, 20, 80, None))), 2)
        self.assertEqual(ranked(dict(case, stress=True), ref), [])

if __name__ == "__main__":
    unittest.main()
