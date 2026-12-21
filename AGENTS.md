# SolarX-1D 项目约束

- 工作前读 `CONTRIBUTING.md` 和 `docs/pipeline.md`。涉及模型、数据、依赖、发布或宣传时读 `docs/verification.md` 与 `docs/risks.md`。
- 只用公开科学方法和有权使用的独立材料。不得搜索、下载、打开、执行、转写或向模型提供参考软件的受限材料。疑似污染时停止受影响部分，按争议流程处理，不在报告中复述内容。
- 先提交公开来源、推导、单位、边界、容差和反例规格，独立复核后另开实现变更。不要用参考软件的输出拟合实现，不要为让测试通过而改基准或放宽容差。
- 新文件须登记到 `governance/provenance.json`。不要代签贡献声明、虚构授权、评审、DOI 或运行结果。检查规则变更须单独说明原因并补反例测试。
- 完成前运行 `python3 tools/check_policy.py` 和 `python3 -m unittest discover -s tests -v`。明确区分规则检查、数值验证和实验验证。未经明确授权不上传、不发布、不更改远端权限。
