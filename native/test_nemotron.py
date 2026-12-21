"""Exercita os pipes com a voz sintética do ensaio pt-BR."""

import sys
import wave
from array import array
from pathlib import Path
from struct import pack, unpack_from
from subprocess import run


RATE = 16_000
READY = pack("<I", 1)
ERROR = pack("<I", 0xFFFFFFFF)
BEGIN, FEED, FINISH, RESET, BATCH = range(1, 6)


def audio_frame(opcode, samples=()):
    values = array("f", samples)
    if sys.byteorder != "little":
        values.byteswap()
    return pack("<II", opcode, len(values)) + values.tobytes()


def responses(data):
    assert data[:4] == READY, "sinal de prontidão ausente"
    pos = 4
    while pos < len(data):
        (size,) = unpack_from("<I", data, pos)
        pos += 4
        assert size <= 256 * 1024 and pos + size <= len(data)
        yield data[pos : pos + size].decode("utf-8")
        pos += size


def test(exe, model, sample_path):
    command = [str(exe.resolve()), str(model.resolve())]

    def request(data):
        result = run(command, input=data, capture_output=True, timeout=150)
        assert not result.stderr, "a ponte escreveu no canal de log"
        return result

    idle = request(b"")
    assert idle.returncode == 0 and idle.stdout == READY
    missing_model = run(command[:1] + [str(model / "missing.gguf")], input=b"",
                        capture_output=True, timeout=150)
    assert missing_model.returncode != 0 and missing_model.stdout == ERROR
    assert not missing_model.stderr
    print("OK: sinal de prontidão e fim normal")

    start = pack("<I", BEGIN)
    reset = pack("<I", RESET)
    empty = request(start + audio_frame(FINISH))
    assert empty.returncode == 0 and list(responses(empty.stdout)) == ["", ""]
    invalid = [
        (b"\x01", b""),
        (pack("<I", 99), b""),
        (audio_frame(FEED, [0.5]), b""),
        (audio_frame(FINISH), b""),
        (audio_frame(BATCH), b""),
        (pack("<II", BATCH, 9_600_001), b""),
        (pack("<II", BATCH, 16_000) + b"\0", b""),
        (audio_frame(BATCH, [float("nan")]), b""),
        (audio_frame(BATCH, [1.5]), b""),
        (start + start, pack("<I", 0)),
        (start + audio_frame(FEED), pack("<I", 0)),
    ]
    for bad, before_error in invalid:
        result = request(bad)
        assert result.returncode != 0 and result.stdout == READY + before_error + ERROR, (
            bad[:12], result.returncode, result.stdout[:20]
        )
    print("OK: ordem inválida, tamanho, amplitude e EOF truncado")

    with wave.open(str(sample_path.resolve()), "rb") as source:
        assert (source.getnchannels(), source.getsampwidth(), source.getframerate()) == (
            1,
            2,
            RATE,
        )
        pcm16 = array("h", source.readframes(source.getnframes()))
    if sys.byteorder != "little":
        pcm16.byteswap()
    pcm = array("f", (value / 32768 for value in pcm16))
    assert 2 * RATE < len(pcm) < 9_600_000
    chunk = RATE * 112 // 100
    first = audio_frame(FEED, pcm[:chunk])
    last = audio_frame(FINISH, pcm[chunk:])
    commands = (
        start + first + reset + start + first + last + audio_frame(BATCH, pcm)
        + start + audio_frame(FEED, pcm) + audio_frame(FINISH)
    )
    result = request(commands)
    assert result.returncode == 0
    ack, old, cleared, ready, preview, final, batch, again, _, complete = responses(
        result.stdout
    )
    assert ack == cleared == ready == again == ""
    assert old and preview and old == preview
    for text in (final, batch, complete):
        assert "reunião" in text.casefold() and "equipe" in text.casefold()
    assert final == complete
    print("OK: prévia, descarte, final pt-BR, final vazio e comparação local")


if __name__ == "__main__":
    if len(sys.argv) != 4:
        raise SystemExit("Uso: test_nemotron.py <motor> <modelo> <wav-sintético>")
    test(*map(Path, sys.argv[1:]))
