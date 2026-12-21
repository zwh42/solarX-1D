# 从光子收支到接触损失 / From incident photons to contact losses

[晶硅实验 / Si](silicon-results.md) · [04 & 04b](silicon.md) · [English](#english)

**结论。** 目前适合做器件假设检验和灵敏度分析。最值得先改的两项是接触的少数载流子边界和实际光学输入。现有证据不足以宣称在陌生材料上能预测绝对效率，也不足以替代三种参考工具。

16 篇器件研究，56 个器件或实验组情景，76 条对照。其中 58 条是论文模拟，18 条是实测对照，一条实测缺效率。原有三篇包含在内。参考值均来自论文，未直接运行其他软件。每条对照使用标量，缺少同条件原始 J–V、EQE 曲线。没有 A 级复现、独立盲测或正式的工具排名。分组、压力测试和已知答案均会影响结果。

| 比较对象 | 有效率的行数 | 标称效率平均绝对差，百分点 | 如何解读 |
|---|---:|---:|---|
| 论文中的 SCAPS | 33 | 2.601 | 合并 X 系列后按 7 个研究组等权为 4.217 |
| 论文中的 wxAMPS | 20 | 2.293 | X 系列和 E04 两组等权为 2.943 |
| 论文中的 AMPS-1D | 5 | 8.294 | 全部来自一篇 CdTe 研究，均含高掺杂压力层 |
| 02 实验 | 8 | 11.657 | E01 与两篇 Liu 研究分组等权为 11.824 |
| 04 新增晶硅实验 | 9 | 3.869 | 三篇论文，另算接触机制试验，保留原始结果 |

**最公平的同结构描述**来自 [X01](https://doi.org/10.1038/s41598-023-28506-2)、[X02](https://doi.org/10.1021/acsomega.2c05912)、[X03](https://doi.org/10.1039/D2RA06734J) 的 19 对。在这批器件上，SolarX 对 SCAPS 和 wxAMPS 的效率平均绝对差分别为 0.817 和 2.221 个百分点，原文两套工具之间为 2.420。结构相同不保证光学和默认参数一致。X01 的输运层排序仍有误，不能按效率接近程度选材料。三篇来自相关团队，不视为独立重复。

## 晶硅的主要线索

选择依据是对照组、输入可追溯性和测试工况。优先用 [Wang 等](https://doi.org/10.1155/2016/8982376)检验单晶和多晶各自从 Al-BSF 到 PERC 的变化，用 [Lv 等](https://doi.org/10.1016/j.solmat.2019.110202)检验工业 PERC 的背膜变化，再用 [Hsu 等](https://doi.org/10.1155/2023/3312619)检验能否跨工艺迁移。[Green 等的独立认证汇总](https://doi.org/10.1002/pip.3831)仅当量级参照，不能从认证效率猜出整套掺杂和接触参数。[E04](results.md) 仍只和优化仿真比。

在稳态下积分两条连续性方程，取 n 区朝光，零结压时有

```
J = q ∫ G dx − q ∫ R dx + Jn(背) + Jp(前)
```

当少子从错误的一侧离开时，最后两项为负。复合积分含中性界面损失。外端短路在有串阻时须单独插值。以 S16 单晶 Al-BSF 为例，36.392 − 0.261 − 5.984 − 0.573 ≈ 29.575 mA/cm²，最后一位受舍入影响。前端损失比体及界面复合大得多。默认欧姆端将两种载流子都钉在平衡浓度，相当于整个表面都可无限快交换载流子。真实器件有栅线、局域金属和钝化区，接触对两类载流子的传输能力不同。

- **机制试验 04b。** 保持吸收和总厚度不变，只在端部薄区限制少子输运。S16 单晶 Al-BSF 仅改前端时效率由 15.276% 变为 18.053%，仅改后端为 15.625%，同时改变为 18.515%。单纯拆层仍为 15.276%。端区从 0.25 到 2 nm 时为 18.545% 到 18.477%，四倍父网格为 18.730%。还须检查空间误差。薄区是机理探针，不能当作真实材料层或已验证的边界算法。
- **方向是否正确。** 同一单晶工艺，实测 PERC 比 Al-BSF 高 0.860 个百分点。原模型低 0.431，接触试验高 1.286。多晶实测仅高 0.150，当前模型仍给出 1.286。材料参数相同且未建模晶界，模型无法区分两组。S20 的背膜增益实测 0.150，接触试验 0.313。
- **误差抵消。** 九组效率平均绝对差由 3.869 降至 1.524 个百分点，Jsc 从 8.896 降到 2.918 mA/cm²，Voc 却由 0.027 升到 0.050 V。S23 的效率误差从 1.630 增至 2.736。即使 S16 多晶 Al-BSF 的效率只差 0.055 个百分点，仍有 +27 mV、−2.165 mA/cm²、+1.769 个百分点的三项误差。
- **缺参能否解决。** 在原接触下，S16 单晶两组共同选择落在 3 Ω cm、1500 µs、长波光程 2/3 倍、背面速度 0.1 倍。54 对中 21 对得分接近，单晶 PERC 仍差 −5.231 个百分点。继续极端化体寿命会掩盖边界问题。表内电阻按实测面积换算后，单晶 PERC 相对原电路只变 +0.004 个百分点。

## 用物理量定位偏差

![47 个情景的单因素效率变化。圆点是中位数，条形到最大值。](../docs/figures/sensitivity.svg)

上图限于 02。每个器件在指定范围内只改变一项，取相对标称的最大绝对变化。不同参数的扫描宽度和样本数不同。不能把柱长当作误差占比。

1. **光子预算。** 在无增益且只有一个活性层的阶跃吸收近似下，按 q ∫ Φ(E) dE 积分带隙以上光子。再用真实吸收和收集概率检查电流。W22 的 1.55 eV 对应约 800 nm，合成光谱最多 25.429 mA/cm²。[另一项 AM1.5 研究](https://doi.org/10.1063/1.4953336)在 300–800 nm 的可用电流约 27.2。[W22](https://doi.org/10.1016/j.heliyon.2022.e09800)报告约 33.3–33.6，采用文献吸收系数与背反射。光谱替换本身未必够。应核对 800 nm 以上响应、光学边与电学带隙、波长单位和归一化。现有比较不能判定原文违反守恒。S20 的 EQE 积分 40.2–40.5 也已超过本合成硅光谱的 39.673。
2. **带隙与能带偏移。** 带隙既控制吸收边，也通过 ni² = Nc Nv exp(−Eg/kT) 控制暗电流。对 [P02](https://doi.org/10.1016/j.egypro.2015.07.809) 使用表中 1.50 eV 得 0.985 V、26.243 mA/cm²。单独换成 [C13](https://doi.org/10.1155/2013/421076) 的 1.15 eV 得 0.645 V、37.783 mA/cm²，与论文的 0.668 V、35.76 更接近。两者成分未对齐，不能把 1.15 写回原文。L13 的 CdS 到 SnO₂ 按亲和势估计有 1.06 eV 上坡，须核对界面偶极、能带弯曲与输运。模型中吸收 28.159，复合 27.234，错误端流失 0.923，电流接近零。统一光生也接近零。
3. **开路与填充因子。** 稳态开路要求光生与全部净损耗平衡。选择性良好时，电压反映准费米能级分裂。端口串阻压降在开路为零。对 [E01](https://doi.org/10.1016/j.solener.2020.05.041) D-B，03 的电流差仅 +0.044 mA/cm²，但 Voc 高 0.233 V，FF 高 13.883 个百分点。若先忽略分流且保持同一光生，单二极管估计的等效饱和电流比为 exp(ΔV/nVT)，在 300 K、n=2 到 1 时约 91–8200 倍。仅为数量级诊断。应区分体复合、接触选择性、泄漏、相变和离子迁移，不能据此反推一个唯一的缺陷密度。
4. **高掺杂适用域。** [P06](https://doi.org/10.1155/2013/652695) 的五例都有掺杂达到或超过相应有效态密度的层。极窄带隙背层和高掺杂会放大载流子统计、能带、复合及接触近似的影响。Sb₂Te₃ 例效率低约 16.60 个百分点。须先处理简并统计、带隙收缩、真实接触及异质界面，再判断主因。不能由这五个压力例概括 AMPS-1D 的精度。
5. **数值与输入范围。** [FP-001](../specs/FP-001.md) 解决高导电层中两个近乎相同的对数活度作差时丢失微小增量的问题。同样的 3,838 次计算，失败数 82 → 0，44 个原已收敛的标称效率完全不变。原网格中所有成功的扫描行相同，P06-ZnTe 的 step5 效率变化小于 4×10⁻¹² 个百分点，bin5 最大电流极差变化小于 3×10⁻⁹ A/m²。没有放宽门槛。另有 63 个百倍寿命点无开路交点，扩到 1.8 V 后全数覆盖，仍不参与选点。
6. **独立残差与网格。** 02 的最大吸收积分差为 9.24×10⁻¹⁴ mA/cm²。四个标称案例局部连续性残差大于合成测试的 10⁻⁴ A/m²，最坏 3.50×10⁻⁴，收紧十倍后均低于 1.1×10⁻⁶。整体电流极差有独立的相对判据。网格加密四倍的效率变化中位数约 0.00053 个百分点，但 [Z23](https://doi.org/10.1039/D3RA03996J) 从 22.443% 降到 20.981%，16 倍为 20.882%，仍高于原文 11.6%。数值误差真实存在，解释不了全部差距。

## 如何判断扫描有没有用

用 Voc、Jsc、FF 的归一化均方根选点，避免重复把效率纳入目标。五条效率与三项乘积相差超过 0.5 个百分点，可能有舍入和组均值效应。13 个情景触及态密度筛查，另有两条只报告效率。均保留，按原始协议限制选点。

- **同一子集。** 可选的 21 条 SCAPS 和 16 条 wxAMPS 对照中，标称 → 事后最近点的效率平均绝对差分别为 2.415 → 1.518 和 2.546 → 0.890 个百分点。没有改变核心模型或据此恢复其他软件的设置。这是已知答案下的搜索结果。
- **迁移。** 02 的 D-B 最接近组合为吸收倍率 1、前层等级 2、寿命 250 ns、串阻 5 Ω cm²、并阻 1000 Ω cm²，17 组得分接近。只把光学组合移到 X 系列，SCAPS 差值从 0.800 增至 2.438，wxAMPS 从 2.221 增至 3.700 个百分点。03 的界面量级另参考[独立测量](https://doi.org/10.1002/aenm.202400965)，D-B 增加 2000 cm/s 后侧损耗后为 15.916%，实测 9.9%。前侧三档在该组合下同分。迁移给 D-A 和 D-C 后分别偏 +11.665 和 −1.759 个百分点，排序仍反向。不能设为通用默认参数。

下一步优先采集同片正反面反射和 EQE、校准光谱、暗态 J–V、不同照度下 Voc、稳定最大功率和正反扫历史。先对齐光生，再以选择性边界和独立测得的接触/体寿命约束电学，最后在新工艺上冻结参数验证。保留晶硅与薄膜两条独立验证线。

## English

The 16 papers contribute 56 design or group scenarios and 76 comparisons, including 58 published simulations and 18 experimental comparisons. One experimental row lacks efficiency. These retrospective reconstructions use approximate inputs and a normalized synthetic 5778 K spectrum. No legacy simulator was run. We lack matched raw J–V and EQE traces and independent data extraction. No case establishes A-grade reproduction, blind prediction or comparative superiority.

**Same devices.** On the 19 X-series designs with both simulations the mean absolute efficiency gaps are 0.817 pp to SCAPS and 2.221 pp to wxAMPS. The two published series differ by 2.420 pp. On all available rows those first two gaps are 2.601 and 2.293 pp. Equal weighting of related paper groups gives 4.217 and 2.943 pp. All five AMPS-1D cases are high-doping stress tests from one paper, with 8.294 pp mean absolute gap. Experimental gaps are larger in 02 (11.657 pp over eight efficiencies).

**Crystalline silicon.** [S16](https://doi.org/10.1155/2016/8982376) tests paired Al-BSF and PERC changes on mono and multicrystalline wafers. [S20](https://doi.org/10.1016/j.solmat.2019.110202) adds rear-stack optical changes and integrated EQE. [S23](https://doi.org/10.1155/2023/3312619) probes transfer to small samples. The [independently tested devices](https://doi.org/10.1002/pip.3831) are context only. The [nine-group study](silicon-results.md) uses one-dimensional surrogates for spatially localized contacts. It cannot resolve grain boundaries, texturing or lateral transport.

Integrating the continuity equations shows that front holes and rear electrons can drain generated current. In S16 Cz Al-BSF the zero-junction-voltage balance in mA/cm² is 36.392 absorbed less 0.261 recombination, 5.984 front and 0.573 rear losses. Terminal short circuit differs slightly due to series resistance. Suppressing minority transfer with the **exploratory thin-layer perturbation** in 04b changes efficiency from 15.276% to 18.053% for a front-only change, 15.625% for rear only and 18.515% for both. Only splitting the layers leaves it at 15.276%. At 4× mesh the two-sided value becomes 18.730%. This mechanism needs a separately validated finite-velocity boundary.

The paired Cz PERC gain changes from −0.431 pp to +1.286 pp against a measured +0.860 pp. The model predicts the same gain for multicrystalline devices, which gained just 0.150 pp. Across nine groups the absolute average efficiency gap falls from 3.869 to 1.524 pp. Current error falls from 8.896 to 2.918 mA/cm² but voltage error rises from 27 to 50 mV. S23 efficiency error grows from 1.630 to 2.736 pp. The calibrated missing-input grid with the original contacts also fails to recover the correct gain. Matching efficiency alone can mask cancellation.

**Other mechanisms.** In W22, a 1.55 eV step edge gives 25.429 mA/cm² under our light. An [independent 300–800 nm AM1.5 estimate](https://doi.org/10.1063/1.4953336) gives about 27.2. [W22](https://doi.org/10.1016/j.heliyon.2022.e09800) used literature absorption data and rear reflection. Check longer-wavelength response and normalization before interpreting its 33.3–33.6 mA/cm². In P02 the C13 gap assumption moves current from 26.243 to 37.783 mA/cm² and voltage from 0.985 to 0.645 V. The compositions are unverified. In L13-SnO₂ near-zero collection persists under flat generation. Investigate the large affinity step and omitted interface mechanisms.

D-B's exploratory choice in 02 has a 250 ns lifetime, 5 Ω cm² series and 1000 Ω cm² shunt with unchanged absorber law and strong front filtering. Seventeen combinations are close. Its optical assumptions worsen average X-series efficiency gaps from 0.800 to 2.438 pp and 2.221 to 3.700 pp. Even after the 03 interface scan, D-B current is within 0.044 mA/cm² but voltage and FF remain high by 0.233 V and 13.883 pp. Series voltage drop vanishes at open circuit. Check recombination, contact selectivity, leakage and time dependence independently. Transferring the same settings to D-A and D-C gives +11.665 and −1.759 pp with the wrong ordering. The smaller distances available through per-row selection against known simulation outputs (2.415 → 1.518 pp and 2.546 → 0.890 pp on eligible SCAPS and wxAMPS rows) do not generalize by construction.

**Numerics.** [FP-001](../specs/FP-001.md) reduced failures from 82 to zero in 3,838 jobs without changing thresholds. All 44 previously successful nominal efficiencies and all successful grid rows were unchanged. Only P06-ZnTe step5 and bin5 diagnostics differed among prior successes, by less than 4×10⁻¹² pp in efficiency and 3×10⁻⁹ A/m² in maximum current spread. All 63 incomplete stress sweeps bracketed open circuit on extension to 1.8 V. They remain excluded. Four local balance residuals above 10⁻⁴ A/m² dropped below 1.1×10⁻⁶ with 10× tighter termination. A 4× mesh changed nominal efficiencies by a median 0.00053 pp but shifted Z23 by 1.462 pp. Even at 16× mesh it gives 20.882% versus 11.6%. These contrasts measure sensitivity within a model. They cannot bound its physical bias.

Prioritize measured illumination, reflectance and EQE, selective contact tests, dark curves, light-dependent Voc, stabilized power and both scan directions. Freeze parameters before evaluating fresh samples.

## Replay / 重算

The local research total of 5,251 includes 3,838 jobs in 02, 563 in 03, 661 in 04 and 189 in 04b. Extended study inputs, measurement compilations and archives for 02–03 remain outside the public tree pending redistribution review. The sensitivity chart is a summary of local calculations. No third-party simulator was executed. Use the [protocol 01 commands](../README.md) for 36 X01/E04 jobs and the following for 850 silicon jobs plus the 27 new direct boundary checks.

扩展研究的输入、完整计分表和归档留在本地等待权利复核。公开版支持复算 X01、E04 和晶硅 04、04b 及新增的有限速度接触对照。5,251 是本地研究的计算任务数，包含重复控制点和压力测试。公开研究与本地研究有重叠。

```sh
python -m pip install ".[arrays]"
python tests/atlas.py
python benchmarks/silicon.py --workers 5
python benchmarks/si_contacts.py --workers 5
python benchmarks/si_report.py --check
python benchmarks/finite.py
```

Compare `outputs/silicon/S16-Cz-Al.json` with `outputs/silicon/S16-Cz-Al.contacts.json` in the workbench. Use the same new `--out` folder for all three silicon scripts to retain old results. Review any differences before updating reference values. See [finite-contact methods and limitations](../docs/physics.md).
