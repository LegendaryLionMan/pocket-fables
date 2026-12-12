#!/usr/bin/env python3
"""Release-on-merge for Pocket Fables (run by `.github/workflows/auto-release.yml`).

Versioning rule (see `05. Go-Live/RELEASE.md`):

- every merge into ``main`` publishes a release;
- fewer than 5 pull requests in the release  -> patch bump (``v1.1.1`` -> ``v1.1.2``);
- 5 or more pull requests in the release     -> minor bump (``v1.1.4`` -> ``v1.2.0``);
- the major number changes only when the owner runs the workflow by hand and picks ``major``.

``prepare`` finds the pull requests merged since the last ``v*`` tag, picks the bump,
rewrites every version field (pyproject, ``__version__``, branding.json, README), rolls the
CHANGELOG ``[Unreleased]`` section into the new version (listing the pull requests) and
rebuilds the shelf so its footer shows the new version. It prints a JSON plan.
"""
from __future__ import annotations

import argparse
import datetime as dt
import json
import re
import subprocess
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
MINOR_THRESHOLD = 5
BUMPS = ("auto", "patch", "minor", "major")


def next_version(current: str, part: str) -> str:
    major, minor, patch = (int(x) for x in current.split("."))
    if part == "major":
        return f"{major + 1}.0.0"
    if part == "minor":
        return f"{major}.{minor + 1}.0"
    if part == "patch":
        return f"{major}.{minor}.{patch + 1}"
    raise ValueError(f"Unknown bump {part!r}")


def decide_bump(pr_count: int, requested: str = "auto") -> str | None:
    """Return the bump to apply, or None when there is nothing to release."""
    if requested not in BUMPS:
        raise ValueError(f"Unknown bump {requested!r}")
    if requested != "auto":
        return requested  # chosen by hand in the workflow form (major needs the owner)
    if pr_count <= 0:
        return None
    return "minor" if pr_count >= MINOR_THRESHOLD else "patch"


def is_release_pr(pr: dict) -> bool:
    """The workflow's own ``release: vX.Y.Z`` pull requests never count as released work."""
    return pr.get("title", "").startswith("release: v")


def prs_until_release(commits: list[list[dict]]) -> list[dict]:
    """Merged PRs of first-parent commits (newest first) up to a release merge, which ends the range."""
    prs: dict[int, dict] = {}
    for found in commits:
        if any(is_release_pr(pr) for pr in found):
            break
        for pr in found:
            prs.setdefault(pr["number"], pr)
    return sorted(prs.values(), key=lambda p: p["number"])


def release_version_of(prs: list[dict]) -> str | None:
    """Version named by a release pull request among ``prs`` (``release: v1.2.3``)."""
    for pr in prs:
        match = re.match(r"release: v(\d+\.\d+\.\d+)$", pr.get("title", ""))
        if match:
            return match.group(1)
    return None


def roll_changelog(text: str, version: str, date: str, prs: list[dict]) -> str:
    """Move the ``[Unreleased]`` notes under ``## [vX.Y.Z] - date`` and list the pull requests."""
    head = "## [Unreleased]\n"
    start = text.index(head) + len(head)
    nxt = text.find("\n## [", start)
    end = nxt + 1 if nxt != -1 else len(text)
    body = text[start:end].strip("\n")
    pr_lines = "\n".join(f"- {pr['title']} (#{pr['number']})" for pr in prs)
    if not body:
        body = "### Changed\n" + (pr_lines or "- Maintenance release.")
    elif pr_lines:
        body += "\n\n### Pull requests\n" + pr_lines
    section = f"## [v{version}] - {date}\n\n{body}\n\n"
    return text[:start] + "\n" + section + text[end:]


# Only the README spots that name the *current* release (badge, links, "Current release"),
# so prose examples such as "`v1.1.1` -> `v1.1.2`" are never rewritten.
_README_CONTEXTS = (r"(?<=releases/tag/)", r"(?<=badge/release-)", r'(?<=alt="Release )', r"(?<=\[)", r"(?<=\[`)")


def _sub_version(text: str, old: str, new: str) -> str:
    pattern = "|".join(f"{ctx}v{re.escape(old)}(?![0-9])" for ctx in _README_CONTEXTS)
    return re.sub(pattern, f"v{new}", text)


