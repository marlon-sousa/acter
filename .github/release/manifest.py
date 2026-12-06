"""Adapter: writes the release.json asset and gathers every built file into one folder.

Run as `manifest.py <built> <out>`, where `<built>` holds one folder per platform, named as the
platform, with that platform's files.
"""

import hashlib
import json
import pathlib
import shutil
import sys


def asset(platform, path):
    return {
        "platform": platform,
        "file": path.name,
        "size": path.stat().st_size,
        "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
    }


def manifest(release, built):
    """The release.json asset: the committed file's version and platforms, and every built file."""
    assets = [
        asset(platform, path)
        for platform in release["platforms"]
        for path in sorted((built / platform).glob("*"), key=lambda path: path.name)
        if path.is_file()
    ]
    return {"schema": 1, "version": release["version"], "platforms": release["platforms"], "assets": assets}


def main(built, out):
    release = json.loads(pathlib.Path("release.json").read_text(encoding="utf-8"))
    written = manifest(release, built)
    missing = [p for p in release["platforms"] if not any(a["platform"] == p for a in written["assets"])]
    if missing:
        print(f"::error::No files were built for {', '.join(missing)}.")
        sys.exit(1)
    out.mkdir(parents=True, exist_ok=True)
    for entry in written["assets"]:
        shutil.copy2(built / entry["platform"] / entry["file"], out / entry["file"])
    (out / "release.json").write_text(json.dumps(written, indent=2) + "\n", encoding="utf-8")
    print(f"release.json lists {len(written['assets'])} files.")


if __name__ == "__main__":
    main(pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]))
