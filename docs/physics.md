# Optional physics / 可选物理模型

[English guide](en.md) · [中文手册](zh.md) · [Equations, assumptions and tests / 推导与验收](../specs/EXT-001.md)

Open a YAML example in the workbench. Use **Experiment → Advanced physics** for device settings and **Device → Material and interfaces** for each layer. Checkboxes fill in illustrative coefficients. Replace them with justified inputs. The full JSON editor and Python use the same fields. Removing the optional blocks restores the original equations.

在工作台中打开下列 YAML。进入“实验条件 → 高级物理”调整全局参数，在“器件结构 → 材料与界面”逐层设置。勾选后填入的数值仅为演示。每层都应核对单位和测量依据。完整 JSON 与 Python 使用相同字段。去掉可选配置后恢复原模型。

| Input / 输入 | What to inspect / 核对内容 |
| --- | --- |
| [contacts.yaml](../examples/contacts.yaml) | 138 cells after two passes, Jsc 47.929 mA/cm², Voc 0.62886 V. 有限速度前后接触、肖特基势垒、带电体与面缺陷、界面热发射、前后反射与网格加密 |
| [statistics.yaml](../examples/statistics.yaml) | 157 cells, Jsc 31.133 mA/cm², Voc 0.56101 V. 重掺杂发射极、费米–狄拉克统计、带隙收窄、掺杂和注入相关迁移率与俄歇增强 |
| [ion-scan.yaml](../examples/ion-scan.yaml) | 0 → 0.5 → 0 V, 81 samples over 8 ms. 查看第 0、40、80 点的离子分布，回扫沿用转折点状态 |

All three use synthetic 650 nm light. These are installation checks. The ion example is a model problem with no material calibration. 三例均使用合成单色光，仅供安装检查。离子算例没有针对具体钙钛矿做参数标定。

```sh
cargo build --release --locked
target/release/solarx run examples/contacts.yaml
target/release/solarx run examples/statistics.yaml
target/release/solarx csv examples/ion-scan.yaml 80
```

## Input choices / 配置约束

- `physics.front` and `rear` take positive electron and hole velocities in cm/s. A blank `barrier_ev` uses neutral contact electrostatics. A specified value pins the electron barrier. `material.right_emission` adds an interfacial transfer resistance. 速度分别控制两类载流子的交换，势垒以 eV 计。最右层不能再指定右侧界面。
- `material.defect` and `right_defect` use cm⁻³ and cm⁻² respectively, with capture in cm³/s. The sheet samples its left host. An enabled neutral SRH lifetime remains additive. 带电陷阱同时进入泊松方程和复合项。若寿命已包含同一损失，请移除重复项。
- `physics.fermi_dirac` excludes finite contacts, Schottky barriers, charged traps and thermionic transfer. Bulk recombination and mobility corrections are phenomenological. `material.auger` multiplies existing layer coefficients, which default to zero. 简并统计限于抛物能带。带隙收窄在两带平均分配，不能闭合带隙。俄歇增强需要非零基础系数。
- `physics.optics` uses wavelength-independent front and rear reflectance from 0 to 1. Incoherent passes omit interference and scattering. `adaptive` bisects at material transitions and large equilibrium potential steps for 1–8 passes, then freezes the mesh. Check `profile.cells[].width_nm` and `layer_index`. 只在平衡态加密，强注入下仍需另做网格收敛试验。总网格数上限 16,384，网格数乘波段数不超过八百万。
- `physics.transient.dt_s` is seconds per junction-voltage step. `reverse` adds a return leg, giving 2N−1 samples. The first point uses steady electrons and holes with uniform ions. One mobile species per enabled layer, sign ±1, blocking ends and uniform compensating background. No dynamic charged traps. 采用滞后电场推进离子，再隐式推进电子和空穴。大步长可能不稳定，应固定总时间，将每段点数从 N 增至 2N−1，同时将步长减半。正反扫的电流差也可能来自电子储存和位移电流，须与无离子对照。
- Dynamic results include `curve[].time_s`, `ion_cm3`, `ionic_a_m2` and `displacement_a_m2`. Profiles use zero-based indices. Terminal current includes transient terms. 不对动态扫描报告稳态效率或 EQE。选择同一电压时请核对时间和方向，按采样顺序读取 CSV。

## Local AM1.5G and absorption / 本地光谱与吸收

