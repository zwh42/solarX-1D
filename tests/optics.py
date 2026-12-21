from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
import solarx


class Optics(unittest.TestCase):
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
