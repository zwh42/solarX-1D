# Thin films and spectral response · 薄膜与量子效率

[English instructions](#operating-guide) · [光学规格](../specs/OPT-001.md) · [论文复算](../benchmarks/g173.md) · [基础物理](physics.md)

## 使用步骤

1. 在工作台打开 [films.yaml](../examples/films.yaml)，或把下文两条命令放在仓库根目录执行。合成例给出三个波长、一个寄生吸收层、有效吸收层以及界面势垒。它只用于检查程序。
2. 在“实验条件 → 高级物理”启用相干薄膜。入射和出射折射率均为实数。关闭原有标量反射率选项。可加独立的无损前减反膜，它不占用电学网格。关闭相干薄膜前先保存文件，关闭会清除折射率数组。
3. 在“器件结构 → 光学参数”逐层填入折射率 n 和吸收系数 α。勾选“仅寄生吸收”会消耗光子且不产生电子空穴对。层的电学参数仍然生效。超过 16 个波段时请在 YAML/JSON 或 Python 中编辑。新开启模型时自动填入的 1.5 仅为演示值。
4. 运行后在 EQE 页对比外量子效率、有效吸收和内部量子效率，下载光谱 CSV。数值文件为比例，图为百分数。无有效吸收时 IQE 为 null 或空。逐波长光子预算在运行 JSON 的 optical 数组。时间扫描不提供稳态 EQE。
5. 在左层“材料与界面”先启用右侧热发射，再按需启用 WKB。宽度用 nm，正势垒高度用 eV，有效质量用自由电子质量的倍数，尝试速度用 cm/s。不得在末层、简并统计模式或没有热发射的界面使用。仅适合探索固定薄势垒的有效输运速度，不包括场致带间隧穿和共振效应。

## Operating guide

Build with the Rust toolchain and install Python ≥3.10 as described in the [guide](en.md).

```sh
cargo run --release --locked -- run examples/films.yaml
cargo run --release --locked -- eqe examples/films.yaml 1
```

The browser and desktop share the same device editor. Enable coherent films under Experiment, set layer indices under Optical properties, then inspect EQE. Open the synthetic file first for a complete schema. Disabling the model clears the per-layer index arrays. Save edits first. Use the raw file or API above 16 bins. Both scalar mirrors and a second reflection correction would double count losses, so the solver rejects that combination.

| Field | Definition |
|---|---|
| physics.coherent | incident_n and exit_n, positive real indices in [0.01,100] |
| physics.coating | optional index_n and thickness_nm for one nonabsorbing optical entrance layer |
| layers[].index_n | one real refractive index per spectral bin, required only in coherent mode |
| layers[].absorption_cm1 | α in cm⁻¹, same order as the strictly increasing wavelength bins |
| layers[].parasitic | false by default. True assigns zero pair yield to this layer in both optical modes |
| material.right_tunnel | width_nm, electron_ev, hole_ev, electron_mass_ratio, hole_mass_ratio, electron_cm_s, hole_cm_s. Positive rectangular-barrier inputs adding to right_emission |
| optical[] | Reflectance, transmittance, active and parasitic absorption, layer_absorption in device order |
| eqe, iqe | Dark-subtracted carriers per incident or actively absorbed photon respectively, at terminal short circuit |

The field recursion is algebraically equivalent to the normal-incidence transfer matrix. It evaluates decaying waves from opposite faces to avoid exponential growth. Exact integration on each cell preserves absorption when the equilibrium mesh changes. The solver checks R+T+A within 10⁻⁹. It has no diffuse scattering, texture, angular averaging, polarization mixing or partial coherence. A thick wafer under finely spaced fringes may need phase averaging. Refine both wavelength and mesh spacing. In this model subgap α produces pairs unless marked parasitic or explicitly removed by the user. Record that choice.

### Python

```python
import solarx
device = solarx.load("examples/films.yaml")
result = solarx.simulate(device)
probes = solarx.eqe(device, probe_w_m2=1.0)
print(result["optical"][0])
print(probes[0]["eqe"], probes[0]["iqe"])
print(solarx.integrated_current(device["spectrum"], probes))
print(result["metrics"]["jsc_ma_cm2"])
```

The last two currents use mA/cm². The integral tests linear superposition. Nonlinear recombination, contacts and series resistance can cause a difference. Repeat at several probe powers and verify the short-circuit bracket. A missing bracket is an error. A finite dark probe is distinct from a differential measurement around white-light bias.

The following example requires two user-supplied CSV files with header
`wavelength_nm,n,k`, real n and nonnegative extinction coefficient k.
Each table must cover every requested wavelength. No extrapolation,
implicit download or unit inference is performed. The reader converts
k to α at the original wavelengths, then interpolates n and α separately.

```python
stack = solarx.coherent_stack(
    device, device["spectrum"],
    {"Emitter": "front.csv", "Base": "absorber.csv"},
    incident_n=1.0, exit_n=1.5, parasitic=["Emitter"],
    source="Replace with sample, DOI, table version and temperature",
)
print(solarx.simulate(stack)["metrics"])
```

For AM1.5G use `solarx.read_g173(path)`. See the [replay protocol](../benchmarks/g173.md) before truncating optical coverage. Restricted illumination changes the denominator unless corrected. Initial presets are synthetic. No n,k data ship with the solver.

### Prospective measurements · 独立留出实验

Use different batches for calibration and testing. Freeze a list of
unlabeled devices before obtaining any measured outcomes. Each conditions
ID must identify a fixed protocol including area, spectrum, temperature
and scan direction. Keep the returned digest with an independent custodian.
Archive raw files and permissions outside the repository.

```python
from solarx.holdout import freeze, score
inputs = [dict(id="demo", batch="B", conditions="synthetic-300K", device=device)]
manifest, digest = freeze(inputs, calibration_batches=["A"], revision="demo-only")
# Synthetic exercise only. In real use, release labels after independent archiving.
labels = [dict(id="demo", batch="B", conditions="synthetic-300K",
               source="synthetic test", values={"voc_v": 0.5},
               uncertainty={"voc_v": 0.01})]
print(score(manifest, digest, labels))
```

Accepted quantities are voc_v, jsc_ma_cm2, ff_pct and pce_pct. Use absolute
uncertainties in the same units. Scores retain each signed difference,
unweighted MAE, missing counts and solver failures. This helper checks
IDs, declared batches and digest consistency. It cannot authenticate the
identity of a physical specimen, prevent deliberate leakage or establish
when a measurement was seen. No independent blind data are included.

留出集必须按实际工艺批次隔离。预测文件与摘要交独立保管后再接收标签，并保留测量来源、误差、温度与光照条件。上述示例完全由合成数据构成，不能据此宣称已通过盲测。
