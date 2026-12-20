# SolarX-1D user and developer guide

[Coherent films, active IQE and interface paths](spectral.md) · [16-study optical replay](../benchmarks/g173.md)


[Home](../README.md) · [简体中文](zh.md) · [Transport model](../specs/DD-001.md) · [Benchmarks](../benchmarks/results.md)

## Choose an entry point

All paths below start in a Git checkout. Use current stable Rust (core manifest minimum 1.89), Cargo, a native linker and Python 3.10+ for scripts. Python 3.12 and Node.js 26 with npm were exercised locally. For Windows use the MSVC toolchain, append `.exe` to binaries and use `python` if `python3` is unavailable. Initial builds need access to package registries. Calculations use local data.

```sh
mkdir -p outputs
cargo build --locked --release
target/release/solarx check examples/junction.yaml
target/release/solarx run examples/junction.yaml 5 > outputs/result.json
target/release/solarx csv examples/junction.yaml > outputs/curve.csv
target/release/solarx eqe examples/junction.yaml 1
target/release/solarx batch 2 examples/intrinsic.json examples/junction.yaml
```

Redirect generated files to a separate working directory or ignored `outputs/` before running the repository checks. In a shell, `-` reads one UTF-8 device from standard input. `check` prints the validated JSON with defaults. `run` and `csv` take an optional zero-based profile index, default 0. CSV contains only the curve. `eqe` takes a monochromatic probe power in W/m². Its result is a fraction, displayed as a percentage in the GUI. It subtracts dark Jsc and disables other light and prescribed generation. With series resistance ensure both scans bracket terminal short circuit.

`batch` accepts 1–64 workers and 1–10,000 devices, in input order. A malformed file prevents dispatch. Failed solves retain their own index and error in the returned JSON, and CLI batch exits nonzero. The synthetic [dark example](../examples/intrinsic.json) has a valid zero current at equilibrium and no power metrics.

## Desktop and browser

