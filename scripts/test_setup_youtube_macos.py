"""Testes do instalador isolados de rede e do perfil local."""
import hashlib
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import setup_youtube_macos as setup


class Installation(unittest.TestCase):
    def test_installs_only_verified_release_and_reuses_it(self):
        with tempfile.TemporaryDirectory() as folder:
            target = Path(folder) / "youtube-tools" / "yt-dlp_macos"
            data = b"fixture da ferramenta"
            with (
                patch.object(setup, "SHA256", hashlib.sha256(data).hexdigest()),
                patch.object(setup, "download", side_effect=lambda _, p: p.write_bytes(data)) as fetch,
                patch.object(setup, "verify_version") as version,
            ):
                self.assertEqual(setup.install(target), target)
                self.assertEqual(setup.install(target), target)
                fetch.assert_called_once()
                self.assertEqual(version.call_count, 2)
            self.assertEqual(target.read_bytes(), data)
            self.assertEqual(list(target.parent.iterdir()), [target])

    def test_modified_asset_or_failed_probe_keeps_existing_binary(self):
        with tempfile.TemporaryDirectory() as folder:
            target = Path(folder) / "yt-dlp_macos"
            target.write_bytes(b"executavel anterior")
            with patch.object(setup, "download", side_effect=lambda _, p: p.write_bytes(b"alterado")):
                with self.assertRaises(ValueError):
                    setup.install(target)
            data = b"fixture da ferramenta"
            with (
                patch.object(setup, "SHA256", hashlib.sha256(data).hexdigest()),
                patch.object(setup, "download", side_effect=lambda _, p: p.write_bytes(data)),
                patch.object(setup, "verify_version", side_effect=ValueError("falhou")),
            ):
                with self.assertRaises(ValueError):
                    setup.install(target)
            self.assertEqual(target.read_bytes(), b"executavel anterior")
            self.assertEqual(list(target.parent.iterdir()), [target])


if __name__ == "__main__":
    unittest.main()
