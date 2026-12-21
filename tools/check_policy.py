"""Check the current Git worktree against SolarX-1D's research-build admission rules."""

import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
from xml.etree import ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]
REGISTER = "governance/provenance.json"
LICENSE_SHA256 = "c71d239df91726fc519c6eb72d318ec65820627232b2f796219e87dcf35d0ab4"
REQUIRED = {
    "LICENSE",
    "README.md",
    "CONTRIBUTING.md",
    "AGENTS.md",
    ".github/workflows/policy.yml",
    ".github/pull_request_template.md",
    "tools/check_policy.py",
    "tests/test_policy.py",
    "docs/pipeline.md",
    "docs/verification.md",
    "docs/risks.md",
}
# New asset types and build systems require a separate policy review.
ALLOWED = {
    "governance": r"docs/[\w/-]+\.md|\.gitignore|\.gitattributes",
    "spec": r"specs/[A-Z][A-Z0-9]*-[0-9]+\.md",
    "build": (
        r"Cargo\.(toml|lock)|pyproject\.toml|desktop/(Cargo\.(toml|lock)|tauri\.conf\.json|capabilities/default\.json)|ui/(package(-lock)?|tsconfig)\.json"
    ),
    "implementation": (
        r"src/[\w/-]+\.(rs|py|cpp|hpp|cc|h)|python/[\w/-]+\.py|desktop/build\.rs|desktop/src/[\w/-]+\.rs|ui/(index\.html|src/[\w/-]+\.(tsx?|css))|benchmarks/[\w/-]+\.py"
    ),
    "figure": r"docs/figures/[\w-]+\.svg",
    "literature": r"benchmarks/[\w/-]+\.(json|yaml|md)",
    "verification": r"tests/[\w/-]+\.(rs|py|cpp|hpp|cc|h|mjs)",
    "synthetic": r"(examples|benchmarks)/[\w/-]+\.(json|yaml|csv)",
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def unique_keys(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, f"duplicate JSON key: {key!r}")
        result[key] = value
    return result


def read_text(root, path):
    file = root / path
    require(
        not any(
            p.is_symlink() for p in [file, *file.parents] if p.is_relative_to(root)
        ),
        f"symlink: {path!r}",
    )
    require(file.is_file(), f"missing or non-regular file: {path!r}")
    require(file.stat().st_size <= 1024 * 1024, f"file over 1 MiB: {path!r}")
    raw = file.read_bytes()
    require(
        b"\0" not in raw and not raw.startswith(b"version https://git-lfs."),
        f"binary or LFS pointer: {path!r}",
    )
    return raw.decode("utf-8")


def check_svg(content):
    require("<!" not in content and "<?" not in content, "SVG declarations disabled")
    try:
        svg = ET.fromstring(content)
    except ET.ParseError as error:
        raise ValueError(f"invalid SVG: {error}") from error
    ns = "{http://www.w3.org/2000/svg}"
    require(svg.tag == ns + "svg", "expected SVG")
    allowed = {
        "svg",
        "title",
        "desc",
        "g",
        "text",
        "tspan",
        "rect",
        "path",
        "line",
        "polyline",
        "polygon",
        "circle",
        "ellipse",
        "defs",
        "linearGradient",
        "stop",
        "clipPath",
    }
    for element in svg.iter():
        require(
            element.tag.startswith(ns) and element.tag[len(ns) :] in allowed,
            "unsafe SVG tag",
        )
        for name, value in element.attrib.items():
            require(
                not name.lower().startswith(("on", "{"))
                and name not in {"style", "href"},
                "unsafe SVG attribute",
            )
            if re.search(r"url|[\\:]|/\*", value, re.I):
                require(re.fullmatch(r"url\(#[\w-]+\)", value), "unsafe SVG resource")


def check(root, files):
    require(REGISTER in files, "missing provenance register")
    data = json.loads(read_text(root, REGISTER), object_pairs_hook=unique_keys)
    require(
        type(data) is dict
        and set(data) == {"version", "records"}
        and type(data["version"]) is int
        and data["version"] == 1
        and type(data["records"]) is list,
        "invalid provenance format",
    )
    ids, paths, specs, tests, implementations = set(), {REGISTER}, set(), set(), set()
    references = set()
    for record in data["records"]:
        require(type(record) is dict, "record must be an object")
        kind = record.get("kind")
        require(isinstance(kind, str) and kind in ALLOWED, f"invalid kind: {kind!r}")
        fields = {"id", "kind", "basis", "paths", "sources"}
        if kind not in {"spec", "governance", "build"}:
            fields.add("spec")
        require(
            set(record) == fields, f"wrong fields for {kind}: {set(record) ^ fields}"
        )
        key = record["id"]
        require(
            isinstance(key, str)
            and re.fullmatch(r"[A-Z][A-Z0-9]*-[0-9]+", key)
            and key not in ids,
            f"invalid or duplicate id: {key!r}",
        )
        ids.add(key)
        basis = record["basis"]
        require(isinstance(basis, str) and basis.strip(), f"{key}: missing basis")
        sources = record["sources"]
        require(
            isinstance(sources, list)
            and all(
                isinstance(url, str) and re.fullmatch(r"https://[^/\s]+/\S*", url)
                for url in sources
            ),
            f"{key}: use HTTPS sources or DOI URLs",
        )
        if kind == "literature":
            require(
                any(
                    re.fullmatch(r"https://doi\.org/10\.\d{4,9}/\S+", url)
                    for url in sources
                ),
                f"{key}: DOI required for literature",
            )
        if kind == "spec":
            require(
                sources and record["paths"] == [f"specs/{key}.md"],
                f"{key}: spec needs sources and a matching path",
            )
            specs.add(key)
        if "spec" in fields:
            ref = record["spec"]
            require(isinstance(ref, str), f"{key}: invalid spec reference")
            references.add(ref)
            if kind == "verification":
                tests.add(ref)
            elif kind == "implementation":
                implementations.add(ref)
        entries = record["paths"]
        require(isinstance(entries, list) and entries, f"{key}: paths required")
        for path in entries:
            require(
                isinstance(path, str) and path not in paths,
                f"{key}: invalid or duplicate path: {path!r}",
            )
            allowed = (
                kind == "governance"
                if path in REQUIRED
                else re.fullmatch(ALLOWED[kind], path, re.ASCII)
            )
            require(
                allowed and path in files, f"{key}: forbidden or missing path: {path!r}"
            )
            paths.add(path)

    require(not files - paths, f"unregistered files: {sorted(files - paths)!r}")
    require(not REQUIRED - paths, f"missing policy files: {sorted(REQUIRED - paths)!r}")
    require(not references - specs, f"missing specs: {sorted(references - specs)!r}")
    require(
        not implementations - tests,
        f"missing verification records: {sorted(implementations - tests)!r}",
    )
    for path in sorted(paths - {REGISTER}):
        content = read_text(root, path)
        require(content.strip(), f"empty file: {path!r}")
        if path.endswith(".svg"):
            check_svg(content)
        if path == "LICENSE":
            digest = hashlib.sha256(content.encode()).hexdigest()
            require(
                digest == LICENSE_SHA256, "LICENSE differs from Apache-2.0 baseline"
            )


def worktree_files(root):
    output = subprocess.check_output(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
        cwd=root,
    )
    return {name.decode("utf-8") for name in output.split(b"\0") if name}


if __name__ == "__main__":
    try:
        check(ROOT, worktree_files(ROOT))
    except (
        OSError,
        subprocess.CalledProcessError,
        ValueError,
        RecursionError,
    ) as error:
        sys.exit(f"Policy check failed: {error}")
    print("File and provenance structure passed. Rights and science require review.")
