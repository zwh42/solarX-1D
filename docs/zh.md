![SolarX-1D · 由合成单结算例生成的 J–V 曲线与最大功率点](figures/solarx.svg)

[相干薄膜、IQE 和界面输运](spectral.md) · [16 篇论文复算与对照](../benchmarks/g173.md)


[English README](../README.md) · [English guide](en.md) · [数值验证与本机测试](checks.md) · [架构](architecture.md) · [路线图](roadmap.md)

# SolarX-1D 中文手册

在图形界面里按层搭建太阳电池，计算 J–V 曲线，再查看光生载流子在哪里产生、输运和复合。桌面端、浏览器、Python 和命令行共用一套 Rust 求解器和[可读器件文件](../examples/junction.yaml)。

**研究预览版**支持一维稳态漂移扩散及[实验性瞬态扫描](physics.md)。已对 [16 篇研究](../benchmarks/atlas-results.md)开展回顾性近似重建，包含[传统晶硅专项](../benchmarks/silicon-results.md)。现有证据不足以声称已能准确预测实验，或在性能、精度上全面超越其他工具。

## 第一次计算

以下命令均从仓库根目录运行。准备稳定版 Rust、Cargo、原生链接器，内核清单要求 Rust 1.89 起。脚本使用 Python 3.10 及以上。本机测试使用 Python 3.12、Node.js 26 和 npm。Windows 使用 MSVC 工具链，可执行文件加 `.exe`，若没有 `python3` 命令则用 `python`。首次构建要联网获取依赖，求解使用本地数据。

```sh
mkdir -p outputs
cargo build --release --locked
target/release/solarx check examples/junction.yaml
target/release/solarx run examples/junction.yaml 5 > outputs/result.json
target/release/solarx csv examples/junction.yaml > outputs/curve.csv
target/release/solarx eqe examples/junction.yaml 1
target/release/solarx batch 2 examples/intrinsic.json examples/junction.yaml
```

仓库检查前将生成文件移出工作树，或放在忽略目录 `outputs/` 下。合成 n/p 结在 650 nm、1000 W/m² 单色光下的 Jsc 约 **36.36 mA/cm²**，Voc 约 **0.526 V**，FF 约 **71.66%**，效率约 **13.71%**。这些数值用于核对安装。它们没有采用标准太阳光谱。[暗态本征层](../examples/intrinsic.json)在零偏压下电流为零，无发电效率。

- `check` 输出补全默认项的 JSON。输入路径写 `-` 表示从标准输入读取 UTF-8 文本。
- `run` 导出完整结果。最后一个参数选择从 0 开始的空间剖面索引，默认 0。上例 5 指第六个偏压点。`csv` 只导出曲线。
- `eqe` 的可选参数是单色探测功率，单位 W/m²，默认 1。依次关闭其他光源和指定光生率，扣除暗态 Jsc。输出为小数，图上显示百分比。设置串联电阻时，暗态与探测态扫描都要覆盖端口短路点。
- `batch` 使用 1–64 个工作线程，按输入顺序处理 1–10000 份器件。输入非法会在派发前终止。求解失败的记录保留索引及错误，整个批命令返回非零退出码。

## 跨平台工作台

