"""Internal audit only; never publishes, changes licensing, or installs packages."""
import argparse
import json
from pathlib import Path


def audit(metadata, root):
    packages = metadata["packages"]
    members = set(metadata["workspace_members"])
    workspace = [p for p in packages if p["id"] in members]
    if not workspace or len(workspace) != len(members):
        raise ValueError("Incomplete workspace metadata")
    missing = sorted(
        p["name"] for p in workspace if not (p.get("license") or p.get("license_file"))
    )
    builder = (root / "packaging/deb/build.sh").read_text()
    desktop = (root / "packaging/deb/easy-tailscale.desktop").read_text()
    checks = {
        "workspace_license_declarations_missing": missing,
        "root_license_file_present": any(
            (root / name).is_file() for name in ("LICENSE", "LICENSE.md", "COPYING")
        ),
        "placeholder_maintainer": "packaging@example.invalid" in builder,
        "original_icon_candidate_present": (root / "packaging/deb/easy-tailscale.svg").is_file(),
        "desktop_entry_uses_managed_wayland_app": (
            "Exec=/usr/bin/easy-tailscale-app --desktop-settings" in desktop.splitlines()
        ),
        "distribution_authorization": "not granted",
        "trademark_review": "pending",
        "release_allowed": False,
    }
    return checks


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("metadata", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    result = audit(json.loads(args.metadata.read_text()), Path(__file__).resolve().parent.parent)
    args.output.write_text(json.dumps(result, indent=2) + "\n")
    print("Internal release readiness report generated; distribution remains blocked.")
    if not result["desktop_entry_uses_managed_wayland_app"]:
        raise SystemExit("Managed desktop entry mismatch")


if __name__ == "__main__":
    main()