1. Install Node.js and run `npm --prefix ui ci`. For the browser run `npm --prefix ui run build` and `python3 src/serve.py` after the Rust build. Open [127.0.0.1:4317](http://127.0.0.1:4317/). Stop with Ctrl+C. Use `--port 4318` if occupied. The server accepts only its numeric loopback origin, up to four concurrent jobs with a 180-second limit. Do not expose this local development service to the network.
2. For the desktop install the [Tauri 2 platform prerequisites](https://v2.tauri.app/start/prerequisites/) and run `npm --prefix ui run desktop -- --no-bundle`. Launch `desktop/target/release/solarx-desktop`. Use `npm --prefix ui run desktop -- --bundles app` on macOS to build a local .app under `desktop/target/release/bundle/macos/`. The application starts a separate copy of itself as a restricted solver worker. It runs without a Python service. Windows and Linux are CI targets pending native testing.
3. The synthetic junction runs at startup. Select **Emitter**, change thickness from 200 to 250 nm, run, then select #01 in history to overlay it. Click a run name to restore its input, replacing the draft. **Thickness sweep** spans the current value to the end value, inclusive, for 2–8 runs. It stops at the first failure. The last 12 successes stay in memory. Up to four older curves can be compared. Save before closing.
4. Edit temperature, junction voltages, resistance and light under **Experiment**. Use **Edit full device JSON** for all parameters. Moving a layer moves its right-hand sink. Recheck adjacency. Saving a draft exports JSON and loses YAML comments. Keep your original. Run validation before relying on the export.
5. The J–V and power tabs initially focus on the generation quadrant if both crossings exist. **Full scan** shows all calculated voltages. The dot marks maximum power on the interpolated J–V curve. The other tabs show band edges and quasi-Fermi levels, log₁₀ densities, generation and net recombination, and monochromatic EQE at 1 W/m². Changing the profile voltage reruns the stored device. Changes to the draft never retroactively change results.
6. Download run JSON for the complete record, **J–V CSV** for curve data, or **HTML** for a standalone view of the selected chart and inputs. In EQE mode the JSON holds the probe records and device. Reports include device sources and compared inputs. Review before sharing. **Solver diagnostics** shows the worst current spread over the scan and residual details at the selected profile. Its **Layer table CSV** exports numerical values in layer order for manual transcription. The table converts nm to µm and ns to seconds, splits signed net doping into net donors or acceptors and leaves disabled SRH fields blank. Check optics, interfaces, contact physics and circuits separately. No native import or export for other simulators.

## Python

In a fresh virtual environment install from the repository root. The optional arrays extra adds NumPy. The wheel and CLI link the same Rust crate.

```sh
python -m pip install ".[arrays]"
python tests/python_api.py
```

```python
from copy import deepcopy
import solarx

d = solarx.load("examples/junction.yaml")
r = solarx.simulate(d, profile_index=5)
print(r["metrics"], solarx.eqe(d, probe_w_m2=1.0))
print(solarx.arrays(r)["current_ma_cm2"])
print(solarx.arrays(r, "cells")["n_cm3"].shape)
print(solarx.arrays(r, "faces")["jn_a_m2"].shape)

def devices():
    for nm in (100, 200, 300):
        item = deepcopy(d)
        item["layers"][0]["thickness_nm"] = nm
        yield item

for row in solarx.sweep(devices(), workers=2, chunk=2):
    print(row["index"], row["error"] or row["metrics"])
```

Use `solarx.loads(text)` for a string. Validation and single-run errors raise `ValueError`. `sweep` releases the GIL during Rust computation, returning ordered summaries in chunks of 1–10,000. Validation errors abort the current chunk. Catch them separately from per-device nonconvergence. Arrays are copies of numeric columns. Rust callers use `Device::parse`, `simulate`, `eqe`, `batch` or `run_with_progress`. Return false from the callback to cancel at a continuation boundary.

## Device schema 1

Use [junction.yaml](../examples/junction.yaml) or [intrinsic.json](../examples/intrinsic.json) as a starting point. Each file is self-contained. No aliases, external includes, duplicate keys, unknown fields or expressions. The parser accepts at most 1 MiB and validates numeric domains in [input.rs](../src/input.rs).

| Field | Meaning and constraints |
| --- | --- |
| `schema_version`, `name`, `source`, `temperature_k` | Integer 1, two nonempty strings and uniform temperature 100–600 K. Document the source and all changes |
| `layers` | 1–64 layers from the illuminated left side. Each has unique `id`, positive `thickness_nm` and integer `cells`. Total 2–16,384 finite volumes. Each layer is uniform |
| `gap_ev`, `affinity_ev`, `epsilon_r`, `nc_cm3`, `nv_cm3` | Band gap and electron affinity in eV, relative dielectric constant, conduction and valence effective densities of states in cm⁻³ |
| `mu_n_cm2_vs`, `mu_p_cm2_vs`, `doping_cm3` | Electron and hole mobility in cm²/(V·s). Signed ionized donors minus acceptors in cm⁻³ |
| `spectrum`, `absorption_cm1` | Top-level list of up to 4096 increasing `wavelength_nm` bins with **integrated** `power_w_m2`. Integrate spectral irradiance over each bin first. Each layer needs one absorption coefficient in cm⁻¹ per bin. Use empty lists for dark. Cells × bins ≤ 8 million |
| Optional layer terms | `generation_cm3_s` adds uniform pairs per cm³ per second. It disables efficiency reporting because incident power is incomplete. `radiative_cm3_s` and `auger_n_cm6_s`, `auger_p_cm6_s` are B and C coefficients. All default to zero |
| `srh`, `right_sink` | Optional neutral bulk and right-interface loss terms. Supply `tau_n_ns`, `tau_p_ns` for bulk or `electron_cm_s`, `hole_cm_s` for the sheet, plus `offset_ev` from the intrinsic level. The sink is counted once on the left side and forbidden on the last layer |
| `scan` | `start_v`, `end_v` from −10 to +10 V, `points` 2–4096 inclusive of both ends or 1 if equal. These are junction voltages |
| `circuit` | Optional `series_ohm_cm2` defaults to zero and `shunt_ohm_cm2` to null (open). Multiply Ω by active area in cm² if appropriate |
| `solver` | Optional `iterations` cap, default 100 (1–500), and `tightening`, default 1 (1–1000). Larger factors tighten the three termination tests |

## Results and failure diagnosis

The left contact is the reference. Positive right bias drives an n-left/p-right junction forward. Conventional current along +x gives positive delivered power in the generation quadrant. With current in A/cm², Jout = J − Vj/Rsh and V = Vj − Rs Jout. The program interpolates Jsc and Voc linearly and maximizes VJ on each segment. A missing zero bracket, nonmonotone terminal voltages, multiple generating branches or missing illumination can leave metrics null. Check orientation and scan coverage, then refine voltage spacing.

`curve` uses V, mA/cm² and mW/cm². `profile.cells` contains depth, widths, potential, band and quasi-Fermi energies, densities and rates. `profile.faces` contains displacement in C/m² and conventional electron and hole currents in A/m². The digest is SHA-256 of the serialized, validated device including names and solver options. Archive the original file, JSON, Git revision and environment separately.

The finite-volume solver uses f64 SI quantities, thermal scaling, exponential fitting, analytic derivatives, damped Newton iterations, pivoted band elimination and voltage continuation. Check the scaled residual, correction and total-current spread jointly. On failure inspect the reported cell and equation, signs, DOS, dopants, lifetimes, absorption units and interface order. Try equilibrium first, then illumination, then small voltage steps. Repeat with more cells and stricter solver settings. Record each change and keep the failed case. Convergence alone says nothing about accuracy against real samples.

The default model uses Boltzmann statistics, complete ionization, ideal ohmic contacts, continuous quasi-Fermi levels and single-pass absorption. See [optional models and example runs](physics.md) for selective contacts, reflections, degeneracy, charged traps, time scans and blocking ions. Interference, tunnelling and tandem coupling remain outside scope. Temperature does not supply missing material data.

## Reproduction and maintenance

Start with the [16-study interpretation and replay steps](../benchmarks/atlas-results.md#english) and [crystalline Si experiments](../benchmarks/silicon-results.md). Compare `outputs/silicon/S16-Cz-Al.json` and `outputs/silicon/S16-Cz-Al.contacts.json` in the workbench. The second is an exploratory minority transport perturbation. In filtered-light cases, use the external power convention in the report.

[Selective floating-point compensation](../specs/FP-001.md) activates when residual and correction pass but current conservation still fails. Check `diagnostics.compensated` in each point and the dimensionless `electron_log_drop_low` and `hole_log_drop_low` on each profile face. Convergence thresholds stay unchanged.

### Baseline runs

Run the [README commands](../README.md) to regenerate X01 and E04 under `outputs/papers/`. The generators store inputs, run records and summary files. A rerun reuses these paths. Keep prior experiments separately. `--check` compares rounded outputs with the checked-in reports. Investigate changes before regenerating reference files. See [local timing and test evidence](checks.md).

The [development plan](roadmap.md) retains longer-term goals. First close numerical and rights reviews, test all native platforms and get independent reruns. Next address measured optics, selective contacts and same-condition experimental holdouts. Dynamic models need experimental validation. Tandem and GPU work needs separate development. To extend the solver, specify limits and counterexamples first, then update input validation, transport derivatives, assembly, diagnostics and regression cases. Follow [contribution rules](../CONTRIBUTING.md) and register every path. Keep restricted simulator files, unpublished data and copied assets outside development. Report suspected rights or research-integrity issues privately.
