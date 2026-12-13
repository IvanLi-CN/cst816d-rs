#!/usr/bin/env python3
"""Fail closed unless every required check passed on the exact release commit."""

from __future__ import annotations

import argparse
import json
import os
import sys
import urllib.request


def github_json(url: str, token: str) -> dict:
    request = urllib.request.Request(
        url,
        headers={
            "Authorization": f"Bearer {token}",
            "Accept": "application/vnd.github+json",
            "X-GitHub-Api-Version": "2022-11-28",
        },
    )
    with urllib.request.urlopen(request, timeout=30) as response:
        return json.load(response)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--repo", required=True)
    parser.add_argument("--sha", required=True)
    parser.add_argument("--expected", nargs="+", required=True)
    args = parser.parse_args()

    token = os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN")
    if not token:
        print("GH_TOKEN is required", file=sys.stderr)
        return 1

    url = f"https://api.github.com/repos/{args.repo}/commits/{args.sha}/check-runs?per_page=100"
    payload = github_json(url, token)

    observed: dict[str, str] = {}
    for run in payload.get("check_runs", []):
        if run.get("head_sha") != args.sha:
            continue
        name = run.get("name", "")
        conclusion = run.get("conclusion") or run.get("status", "")
        # Keep the worst observation when a check re-ran.
        if observed.get(name) not in {"success"}:
            observed[name] = conclusion

    missing = [name for name in args.expected if name not in observed]
    failed = [
        f"{name}={observed[name]}"
        for name in args.expected
        if name in observed and observed[name] != "success"
    ]

    if missing or failed:
        if missing:
            print(f"missing required checks on {args.sha}: {', '.join(missing)}", file=sys.stderr)
        if failed:
            print(f"non-successful required checks on {args.sha}: {', '.join(failed)}", file=sys.stderr)
        return 1

    print(json.dumps({"sha": args.sha, "checks": observed}, sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