def apply_version(root: Path, old: str, new: str) -> list[Path]:
    """Write ``new`` into every place the hygiene tests keep in sync."""
    changed = []

    def edit(rel: str, fn) -> None:
        path = root / rel
        text = path.read_text(encoding="utf-8")
        updated = fn(text)
        if updated == text:
            raise SystemExit(f"Version {old} not found in {rel}")
        path.write_text(updated, encoding="utf-8", newline="\n")
        changed.append(path)

    edit("pyproject.toml", lambda t: t.replace(f'version = "{old}"', f'version = "{new}"', 1))
    edit("src/pocket_fables/__init__.py", lambda t: t.replace(f'__version__ = "{old}"', f'__version__ = "{new}"', 1))
    edit("tools/branding.json", lambda t: t.replace(f'"version": "{old}"', f'"version": "{new}"', 1))
    edit("README.md", lambda t: _sub_version(t, old, new))
    return changed


def current_version(root: Path) -> str:
    text = (root / "src/pocket_fables/__init__.py").read_text(encoding="utf-8")
    return re.search(r'__version__ = "([0-9]+\.[0-9]+\.[0-9]+)"', text).group(1)


def _run(*cmd: str) -> str:
    return subprocess.run(cmd, cwd=REPO_ROOT, check=True, capture_output=True, text=True).stdout.strip()


def _pulls_of(repo: str, ref: str) -> list[dict]:
    out = _run(
        "gh", "api", f"repos/{repo}/commits/{ref}/pulls",
        "--jq", '[.[] | select(.merged_at != null and .base.ref == "main") | {number, title}]',
    )
    return json.loads(out or "[]")


def merged_prs_since_last_tag(repo: str) -> tuple[str, list[dict]]:
    """Pull requests whose merge reached ``HEAD`` after the newest ``v*`` tag (needs ``gh``).

    A merged release pull request ends the range: everything up to it is already released.
    """
    tag = _run("git", "describe", "--tags", "--abbrev=0", "--match", "v*", "HEAD")
    commits = [_pulls_of(repo, sha) for sha in _run("git", "rev-list", "--first-parent", f"{tag}..HEAD").split()]
    return tag, prs_until_release(commits)


def pending_release(repo: str) -> str | None:
    """Version of a release merge on ``HEAD`` that has no tag yet (a run interrupted after the merge)."""
    version = release_version_of(_pulls_of(repo, "HEAD"))
    if version is None:
        return None
    tagged = subprocess.run(
        ["git", "rev-parse", "-q", "--verify", f"refs/tags/v{version}"],
        cwd=REPO_ROOT, capture_output=True, text=True,
    )
    return None if tagged.returncode == 0 else version


def cmd_prepare(args: argparse.Namespace) -> int:
    tag, prs = merged_prs_since_last_tag(args.repo)
    bump = decide_bump(len(prs), args.bump)
    old = current_version(REPO_ROOT)
    pending = pending_release(args.repo)
    if pending:
        bump = None  # finish the interrupted release (tag + publish) before starting a new one
    plan = {"last_tag": tag, "prs": prs, "bump": bump, "from": old, "pending_tag": pending}
    if bump is None:
        plan["version"] = None
        print(json.dumps(plan))
        return 0
    new = next_version(old, bump)
    plan["version"] = new
    apply_version(REPO_ROOT, old, new)
    changelog = REPO_ROOT / "CHANGELOG.md"
    today = dt.datetime.now(dt.timezone.utc).date().isoformat()
    changelog.write_text(
        roll_changelog(changelog.read_text(encoding="utf-8"), new, today, prs), encoding="utf-8", newline="\n"
    )
    # Rebuild the shelf in a fresh interpreter so its footer reads the bumped __version__.
    subprocess.run(
        [sys.executable, "-c", "from pocket_fables.builder import build_shelf_index; "
         "from pocket_fables.paths import STORIES_DIR; build_shelf_index(STORIES_DIR)"],
        cwd=REPO_ROOT, check=True, env={**__import__("os").environ, "PYTHONPATH": str(REPO_ROOT / "src")},
    )
    print(json.dumps(plan))
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = parser.add_subparsers(dest="command", required=True)
    p = sub.add_parser("prepare", help="Pick the bump from merged PRs and update version files")
    p.add_argument("--repo", required=True, help="owner/name of the GitHub repository")
    p.add_argument("--bump", default="auto", choices=BUMPS)
    p.set_defaults(func=cmd_prepare)
    args = parser.parse_args(argv)
    return args.func(args)


if __name__ == "__main__":
    raise SystemExit(main())
