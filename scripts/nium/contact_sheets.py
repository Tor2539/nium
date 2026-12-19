#!/usr/bin/env python3
"""Build two-column contact sheets and an index from Nium's 100 native captures."""

from pathlib import Path
import json
import struct
import subprocess

ROOT = Path("captures/nium-elements-100")
CELL_WIDTH = 540
CELL_HEIGHT = 512
COLUMNS = 2
ROWS = 5


def validate_png(path: Path, dimensions: tuple[int, int]) -> None:
    header = path.read_bytes()[:24]
    if len(header) != 24 or header[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError(f"not a PNG: {path}")
    actual = struct.unpack(">II", header[16:24])
    if actual != dimensions:
        raise ValueError(f"expected {dimensions} for {path}, found {actual}")


def create_sheet(records: list[dict], number: int) -> Path:
    inputs = []
    filters = []
    for index, record in enumerate(records):
        inputs.extend(["-i", record["path"]])
        filters.append(f"[{index}:v]scale={CELL_WIDTH}:{CELL_HEIGHT}:flags=lanczos[cell{index}]")
    for row in range(ROWS):
        left = row * COLUMNS
        right = left + 1
        filters.append(f"[cell{left}][cell{right}]hstack=inputs=2[row{row}]")
    filters.append("[row0][row1][row2][row3][row4]vstack=inputs=5[sheet]")
    output = ROOT / f"sheet-{number:02d}.png"
    command = ["ffmpeg", "-y", "-hide_banner", "-loglevel", "error", *inputs]
    command.extend(["-filter_complex", ";".join(filters), "-map", "[sheet]", "-frames:v", "1", str(output)])
    subprocess.run(command, check=True)
    return output


def write_index(records: list[dict], sheets: list[Path]) -> None:
    lines = [
        "# Nium Elements — 100 native component captures",
        "",
        "Every image below is an individual offscreen GPU render, not a mockup or image-generation result.",
        "The `elements/` folder contains all 100 full-size PNGs. Contact sheets are viewing aids only.",
        "For the matching studio theme and before/after views, see the [modern visual comparison](../nium-modern/INDEX.md).",
        "",
        "## Contact sheets",
        "",
    ]
    for sheet in sheets:
        lines.extend([f"![{sheet.stem}]({sheet.name})", ""])
    lines.extend([
        "## Individual files",
        "",
        "| # | Family | Recipe ID | PNG |",
        "| ---: | --- | --- | --- |",
    ])
    for record in records:
        lines.append(
            f"| {record['ordinal']:03d} | {record['family']} | `{record['id']}` | "
            f"[{Path(record['path']).name}](elements/{Path(record['path']).name}) |"
        )
    (ROOT / "INDEX.md").write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    records = json.loads((ROOT / "manifest.json").read_text(encoding="utf-8"))
    if len(records) != 100:
        raise ValueError(f"expected 100 captures, found {len(records)}")
    if len({record["id"] for record in records}) != 100:
        raise ValueError("recipe IDs must be unique")
    for ordinal, record in enumerate(records, start=1):
        if record["ordinal"] != ordinal:
            raise ValueError("manifest ordinals must be consecutive")
        path = Path(record["path"])
        if not path.is_file():
            raise FileNotFoundError(path)
        validate_png(path, (760, 720))
    expected = {Path(record["path"]).name for record in records}
    actual = {path.name for path in (ROOT / "elements").glob("*.png")}
    if actual != expected:
        raise ValueError("elements/ must contain exactly the 100 PNGs named in the manifest")
    sheets = [
        create_sheet(records[start:start + 10], start // 10 + 1)
        for start in range(0, 100, 10)
    ]
    for sheet in sheets:
        validate_png(sheet, (CELL_WIDTH * COLUMNS, CELL_HEIGHT * ROWS))
    write_index(records, sheets)
    print(f"Validated 100 PNGs and generated {len(sheets)} contact sheets and {ROOT / 'INDEX.md'}")


if __name__ == "__main__":
    main()
