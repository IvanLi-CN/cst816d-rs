#!/usr/bin/env python3
"""Render release notes from the CHANGELOG section for one version."""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path


def section_for(changelog: str, version: str) -> str | None:
    pattern = re.compile(
        rf"^##\s*\[?{re.escape(version)}\]?.*?$(.*?)(?=^##\s|\Z)",
        re.MULTILINE | re.DOTALL,
    )
    match = pattern.search(changelog)
    if not match:
        return None
    return match.group(1).strip()


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--version", required=True)
    parser.add_argument("--changelog", type=Path, default=Path("CHANGELOG.md"))
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()

    body = None
    if args.changelog.exists():
        body = section_for(args.changelog.read_text(encoding="utf-8"), args.version)

    if not body:
        body = f"cst816d {args.version}. See CHANGELOG.md for details."

    args.output.write_text(body + "\n", encoding="utf-8")
    print(body)
    return 0


if __name__ == "__main__":
    sys.exit(main())
