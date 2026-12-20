![SolarX-1D · Rust, Python, desktop and web · generated J–V curve for the synthetic junction](docs/figures/solarx.svg)

[中文说明与手册](docs/zh.md) · [User guide](docs/en.md) · [Local checks and timing](docs/checks.md) · [16-study benchmark](benchmarks/atlas-results.md) · [Crystalline Si](benchmarks/silicon-results.md) · [Contributing](CONTRIBUTING.md)

# SolarX-1D

Build a solar cell layer by layer, calculate its current–voltage curve, then inspect where carriers are generated and lost. The Rust solver, Python API and desktop and browser workbenches use the same readable [device file](examples/junction.yaml).

**Research preview.** The solver handles one-dimensional drift–diffusion, with steady-state and experimental time-domain modes. The [16-study reconstruction](benchmarks/atlas-results.md) probes 56 device scenarios. Contact assumptions can even reverse the predicted benefit of rear passivation. No predictive accuracy or superiority over another simulator has been established.

## Thin films and paper comparisons

[**16-study AM1.5G report · 论文逐篇对照**](benchmarks/g173.md) · [Optics guide · 光学手册](docs/spectral.md) · [Try the film stack](examples/films.yaml)

The spectral study compares 56 simulated designs with 76 published endpoints. With a reference spectrum and material-specific absorption where available, mean absolute efficiency error fell from 7.534 to 6.854 percentage points on 17 experimental rows. Differences from published SCAPS and wxAMPS values grew. The report includes failures, numerical checks and separate transfer-matrix controls.

Open the film example to inspect EQE, active IQE and parasitic losses. Run [113 public cases](benchmarks/g173.py) with two locally supplied files, including a fixed antireflection coating test. The default replay ships five study builders. The [full panel runner](benchmarks/panel.py) accepts additional local inputs for all 56 designs. The report covers all 16 studies and distinguishes the other local inputs awaiting review.

## Run your first cell

From the repository root, with stable Rust and Cargo installed, run

```sh
cargo build --release --locked
cargo run --release --locked -- csv examples/junction.yaml
```

The [synthetic n/p junction](examples/junction.yaml) under 650 nm light gives **36.36 mA/cm²** short-circuit current density, **0.526 V** open-circuit voltage and **13.71%** efficiency. These numbers check the installation. The light is monochromatic.

| Workflow | Starting point |
| --- | --- |
| Interactive | Install Node.js with npm, run `npm --prefix ui ci`, then `npm --prefix ui run dev` with Python 3 available. Open [the local workbench](http://127.0.0.1:4317/). Change the emitter thickness and compare runs |
| Desktop | Install the [Tauri build prerequisites](https://v2.tauri.app/start/prerequisites/). After npm setup run `npm --prefix ui run desktop -- --no-bundle`. Launch `desktop/target/release/solarx-desktop` |
| Python | In a virtual environment run `python -m pip install ".[arrays]"`. See the [sweep and NumPy examples](docs/en.md#python) |
| Automation | Run `cargo run --release --locked -- run examples/junction.yaml 5` for a JSON record including cell and face profiles at scan index 5 |

## Explore optional physics

Open [selective contacts](examples/contacts.yaml), a [degenerate emitter](examples/statistics.yaml) or a [forward and reverse ion scan](examples/ion-scan.yaml). The [bilingual model guide](docs/physics.md) covers local AM1.5G and absorption CSV import, mesh refinement, model combinations and time-step checks. All bundled examples use synthetic inputs. After installing the Python package, run `python benchmarks/model_controls.py` to separate mesh and statistics effects in 16 baseline scenarios.

## What the benchmarks tell us

**16 studies · 76 comparisons · 5,251 calculation jobs.** These counts include retrospective scans and controls. The [research summary](benchmarks/atlas-results.md) separates published simulations from experiments. This public preview includes reruns for X01, E04 and three silicon studies. Other study inputs and detailed ledgers await redistribution review. In 19 designs with both published simulations, the mean absolute efficiency gaps are 0.817 percentage points to SCAPS and 2.221 to wxAMPS. The two published series differ by 2.420 points. These are related studies and use different optical assumptions.

**Crystalline silicon.** In [nine experimental groups](benchmarks/silicon-results.md), a contact sensitivity test reduced the mean absolute efficiency gap from 3.869 to 1.524 points while increasing the voltage gap from 27 to 50 mV. The [new finite-velocity boundary](docs/physics.md) gives 1.528 points and 50.6 mV on the same groups. The model still misses differences between mono and multicrystalline devices. See the [physical interpretation and rerun commands](benchmarks/atlas-results.md#replay--重算).

![One-factor sensitivity in 47 baseline designs. Bars show maximum efficiency change, dots show medians.](docs/figures/sensitivity.svg)

### Reproducible baseline

![X01 · Matched simulated PCE for six electron transport layers. SolarX varies much less than either published series.](docs/figures/x01.svg)

**Two studies, 36 computed cases.** A case is one scenario, sensitivity run or grid check. The counts do not represent independent experiments. The protocols use synthetic light and approximate absorption. Published reference numbers enter only during scoring.

| Study | Comparison | Observation |
| --- | --- | --- |
| [X01 · Hossain et al.](https://doi.org/10.1038/s41598-023-28506-2) | Six CsSnCl₃ stacks, Table 6 | Mean absolute efficiency differences of **0.793 percentage points** against the reported SCAPS simulations and **5.231** against wxAMPS. The transport-layer ranking differs |
| [E04 · Mohamad et al.](https://doi.org/10.1016/j.heliyon.2024.e31193) | Optimized silicon junction, Table 4 | SolarX gives **10.516%**, 3.664 percentage points below the published wxAMPS result. The fabricated samples are separate |

Inspect [X01/E04 assumptions and credit](benchmarks/protocol.md) and [differences and sensitivity](benchmarks/results.md). The chart adapts selected simulation values from Hossain et al., Table 6, under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Recompute the reports and both figures after the release build with

```sh
python3 benchmarks/reproduce.py
python3 benchmarks/report.py --check
python3 benchmarks/figures.py --check
```

Open a generated input such as `outputs/papers/WS2-t1-m1.json` in the workbench. The adjacent `.result.json` contains the corresponding curve and profile.

## Numerical scope and development

The [transport specification](specs/DD-001.md) describes the finite-volume discretization, Scharfetter–Gummel fluxes, recombination, Beer–Lambert generation and terminal circuit. The [guide](docs/en.md) covers units, signs, limits, API, troubleshooting, build targets and checks. The [roadmap](docs/roadmap.md) and [paper shortlist](docs/papers.md) are planning documents in Chinese.

```sh
cargo test --release --locked
python3 tools/check_policy.py
python3 -m unittest discover -s tests -v
```

SolarX-1D is an independent implementation inspired by the pioneering work of [SCAPS-1D](https://scaps.elis.ugent.be/), [AMPS-1D](https://doi.org/10.1109/PVSC.2013.6744152) and related research. No affiliation, endorsement or native file compatibility is claimed. We follow a [clean-room contribution process](CONTRIBUTING.md). This research preview includes AI-assisted development. Independent human review, rights review and release approval remain open.

Original code is licensed under [Apache-2.0](LICENSE). Paper material and dependencies retain their own terms. When reporting results, cite the exact commit, methods and input sources, disclose assumptions, and retain failed cases.
