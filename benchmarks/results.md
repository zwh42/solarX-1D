# Paper reconstructions · 文献近似重建

36 jobs · 7 baseline devices · 2 studies · [assumptions, attribution & licenses](protocol.md)

Simulation-to-simulation comparisons under substituted optical and recombination assumptions. These are not measured errors. The devices in X01 share one study design. A small difference in efficiency alone cannot validate the physics.

下表比较独立重建和论文模拟，采用合成光谱与假设的复合参数。偏差不代表实测误差。同一研究中的六种器件不能作为六篇独立证据。

## Nominal SolarX results · 标称计算

| Case | Voc (V) | Jsc (mA/cm²) | FF (%) | PCE (%) |
|---|---:|---:|---:|---:|
| E04 / Si | 0.5026 | 26.7875 | 78.1019 | 10.5160 |
| X01 / PCBM | 1.0212 | 25.3782 | 81.7476 | 21.1856 |
| X01 / TiO2 | 1.0221 | 25.3786 | 81.9576 | 21.2597 |
| X01 / ZnO | 1.0258 | 25.3744 | 81.9970 | 21.3431 |
| X01 / C60 | 1.0220 | 25.3773 | 81.9273 | 21.2490 |
| X01 / IGZO | 1.0414 | 25.3713 | 79.6786 | 21.0524 |
| X01 / WS2 | 1.0281 | 25.3713 | 82.0361 | 21.3975 |

## SolarX − published simulation · 相对论文模拟的有符号差

pp = percentage points / 百分点. MAE rows are unweighted means of absolute differences for the six X01 structures only.

| Case | Reference | ΔVoc (mV) | ΔJsc (mA/cm²) | ΔFF (pp) | ΔPCE (pp) |
|---|---|---:|---:|---:|---:|
| Si | wxAMPS | -9.359 | -8.263 | -0.958 | -3.664 |
| PCBM | SCAPS | +11.184 | +0.248 | +0.848 | +0.716 |
| PCBM | wxAMPS | +31.184 | +8.588 | +0.828 | +7.666 |
| TiO2 | SCAPS | +12.119 | -0.841 | -0.072 | -0.490 |
| TiO2 | wxAMPS | +12.119 | +4.129 | -0.272 | +3.580 |
| ZnO | SCAPS | +15.802 | -0.846 | +0.067 | -0.377 |
| ZnO | wxAMPS | +25.802 | +5.114 | +1.167 | +4.883 |
| C60 | SCAPS | +22.034 | +2.217 | +3.707 | +3.079 |
| C60 | wxAMPS | +32.034 | +8.227 | +0.987 | +7.409 |
| IGZO | SCAPS | +21.401 | -0.769 | +0.989 | -0.018 |
| IGZO | wxAMPS | +21.401 | +3.861 | -0.161 | +3.582 |
| WS2 | SCAPS | +18.051 | -0.549 | +0.706 | +0.077 |
| WS2 | wxAMPS | +18.051 | +4.351 | +1.106 | +4.267 |
| X01 MAE | SCAPS | 16.765 | 0.912 | 1.065 | 0.793 |
| X01 MAE | wxAMPS | 23.432 | 5.712 | 0.754 | 5.231 |

## Sensitivity · 敏感性

Lifetime multipliers refer to the assumed SRH lifetimes. The last column is the change from doubling cells in every layer. Near mesh convergence does not remove model error.

前三列改变 SRH 寿命。末列为各层网格加倍后的效率变化，网格收敛不能消除模型误差。

| Case | 0.1× PCE (%) | Nominal (%) | 10× PCE (%) | ΔPCE mesh (pp) |
|---|---:|---:|---:|---:|
| Si | 9.506 | 10.516 | 11.198 | +0.00009 |
| PCBM | 16.656 | 21.186 | 23.901 | +0.00006 |
| TiO2 | 16.553 | 21.260 | 23.971 | -0.00015 |
| ZnO | 16.435 | 21.343 | 24.078 | +0.00001 |
| C60 | 16.573 | 21.249 | 23.963 | -0.00008 |
| IGZO | 16.192 | 21.052 | 24.041 | -0.00003 |
| WS2 | 16.422 | 21.397 | 24.138 | -0.00009 |

## E04 · emitter sweep / 发射区扫描

| Nd (10¹⁵ cm⁻³) | Voc (V) | Jsc (mA/cm²) | FF (%) | PCE (%) |
|---|---:|---:|---:|---:|
| 1 | 0.4351 | 31.7279 | 70.4823 | 9.7305 |
| 2 | 0.4588 | 29.5925 | 73.4080 | 9.9669 |
| 3 | 0.4713 | 28.5752 | 74.9325 | 10.0912 |
| 4 | 0.4800 | 27.9825 | 75.9198 | 10.1973 |
| 5 | 0.4861 | 27.5897 | 76.6952 | 10.2857 |
| 6 | 0.4914 | 27.3074 | 77.0909 | 10.3457 |
| 7 | 0.4956 | 27.0933 | 77.5916 | 10.4186 |
| 8 | 0.4997 | 26.9245 | 77.8321 | 10.4710 |
| 9 | 0.5026 | 26.7875 | 78.1019 | 10.5160 |

## Interpretation · 解读

E04 underestimates the published simulated short-circuit current. X01 has much less ETL-dependent current variation than the paper. Transparent transport layers and the same approximate absorber optics constrain this reconstruction. The simplified model does not reproduce the paper’s ETL ranking. Test measured absorption, interfaces and contact models independently before attributing discrepancies.

硅器件的短路电流低于原文模拟。X01 的短路电流随输运层改变的幅度远小于论文，效率排序也不一致。透明输运层、共同的近似吸收模型和理想接触限制了解释力。需要独立测量和分项验证才能判断偏差来源。

Recompute from the repository root / 在仓库根目录重跑

```sh
cargo build --locked --release
python3 benchmarks/reproduce.py
python3 benchmarks/report.py --check
```
