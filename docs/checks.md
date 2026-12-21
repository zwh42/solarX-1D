# Local evidence / 本机验证记录

[English guide](en.md) · [中文手册](zh.md) · [Scientific scope](verification.md)

The historical observations below refer to earlier local builds. The public snapshot includes the optional-model changes and five rerunnable studies. Local revision IDs refer to the development history. They document a local rerun by the implementer. Independent replication and release review remain outstanding.

下列结果对应研究构建 `3d20d64`，均为开发环境本机检查，仍待独立复跑与发布审查。

| Check / 检查 | Scope and result / 范围及结果 |
| --- | --- |
| Rust | 4 unit + 6 integration tests passed in debug and release. 带主元带状矩阵与稠密解、解析导数与中心差分、非零场泊松制造解、平衡及其反例、双极性电阻、光生守恒、网格与容差、界面、失败取消、电路与批次顺序 |
| Python | 3 tests passed with Python 3.12. CLI/binding parity, arrays, ordered batches with failure, invalid inputs. 入口一致性、数组、失败保留与非法输入 |
| Workbench / 工作台 | Playwright with Chrome and WebKit at 1440×900 and 390×844. Edit, validate, recover, cancel, restore, sweep, compare, inspect profiles, switch language and download. 两种尺寸均通过编辑、错误恢复、剖面、双语和导出测试，桌面宽度另测扫描与取消 |
| Desktop / 桌面 | Local macOS .app built. Its worker returned byte-identical JSON to the CLI for the synthetic junction. 原生窗口端到端交互、签名安装、Windows 与 Linux 实机仍待测试 |
| Literature / 论文 | [36 jobs](../benchmarks/results.md) plus 24 local E01 jobs, zero unscored cases. All reports and two generated SVGs passed regeneration checks. 60 次计算均可计分，代表三项研究，与实验一致性另计 |
| Governance / 治理 | 18 tests plus structural file checks. 只检查文件与来源结构，不能证明授权或物理有效性 |

## Expanded rerun / 扩展验证

The local solver at `d45b3a2` and protocols through `3187f4d` add two Rust checks and seven Python checks. All 12 Rust tests (debug and release), 3 Python API tests, 7 atlas tests, original report checks, Chrome/WebKit scenarios and the rebuilt macOS worker comparison passed. The [5,251 jobs](../benchmarks/atlas-results.md) were repeated on the same machine with five workers after an initial six-worker run. All four JSON result ledgers matched byte for byte. The locally archived pre-fix run retains 82 failures. The timing below remains tied to its earlier revision.

同机将并行数从 6 改成 5，独立目录重跑，四份结果记录逐字节一致。已重新测试 Rust、Python、浏览器、原始论文报表和 macOS 应用计算进程。原生窗口、其他操作系统和独立实验室的检验仍待完成。旧计时不代表最新构建。

## Optional-model validation / 扩展模型检查

20 Rust tests passed in debug and release. The Python API, synthetic CSV and local research checks passed. All 5,251 prior jobs reproduced their four local ledgers byte for byte. The [finite-contact study](physics.md) adds 27 solves. Synthetic triangular ramps with 9, 17 and 33 samples per leg gave successive RMS current differences of 1.405×10⁻⁷ and 7.324×10⁻⁸ mA/cm² with ions, 9.625×10⁻⁸ and 4.885×10⁻⁸ without. See `cargo test --release mobile_charge_and_time_convergence -- --nocapture`.

Chrome 和 WebKit 均通过两种宽度的界面测试，包括回扫末点、离子剖面、时间列导出和动态 EQE 禁用。macOS 应用计算进程在原始结及三个扩展示例上均与命令行逐字节一致。验证只覆盖合成光谱导入，未打包或测试第三方实测光谱。未做真实钙钛矿电池的迟滞验证。

## Batch time / 批量耗时

Local Apple M4, 24 GiB, macOS 26.7.3 arm64, AC power, low power mode off. rustc 1.100.1, Cargo release with thin LTO. Each sample launches the CLI, parses the same [128-cell input](../examples/junction.yaml) 16 times, solves 41 biases per device and reads the JSON summaries. The script rejects failures and any difference in ordered output. Three warmups per configuration followed by 30 alternating paired measurements. First is the first warmup, p95 uses nearest rank. No external simulator was run.

本次只比较本程序的串行与并行路径。每次包含启动、读入 16 份相同器件、求解与读取结果，不能代表全部材料或真实高通量负载。每组预热三次后交错计时 30 轮，有序汇总完全一致，失败为零。未统计峰值内存或控制系统调度。

| Workers / 线程数 | First (ms) | Median (ms) | p95 (ms) |
| ---: | ---: | ---: | ---: |
| 1 | 110.25 | 111.01 | 126.51 |
| 4 | 32.68 | 33.25 | 45.21 |

`python3 benchmarks/timing.py` prints all samples, environment, revision and digest. The input digest was `37b700344f78c91f51e8c1b22867891e2fe1dec8410013df1d13d1002b21014e`.

## Repeat / 重跑

Run from a checkout with Python bindings installed as described in the guide. For the UI test, start the local server in another terminal. Playwright uses its own Chromium build or set `CHANNEL=chrome` for installed Chrome. 安装 Python 绑定后在根目录执行，浏览器测试另开终端启动本地服务。图形测试需要 Node.js 依赖及浏览器。

```sh
python3 tools/check_policy.py
python3 -m unittest discover -s tests -v
cargo fmt --check
cargo clippy --locked --all-targets --features python -- -D warnings
cargo test --locked
cargo test --locked --release
cargo build --locked --release
python tests/python_api.py
python tests/optics.py
python tests/atlas.py
python benchmarks/silicon.py --workers 5
python benchmarks/si_contacts.py --workers 5
python benchmarks/si_report.py --check
python benchmarks/finite.py
python3 benchmarks/reproduce.py
python3 benchmarks/report.py --check
python3 benchmarks/figures.py --check
python3 benchmarks/timing.py
npm --prefix ui ci
npm --prefix ui run build
ui/node_modules/.bin/playwright install chromium
# Separate terminal / 另开终端运行 python3 src/serve.py
node tests/ui.mjs
```

The physical and numerical caveats in the [study protocols](../benchmarks/protocol.md) apply even if every command passes. 论文测试检测回归，不是对真实器件的精度认证。
