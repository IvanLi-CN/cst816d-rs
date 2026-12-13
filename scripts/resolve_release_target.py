#!/usr/bin/env python3
"""Resolve one manual SemVer release target against the trusted crates.io baseline.

The workflow receives a single owner-supplied target. This script turns it into a
canonical version and verifies that the exact source commit already carries that
version in `Cargo.toml`. It never edits the manifest: the version bump travels
through a normal pull request, so `main` stays PR-only.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import urllib.error
import urllib.request
from pathlib import Path

try:
    from .registry_state import RegistryError, lookup
except ImportError:
    from registry_state import RegistryError, lookup

VERSION_RE = re.compile(r'^version\s*=\s*"([^"]+)"', re.MULTILINE)
SEMVER_RE = re.compile(r"^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-([0-9A-Za-z.-]+))?$")


def git(*args: str) -> str:
    return subprocess.run(
        ["git", *args], check=True, capture_output=True, text=True
    ).stdout.strip()


def parse_semver(value: str) -> tuple[int, int, int, str | None]:
    match = SEMVER_RE.match(value)
    if not match:
        raise SystemExit(f"not a SemVer version: {value}")
    major, minor, patch, pre = match.groups()
    return int(major), int(minor), int(patch), pre


def format_semver(major: int, minor: int, patch: int) -> str:
    return f"{major}.{minor}.{patch}"


def bump(base: str, kind: str) -> str:
    major, minor, patch, _ = parse_semver(base)
    if kind == "major":
        return format_semver(major + 1, 0, 0)
    if kind == "minor":
        return format_semver(major, minor + 1, 0)
    return format_semver(major, minor, patch + 1)


def manifest_version(rev: str) -> str:
    text = git("show", f"{rev}:Cargo.toml")
    match = VERSION_RE.search(text)
    if not match:
        raise SystemExit(f"no package version found in Cargo.toml at {rev}")
    return match.group(1)


def published_versions(crate: str) -> list[str]:
    """Return every non-yanked version currently published for the crate.

    A 404 means the crate has never been published, which is the bootstrap case
    rather than an error.
    """
    request = urllib.request.Request(
        f"https://crates.io/api/v1/crates/{crate}",
        headers={"User-Agent": "cst816d-rs release workflow"},
    )
    try:
        with urllib.request.urlopen(request, timeout=20) as response:
            data = json.load(response)
    except urllib.error.HTTPError as error:
        if error.code == 404:
            return []
        raise SystemExit(f"crates.io lookup failed: HTTP {error.code}") from error
    except urllib.error.URLError as error:
        raise SystemExit(f"crates.io lookup failed: {error}") from error
    return [v["num"] for v in data.get("versions", []) if not v.get("yanked")]


def stable_baseline(versions: list[str]) -> str | None:
    stable = [v for v in versions if parse_semver(v)[3] is None]
    if not stable:
        return None
    return max(stable, key=lambda v: parse_semver(v)[:3])


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--repo", required=True, help="owner/name")
    parser.add_argument("--crate", required=True)
    parser.add_argument("--target", required=True, help="patch, minor, major, auto, or X.Y.Z")
    parser.add_argument("--source-sha", default="")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()

    source_sha = args.source_sha or git("rev-parse", "origin/main")
    if not re.fullmatch(r"[0-9a-f]{40}", source_sha):
        raise SystemExit(f"source_sha must be a full 40-character commit SHA: {source_sha}")

    # The release source must already be merged into main.
    if subprocess.run(
        ["git", "merge-base", "--is-ancestor", source_sha, "origin/main"]
    ).returncode != 0:
        raise SystemExit(f"source commit {source_sha} is not an ancestor of main")

    checked_in = manifest_version(source_sha)
    versions = published_versions(args.crate)
    baseline = stable_baseline(versions)

    target = args.target.strip()
    if target == "auto":
        version = checked_in
    elif target in {"patch", "minor", "major"}:
        version = bump(baseline or checked_in, target)
    else:
        version = target

    parse_semver(version)

    if version != checked_in:
        raise SystemExit(
            f"resolved version {version} does not match Cargo.toml at {source_sha} "
            f"({checked_in}); bump the version in a normal PR, then re-run"
        )

    already_published = version in versions
    if already_published:
        # Versions are immutable, so a published version is a recovery run: the
        # workflow skips publishing and only completes the missing surfaces for
        # the same source commit.
        print(
            f"{args.crate} {version} is already published; recovery mode",
            file=sys.stderr,
        )
    else:
        if baseline is not None and parse_semver(version)[:3] <= parse_semver(baseline)[:3]:
            raise SystemExit(f"{version} is not greater than the published baseline {baseline}")

        try:
            state = lookup(args.crate, version)
        except RegistryError as exc:
            raise SystemExit(f"crates.io lookup failed: {exc}") from exc
        if state.get("exists"):
            raise SystemExit(f"{args.crate} {version} already exists on crates.io")

    payload = {
        "schema_version": 1,
        "crate": args.crate,
        "target": target,
        "version": version,
        "source_sha": source_sha,
        "baseline": baseline,
        "checked_in_version": checked_in,
        "published_versions": versions,
        "published": already_published,
    }
    args.output.write_text(json.dumps(payload, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    print(json.dumps(payload, sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
