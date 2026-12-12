"""Release-on-merge rule: 1–4 PRs -> patch, 5+ PRs -> minor, major only by hand."""
from __future__ import annotations

import importlib.util
import shutil
from pathlib import Path

import pytest

REPO_ROOT = Path(__file__).resolve().parent.parent
_spec = importlib.util.spec_from_file_location("auto_release", REPO_ROOT / "tools" / "auto_release.py")
auto_release = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(auto_release)


@pytest.mark.parametrize(
    ("count", "requested", "expected"),
    [
        (0, "auto", None),
        (1, "auto", "patch"),
        (4, "auto", "patch"),
        (5, "auto", "minor"),
        (9, "auto", "minor"),
        (1, "major", "major"),
        (0, "patch", "patch"),
    ],
)
def test_decide_bump(count, requested, expected):
    assert auto_release.decide_bump(count, requested) == expected


def test_release_pull_requests_end_the_range_and_do_not_count():
    commits = [
        [{"number": 7, "title": "fix: later"}],
        [{"number": 6, "title": "release: v1.1.2"}],
        [{"number": 3, "title": "docs: earlier"}, {"number": 4, "title": "feat: earlier"}],
    ]
    assert auto_release.prs_until_release(commits) == [{"number": 7, "title": "fix: later"}]
    assert auto_release.prs_until_release([[{"number": 6, "title": "release: v1.1.2"}]]) == []
    assert auto_release.prs_until_release([]) == []
    assert auto_release.is_release_pr({"title": "release: v1.1.2"})
    assert not auto_release.is_release_pr({"title": "release notes"})


def test_release_version_of_names_the_merged_release():
    assert auto_release.release_version_of([{"number": 6, "title": "release: v1.1.2"}]) == "1.1.2"
    assert auto_release.release_version_of([{"number": 3, "title": "docs: x"}]) is None
    assert auto_release.release_version_of([]) is None


def test_auto_never_picks_major():
    assert all(auto_release.decide_bump(n) != "major" for n in range(0, 50))


@pytest.mark.parametrize(
    ("current", "part", "expected"),
    [("1.1.1", "patch", "1.1.2"), ("1.1.9", "patch", "1.1.10"), ("1.1.4", "minor", "1.2.0"), ("1.2.3", "major", "2.0.0")],
)
def test_next_version(current, part, expected):
    assert auto_release.next_version(current, part) == expected


CHANGELOG = """# Changelog

## [Unreleased]
{unreleased}
## [v1.1.1] - 2026-12-12

### Added
- Old entry.
"""


def test_roll_changelog_keeps_notes_and_lists_prs():
    text = CHANGELOG.format(unreleased="\n### Fixed\n- A bug.\n\n")
    out = auto_release.roll_changelog(text, "1.1.2", "2026-12-13", [{"number": 3, "title": "fix: a bug"}])
    assert "## [Unreleased]\n\n## [v1.1.2] - 2026-12-13\n\n### Fixed\n- A bug.\n\n### Pull requests\n- fix: a bug (#3)\n\n## [v1.1.1]" in out
    assert out.count("- Old entry.") == 1


def test_roll_changelog_uses_pr_titles_when_unreleased_is_empty():
    text = CHANGELOG.format(unreleased="\n")
    out = auto_release.roll_changelog(text, "1.1.2", "2026-12-13", [{"number": 4, "title": "docs: typo"}])
    assert "## [v1.1.2] - 2026-12-13\n\n### Changed\n- docs: typo (#4)\n\n## [v1.1.1]" in out


def test_apply_version_updates_every_synced_field(tmp_path: Path):
    for rel in ("pyproject.toml", "src/pocket_fables/__init__.py", "tools/branding.json", "README.md"):
        (tmp_path / rel).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(REPO_ROOT / rel, tmp_path / rel)
    old = auto_release.current_version(tmp_path)
    new = auto_release.next_version(old, "patch")
    auto_release.apply_version(tmp_path, old, new)
    assert auto_release.current_version(tmp_path) == new
    assert f'version = "{new}"' in (tmp_path / "pyproject.toml").read_text(encoding="utf-8")
    assert f'"version": "{new}"' in (tmp_path / "tools/branding.json").read_text(encoding="utf-8")
    readme = (tmp_path / "README.md").read_text(encoding="utf-8")
    assert f"releases/tag/v{new}" in readme and f"badge/release-v{new}-" in readme
    assert f"releases/tag/v{old}" not in readme and f"badge/release-v{old}-" not in readme


def test_readme_prose_examples_are_not_rewritten():
    text = (
        '<a href="https://x/releases/tag/v1.1.1"><img src="https://img.shields.io/badge/release-v1.1.1-FFD93D" alt="Release v1.1.1"></a>\n'
        "- Current release: **[`v1.1.1`](https://x/releases/tag/v1.1.1)** and the [v1.1.1 Release](https://x)\n"
        "- patch (`v1.1.1` → `v1.1.2`), minor (`v1.1.4` → `v1.2.0`); not v1.1.10\n"
    )
    out = auto_release._sub_version(text, "1.1.1", "1.1.2")
    assert out.count("v1.1.2") == 7
    assert "- patch (`v1.1.1` → `v1.1.2`), minor (`v1.1.4` → `v1.2.0`); not v1.1.10\n" in out


def test_banner_does_not_embed_the_version():
    # The banner is rendered on Windows and is not re-rendered by the release workflow.
    import json

    branding = json.loads((REPO_ROOT / "tools" / "branding.json").read_text(encoding="utf-8"))
    assert all(branding["version"] not in pill["label"] for pill in branding["pills"])


def test_workflows_enforce_the_rule_for_every_harness():
    ci = (REPO_ROOT / ".github/workflows/ci.yml").read_text(encoding="utf-8")
    assert "\n  workflow_dispatch:\n" in ci  # started on release/vX.Y.Z by auto-release.yml
    assert "- name: Versions are bumped only by the release workflow" in ci
    assert "github.event.pull_request.user.login == 'github-actions[bot]'" in ci  # only the bot's release PRs skip it
    assert "startsWith(github.head_ref, 'release/v')" in ci

    release = (REPO_ROOT / ".github/workflows/auto-release.yml").read_text(encoding="utf-8")
    assert 'gh workflow run ci.yml --ref "$BRANCH"' in release
    assert 'gh workflow run pages.yml --ref "$BRANCH"' in release
    assert "steps.plan.outputs.version || steps.plan.outputs.pending" in release
    assert "git push origin HEAD:main" not in release  # main is protected: releases go through a PR
    assert 'git push --force origin "$branch"' in release  # a retry replaces a leftover release branch
    assert "mergeCommit" in release  # the tag goes on the release merge, not on whatever main is now
