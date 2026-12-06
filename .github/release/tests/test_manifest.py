import hashlib
import pathlib
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))

import manifest  # noqa: E402


class Manifest(unittest.TestCase):
    def test_every_built_file_of_a_listed_platform_is_described(self):
        with tempfile.TemporaryDirectory() as folder:
            built = pathlib.Path(folder)
            (built / "windows").mkdir()
            (built / "windows" / "Acter_0.1.0_x64-setup.exe").write_bytes(b"installer")
            (built / "windows" / "acter-0.1.0-windows-x64-portable.zip").write_bytes(b"zip")
            (built / "macos").mkdir()
            (built / "macos" / "Acter.dmg").write_bytes(b"not listed")

            written = manifest.manifest({"version": "0.1.0", "platforms": ["windows"]}, built)

        self.assertEqual(written["schema"], 1)
        self.assertEqual(written["version"], "0.1.0")
        self.assertEqual([a["file"] for a in written["assets"]],
                         ["Acter_0.1.0_x64-setup.exe", "acter-0.1.0-windows-x64-portable.zip"])
        first = written["assets"][0]
        self.assertEqual(first["platform"], "windows")
        self.assertEqual(first["size"], len(b"installer"))
        self.assertEqual(first["sha256"], hashlib.sha256(b"installer").hexdigest())


if __name__ == "__main__":
    unittest.main()
