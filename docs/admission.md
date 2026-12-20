# Research build admission

The owner selected Rust, Python and a cross-platform workbench. This change
adds a narrow file policy before introducing the implementation. Local
research work is not approval to merge, release, redistribute source material
or represent an independent scientific review.

- Only named build manifests and lockfiles are accepted. Do not vendor a
  package tree. Review direct and transitive licenses and advisories before
  distribution. CI has no publication credentials.
- Source, UI and test records require a scientific specification reference.
  Educational devices remain synthetic. An authored reconstruction from
  literature instead requires a dedicated record, paper DOI link, methods
  and assumptions in the accompanying report. No third-party files, grids,
  screenshots, parameter libraries or measured curves are admitted.
- Figures must be local, self-contained SVG without scripts, foreign objects,
  embedded files or external requests. Charts are generated from reported
  runs. New data and figures remain subject to manual review.
- The checks cover registered paths and structural constraints only.
  Re-run the policy suite and inspect the changes before merge.

UI and benchmark scripts are executable contributions and cannot enter as
manifests. Restrict their roots, pin dependencies, and review import and
process boundaries. YAML is treated as data with duplicate keys, expansion
and implicit file access disallowed. No desktop build script exemption.
