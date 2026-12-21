"""Apenas arquivos temporários, sem abrir o microfone ou acessar serviços."""
import hashlib
import plistlib
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import setup_macos as setup


class Installation(unittest.TestCase):
    def test_only_supported_macs(self):
        self.assertTrue(setup.supported("Darwin", "arm64", "14.2"))
        self.assertTrue(setup.supported("Darwin", "arm64", "15.0.1"))
        self.assertFalse(setup.supported("Darwin", "x86_64", "15.0"))
        self.assertFalse(setup.supported("Darwin", "arm64", "14.1.2"))
        self.assertFalse(setup.supported("Windows", "arm64", ""))
        self.assertFalse(setup.sdk_supported("14.1"))
        self.assertTrue(setup.sdk_supported("14.2.1"))
        self.assertTrue(setup.sdk_supported("26.0"))

    def test_rejects_changed_download_and_keeps_existing_file(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "modelo"
            digest = hashlib.sha256(b"teste").hexdigest()
            url = "https://example.invalid/modelo"
            with patch.object(setup, "download", lambda _, p: p.write_bytes(b"incorreto")):
                with self.assertRaises(ValueError):
                    setup.verified(url, path, digest)
            self.assertFalse(path.exists())
            path.write_bytes(b"antigo")
            with self.assertRaises(ValueError):
                setup.verified(url, path, digest)
            self.assertEqual(path.read_bytes(), b"antigo")
            path.write_bytes(b"teste")
            self.assertEqual(setup.verified(url, path, digest), path)

    def test_bundle_has_both_privacy_reasons_and_an_executable(self):
        info = plistlib.loads(setup.info("0.0.1"))
        self.assertEqual(info["LSMinimumSystemVersion"], "14.2")
        self.assertEqual(info["CFBundleExecutable"], "rustwhisper")
        self.assertEqual(info["CFBundleShortVersionString"], "0.0.1")
        self.assertTrue(info["NSMicrophoneUsageDescription"])
        self.assertTrue(info["NSAudioCaptureUsageDescription"])
        self.assertTrue((setup.PROJECT / "assets" / info["CFBundleIconFile"]).is_file())


if __name__ == "__main__":
    unittest.main()