1. 安装 Node.js 后运行 `npm --prefix ui ci`。浏览器版先完成上面的 Rust 构建，依次执行 `npm --prefix ui run build` 和 `python3 src/serve.py`，打开 [127.0.0.1:4317](http://127.0.0.1:4317/)。端口被占用时加 `--port 4318`。Ctrl+C 结束服务。仅供本机使用，每次最多同时计算四个作业，单次上限 180 秒，不向公网暴露。
2. 桌面版先安装 [Tauri 2 各平台依赖](https://v2.tauri.app/start/prerequisites/)，执行 `npm --prefix ui run desktop -- --no-bundle`，打开 `desktop/target/release/solarx-desktop`。macOS 可改用 `npm --prefix ui run desktop -- --bundles app` 在 `desktop/target/release/bundle/macos/` 生成本地应用。桌面端另启受限 Rust 子进程，不依赖 Python 服务。Windows、Linux 已配置 CI，仍待原生环境实测。
3. 首次启动自动运行单结示例。点击“中文”，选中 Emitter，把厚度从 200 改成 250 nm，点击“运行模拟”，在历史表勾选 #01 叠图。点击历史名称会用该次输入替换草稿。展开“层厚扫描”，从当前厚度到指定终点等距取 2–8 个值，含两端，遇到首次失败停止。内存保留最近 12 次成功结果，可另叠加四条旧曲线。退出前导出要保留的内容。
4. “实验条件”可改温度、结电压、电阻和光照。通过“编辑完整器件 JSON”修改其余参数。移动层时其右侧界面项一起移动，务必核对相邻材料。保存按钮导出当前草稿 JSON，不保留 YAML 注释。请保留原稿并校验导出的文件。
5. J–V 和 P–V 在截点齐备时默认聚焦发电象限，可勾选“完整扫描”。圆点对应分段线性 J–V 上的最大功率点。其余页面显示带边及准费米能级、浓度常用对数、产生与净复合率、1 W/m² 单色探测 EQE。改变剖面电压会按已有结果的输入重算。修改草稿后，旧结果有明确标识。
6. JSON 保存完整计算，EQE 页则保存器件与探测结果。J–V CSV 导出端口曲线，HTML 生成可离线打开的图表和输入报告，分享前检查其中的来源说明与对比器件。展开“求解诊断”，检查整条曲线最大电流差与当前剖面的残差、方程及单元号。
7. 诊断区的“分层转录表 CSV”按左至右顺序列出物理量，厚度由 nm 转成 µm，寿命由 ns 转成 s，净掺杂拆为施主和受主两列。关闭 SRH 时对应项留空。手工转录时仍需单独核对光学、接触、界面与电路。详见[转录原则](device-format.md)。不读写 SCAPS、AMPS 或 wxAMPS 原生文件。

## Python

在虚拟环境中安装，`arrays` 额外安装 NumPy。使用同一套 Rust 内核。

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

文本可直接交给 `solarx.loads(text)`。校验或单次求解错误抛出 `ValueError`。批量 `sweep` 按 1–10000 条分块，计算时释放 GIL。当前块输入非法时抛出异常，合法器件不收敛则单独记录。数组是数值列副本。Rust 调用方可用 `Device::parse`、`simulate`、`eqe`、`batch` 或 `run_with_progress`，进度回调返回 false 可在延拓步之间取消。

## 器件格式 v1

以 [junction.yaml](../examples/junction.yaml) 和 [intrinsic.json](../examples/intrinsic.json) 为准。使用自包含 YAML 子集或 JSON，最大 1 MiB。禁止别名、外部引用、重复键、未知字段与可执行表达式。[输入校验代码](../src/input.rs)列出完整范围。

| 字段 | 含义及约束 |
| --- | --- |
| `schema_version`、`name`、`source`、`temperature_k` | 整数 1、非空名称、非空来源、100–600 K 均匀温度。标明数据出处及修改 |
| `layers` | 从左侧入光面依次排列 1–64 层。每层 `id` 唯一，`thickness_nm` 为正，`cells` 为正整数。器件总计 2–16384 个有限体积单元，每层均匀 |
| `gap_ev`、`affinity_ev`、`epsilon_r`、`nc_cm3`、`nv_cm3` | 带隙和电子亲和能用 eV，相对介电常数无量纲，导带和价带有效态密度用 cm⁻³ |
| `mu_n_cm2_vs`、`mu_p_cm2_vs`、`doping_cm3` | 电子及空穴迁移率用 cm²/(V·s)。净掺杂为电离施主减受主，单位 cm⁻³，负值为 p 型 |
| `spectrum`、`absorption_cm1` | 顶层光谱最多 4096 个波段，`wavelength_nm` 严格递增，`power_w_m2` 为**各波段已积分的功率密度**，不可直接填每 nm 谱密度。每层按相同顺序给出吸收系数 cm⁻¹。暗态两处都填空列表。单元与波段数乘积不超过 800 万 |
| 可选层参数 | `generation_cm3_s` 叠加每 cm³ 每秒产生的载流子对，启用时总入射功率未知，停报效率。`radiative_cm3_s`、`auger_n_cm6_s`、`auger_p_cm6_s` 为辐射与俄歇系数。以上默认零 |
| `srh`、`right_sink` | 可选中性体复合与右边界面复合。前者含 `tau_n_ns`、`tau_p_ns`，后者含 `electron_cm_s`、`hole_cm_s`，都要求相对本征能级的 `offset_ev`。界面在左侧单元计一次，最右层禁止设置 |
| `scan` | `start_v`、`end_v` 均为 −10 到 +10 V 的结电压，`points` 取 2–4096，含两端。相等时取 1 |
| `circuit` | 可选。串阻 `series_ohm_cm2` 默认为零，并阻 `shunt_ohm_cm2` 默认为 null 即开路。适用时将 Ω 值乘有效面积 cm² |
| `solver` | 可选。`iterations` 为迭代上限，默认 100，范围 1–500。`tightening` 默认 1，范围 1–1000，越大则三项收敛判据越严 |

## 物理方向与排错

以左接触为电势参考，右正偏使左 n 右 p 结正向导通。常规电流沿 +x，发电象限交付功率为正。电流密度用 A/cm² 时，Jout = J − Vj/Rsh，V = Vj − Rs Jout。程序线性插值求 Jsc 与 Voc，在每一段上最大化 VJ。缺少过零括区、端电压非单调、多发电分支或功率未知会使部分指标缺失。先查方向与覆盖范围，再细化电压步长。

`curve` 使用 V、mA/cm²、mW/cm²。`profile.cells` 含深度、单元宽度、电势、带边、准费米能、浓度和产生复合率。`profile.faces` 含电位移 C/m² 和电子、空穴电流 A/m²。摘要为校验后序列化器件的 SHA-256，含名称与求解选项。原文件、运行结果、提交号和环境另行归档。

核心采用 SI 与 f64、热电压缩放、指数拟合、解析导数、阻尼 Newton、带主元带状消元和电压延拓。收敛同时考察缩放残差、修正量及总电流极差。失败时看单元号、方程、掺杂符号、态密度、寿命、吸收系数单位及界面顺序。依次测试暗态平衡、光照和小偏压步长，再加密网格并收紧容差。记录所有失败及改动。

默认模型采用玻尔兹曼统计、完全电离、理想欧姆接触、带阶处准费米能级连续和单程吸收。可选的选择性接触、反射、简并、带电陷阱、瞬态及离子迁移见[扩展模型与示例](physics.md)。尚不含干涉、隧穿和叠层耦合。温度变化不会自动更新材料参数。

## 论文和实验对照

先读[偏差归因与复跑命令](../benchmarks/atlas-results.md)。16 篇论文共 56 个情景、76 条对照，5,251 次计算包括控制试验和重复点。晶硅专项见[输入来源](../benchmarks/silicon.md)和[实测对照](../benchmarks/silicon-results.md)。在工作台依次打开 `outputs/silicon/S16-Cz-Al.json` 与 `outputs/silicon/S16-Cz-Al.contacts.json`，比较普通接触和受限制少子输运的 J–V。它们只用于诊断。光谱预滤的情景请按报告的外部入射功率核算效率。

[浮点补偿](../specs/FP-001.md)只在残差和修正量达标、总电流极差仍超标时触发。每个点的 `diagnostics.compensated` 表示是否启用，面上 `electron_log_drop_low` 和 `hole_log_drop_low` 给出无量纲差值低位。它不改变收敛门槛或接触条件。

### 公开版复算基线

![六种电子输运层的模拟效率对照](figures/x01.svg)

两项研究共 36 个计算任务，包含网格加密和寿命敏感性，不能按 36 个独立实验计数。均使用近似吸收模型和合成光谱。论文对照值只进入评分环节。

| 研究 | 观察 |
| --- | --- |
| [X01 · Hossain 等](https://doi.org/10.1038/s41598-023-28506-2) | 表 6 六种 CsSnCl₃ 器件的效率与原文 SCAPS、wxAMPS 模拟平均绝对差分别为 0.793、5.231 个百分点，输运层排名不一致。图中原文模拟值据表 6 改绘，采用 [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
| [E04 · Mohamad 等](https://doi.org/10.1016/j.heliyon.2024.e31193) | 优化硅结效率 10.516%，比表 4 的 wxAMPS 模拟低 3.664 个百分点。不能把另列的制备样品当作同一器件 |

```sh
python3 benchmarks/reproduce.py
python3 benchmarks/report.py --check
python3 benchmarks/figures.py --check
python3 benchmarks/timing.py
```

先构建 release。两篇的[协议](../benchmarks/protocol.md)与[结果](../benchmarks/results.md)分开维护。输入、逐次计算与汇总存放在 `outputs/papers/`，重跑前另存需保留的旧记录。可在界面打开 `outputs/papers/WS2-t1-m1.json`，同名 `.result.json` 为输出。检查命令逐项核对报告精度下的结果，差异需调查后才更新。

## 贡献与引用

本项目致敬 SCAPS-1D、AMPS-1D 等先驱工作，未获其官方背书。原始代码采用 [Apache-2.0](../LICENSE)，第三方内容各有条款。模型扩展先定适用域、反例与容差，再修改输入校验、输运导数、装配和测试。参见[贡献规则](../CONTRIBUTING.md)、[开发流程](pipeline.md)、[法律与学术争议](risks.md)、[来源登记](../governance/provenance.json)及[论文清单](papers.md)。本地开发有 AI 辅助，独立人工审查、权利核验及发布审批仍待完成。论文请分别引用所用版本、方法与输入来源，保留失败记录和近似假设。
