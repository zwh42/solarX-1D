from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
import solarx


class Optics(unittest.TestCase):
    def test_optical_table(self):
        with TemporaryDirectory() as folder:
            path = Path(folder) / "sample.csv"
            path.write_text("wavelength_nm,n,k\n400,2,0.02\n800,4,0.04\n")
            d = solarx.load("examples/junction.yaml")
            bins = [dict(wavelength_nm=600, power_w_m2=1)]
            stack = solarx.coherent_stack(
                d,
                bins,
                {"Emitter": path, "Base": path},
                incident_n=1,
                exit_n=1.5,
                source="synthetic",
                parasitic=["Emitter"],
            )
            self.assertEqual(stack["layers"][1]["index_n"], [3])
            self.assertAlmostEqual(
                stack["layers"][0]["absorption_cm1"][0], 6283.18530718, 6
            )
            self.assertNotIn("index_n", d["layers"][0])
            probes = solarx.eqe(stack)
            self.assertAlmostEqual(
                solarx.integrated_current(bins, probes),
                solarx.simulate(stack)["metrics"]["jsc_ma_cm2"],
                8,
            )
            with self.assertRaises(ValueError):
                solarx.read_nk(path, [dict(wavelength_nm=900)])
            with self.assertRaises(ValueError):
                solarx.integrated_current(d["spectrum"], probes)

    def test_frozen_batch(self):
        from solarx.holdout import freeze, score

        sample = dict(
            id="cell",
            batch="wafer",
            conditions="light",
            device=solarx.load("examples/junction.yaml"),
        )
        with self.assertRaises(ValueError):
            freeze([sample], calibration_batches=["wafer"], revision="test")
        manifest, digest = freeze([sample], calibration_batches=[], revision="test")
        obs = dict(
            id="cell",
            batch="wafer",
            conditions="light",
            source="synthetic",
            values=dict(voc_v=0.5),
            uncertainty=dict(voc_v=0.01),
        )
        self.assertEqual(score(manifest, digest, [obs])["metrics"]["voc_v"]["n"], 1)
        for rows in [
            [],
            [obs, obs],
            [dict(obs, conditions="dark")],
            [dict(obs, uncertainty=dict(voc_v=-1))],
        ]:
            with self.assertRaises(ValueError):
                score(manifest, digest, rows)
        manifest["revision"] = "changed"
        with self.assertRaises(ValueError):
            score(manifest, digest, [obs])

    def test_local_spectrum(self):
        with TemporaryDirectory() as folder:
            path = Path(folder) / "bins.csv"
            header = "Synthetic test only\nWvlgth nm,ETR,Global tilt W/m2/nm,Direct+circumsolar\n"
            rows = "280,55,0.28,66\n550,55,0.55,66\n4000,55,4,66\n"
            path.write_text(header + rows, encoding="utf8")
            bins = solarx.read_g173(path)
            integral = (4000**2 - 280**2) / 2000
            self.assertAlmostEqual(
                sum(b["power_w_m2"] for b in bins) / integral, 1, places=12
            )
            a = Path(folder) / "alpha.csv"
            a.write_text(
                "wavelength_nm,absorption_cm1\n280,3720\n4000,0\n", encoding="utf8"
            )
            self.assertEqual(solarx.read_absorption(a, bins), [3720, 3450, 0])
            d = solarx.load("examples/junction.yaml")
            lit = solarx.illuminate(
                d, path, {"Emitter": a, "Base": a}, source="synthetic test"
            )
            self.assertEqual(len(d["spectrum"]), 1)
            self.assertEqual(solarx.simulate(lit)["incident_w_m2"], integral)
            with self.assertRaises(ValueError):
                solarx.read_absorption(a, [dict(wavelength_nm=279)])
            for text in [
                header.replace("Global tilt", "Direct") + rows,
                header + rows.replace("550", "280"),
                header + rows.replace("0.55", "NaN"),
                header + rows.replace("4000", "3900"),
            ]:
                path.write_text(text, encoding="utf8")
                with self.assertRaises(ValueError):
                    solarx.read_g173(path)


if __name__ == "__main__":
    unittest.main()
