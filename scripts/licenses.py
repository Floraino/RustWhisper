"""Reúne as licenças das bibliotecas Rust incluídas no executável do Windows."""

import json
import subprocess
import sys
from pathlib import Path

TARGET = "x86_64-pc-windows-msvc"


def used(metadata):
    nodes = {n["id"]: n for n in metadata["resolve"]["nodes"]}
    pending, seen = [metadata["resolve"]["root"]], set()
    while pending:
        current = pending.pop()
        if current in seen:
            continue
        seen.add(current)
        for dep in nodes[current]["deps"]:
            if any(kind["kind"] is None for kind in dep["dep_kinds"]):
                pending.append(dep["pkg"])
    return seen - {metadata["resolve"]["root"]}


def main(output):
    command = ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", TARGET]
    metadata = json.loads(subprocess.run(command, check=True, capture_output=True).stdout)
    ids = used(metadata)
    parts = []
    for package in sorted((p for p in metadata["packages"] if p["id"] in ids), key=lambda p: p["name"]):
        assert package["license"] or package["license_file"], f"{package['name']} sem licença"
        folder = Path(package["manifest_path"]).parent
        files = sorted(
            f for f in folder.iterdir()
            if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE", "UNLICENSE", "COPYRIGHT"))
        )
        # O egui guarda as licenças das fontes que embute ao lado delas.
        files += sorted(folder.glob("fonts/*.txt"))
        text = "\n\n".join(f.read_text(encoding="utf-8", errors="replace").strip() for f in files)
        parts.append(
            f"{package['name']} {package['version']}\nLicença: {package['license'] or 'ver texto'}\n"
            f"{package['repository'] or ''}\n\n{text}".rstrip()
        )
    assert len(parts) > 100, "lista de bibliotecas incompleta"
    fonts = next(p for p in parts if p.startswith("epaint_default_fonts "))
    assert all(name in fonts for name in ("UBUNTU FONT LICENCE", "SIL OPEN FONT LICENSE", "Bitstream Vera")), "licenças das fontes ausentes"
    Path(output).write_text(("\n\n" + "=" * 78 + "\n\n").join(parts) + "\n", encoding="utf-8")
    print(f"{len(parts)} bibliotecas")


if __name__ == "__main__":
    main(sys.argv[1])