Use a locally authorized CSV in [G173 column order](https://www.nlr.gov/grid/solar-resource/spectra-am1.5). The reader uses wavelength in nm and the third column, Global Tilt in W m⁻² nm⁻¹. It integrates nonuniform bins by trapezoids and preserves incident power. Supply a second CSV per layer with the exact header `wavelength_nm,absorption_cm1`. Both wavelength axes must increase. Absorption must cover every spectral bin. No automatic download, extrapolation or renormalization.

光谱须覆盖 280–4000 nm，最多 4,096 个采样点。每层提供覆盖全波段的吸收系数，单位 cm⁻¹。请自行确认授权，记录实测条件、来源、文件版本和校验值。下列路径为占位示例，仓库仅用合成 CSV 检查导入。

```python
from pathlib import Path
import json
import solarx

device = solarx.load("examples/contacts.yaml")
lit = solarx.illuminate(
    device, "ASTMG173.csv",
    {"Emitter": "emitter.csv", "Base": "base.csv"},
    source="Replace with spectrum version, absorption sources and conditions",
)
out = Path("outputs")
out.mkdir(exist_ok=True)
(out / "illuminated.json").write_text(json.dumps(lit), encoding="utf-8")
result = solarx.simulate(lit)
print(result["incident_w_m2"], result["metrics"])
```

## Finite-contact check / 晶硅边界复算

Run `python benchmarks/finite.py` with the wheel installed. This retrospective check adds 27 solves to [protocol 04](../benchmarks/silicon.md). Use its original geometry and synthetic illumination with actual finite-velocity boundaries, without 04b's diagnostic skins. Adopt 10⁷ cm/s for majority carriers as an assumption. Minority speeds follow the 04b central values, 6×10⁴ cm/s at the front and 5×10⁴ or 3×10³ cm/s at the rear for Al-BSF or PERC. No per-group fitting. The original effective rear loss can overlap contact loss.

| Nine groups / 九组 | Voc (mV) | Jsc (mA/cm²) | FF (pp) | PCE (pp) |
| --- | ---: | ---: | ---: | ---: |
| Mean absolute difference to experiment / 实测平均绝对偏差 | 50.551 | 2.842 | 2.931 | 1.528 |
| Maximum shift at 4× mesh / 四倍网格最大变化 | 5.150 | 0.104 | 0.064 | 0.216 |

Tightening the solver tenfold changed no reported value at seven decimals in V, mA/cm² and percentage points. This does not bound model error. 相比[原始欧姆接触](../benchmarks/silicon-results.md)，效率偏差从 3.869 降到 1.528 个百分点，电压偏差却从约 27 增至 50.6 mV。原先的薄层扰动得到 1.524 个百分点。两种方法都提示前表面少子损失重要。两者使用相同的假设，不能相互独立验证。下一步需同片 EQE、暗态曲线、寿命和接触数据，特别要区分单晶与多晶。其他扩展模型未在这九组上联合标定。

## Separating mesh and statistics / 分离网格与统计效应

Run `python benchmarks/model_controls.py` to compare the same 16 nominal devices under four settings. Start with the public X01, E04 and 04 inputs. Enable three mesh passes at a threshold of one thermal voltage, Fermi–Dirac statistics, or both. Keep original ohmic contacts. Compare maximum power on the same 1000 W/m² external basis. The 64 jobs include repeated baselines. Inspect `outputs/model-controls-public.json` for input digests, cell counts, metrics and failures.

| Absolute efficiency shift (pp) / 效率绝对变化，百分点 | Mesh / 加密 | Statistics / 统计 | Both / 同时 |
| --- | ---: | ---: | ---: |
| Public 16 median / 公开 16 例中位数 | 0.00029 | 0.03151 | 0.03025 |
| Public 16 maximum / 公开 16 例最大值 | 0.10727 | 0.03765 | 0.15257 |
| Local 56 median / 本地 56 例中位数 | 0.00118 | 0.00186 | 0.00206 |
| Local 56 maximum / 本地 56 例最大值 | 1.53659 | 4.13429 | 4.13380 |

All 224 local runs completed. A second run gave the same serialized ledger. The 16 public inputs are a subset, with identical efficiencies. Large changes in the local stress cases are sensitivity signals. They provide no evidence of improved experimental accuracy by themselves.

本地 56 例包含公开的 16 例。单独加密时，[Z23](https://doi.org/10.1039/D3RA03996J) 从 22.443% 降至 20.907%，接近先前十六倍网格的 20.882%。单独切换统计时，[P06](https://doi.org/10.1155/2013/652695) 的 Cu₂Te 情景从 18.433% 变为 22.567%，同一研究的 ZnTe 情景仅变约 0.0007 个百分点。因此要逐层检查载流子浓度相对有效态密度的大小。简并修正尚不能与有限速度接触同时启用，不能将两项变化直接相加。
