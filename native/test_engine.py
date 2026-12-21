"""Teste do protocolo binário somente com amostras artificiais."""
import os
import sys
from pathlib import Path
from struct import pack, unpack_from
from subprocess import run

if sys.platform == "darwin":
    root = Path.home() / "Library/Application Support/RustWhisper"
    executable = "rw-engine-v4"
else:
    root = Path(os.environ["LOCALAPPDATA"]) / "RustWhisper"
    executable = "rw-engine-v4.exe"
command = [Path(sys.argv[1]) if len(sys.argv) == 2 else root / "b5907/Release" / executable,
           root / "models/ggml-large-v3-turbo-q5_0.bin"]
ready = pack("<I", 1)


def check(payload, valid):
    process = run(command, input=payload, capture_output=True, timeout=120)
    assert process.stdout == ready, "A ponte não iniciou ou misturou logs no protocolo"
    assert (process.returncode == 0) == valid, "Estado incorreto ao ler o áudio"


check(b"", True)
print("OK: sinal de prontidão e fim normal")

for payload in [
    b"\x01",
    pack("<I", 0),
    pack("<I", 9_600_001),
    pack("<I", 16_000) + b"\x00",
    pack("<If", 1, float("nan")),
    pack("<II", 0x80000001, 0),
    pack("<II", 0x80000001, 1651),
    pack("<II1104sf", 0x80000001, 1104, "🎙".encode() * 276, 0.5),
    pack("<II551sf", 0x80000001, 551, b"a" * 551, 0.5),
    pack("<II201sf", 0x80000001, 201, b"a," * 100 + b"b", 0.5),
    pack("<II", 0x80000001, 5) + b"abc",
    pack("<II3sf", 0x80000001, 3, b"x\x00y", 0.5),
    pack("<II1sf", 0x80000001, 1, b"\xff", 0.5),
]:
    check(payload, False)
print("OK: entrada vazia, truncada, excessiva ou inválida")

# Forçar uma inferência completa, inclusive na primeira instalação com Metal.
silent = pack("<I", 16_000) + bytes(16_000 * 4)
result = run(command, input=silent, capture_output=True, timeout=120, check=True)
assert result.stdout[:4] == ready and len(result.stdout) >= 8
assert unpack_from("<I", result.stdout, 4)[0] == len(result.stdout) - 8
result.stdout[8:].decode("utf-8")
print("OK: inferência de um segundo de silêncio e resposta em UTF-8")
