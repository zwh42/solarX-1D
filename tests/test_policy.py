"""Run each policy scenario in a disposable repository with synthetic files."""

import json
from pathlib import Path
import subprocess
import tempfile
import unittest

from tools import check_policy as policy


class PolicyTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()
        subprocess.run(["git", "init", "-q"], cwd=self.root, check=True)
        self.register = self.root / policy.REGISTER
        self.records = []
        for number, path in enumerate(sorted(policy.REQUIRED)):
            self.add(f"FIX-{number}", "governance", path)
        (self.root / "LICENSE").write_bytes((policy.ROOT / "LICENSE").read_bytes())
        self.add("CASE-1", "spec", "specs/CASE-1.md")

    def write(self, path, content="test"):
        file = self.root / path
        file.parent.mkdir(exist_ok=True, parents=True)
        file.write_text(content, encoding="utf-8")

    def add(self, key, kind, path, **extra):
        self.write(path)
        self.records.append(
            dict(
                id=key,
                kind=kind,
                paths=[path],
                basis="fixture",
                sources=["https://example.org/test"],
                **extra,
            )
        )

    def check(self):
        self.write(policy.REGISTER, json.dumps({"version": 1, "records": self.records}))
        policy.check(self.root, policy.worktree_files(self.root))

    def test_complete_chain(self):
        self.add("IMP-1", "implementation", "src/cell.cpp", spec="CASE-1")
        self.add("VER-1", "verification", "tests/cell.cpp", spec="CASE-1")
        self.add("SYN-1", "synthetic", "examples/input.json", spec="CASE-1")
        self.check()

    def test_unregistered_file(self):
        self.write("docs/extra.md")
        with self.assertRaisesRegex(ValueError, "unregistered"):
            self.check()

    def test_forbidden_even_when_registered(self):
        for path in (
            "examples/cell.def",
            "examples/stack.material",
            "examples/installer.exe",
            "examples/source.zip",
            ".github/workflows/upload.yml",
        ):
            with self.subTest(path=path):
                self.add("SYN-1", "synthetic", path, spec="CASE-1")
                with self.assertRaisesRegex(ValueError, "forbidden"):
                    self.check()
                self.records.pop()
                (self.root / path).unlink()

    def test_tracked_file_still_checked_when_ignored(self):
        self.write("private.def")
        subprocess.run(["git", "add", "-f", "private.def"], cwd=self.root, check=True)
        self.add("GOV-1", "governance", ".gitignore")
        self.write(".gitignore", "*.def")
        with self.assertRaisesRegex(ValueError, "unregistered"):
            self.check()

    def test_missing_verification(self):
        self.add("IMP-1", "implementation", "src/model.py", spec="CASE-1")
        with self.assertRaisesRegex(ValueError, "missing verification"):
            self.check()

    def test_missing_spec(self):
        self.add("VER-1", "verification", "tests/example.py", spec="CASE-2")
        with self.assertRaisesRegex(ValueError, "missing specs"):
            self.check()

    def test_duplicate_path(self):
        self.records[0]["paths"].append(self.records[1]["paths"][0])
        with self.assertRaisesRegex(ValueError, "duplicate path"):
            self.check()

    def test_duplicate_id(self):
        self.records[0]["id"] = self.records[1]["id"]
        with self.assertRaisesRegex(ValueError, "duplicate id"):
            self.check()

    def test_duplicate_json_keys(self):
        self.write(policy.REGISTER, '{"version":1,"version":1,"records":[]}')
        with self.assertRaisesRegex(ValueError, "duplicate JSON key"):
            policy.check(self.root, policy.worktree_files(self.root))

    def test_spec_needs_sources(self):
        self.records[-1]["sources"] = []
        with self.assertRaisesRegex(ValueError, "spec needs sources"):
            self.check()

    def test_non_text_assets(self):
        for content in ("abc\x00def", "version https://git-lfs.github.com/spec/v1"):
            self.write("README.md", content)
            with self.assertRaisesRegex(ValueError, "binary or LFS"):
                self.check()

    def test_symlink(self):
        readme = self.root / "README.md"
        readme.unlink()
        readme.symlink_to("LICENSE")
        with self.assertRaisesRegex(ValueError, "symlink"):
            self.check()

    def test_license_replacement(self):
        self.write("LICENSE", "different terms")
        with self.assertRaisesRegex(ValueError, "LICENSE differs"):
            self.check()

    def test_rust_chain_and_build_files(self):
        self.add("IMP-2", "implementation", "src/lib.rs", spec="CASE-1")
        self.add("VER-2", "verification", "tests/transport.rs", spec="CASE-1")
        self.add("BUILD-1", "build", "Cargo.toml")
        self.check()
        self.add("BUILD-2", "build", "build.rs")
        with self.assertRaisesRegex(ValueError, "forbidden"):
            self.check()

    def test_no_unreferenced_paper_or_foreign_deck(self):
        self.add("PAPER-1", "literature", "benchmarks/note.md", spec="CASE-1")
        with self.assertRaisesRegex(ValueError, "DOI required"):
            self.check()
        self.records[-1]["sources"] = ["https://doi.org/10.0000/example"]
        self.add("PAPER-2", "literature", "benchmarks/raw.def", spec="CASE-1")
        self.records[-1]["sources"] = self.records[-2]["sources"]
        with self.assertRaisesRegex(ValueError, "forbidden"):
            self.check()

    def test_figure_safety(self):
        self.add("PLOT-1", "figure", "docs/figures/test.svg", spec="CASE-1")
        for body in (
            "<script/>",
            '<path fill="url(https://example.org)"/>',
            '<g onclick="hello"/>',
        ):
            self.write(
                "docs/figures/test.svg",
                f'<svg xmlns="http://www.w3.org/2000/svg">{body}</svg>',
            )
            with self.assertRaisesRegex(ValueError, "unsafe SVG"):
                self.check()

    def test_build_script_and_ui_cannot_skip_review(self):
        for path in (
            "desktop/build.rs",
            "ui/src/chart.tsx",
            "benchmarks/run.py",
            "examples/cell.yaml",
        ):
            with self.subTest(path=path):
                self.add("BUILD-3", "build", path)
                with self.assertRaisesRegex(ValueError, "forbidden"):
                    self.check()
                self.records.pop()
                (self.root / path).unlink()

    def test_incomplete_doi(self):
        self.add("PAPER-3", "literature", "benchmarks/test.yaml", spec="CASE-1")
        self.records[-1]["sources"] = ["https://doi.org/10.1234"]
        with self.assertRaisesRegex(ValueError, "DOI required"):
            self.check()
