"""Benchmark controlado de voz pt-BR no Windows, sem perfil do aplicativo."""
import argparse
from array import array
import ctypes as ct
from ctypes import wintypes as wt
import json
from pathlib import Path
import re
import statistics
import struct
import subprocess
import sys
import threading
import time
import unicodedata
import wave

CLOCK = time.perf_counter
MIB = 1024 ** 2
RATE = 16_000
CHUNK = 1_120 * RATE // 1_000
NO_WINDOW = subprocess.CREATE_NO_WINDOW


def read_exact(stream, size):
    data = stream.read(size)
    if len(data) != size:
        raise EOFError(f"protocolo incompleto: {len(data)} de {size} bytes")
    return data


def write_frame(stream, data):
    stream.write(struct.pack("<I", len(data)))
    stream.write(data)
    stream.flush()


def read_frame(stream):
    size = struct.unpack("<I", read_exact(stream, 4))[0]
    if size > 256 * 1024:
        raise ValueError(f"resposta fora do protocolo: {size} bytes")
    return read_exact(stream, size).decode("utf-8")


def nemotron(model_path, streaming):
    import transcribe_cpp as tc
    assert tc.__version__ == "0.6.0", tc.__version__
    gpu, = (gpu for gpu in tc.backends()
            if gpu.kind == "vulkan" and "RTX 5060 Ti" in gpu.description)
    print(f"dispositivo pedido: {gpu}", file=sys.stderr, flush=True)
    with tc.Model(model_path, backend="vulkan", device=gpu) as model, model.session() as session:
        print(f"backend em uso: {model.backend}, dispositivo: {model.device}", file=sys.stderr, flush=True)
        assert model.device.kind == "vulkan" and model.device.device_id == gpu.device_id
        sys.stdout.buffer.write(struct.pack("<I", 1))
        sys.stdout.buffer.flush()
        while (header := sys.stdin.buffer.read(4)):
            frames = struct.unpack("<I", header)[0]
            pcm = memoryview(read_exact(sys.stdin.buffer, frames * 4)).cast("f")
            first_ms = None
            if streaming:
                options = tc.ParakeetStreamOptions(att_context_right=13)
                with session.stream(language="pt-BR", family=options) as stream:
                    for i in range(0, len(pcm), CHUNK):
                        stream.feed(pcm[i:i + CHUNK])
                        preview = stream.text()
                        if first_ms is None and (preview.committed + preview.tentative).strip():
                            first_ms = min(i + CHUNK, len(pcm)) * 1000 / RATE
                    stream.finalize()
                    result = stream.snapshot().text
            else:
                result = session.run(pcm, language="pt-BR", timestamps="none").text
            write_frame(sys.stdout.buffer, json.dumps({"text": result, "first_ms": first_ms}).encode())


class Memory(ct.Structure):
    _fields_ = [("cb", wt.DWORD), ("faults", wt.DWORD)] + [
        (name, ct.c_size_t) for name in (
            "peak_ws", "ws", "peak_paged", "paged", "peak_nonpaged", "nonpaged",
            "pagefile", "peak_pagefile", "private_commit", "private_ws", "shared_commit",
        )
    ]


K32 = ct.WinDLL("kernel32", use_last_error=True)
K32.OpenProcess.argtypes = [wt.DWORD, wt.BOOL, wt.DWORD]
K32.OpenProcess.restype = wt.HANDLE
K32.CloseHandle.argtypes = [wt.HANDLE]
K32.K32GetProcessMemoryInfo.argtypes = [wt.HANDLE, ct.POINTER(Memory), wt.DWORD]
K32.K32GetProcessMemoryInfo.restype = wt.BOOL


def ram(handle):
    counters = Memory()
    counters.cb = ct.sizeof(counters)
    if not K32.K32GetProcessMemoryInfo(handle, ct.byref(counters), counters.cb):
        raise ct.WinError(ct.get_last_error())
    assert counters.cb == ct.sizeof(counters)
    return {"private_ws_mib": counters.private_ws / MIB, "ws_mib": counters.ws / MIB,
            "private_commit_mib": counters.private_commit / MIB}


def gpu_memory(pid):
    cmd = (
        "$rows=Get-CimInstance -ClassName Win32_PerfFormattedData_GPUPerformanceCounters_GPUProcessMemory "
        f"| Where-Object {{ $_.Name -like 'pid_{pid}_*' }}"
        " | Select-Object Name,DedicatedUsage,SharedUsage; ConvertTo-Json -InputObject @($rows) -Compress"
    )
    data = subprocess.check_output(
        ["pwsh", "-NoLogo", "-NoProfile", "-NonInteractive", "-Command", cmd],
        creationflags=NO_WINDOW, text=True, timeout=20,
    )
    return json.loads(data)


def read_pcm(path):
    with wave.open(str(path), "rb") as source:
        assert (source.getnchannels(), source.getsampwidth(), source.getframerate()) == (1, 2, RATE)
        pcm = array("h", source.readframes(source.getnframes()))
    return array("f", (x / 32768.0 for x in pcm))


def words(text):
    numbers = {
        "3": "três", "9": "nove", "15": "quinze", "27": "vinte e sete", "37": "trinta e sete",
        "2026": "dois mil e vinte e seis", "12": "doze", "120": "cento e vinte",
    }
    text = unicodedata.normalize("NFC", text.casefold())
    text = re.sub(r"r\$\s*(\d+),00\b", r"\1 reais", text)
    text = re.sub(r"\b\d+\b", lambda m: numbers.get(m[0], m[0]), text)
    return re.findall(r"[^\W_]+", text)


