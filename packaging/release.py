"""Prepare a GitHub release from the desktop artifacts for one Cargo version."""

import argparse
import hashlib
from pathlib import Path
import re
import tomllib


def release_notes(version, changelog):
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version):
        raise ValueError("Expected a stable Cargo version (X.Y.Z)")
    heading = f"## v{version}"
    sections = re.split(r"^(## (?!#)[^\n]+)$", changelog, flags=re.MULTILINE)
    entries = [body.strip() for title, body in zip(sections[1::2], sections[2::2])
               if title.strip() == heading]
    if len(entries) != 1 or not entries[0]:
        raise ValueError(f"Add exactly one non-empty '{heading}' section to changelog.md")
    return entries[0]


def prepare_assets(directory, version):
    names = [
        f"tinyarcade-{version}-windows-x64-setup.exe",
        f"tinyarcade-{version}-windows-arm64-setup.exe",
        f"tinyarcade_{version}_amd64.deb",
        f"tinyarcade_{version}_arm64.deb",
        f"tinyarcade-{version}-mac-arm64.zip",
    ]
    found = {p.name for p in directory.iterdir()}
    if found != set(names):
        raise ValueError(f"Missing {set(names) - found}, unexpected {found - set(names)}")
    lines = []
    for name in names:
        path = directory / name
        if path.is_symlink() or not path.is_file() or not path.stat().st_size:
            raise ValueError(f"Invalid release asset: {name}")
        with path.open("rb") as stream:
            digest = hashlib.file_digest(stream, "sha256").hexdigest()
        lines.append(f"{digest}  {name}")
    return "\n".join(lines)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--assets", type=Path)
    args = parser.parse_args()
    version = tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
    notes = release_notes(version, Path("changelog.md").read_text(encoding="utf-8"))
    if args.assets:
        sums = prepare_assets(args.assets, version)
        Path("SHA256SUMS").write_text(sums + "\n", encoding="ascii")
        notes += f"\n\n### SHA-256 checksums\n\n```text\n{sums}\n```"
        Path("release-notes.md").write_text(notes + "\n", encoding="utf-8")
    print(version)
