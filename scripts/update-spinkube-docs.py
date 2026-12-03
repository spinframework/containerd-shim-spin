#!/usr/bin/env python3
"""Update SpinKube docs for a shim release without rewriting matrix history."""

import argparse
import os
from pathlib import Path
import re
import subprocess
import tomllib


MATRIX = Path("content/en/docs/install/compatibility-matrices.md")
VERSION = r"[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?"


def update_docs(root: Path, version: str, spin_version: str) -> str:
    for value in (version, spin_version):
        if not re.fullmatch(VERSION, value):
            raise ValueError(f"Invalid release version: {value!r}")

    matrix_path = root / MATRIX
    matrix = matrix_path.read_text()
    section = matrix.index("### Spin and Spin Containerd Shim Version Map\n")
    rows = list(re.finditer(rf"(?m)^\| \*v({VERSION})\* +\|[^\n]*\n", matrix[section:]))
    if not rows:
        raise ValueError("No shim versions found in the compatibility matrix")
    versions = [row[1] for row in rows]
    if version in versions and versions[0] != version:
        raise ValueError(f"Shim v{version} is already a historical matrix entry")
    previous_version = next((value for value in versions if value != version), None)
    if previous_version is None:
        raise ValueError("No previous shim version found in the compatibility matrix")

    if versions[0] != version:
        heading = re.search(
            r"(?m)^\| \*\*Spin v([0-9]+)\.x\*\* *\|[^\n]*\n",
            matrix[section:],
        )
        if heading is None or heading.start() > rows[0].start():
            raise ValueError("No Spin major-version heading found above the latest shim")
        major = spin_version.split(".")[0]
        row = (
            f"| *v{version}*".ljust(16)
            + f"| [Spin v{spin_version}]"
            + f"(https://github.com/fermyon/spin/releases/tag/v{spin_version}) |\n"
        )
        if heading[1] == major:
            insertion = section + rows[0].start()
        else:
            insertion = section + heading.start()
            row = f"| **Spin v{major}.x** |{' ' * 68}|\n" + row
        matrix = matrix[:insertion] + row + matrix[insertion:]

    tracked = subprocess.check_output(
        ["git", "ls-files", "-z"], cwd=root
    ).decode().split("\0")
    for name in filter(None, tracked):
        relative = Path(name)
        path = root / relative
        if relative == MATRIX or "_scratch" in relative.parts or path.is_symlink():
            continue
        data = path.read_bytes()
        if b"\0" in data:
            continue
        try:
            text = data.decode("utf-8")
        except UnicodeDecodeError:
            continue
        updated = text.replace(previous_version, version)
        if updated != text:
            path.write_bytes(updated.encode("utf-8"))
    matrix_path.write_text(matrix)
    return previous_version


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("docs", type=Path)
    parser.add_argument("source", type=Path, help="Checkout of the shim release")
    parser.add_argument("version", help="Release tag, with or without the v prefix")
    args = parser.parse_args()
    source = args.source
    with (source / "Cargo.toml").open("rb") as manifest:
        version = tomllib.load(manifest)["workspace"]["package"]["version"]
    if args.version.removeprefix("v") != version:
        raise ValueError("Release tag does not match the shim Cargo.toml version")
    with (source / "containerd-shim-spin/Cargo.toml").open("rb") as manifest:
        spin_version = tomllib.load(manifest)["dependencies"]["spin-core"]["tag"].removeprefix("v")

    previous_version = update_docs(args.docs, version, spin_version)
    print(f"Updated SpinKube docs: {previous_version} -> {version} (Spin {spin_version})")
    if output_path := os.environ.get("GITHUB_OUTPUT"):
        with open(output_path, "a") as output:
            output.write(
                f"version={version}\nprevious_version={previous_version}\n"
                f"spin_version={spin_version}\n"
            )

if __name__ == "__main__":
    main()
