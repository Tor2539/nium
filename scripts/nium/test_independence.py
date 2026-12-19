#!/usr/bin/env python3
"""Negative and repository-wide checks for Nium's package independence."""

from pathlib import Path
import tempfile
import unittest

from check_independence import validate_independence

REPOSITORY_ROOT = Path(__file__).resolve().parents[2]


class IndependenceTests(unittest.TestCase):
    def test_repository_owned_sources_are_independent(self) -> None:
        checked, errors = validate_independence(REPOSITORY_ROOT)
        self.assertGreater(checked, 0)
        self.assertEqual(errors, [])

    def test_external_product_coupling_is_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            source = root / "crates/nium-kit-core/src/lib.rs"
            source.parent.mkdir(parents=True)
            source.write_text('const PRODUCT: &str = "nymoru";\n', encoding="utf-8")
            checked, errors = validate_independence(root)
            self.assertEqual(checked, 1)
            self.assertEqual(errors, ["crates/nium-kit-core/src/lib.rs"])


if __name__ == "__main__":
    unittest.main()
