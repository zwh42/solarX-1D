# 04 · Conventional crystalline silicon / 晶硅实测专项

Frozen after 02/03, before additional solves. This protocol uses existing
[DD-001](../specs/DD-001.md) models. Study selection favors experimental
controls, known dimensions, measurement conditions and paired changes.
All comparisons are retrospective. The original [E04](protocol.md)
wxAMPS **simulation** and local atlas remain unchanged.

| Study | Evidence and limits | 独立重建 |
|---|---|---|
| S16 | [Wang et al. §§2.1–2.2, Tables 3–4](https://doi.org/10.1155/2016/8982376), production groups measured under STC with calibrated reference cell. Certification applies to calibration cell only. | 单晶 Cz、多晶 Mc，各取常规 Al-BSF 与 PERC。195 µm 初始片厚，0.4 µm 结深。实测总电流按 238.95 和 243.36 cm² 换算。电阻不用来选点，另算一次实测电路。 |
| S20 | [Lv et al. Table 1 and §2.5, Fig. 3c–d](https://doi.org/10.1016/j.solmat.2019.110202), industrial mono-like material, quantum efficiency and production-line tests. | 取表中 170 µm、0.32 µm、150 µs、0.83 Ω cm。比较常规双层与三层背膜。电流用文中 EQE 积分数，效率用产线平均值，不混算。 |
| S23 | [Hsu et al. §2 and Table 2](https://doi.org/10.1155/2023/3312619), 2 × 2 cm² samples, 200 µm wafers, >4 µm back fields in two micrographs. | Al-BSF、PERC A、B 各取表 2 三片均值。表和正文的效率范围有差异，采用表中逐片数。A、B 的真实钝化差别未知，使用相同假设，绝不根据结果指定其损失。温度、光强按 STC 情景假设。 |
| S64 | [Green et al. efficiency tables v64, Table 2](https://doi.org/10.1002/pip.3831), independently tested UNSW and LONGi p-type PERC entries. | 只作数量级和覆盖范围参照。无匹配器件参数，不参与选点、误差或论文复现数。 |

Use n⁺ / p / p⁺ homojunctions at 298.15 K. Nominal 0.4 µm emitter unless
specified, 4.5 µm full rear region for Al-BSF or an effective 0.8 µm rear
region for PERC per S20. Split the base into 2 µm edges and an interior,
48/80/192/48/64 cells from front to rear. Use E04 material constants and
a 10 µs SRH lifetime for the doped regions. Adopt 10¹⁸ cm⁻³ back doping.
Use 10¹⁹ cm⁻³ emitter doping with mobility 200 cm²/Vs as a box approximation
(sheet resistance about 78 Ω/square at 0.4 µm near S20's 70). Use
1/(q μp ρ) for base acceptors at 450 cm²/Vs. Base lifetime 150 µs
from S20 for missing cases, including Mc as a negative control for
unmodelled grain effects. Use 2 Ω cm within S16's 1–3 range for S16/S23.
Set effective rear midgap velocities to 500 / 50 cm/s for full / local contacts.
These are proxies. At low injection S ≈ J₀ Na/(q ni²) gives order 10²–10³
and 1–10 cm/s for the metallized and passivated S20 rear regions. A local
opening fraction near 70/1200 (S16) mixes these scales. The p⁺ layer and
ideal contacts introduce their own losses. No quantitative surface claim.

Take 300 K B from [Richter et al.](https://doi.org/10.1016/j.egypro.2012.07.034)
and fixed high-doping Auger coefficients from [Dziewior and Schmid](https://doi.org/10.1063/1.89694)
as approximations across all layers. No injection-dependent enhancement
or bandgap narrowing. Include one diagnostic resetting DOS to match
9.7×10⁹ cm⁻³ intrinsic concentration at 300 K at fixed gap and Nc/Nv.
Use a sparse log-linear absorption estimate with rounded orders of magnitude
at 300, 400, 500, 600, 700, 800, 900, 1000, 1050 and 1100 nm based on
[Green and Keevers](https://doi.org/10.1002/pip.4670030303)
([300 K reference](https://www.beta.pvcdrom.org/pvcdrom/materials/optical-properties-of-silicon.html)).
Clamp endpoints, cut below 1.124 eV. For λ ≥900 nm multiply optical
depth by 1 for Al-BSF, 2 for PERC and 3 for S20 triple. This is a
long-wavelength path-length hypothesis motivated by the papers' EQE
discussion. It cannot reconstruct reverse illumination or interference.
Keep the original normalized synthetic illumination. No external shading
or broadband reflection. Use 0.5 / 0.7 Ω cm² effective series resistance
for Al-BSF / PERC (orders from S16, hence not an independent test),
open shunt, 0–0.8 V in 5 mV steps. No measured photocurrent as input.

Scan ρ = 1/2/3 Ω cm and τ = 15/150/1500 µs when unknown. Keep S20 values
fixed. At each point use optical depth multiplier 1/2/3 and 0.1/1/10×
rear speed, retaining the nominal combination. Add doubled and quadrupled
mesh, 10× tighter tolerance, no circuit, no Auger, adjusted DOS, 10 µs base,
and a common flat 40 mA/cm² equivalent generation across the wafer (no
efficiency). For S16 additionally replace the circuit with the area-scaled
table values, flagged as reuse. Compare all four scalar errors and paired
gains. Select one common missing ρ, τ, absolute **path multiplier for Al-BSF**
(1 or 2, PERC always one step higher) and rear speed multiplier on the
S16 Cz pair by pooled RMS per atlas 02, breaking ties in listed order.
Transfer unchanged to S16 Mc and S23. Do not select on S20, records or
individual cells. Include all failures. Output per-group ranges, control
effects, relevant reconstruction limitations and separate recorded values.
These constraints define an exploratory comparison, never a pass mark.

本轮固定材料与层结构近似，缺少的电阻率、寿命、背面复合与长波光程按上文扫描。
先由 S16 单晶两组共同选参数，再迁移到多晶和另一篇实验。另比较电路、
材料常数、统一光生、容差与网格的影响。未建模的局域接触、横向输运、晶界、
真实纹理、带隙收缩与非均匀扩散均限制推断。输入均为独立近似，实测标量
只作回顾对照。未完成独立核录和授权审核，不作发布级验证。

## 04b · Exploratory contact controls after 04 / 接触诊断

The first run shows substantial outward minority fluxes. Use only existing
DD-001 layers for a diagnostic perturbation. Keep 04 unchanged. Carve
1 nm out of an existing terminal layer. Keep its material, illumination,
majority mobility, recombination and doping. Vary only its minority
mobility. In the thin, field-free, no-generation diffusion limit the
minority flux into an ideal contact has magnitude q D Δc/d. To test a
finite speed S, set minority mobility to Sd/VT (d in cm, S in cm/s),
one cell in the thin region. This is a numerical series transport
resistance. It is neither a physical film nor an exact finite-velocity
boundary. The quasi-neutral low-injection estimate S ~ J₀ N/(q ni²),
using S20 contact orders and ni near 10¹⁰ cm⁻³, places an effective
emitter (10¹⁹ cm⁻³, J₀ near 10⁻¹³ A/cm²) around 6×10⁴ cm/s.
Rear p⁺ at 10¹⁸ cm⁻³ with fully metallized or mostly passivated
areas motivates orders 5×10⁴ and 3×10³ cm/s. Do not infer these rates
from the efficiency targets. Hold the phenomenological base sheet fixed,
so effective losses may be counted twice. Keep all baseline and
negative results. No selection on the new grid.

For all nine nominal cases run each side independently at ×0.1, 1, 10
and unchanged (all 16 pairs including the no-change rerun). Add central
both-side cases at 0.25 and 2 nm, a 1 nm no-mobility-change split,
a central both-side 4× parent mesh, and a 10× tighter solve. Check
the no-intervention control against 04 and independently sum both carrier
fluxes, bulk plus sheet losses, and generation at zero junction voltage.
Report any failures and sensitivity. A strong shift would motivate a
future derivation of finite contact fluxes with separate majority and
minority transfer. It cannot establish a true contact parameter.

首轮已知结果后的机理检查。保持内核和 04 原始记录。用已有分层模型将端部
极薄区域的少子迁移率改为 Sd/VT，近似有限传输，并检验厚度、拆层、网格和
容差的影响。它只用于检测边界假设是否重要。真实接触仍须独立表征。
