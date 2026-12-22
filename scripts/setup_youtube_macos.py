"""Prepara o auxiliar de links do YouTube para uso pessoal no Mac."""
import os
from pathlib import Path
import platform
import subprocess
import tempfile

from setup_macos import check, supported

VERSION = "2026.12.12"
SHA256 = "1f5896e8d8f6a29c97ce1b9831923284cbe852d086a52b9d7286065e5bbed619"
NAME = "yt-dlp_macos"
URL = f"https://github.com/yt-dlp/yt-dlp/releases/download/{VERSION}/{NAME}"


def download(url, target):
    subprocess.run(
        ["/usr/bin/curl", "-q", "--fail", "--silent", "--show-error", "--location",
         "--max-redirs", "5", "--connect-timeout", "15", "--max-time", "120",
         "--max-filesize", "50000000", "--proto", "=https", "--proto-redir", "=https",
         "--output", target, url],
        timeout=125, check=True,
    )


def verify_version(binary):
    version = subprocess.run(
        [binary, "--ignore-config", "--no-plugin-dirs", "--version"],
        capture_output=True, text=True, timeout=30, check=True,
    ).stdout.strip()
    if version != VERSION:
        raise ValueError("A ferramenta de links não confirmou a versão esperada.")


def install(target):
    target.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
    if target.is_symlink() or target.parent.is_symlink() or target.is_dir():
        raise ValueError("O caminho da ferramenta de links precisa apontar para um arquivo comum.")
    if target.is_file():
        try:
            check(target, SHA256)
        except ValueError:
            pass
        else:
            verify_version(target)
            return target

    with tempfile.TemporaryDirectory(dir=target.parent) as folder:
        binary = Path(folder) / NAME
        download(URL, binary)
        check(binary, SHA256)
        binary.chmod(0o700)
        verify_version(binary)
        os.replace(binary, target)
    return target


def main():
    if not supported(platform.system(), platform.machine(), platform.mac_ver()[0]):
        raise SystemExit("Use um Mac com Apple Silicon e macOS 14.2 ou posterior.")
    target = Path.home() / "Library/Application Support/RustWhisper/youtube-tools" / NAME
    try:
        install(target)
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        raise SystemExit(f"Não consegui instalar a ferramenta de links. {error}") from None
    print(f"Ferramenta de links instalada. Versão {VERSION}.")


if __name__ == "__main__":
    main()
