"""Validate Nium's source provenance without accessing the network."""

from pathlib import Path
import sys
import tomllib

UPSTREAM_REPOSITORY = "https://github.com/anomalyco/rune"
UPSTREAM_REVISION = "3640fa19f1bd571c90d026432878199720c6f1af"


class FoundationError(ValueError):
    """Raised when the imported source loses required provenance."""


def _read_required(root: Path, relative_path: str) -> str:
    path = root / relative_path
    try:
        return path.read_text(encoding="utf-8")
    except (OSError, UnicodeError) as error:
        raise FoundationError(f"{relative_path} must exist as readable UTF-8") from error


def validate_foundation(root: Path) -> str:
    """Return the locked source revision after checking all required records."""
    manifest_path = root / "nium.toml"
    try:
        with manifest_path.open("rb") as manifest_file:
            manifest = tomllib.load(manifest_file)
    except (OSError, tomllib.TOMLDecodeError) as error:
        raise FoundationError("nium.toml must be a readable TOML manifest") from error

    expected_fields = {
        "project": "Nium",
        "upstream_repository": UPSTREAM_REPOSITORY,
        "upstream_revision": UPSTREAM_REVISION,
        "automatic_updates": False,
    }
    for field, expected in expected_fields.items():
        if manifest.get(field) != expected:
            raise FoundationError(f"{field} must remain {expected!r}")

    foundation_document = _read_required(root, "docs/nium/README.md")
    if UPSTREAM_REVISION not in foundation_document:
        raise FoundationError("docs/nium/README.md must record upstream_revision")
    license_text = _read_required(root, "LICENSE")
    if "MIT License" not in license_text or "Copyright (c) 2026 Anomaly" not in license_text:
        raise FoundationError("LICENSE must retain the upstream MIT notice")
    notices = _read_required(root, "THIRD_PARTY_NOTICES.md")
    if "copyright" not in notices.lower() or "license" not in notices.lower():
        raise FoundationError("THIRD_PARTY_NOTICES.md must retain attribution")
    return UPSTREAM_REVISION


def main() -> int:
    revision = validate_foundation(Path(__file__).resolve().parents[2])
    print(f"Nium foundation OK: {revision}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except FoundationError as error:
        print(f"Nium foundation error: {error}", file=sys.stderr)
        sys.exit(2)
