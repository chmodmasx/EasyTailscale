import hashlib
import importlib.util
import tempfile
import unittest
from pathlib import Path


SPEC = importlib.util.spec_from_file_location(
    "release_evidence", Path(__file__).with_name("release-evidence.py")
)
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class AssetInventoryTests(unittest.TestCase):
    def test_inventory_is_deterministic_and_does_not_grant_rights(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "assets").mkdir()
            (root / "assets/icon.svg").write_bytes(b"fixture")
            (root / "other.txt").write_text("not an asset")
            result = MODULE.inventory(root, [
                "other.txt", "assets/icon.svg", "assets/icon.svg", "",
            ])
            self.assertEqual(result["tracked_assets_and_locale_files"], [{
                "path": "assets/icon.svg",
                "bytes": 7,
                "sha256": hashlib.sha256(b"fixture").hexdigest(),
                "rights_review": "pending",
            }])
            self.assertFalse(result["release_allowed"])

    def test_rejects_symlinks_and_parent_paths(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "assets").mkdir()
            (root / "assets/link.svg").symlink_to("/dev/null")
            for name in ("assets/link.svg", "../outside.svg"):
                with self.assertRaises(ValueError):
                    MODULE.inventory(root, [name])


if __name__ == "__main__":
    unittest.main()