def errors(reference, observed):
    prev = list(range(len(observed) + 1))
    for i, ref in enumerate(reference, 1):
        row = [i]
        for j, hyp in enumerate(observed, 1):
            row.append(min(prev[j] + 1, row[-1] + 1, prev[j - 1] + (ref != hyp)))
        prev = row
    return prev[-1]


def compare(cmd, clips, root, label, json_frames):
    sampler_end = threading.Event()
    with (root / f"{label}.stderr.txt").open("wb") as stderr:
        start = CLOCK()
        process = subprocess.Popen(
            cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=stderr,
            cwd=str(Path(cmd[0]).parent), creationflags=NO_WINDOW,
        )
        handle = K32.OpenProcess(0x1000, False, process.pid)
        assert handle, ct.get_last_error()
        maxima = {}
        stage = "load"
        errors_seen = []

        def sample():
            try:
                while not sampler_end.is_set():
                    bucket = maxima.setdefault(stage, {})
                    for key, value in ram(handle).items():
                        bucket[key] = max(bucket.get(key, 0), value)
                    sampler_end.wait(0.01)
            except OSError as error:
                errors_seen.append(str(error))

        sampler = threading.Thread(target=sample)
        sampler.start()
        try:
            assert struct.unpack("<I", read_exact(process.stdout, 4)) == (1,)
            load_s = CLOCK() - start
            ready = ram(handle)

            def exchange(pcm):
                begin = CLOCK()
                process.stdin.write(struct.pack("<I", len(pcm)))
                process.stdin.write(pcm)
                process.stdin.flush()
                text = read_frame(process.stdout)
                duration = CLOCK() - begin
                result = json.loads(text) if json_frames else {"text": text}
                return result | {"seconds": duration}

            stage = "warmup"
            first_s = exchange(clips[-1]["pcm"])["seconds"]
            # Observe GPU allocations outside the timed calls.
            gpu_warm = gpu_memory(process.pid)
            stage = "measured"
            rounds = []
            for i in range(3):
                ordered = clips[i:] + clips[:i]
                rounds.append({
                    clip["id"]: exchange(clip["pcm"])
                    for clip in ordered
                })
            stage = "after"
            gpu_after = gpu_memory(process.pid)
            if errors_seen:
                raise RuntimeError(errors_seen)
            total_audio = sum(len(clip["pcm"]) / RATE for clip in clips)
            totals = [sum(result["seconds"] for result in row.values()) for row in rounds]
            observed = rounds[0]
            bad_words = {
                clip["id"]: errors(words(clip["reference"]), words(observed[clip["id"]]["text"]))
                for clip in clips
            }
            reference_words = sum(len(words(clip["reference"])) for clip in clips)
            report = {
                "cmd": cmd, "pid": process.pid, "load_s": load_s, "first_call_s": first_s,
                "first_call_audio_s": len(clips[-1]["pcm"]) / RATE, "ram_at_load": ready,
                "ram_peak_10ms": maxima, "gpu_warm": gpu_warm, "gpu_after": gpu_after,
                "total_audio_s": total_audio, "round_times_s": totals,
                "median_s": statistics.median(totals),
                "speed_x": total_audio / statistics.median(totals),
                "reference_words": reference_words, "word_errors_by_clip": bad_words,
                "wer": sum(bad_words.values()) / reference_words, "rounds": rounds,
            }
            return report
        finally:
            sampler_end.set()
            sampler.join()
            K32.CloseHandle(handle)
            process.stdin.close()
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", type=Path, required=True)
    parser.add_argument("--worker", choices=("batch", "stream"))
    parser.add_argument("--only", choices=("whisper", "batch", "stream"))
    args = parser.parse_args()
    root = args.root.resolve()
    nem = root / "nemotron-3.5-asr-streaming-0.6b-Q5_K_M.gguf"
    if args.worker:
        return nemotron(nem, args.worker == "stream")
    manifest = json.loads((root / "corpus" / "manifest.json").read_text(encoding="utf-8-sig"))
    clips = [clip | {"pcm": read_pcm(root / "corpus" / clip["file"])} for clip in manifest]
    assert {clip["voice"] for clip in clips} == {"Microsoft Maria Desktop", "Microsoft Daniel"}
    rwroot = root.parent
    whisper = rwroot / "b5907" / "Release" / "rw-engine-v4.exe"
    model = rwroot / "models" / "ggml-large-v3-turbo-q5_0.bin"
    worker = [sys.executable, str(Path(__file__).resolve()), "--root", str(root), "--worker"]
    configs = {
        "whisper": ([str(whisper), str(model)], False),
        "batch": (worker + ["batch"], True),
        "stream": (worker + ["stream"], True),
    }
    if args.only:
        configs = {args.only: configs[args.only]}
    for label, (cmd, json_frames) in configs.items():
        result = compare(cmd, clips, root, label, json_frames)
        result["corpus"] = manifest
        (root / f"{label}.json").write_text(json.dumps(result, ensure_ascii=False, indent=2), encoding="utf-8")
        print(label, json.dumps({k: v for k, v in result.items() if k not in {"rounds", "corpus"}}), flush=True)


if __name__ == "__main__":
    main()
