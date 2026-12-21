"""Instalação pessoal do RustWhisper em um Mac com Apple Silicon."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import plistlib
import shutil
import socket
import subprocess
import sys
import tempfile
import time

PROJECT = Path(__file__).resolve().parents[1]
ROOT = Path.home() / "Library/Application Support/RustWhisper"
CACHE = Path.home() / "Library/Caches/RustWhisper"
BUNDLE = "app.rustwhisper.local"
WHISPER = "5eaee0cc9024eb9e9a99469199920c8b7f5cb9ec"
MODEL = "ggml-large-v3-turbo-q5_0.bin"
QWEN = "359d7dd4bcdab3d86b87d73ac27966f4dbb9f5efdfcc75d34a8764a09474fae7"


def sdk_supported(version):
    return tuple(map(int, version.split(".")[:2])) >= (14, 2)


def supported(system, machine, version):
    return system == "Darwin" and machine == "arm64" and sdk_supported(version)


def info(version):
    return plistlib.dumps({
        "CFBundleName": "RustWhisper", "CFBundleIdentifier": BUNDLE,
        "CFBundleExecutable": "rustwhisper", "CFBundlePackageType": "APPL",
        "CFBundleVersion": version, "CFBundleShortVersionString": version,
        "CFBundleIconFile": "RustWhisper.icns", "LSMinimumSystemVersion": "14.2",
        "NSHighResolutionCapable": True,
        "NSMicrophoneUsageDescription": "Transcrever ditados e sua voz em reuniões que você iniciar.",
        "NSAudioCaptureUsageDescription": "Transcrever o som dos aplicativos nas reuniões que você autorizar.",
    })


def run(*args, **kwargs):
    subprocess.run(args, check=True, **kwargs)


def download(url, dest):
    run("/usr/bin/curl", "-fSL", "--retry", "3", "--proto", "=https",
        "--proto-redir", "=https", "-o", dest, url)


def check(path, expected):
    digest = hashlib.sha256()
    with path.open("rb") as file:
        for data in iter(lambda: file.read(1024 * 1024), b""):
            digest.update(data)
    if digest.hexdigest() != expected:
        raise ValueError(f"Arquivo diferente do esperado. Confira {path}")


def verified(url, dest, digest):
    dest.parent.mkdir(parents=True, exist_ok=True)
    if dest.exists():
        check(dest, digest)
    else:
        with tempfile.TemporaryDirectory(dir=dest.parent) as folder:
            tmp = Path(folder) / "download"
            download(url, tmp)
            check(tmp, digest)
            os.link(tmp, dest)
    return dest


def engine(work, bin_dir):
    archive = verified(f"https://codeload.github.com/ggml-org/whisper.cpp/tar.gz/{WHISPER}",
                       CACHE / "b5907.tar.gz",
                       "2779bca626cadd18674fdd41ffa73e4fbf2dd90df5977d96fd36c97c1c9b68c9")
    run("tar", "-xzf", archive, "-C", work)
    source = work / f"whisper.cpp-{WHISPER}"
    build = work / "build"
    run("cmake", "-S", PROJECT / "native", "-B", build, "-DCMAKE_BUILD_TYPE=Release",
        "-DCMAKE_OSX_ARCHITECTURES=arm64", "-DCMAKE_OSX_DEPLOYMENT_TARGET=14.2",
        f"-DWHISPER_SOURCE={source}")
    run("cmake", "--build", build, "--target", "rw-engine-v4", "--parallel", "4")
    exe = bin_dir / "rw-engine-v4"
    shutil.copy2(build / "engine" / exe.name, exe)
    run("codesign", "--force", "--sign", "-", exe)
    verified("https://huggingface.co/ggerganov/whisper.cpp/resolve/"
             f"5359861c739e955e79d9a303bcbc70fb988958b1/{MODEL}", ROOT / "models" / MODEL,
             "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2")
    run(sys.executable, PROJECT / "native/test_engine.py", exe)
    return source / "LICENSE"


def speakers(work):
    base = "https://github.com/k2-fsa/sherpa-onnx/releases/download"
    runtime = "sherpa-onnx-v1.13.8-osx-arm64-shared-no-tts"
    segment = "sherpa-onnx-pyannote-segmentation-3-0"
    embedding = "3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx"
    binary = "sherpa-onnx-offline-speaker-diarization"
    folder = work / "speakers"
    folder.mkdir()
    for tag, name, digest, files in [
        ("v1.13.8", runtime, "91b96512c4fa1960f8a9ed5360a6c8dda53a4b5015d0590244f14086a234557a",
         [f"bin/{binary}", "lib/libonnxruntime.dylib"]),
        ("speaker-segmentation-models", segment,
         "24615ee884c897d9d2ba09bb4d30da6bb1b15e685065962db5b02e76e4996488", ["model.onnx"]),
    ]:
        archive = verified(f"{base}/{tag}/{name}.tar.bz2", CACHE / f"{name}.tar.bz2", digest)
        run("tar", "-xjf", archive, "-C", folder, "--strip-components", str(len(Path(files[0]).parts)),
            *(f"{name}/{file}" for file in files))
    verified(f"{base}/speaker-recongition-models/{embedding}", folder / embedding,
             "53cab20ba8f2eb2f6e2d89ecc18e88ef3222169b61b4419cbc13666744a4574b")
    for name, digest in [
        (binary, "e1170a93308867d8e343ac22a00b46b1d8e786c763c32a17caff07cf934ff66f"),
        ("libonnxruntime.dylib", "3567d114f7299d559993e536d605a6f46d7bc9d2542004accc80ee9bf5457f0b"),
        ("model.onnx", "220ad67ca923bef2fa91f2390c786097bf305bceb5e261d4af67b38e938e1079"),
    ]:
        check(folder / name, digest)
    if not (ROOT / "speakers").exists():
        folder.rename(ROOT / "speakers")
    else:
        for file in folder.iterdir():
            check(ROOT / "speakers" / file.name, hashlib.sha256(file.read_bytes()).hexdigest())


def chat(work):
    archive = verified("https://github.com/ollama/ollama/releases/download/v0.40.25/ollama-darwin.tgz",
                       CACHE / "ollama-0.40.25.tgz",
                       "156f23311c9c6fe4c103f9f8dcbb9333856993d670991ab77205cfe23eadd988")
    folder = work / "ollama"
    folder.mkdir()
    run("tar", "-xzf", archive, "-C", folder)
    home = ROOT / "ollama"
    if home.exists():
        for file in folder.rglob("*"):
            if file.is_file():
                check(home / file.relative_to(folder), hashlib.sha256(file.read_bytes()).hexdigest())
    else:
        folder.rename(home)
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    addr = f"127.0.0.1:{port}"
    env = dict(HOME=str(home), PATH="/usr/bin:/bin", OLLAMA_HOST=addr,
               OLLAMA_MODELS=str(ROOT / "ollama-models"), OLLAMA_NO_CLOUD="1")
    exe = home / "ollama"
    server = subprocess.Popen([exe, "serve"], env=env, cwd=home, stderr=subprocess.DEVNULL)
    try:
        for _ in range(100):
            owner = subprocess.run(["/usr/sbin/lsof", "-nP", "-a", "-sTCP:LISTEN", "-Fp",
                                    f"-iTCP@{addr}"], capture_output=True, text=True)
            if server.poll() is not None:
                raise RuntimeError("O Ollama encerrou antes de ficar pronto.")
            if owner.returncode == 0 and owner.stdout == f"p{server.pid}\n":
                break
            time.sleep(0.2)
        else:
            raise RuntimeError("Não foi possível confirmar a porta privada do Ollama.")
        run(exe, "pull", "qwen3:4b", env=env)
        tags = subprocess.check_output(["/usr/bin/curl", "-fsS", "--noproxy", "*",
                                        f"http://{addr}/api/tags"], env=env, timeout=10)
        if [m["digest"] for m in json.loads(tags)["models"] if m["name"] == "qwen3:4b"] != [QWEN]:
            raise ValueError("A versão do Qwen mudou. A correção continuará indisponível.")
    finally:
        server.kill()
        server.wait()


def install(complete):
    if not supported(platform.system(), platform.machine(), platform.mac_ver()[0]):
        raise SystemExit("Use o Terminal nativo de um Mac com Apple Silicon e macOS 14.2 ou posterior.")
    import fcntl
    os.umask(0o077)
    os.chdir(PROJECT)
    for tool in ("cargo", "cmake", "xcrun", "codesign"):
        if not shutil.which(tool):
            raise SystemExit(f"Falta {tool}. Confira os pré-requisitos no README.")
    sdk = subprocess.check_output(["xcrun", "--sdk", "macosx", "--show-sdk-version"], text=True)
    if not sdk_supported(sdk.strip()):
        raise SystemExit("Atualize as ferramentas da Apple. A captura de som requer SDK 14.2 ou posterior.")
    os.environ.update(CARGO_TARGET_DIR=str(CACHE / "target"), MACOSX_DEPLOYMENT_TARGET="14.2")
    dest = Path.home() / "Applications/RustWhisper.app"
    for folder in (ROOT, CACHE, dest.parent):
        folder.mkdir(parents=True, exist_ok=True)
    with (ROOT / "app.lock").open("ab") as lock, tempfile.TemporaryDirectory(dir=CACHE) as tmp:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            raise SystemExit("Encerre o RustWhisper pelo menu e tente novamente.")
        if dest.exists() and (dest.is_symlink() or plistlib.loads(
                (dest / "Contents/Info.plist").read_bytes()).get("CFBundleIdentifier") != BUNDLE):
            raise SystemExit("Já existe outro app nesse destino. Nenhum aplicativo foi substituído.")
        work = Path(tmp)
        app = work / dest.name
        contents = app / "Contents"
        binaries = contents / "MacOS"
        resources = contents / "Resources"
        binaries.mkdir(parents=True)
        resources.mkdir()
        run("cargo", "build", "--release", "--locked")
        run("cargo", "test", "--release", "--locked", "--", "--test-threads=1")
        run("cargo", "test", "--release", "--locked", "--test", "backup", "--", "--ignored")
        version = json.loads(subprocess.check_output(
            ["cargo", "metadata", "--locked", "--format-version", "1", "--no-deps"]))["packages"][0]["version"]
        (contents / "Info.plist").write_bytes(info(version))
        shutil.copy2(CACHE / "target/release/rustwhisper", binaries)
        shutil.copy2(engine(work, binaries), resources / "whisper-LICENSE.txt")
        for asset in ["RustWhisper.icns", "Noto-LICENSE.txt", "OpenWhispr-LICENSE.txt"]:
            shutil.copy2(PROJECT / "assets" / asset, resources)
        if complete:
            speakers(work)
            chat(work)
        run("codesign", "--force", "--sign", "-", app)
        run("codesign", "--verify", "--deep", "--strict", app)
        previous = None
        if dest.exists():
            previous = Path(tempfile.mkdtemp(prefix="anterior-", dir=ROOT)) / dest.name
            dest.rename(previous)
        try:
            app.rename(dest)
        except OSError:
            if previous:
                previous.rename(dest)
            raise
        print(f"Instalado em {dest}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--completo", action="store_true", help="Inclui separação de vozes e chat local")
    install(parser.parse_args().completo)
