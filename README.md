# SolarX-1D

SolarX-1D aims to provide an independent, open-source alternative for
one-dimensional drift–diffusion simulation of photovoltaic devices.
The project acknowledges the pioneering work behind
[SCAPS-1D](https://scaps.elis.ugent.be/) and
[AMPS-1D](https://doi.org/10.1109/PVSC.2013.6744152).
No affiliation with or endorsement by either project is claimed.

**Specification review.** This branch contains a clean-room development
policy, [six scientific specifications](specs/) and governance checks. There is no
solver release, verified device prediction or compatibility claim yet.
High-throughput screening, tandem devices and AI-assisted research remain goals.

## Start here

- Explore the [technical design](docs/architecture.md), [development roadmap](docs/roadmap.md),
  [device format](docs/device-format.md), [benchmark protocol](docs/benchmark.md)
  and [paper shortlist](docs/papers.md) (Chinese, proposals only).
- Read [contribution and clean-room rules](CONTRIBUTING.md) **before** opening an issue or PR.
- Review the [first analytical acceptance case](specs/EQ-001.md).
- Run the offline checks from a Git checkout with Python 3.10+.

```sh
python3 tools/check_policy.py
python3 -m unittest discover -s tests -v
```

The checks inspect file admission and provenance records. Human reviewers
assess rights, originality and scientific validity. Passing CI grants no
clearance to publish a simulator or make comparative claims.

## 设计与项目规则

[开发路线图](docs/roadmap.md) · [Rust、Python 与桌面架构](docs/architecture.md) ·
[可读器件文件](docs/device-format.md) · [基准协议](docs/benchmark.md) · [复现论文清单](docs/papers.md)

[开发、审查和发布流程](docs/pipeline.md) · [法律与学术争议处理](docs/risks.md) ·
[程序与物理验证要求](docs/verification.md) · [来源登记表](governance/provenance.json)

## License and citation

Original project work is licensed under [Apache-2.0](LICENSE).
Cite the exact commit used, its repository URL and the underlying methods
and data relevant to your research. Use a version-specific archival DOI
when one exists. Citation guidance does not add license conditions.
