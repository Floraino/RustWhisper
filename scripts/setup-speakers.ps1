$ErrorActionPreference = 'Stop'
$dir = Join-Path $env:LOCALAPPDATA 'RustWhisper\speakers'
$base = 'https://github.com/k2-fsa/sherpa-onnx/releases/download'
$runtime = 'sherpa-onnx-v1.13.8-win-x64-shared-MD-Release-no-tts'
$segment = 'sherpa-onnx-pyannote-segmentation-3-0'
$embedding = '3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx'
New-Item -ItemType Directory -Force -Path $dir | Out-Null

function Get-SpeakerAsset($tag, $name, $sha256) {
    $path = Join-Path $dir $name
    if (Test-Path -LiteralPath $path) {
        if ((Get-FileHash -LiteralPath $path).Hash -ne $sha256) { throw "SHA256 incorreto em $name" }
        return
    }
    curl.exe -fsSL --retry 3 --max-time 600 --proto '=https' --proto-redir '=https' -o "$path.partial" "$base/$tag/$name"
    if ($LASTEXITCODE -or (Get-FileHash -LiteralPath "$path.partial").Hash -ne $sha256) {
        throw "Falha no download ou SHA256 incorreto em $name"
    }
    Move-Item -LiteralPath "$path.partial" -Destination $path
}

Get-SpeakerAsset 'v1.13.8' "$runtime.tar.bz2" '876e6b89b8cf84a3a1b375a397507f2cfe9c227c2a945411a11a668475fcb5d3'
Get-SpeakerAsset 'speaker-segmentation-models' "$segment.tar.bz2" '24615ee884c897d9d2ba09bb4d30da6bb1b15e685065962db5b02e76e4996488'
Get-SpeakerAsset 'speaker-recongition-models' $embedding '53cab20ba8f2eb2f6e2d89ecc18e88ef3222169b61b4419cbc13666744a4574b'

tar.exe -xf "$dir\$runtime.tar.bz2" -C $dir --strip-components 2 "$runtime/bin/sherpa-onnx-offline-speaker-diarization.exe" "$runtime/bin/onnxruntime*.dll"
if ($LASTEXITCODE) { throw 'Falha ao extrair o Sherpa ONNX.' }
tar.exe -xf "$dir\$segment.tar.bz2" -C $dir --strip-components 1 "$segment/model.onnx"
if ($LASTEXITCODE) { throw 'Falha ao extrair o Pyannote.' }
