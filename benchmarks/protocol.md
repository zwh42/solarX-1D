# Public reconstruction protocol · 01

Frozen after reading published summary values, before running SolarX on these
cases. These are open, retrospective **B-grade** reconstructions. They test
a well-specified approximation, not a claim of exact replication or blind
experimental accuracy. See [eligibility](../docs/benchmark.md).

**Inputs and credit.** Adapted selected physical parameters and scalar
comparators from [I. S. Mohamad et al., Heliyon 10, e31193 (2024), Tables
1 & 4](https://doi.org/10.1016/j.heliyon.2024.e31193) and
[M. K. Hossain et al., Scientific Reports 13, 2521 (2023), Tables 2–6](https://doi.org/10.1038/s41598-023-28506-2).
© respective authors, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
Retain this credit for the adapted case descriptions and reference facts.
Original project code is Apache-2.0. No original tables, plots, exported
devices or raw measurement files are distributed. Reconstructed inputs
are separately identified in the driver and carry a DOI and source note.
No parameters are fitted to the reported results.

- E04. Use the optimized n/p/p+ silicon structure, 1 µm emitter and
  9×10¹⁵ cm⁻³ donor density. Treat the current-density unit typo in Table 4
  as mA/cm², consistent with the reported PCE. Split the uniform base into
  mesh regions near the junction. For sensitivity, use 1, 10 (nominal),
  100 µs midgap lifetimes. Approximate absorption in all Si by
  10⁴ max(E−Eg,0)² cm⁻¹ with numerical energies in eV. Test the emitter
  doping sweep at the nominal lifetime. Table 2 fabricated samples lack a
  confirmed one-to-one match with the simulated optimum. Do not compute a
  prediction error by mixing these rows.
- X01. Resolve all six matched ETL / CsSnCl₃ / CBTS stacks in Table 6 at
  its stated 300 K, not the separate 273 K optimization setting. Use
  literature thicknesses from Table 5. Approximate ITO and Au as ideal
  neutral contacts at the semiconductor edges. Use transparent transport
  layers and absorber α = 10⁵ sqrt(max(E−Eg,0)) cm⁻¹. Use neutral midgap SRH
  with τ = 1/(Nt σ vth), Nt = 10¹⁵ cm⁻³, vth = 10⁷ cm/s and assumed
  σ = 10⁻¹⁵ cm². Repeat at 10× and 0.1× this cross-section. Treat interface
  entries as sheets of 10¹⁰ cm⁻² despite ambiguous volume units, with
  velocities σ vth Ns on the left side of each interface (DD-001).
  No extra series or leakage branch. Degenerate contact regions and ion
  migration are outside this approximation.
- Both. Approximate the sun by an independent 5778 K Planck distribution
  sampled at 10 nm midpoints from 280 to 4000 nm, normalized to 1000 W/m².
  This is a synthetic spectrum, **not AM1.5G**. The thermal shape omits
  atmosphere and spectral features. Absolute Jsc and PCE can shift.
  See [ETH lecture 21, Fig. 21.1](https://ethz.ch/content/dam/ethz/special-interest/chab/icb/shih-lab-dam/documents/IEM-lecture/Lecture_21.pdf#page=5).
- Report every nominal case, differences from each published simulation
  separately, the spread over lifetime assumptions, and a mesh doubling
  check. Keep failures and incomplete scans visible. Reference values are
  read only in the scoring step. A solver regression is distinct from the
  scientific disagreement. No score threshold is calibrated to these papers.

## 中文说明

按公开论文的器件信息独立重建两个 B 级案例系列。上方列出论文、表号及
CC BY 4.0 署名，参考值只在评分时使用，不参与求解或拟合。E04 对照表 4
的优化硅器件，扫描发射区掺杂。表 2 的制备样品与优化器件不一一对应，
不能用二者差异声称实测预测误差。X01 逐一计算表 6 的六种输运层，按
该表对比条件取 300 K，将 ITO、Au 简化为欧姆接触，按面密度解释界面
缺陷，透明输运层只参与电学计算。两组均用独立生成的 5778 K 热辐射谱
代替 AM1.5G，使用近似吸收系数。电子和空穴寿命均做十倍双向敏感性
分析，另将网格加密一倍。结果属于公开条件下的近似重建，不是复刻原软件、
全输入复现或盲测。不得按与论文的接近程度挑选寿命。
