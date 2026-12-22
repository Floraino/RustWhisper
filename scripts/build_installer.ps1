[CmdletBinding()]
param(
    [string]$Output = (Join-Path $env:LOCALAPPDATA 'RustWhisper\installer'),
    # Um nome diferente gera um instalador de ensaio, com registro próprio no Windows.
    [string]$TestName
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$data = Join-Path $env:LOCALAPPDATA 'RustWhisper'
if (!$env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR = Join-Path $data 'target' }

function Find-One([string]$What, [string[]]$Paths) {
    $found = Get-Item -Path $Paths -ErrorAction SilentlyContinue | Sort-Object FullName | Select-Object -Last 1
    if (!$found) { throw "Instale $What." }
    $found.FullName
}

$iscc = Find-One 'o Inno Setup 6.7.3' "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe", "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
$crt = Find-One 'o Visual Studio Build Tools 2022' "${env:ProgramFiles(x86)}\Microsoft Visual Studio\2022\*\VC\Redist\MSVC\*\x64\Microsoft.VC143.CRT", "$env:ProgramFiles\Microsoft Visual Studio\2022\*\VC\Redist\MSVC\*\x64\Microsoft.VC143.CRT"
$openmp = Join-Path (Split-Path -Parent $crt) 'Microsoft.VC143.OpenMP\vcomp140.dll'

Push-Location $repo
$stage = Join-Path ([IO.Path]::GetTempPath()) ('rustwhisper-installer-' + [Guid]::NewGuid().ToString('N'))
try {
    # Sem isto, o executável público leva o caminho da pasta do usuário.
    $env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=~"
    $env:CFLAGS = "/d1trimfile:$env:USERPROFILE\"
    cargo build --release --locked
    if ($LASTEXITCODE) { throw 'A compilação falhou.' }
    $version = [regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value

    New-Item -ItemType Directory -Path "$stage\licencas", "$stage\crt", "$stage\speakers" | Out-Null
    Copy-Item "$env:CARGO_TARGET_DIR\release\rustwhisper.exe" "$stage\RustWhisper.exe"
    Copy-Item assets\RustWhisper.ico $stage
    Copy-Item LICENSE "$stage\LICENSE.txt"
    Copy-Item installer\*.txt "$stage\licencas"
    Copy-Item assets\Noto-LICENSE.txt "$stage\licencas\Noto.txt"
    Copy-Item assets\OpenWhispr-LICENSE.txt "$stage\licencas\OpenWhispr.txt"
    python -B -X utf8 scripts\licenses.py "$stage\licencas\bibliotecas-rust.txt"
    if ($LASTEXITCODE) { throw 'Não consegui reunir as licenças.' }
    foreach ($name in 'msvcp140.dll', 'msvcp140_1.dll', 'vcruntime140.dll', 'vcruntime140_1.dll') {
        Copy-Item -LiteralPath (Join-Path $crt $name) -Destination "$stage\crt"
    }
    Copy-Item -LiteralPath $openmp -Destination "$stage\crt"

    # Preparados por setup_nemotron.ps1, setup-speakers.ps1 e setup.ps1.
    Copy-Item -LiteralPath "$data\transcribe-0.6.0" -Destination $stage -Recurse
    Copy-Item -LiteralPath "$data\b5907\Release\rw-engine-v4.exe" -Destination $stage
    # O aplicativo só aceita arquivos com as somas escritas em seu código.
    $source = Get-Content src\diarization.rs -Raw
    $speakers = @(Get-ChildItem -LiteralPath "$data\speakers" -File | Where-Object {
        $source.Contains((Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLower())
    })
    if ($speakers.Count -ne 5) { throw "Esperava cinco arquivos de separação de vozes e encontrei $($speakers.Count)." }
    $speakers | Copy-Item -Destination "$stage\speakers"
    & "$env:WINDIR\System32\tar.exe" -xOf "$data\speakers\sherpa-onnx-pyannote-segmentation-3-0.tar.bz2" 'sherpa-onnx-pyannote-segmentation-3-0/LICENSE' | Set-Content "$stage\licencas\pyannote.txt" -Encoding UTF8
    if ($LASTEXITCODE) { throw 'Não encontrei a licença do Pyannote.' }

    $options = @('/Qp', "/DAppVersion=$version", "/DStage=$stage", "/O$Output")
    if ($TestName) { $options += "/DAppName=$TestName", "/DId=$TestName" }
    & $iscc @options installer\RustWhisper.iss
    if ($LASTEXITCODE) { throw 'O Inno Setup não gerou o instalador.' }
    Get-FileHash -LiteralPath "$Output\RustWhisper-Setup-$version.exe" -Algorithm SHA256 | Format-List Path, Hash
} finally {
    Pop-Location
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
}
