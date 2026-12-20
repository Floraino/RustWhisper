"""Teste do protocolo binário somente com amostras artificiais."""
import os
from pathlib import Path
from struct import pack
from subprocess import run

root = Path(os.environ["LOCALAPPDATA"]) / "RustWhisper"
command = [root / "b5907/Release/rw-engine.exe", root / "models/ggml-large-v3-turbo-q5_0.bin"]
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
]:
    check(payload, False)
print("OK: entrada vazia, truncada, excessiva ou inválida")
