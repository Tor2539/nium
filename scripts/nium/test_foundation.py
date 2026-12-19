#!/usr/bin/env python3
"""Contract tests for Nium's immutable upstream provenance metadata."""

from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from check_foundation import FoundationError, UPSTREAM_REVISION, validate_foundation

REPOSITORY_ROOT = Path(__file__).resolve().parents[2]


def write_fixture(root: Path) -> None:
    (root / "docs" / "nium").mkdir(parents=True)
    (root / "nium.toml").write_text(
        'project = "Nium"\n'
        'upstream_repository = "https://github.com/anomalyco/rune"\n'
        f'upstream_revision = "{UPSTREAM_REVISION}"\n'
        "automatic_updates = false\n",
        encoding="utf-8",
    )
    (root / "docs" / "nium" / "README.md").write_text(
        f"# Nium foundation\n\nUpstream revision: `{UPSTREAM_REVISION}`.\n",
        encoding="utf-8",
    )
    (root / "LICENSE").write_text(
        "MIT License\n\nCopyright (c) 2026 Anomaly\n", encoding="utf-8"
    )
    (root / "THIRD_PARTY_NOTICES.md").write_text(
        "Third-party copyright and license notices.\n", encoding="utf-8"
    )


class FoundationContractTests(unittest.TestCase):
    def fixture(self) -> Path:
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        root = Path(temporary.name)
        write_fixture(root)
        return root

    def test_complete_fixture_validates(self) -> None:
        root = self.fixture()
        self.assertEqual(validate_foundation(root), UPSTREAM_REVISION)

    def test_changed_upstream_revision_is_rejected(self) -> None:
        root = self.fixture()
        manifest = root / "nium.toml"
        manifest.write_text(
            manifest.read_text(encoding="utf-8").replace(
                UPSTREAM_REVISION, "a" * 40
            ),
            encoding="utf-8",
        )
        with self.assertRaisesRegex(FoundationError, "upstream_revision"):
            validate_foundation(root)

    def test_missing_upstream_license_attribution_is_rejected(self) -> None:
        root = self.fixture()
        (root / "LICENSE").write_text("MIT License\n", encoding="utf-8")
        with self.assertRaisesRegex(FoundationError, "LICENSE"):
            validate_foundation(root)

    def test_repository_foundation_is_valid(self) -> None:
        self.assertEqual(validate_foundation(REPOSITORY_ROOT), UPSTREAM_REVISION)

    def test_cli_reports_validation_success(self) -> None:
        completed = subprocess.run(
            [sys.executable, str(Path(__file__).with_name("check_foundation.py"))],
            check=False,
            capture_output=True,
            text=True,
            timeout=15,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn(f"Nium foundation OK: {UPSTREAM_REVISION}", completed.stdout)


if __name__ == "__main__":
    unittest.main()
