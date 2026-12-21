param([switch]$BridgeOnly)
$ErrorActionPreference = 'Stop'
$root = Join-Path $env:LOCALAPPDATA 'RustWhisper'
$runtime = Join-Path $root 'b5907'
$build = Join-Path $runtime 'build'
$include = Join-Path $runtime 'include'
$release = Join-Path $runtime 'Release'
$source = Join-Path $PSScriptRoot '..\native\engine.cpp'
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
if (!(Test-Path $vswhere)) { throw 'Instale as ferramentas de C++ do Visual Studio 2022.' }
$vs = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (!$vs) { throw 'Instale as ferramentas de C++ x64 e o SDK do Windows.' }
New-Item -ItemType Directory -Force -Path $build, $include, "$root\models", "$root\downloads" | Out-Null

function Get-VerifiedFile($url, $path, $sha256) {
    if (Test-Path -LiteralPath $path) {
        if ((Get-FileHash -LiteralPath $path).Hash -ne $sha256) { throw "SHA256 incorreto em $path" }
        return
    }
    curl.exe -fsSL --retry 3 --proto '=https' -o "$path.partial" $url
    if ($LASTEXITCODE -or (Get-FileHash -LiteralPath "$path.partial").Hash -ne $sha256) {
        throw "Falha no download ou SHA256 incorreto em $path"
    }
    Move-Item -LiteralPath "$path.partial" -Destination $path
}

$zip = "$root\downloads\whisper-b5907-cuda.zip"
Get-VerifiedFile 'https://github.com/ggml-org/whisper.cpp/releases/download/b5907/whisper-bin-win-cuda-12.4.0-x64.zip' $zip '34f872ce724ca1ff0a4afca481853e5ee74250f8cb22153e499f953562846039'
$model = 'ggml-large-v3-turbo-q5_0.bin'
Get-VerifiedFile "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/$model" "$root\models\$model" '394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2'

$base = 'https://raw.githubusercontent.com/ggml-org/whisper.cpp/5eaee0cc9024eb9e9a99469199920c8b7f5cb9ec'
Get-VerifiedFile "$base/include/whisper.h" "$include\whisper.h" 'A7D19F7FEB5BE52426628FF07E0602DE28A30DC4312D0D0603E1E536753F76DD'
Get-VerifiedFile "$base/ggml/include/ggml.h" "$include\ggml.h" 'BDB0E75BE8EEB1FC14A742015025505F5810D8200CBB40BDA7E981101413440B'
Get-VerifiedFile "$base/ggml/include/ggml-cpu.h" "$include\ggml-cpu.h" '316279E004CDEB8E6EF78599ACB602BF79A8ABDF897FED9FD1914808C1518C6E'
Get-VerifiedFile "$base/ggml/include/ggml-backend.h" "$include\ggml-backend.h" '34464DA4B46314C710CD634626578C6F2A6811431D41EDDAF5E8AA77082FEA2A'
Get-VerifiedFile "$base/ggml/include/ggml-alloc.h" "$include\ggml-alloc.h" 'D114067F9099C4A0E2BBC0625C676D4894D9CF0EA27168EE072C7DE0E71BB51D'

# Reextrair do pacote verificado recupera inclusive uma instalacao interrompida.
if (!$BridgeOnly) {
    tar.exe -xf $zip -C $runtime 'Release/*.dll' 'Release/whisper-cli.exe'
    if ($LASTEXITCODE) { throw 'Falha ao extrair o whisper.cpp.' }
}

Import-Module "$vs\Common7\Tools\Microsoft.VisualStudio.DevShell.dll"
Enter-VsDevShell -VsInstallPath $vs -SkipAutomaticLocation -DevCmdArguments '-arch=amd64 -host_arch=amd64' | Out-Null
Push-Location $build
try {
    # O pacote oficial traz apenas as DLLs. O linker requer a lista de funcoes usadas.
    'LIBRARY ggml.dll', 'EXPORTS', 'ggml_backend_load_all_from_path' | Set-Content ggml.def -Encoding ASCII
    'LIBRARY whisper.dll', 'EXPORTS', 'whisper_context_default_params', 'whisper_init_from_file_with_params',
        'whisper_free', 'whisper_full_default_params', 'whisper_full', 'whisper_full_n_segments',
        'whisper_full_get_segment_text', 'whisper_log_set' | Set-Content whisper.def -Encoding ASCII
    foreach ($dll in 'ggml', 'whisper') {
        lib.exe /nologo /machine:x64 "/def:$dll.def" "/out:$dll.lib"
        if ($LASTEXITCODE) { throw "Falha ao preparar $dll.lib." }
    }
    cl.exe /nologo /O2 /EHsc /std:c++17 /utf-8 "/I$include" $source ggml.lib whisper.lib "/Fe:$release\rw-engine-v4.exe"
    if ($LASTEXITCODE) { throw 'Falha ao compilar a ponte.' }
} finally {
    Pop-Location
}
