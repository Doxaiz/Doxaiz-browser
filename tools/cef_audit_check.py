#!/usr/bin/env python3
"""Mirror a CEF audit report into its GitHub Actions check run.

This is only an API-readable convenience for repositories whose artifact
storage redirect cannot be fetched by a local client.  The uploaded artifact
remains the complete evidence.  The script never changes the check conclusion
or the audit result.

The workflow supplies GH_TOKEN, GITHUB_REPOSITORY, GITHUB_SHA and
GITHUB_RUN_ID.  The report directory must contain report.json and REPORT.md.
"""

from __future__ import annotations

import argparse
import copy
import json
import os
import subprocess
import sys
from pathlib import Path
from typing import Any


CHECK_NAME = "Official CEF archive audit (Ubuntu)"
OUTPUT_LIMIT = 65_000


def compact_report(report: dict[str, Any]) -> dict[str, Any]:
    """Keep evidence fields while removing the largest sample collections."""
    compact = copy.deepcopy(report)
    for archive in compact.get("archives", []):
        layout = archive.get("layout")
        if isinstance(layout, dict):
            layout.pop("required", None)
        credits = archive.get("credits")
        if isinstance(credits, dict):
            mentions = credits.get("mentions")
            if isinstance(mentions, dict):
                credits["mentions"] = {
                    name: {"count": value.get("count", 0)}
                    for name, value in mentions.items()
                    if isinstance(value, dict)
                }
        for group_name in ("codec_strings", "related_strings"):
            group = archive.get(group_name)
            if isinstance(group, dict):
                archive[group_name] = {
                    name: {"count": value.get("count", 0)}
                    for name, value in group.items()
                    if isinstance(value, dict)
                }
    compact["api_summary"] = "compact; samples and full artifact remain in the workflow artifact"
    return compact


def bounded(text: str, limit: int = OUTPUT_LIMIT) -> tuple[str, bool]:
    if len(text) <= limit:
        return text, False
    marker = "\n\n[Truncated for the Checks API; see the complete workflow artifact.]\n"
    return text[: limit - len(marker)] + marker, True


def gh_api(arguments: list[str], *, input_text: str | None = None) -> str:
    if not os.environ.get("GH_TOKEN"):
        raise RuntimeError("GH_TOKEN is required")
    result = subprocess.run(
        ["gh", "api", *arguments],
        input=input_text,
        text=True,
        capture_output=True,
        env=os.environ.copy(),
        check=False,
    )
    if result.returncode:
        detail = result.stderr.strip() or result.stdout.strip() or "unknown gh error"
        raise RuntimeError(f"gh api failed: {detail}")
    return result.stdout


def find_check(repo: str, sha: str, run_id: str) -> dict[str, Any]:
    response = json.loads(
        gh_api([f"repos/{repo}/commits/{sha}/check-runs?per_page=100"])
    )
    candidates = [
        check
        for check in response.get("check_runs", [])
        if check.get("name") == CHECK_NAME
    ]
    run_marker = f"/actions/runs/{run_id}/job/"
    for check in candidates:
        url = check.get("details_url") or check.get("html_url") or ""
        if run_marker in url:
            return check
    # Some API versions omit details_url on list responses.  The Actions job
    # ID is also the Actions check-run ID; verify it before updating.
    jobs = json.loads(
        gh_api([f"repos/{repo}/actions/runs/{run_id}/jobs?per_page=100"])
    )
    for job in jobs.get("jobs", []):
        if job.get("name") != CHECK_NAME:
            continue
        check_id = job.get("id")
        if check_id is None:
            continue
        check = json.loads(gh_api([f"repos/{repo}/check-runs/{check_id}"]))
        if check.get("name") == CHECK_NAME and check.get("head_sha") == sha:
            return check
    raise RuntimeError(f"could not find the current {CHECK_NAME!r} check run")


def publish(report_dir: Path, repo: str, sha: str, run_id: str) -> None:
    report = json.loads((report_dir / "report.json").read_text(encoding="utf-8"))
    markdown = (report_dir / "REPORT.md").read_text(encoding="utf-8")

    full_json = json.dumps(report, ensure_ascii=False, separators=(",", ":"))
    if len(full_json) <= OUTPUT_LIMIT:
        summary = full_json
        summary_kind = "full report.json"
    else:
        summary = json.dumps(
            compact_report(report), ensure_ascii=False, separators=(",", ":")
        )
        summary_kind = "compact report.json"
    if len(summary) > OUTPUT_LIMIT:
        # Keep the API response valid JSON even for an unusually large error
        # report.  The Markdown field still carries the human-readable details.
        summary = json.dumps(
            {
                "status": report.get("status"),
                "errors": report.get("errors", []),
                "archives": [
                    {
                        "platform": archive.get("platform"),
                        "archive": archive.get("archive"),
                        "status": archive.get("status"),
                        "expected_sha256": archive.get("expected_sha256"),
                        "actual_sha256": archive.get("actual_sha256"),
                        "errors": archive.get("errors", []),
                    }
                    for archive in report.get("archives", [])
                ],
                "api_summary": "truncated; see REPORT.md and the workflow artifact",
            },
            ensure_ascii=False,
            separators=(",", ":"),
        )
        summary_kind = "minimal report.json"
    summary, summary_truncated = bounded(summary)
    text, text_truncated = bounded(markdown)

    check = find_check(repo, sha, run_id)
    check_id = check.get("id")
    if check_id is None or check.get("head_sha") != sha:
        raise RuntimeError("check run identity does not match the current commit")
    payload = {
        "name": check["name"],
        "head_sha": sha,
        "output": {
            "title": "Official CEF archive audit",
            "summary": summary,
            "text": text,
        },
    }
    gh_api(
        ["--method", "PATCH", f"repos/{repo}/check-runs/{check_id}", "--input", "-"],
        input_text=json.dumps(payload, ensure_ascii=False),
    )
    print(
        f"published check {check_id}: {summary_kind}, "
        f"summary_truncated={str(summary_truncated).lower()}, "
        f"markdown_truncated={str(text_truncated).lower()}"
    )


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--report-dir", type=Path, required=True)
    parser.add_argument("--repo", default=os.environ.get("GITHUB_REPOSITORY"))
    parser.add_argument("--sha", default=os.environ.get("GITHUB_SHA"))
    parser.add_argument("--run-id", default=os.environ.get("GITHUB_RUN_ID"))
    args = parser.parse_args(argv)
    if not args.repo or not args.sha or not args.run_id:
        parser.error("--repo, --sha and --run-id are required (or set their CI environment variables)")
    try:
        publish(args.report_dir.resolve(), args.repo, args.sha, args.run_id)
    except Exception as error:
        print(f"could not publish audit check output: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
