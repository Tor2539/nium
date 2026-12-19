"""Verify that Nium-owned packages carry no external product integration."""

from pathlib import Path
import sys

SOURCE_PARENTS = ("crates", "examples")
SOURCE_SUFFIXES = {".rs", ".toml", ".nium"}
EXTERNAL_PRODUCT_MARKER = "nymoru"


def validate_independence(root: Path) -> tuple[int, list[str]]:
    """Return checked file count and relative paths that violate package independence."""
    violations = []
    checked = 0
    for relative_parent in SOURCE_PARENTS:
        parent = root / relative_parent
        if not parent.is_dir():
            continue
        for package in sorted(parent.glob("nium*")):
            if not package.is_dir():
                continue
            for path in sorted(package.rglob("*")):
                if path.is_file() and path.suffix in SOURCE_SUFFIXES:
                    checked += 1
                    contents = path.read_text(encoding="utf-8").lower()
                    if EXTERNAL_PRODUCT_MARKER in contents:
                        violations.append(path.relative_to(root).as_posix())
    return checked, violations


def main() -> int:
    checked, violations = validate_independence(Path(__file__).resolve().parents[2])
    if violations:
        for path in violations:
            print(f"Nium independence error: external product coupling in {path}", file=sys.stderr)
        return 1
    print(f"Nium independence OK: {checked} owned source files checked")
    return 0


if __name__ == "__main__":
    sys.exit(main())
