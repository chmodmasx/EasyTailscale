"""Inventory tracked project assets; never infers license approval."""
import hashlib
import json
import subprocess
import sys
from pathlib import Path, PurePosixPath


ASSET_SUFFIXES = {
    ".svg", ".png", ".jpg", ".jpeg", ".webp", ".ico", ".icns",
    ".gif", ".ttf", ".otf", ".woff", ".woff2",
}


def inventory(root, tracked):
    items = []
    for name in sorted(set(tracked)):
        relative = PurePosixPath(name)
        if relative.is_absolute() or ".." in relative.parts:
            raise ValueError("Invalid tracked path")
        if not relative.parts:
            continue
        if (
            relative.parts[0] not in {"assets", "locales"}
            and relative.suffix.lower() not in ASSET_SUFFIXES
        ):
            continue
        file = root / name
        if file.is_symlink() or not file.is_file() or not file.resolve().is_relative_to(root.resolve()):
            raise ValueError("Asset is not a regular in-repository file")
        data = file.read_bytes()
        items.append({
            "path": name,
            "bytes": len(data),
            "sha256": hashlib.sha256(data).hexdigest(),
            "rights_review": "pending",
        })
    return {
        "tracked_assets_and_locale_files": items,
        "scope": "Tracked project assets and locales; dependency/vendor/runtime assets require separate review",
        "release_allowed": False,
    }


def main():
    root = Path(__file__).resolve().parent.parent
    tracked = subprocess.check_output(["git", "ls-files", "-z"], cwd=root)
    result = inventory(root, tracked.decode("utf-8").split("\0"))
    Path(sys.argv[1]).write_text(json.dumps(result, indent=2) + "\n")


if __name__ == "__main__":
    main()
