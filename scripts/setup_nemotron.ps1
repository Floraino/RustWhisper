[CmdletBinding()]
param([string]$DataRoot = (Join-Path $env:LOCALAPPDATA 'RustWhisper'))

$ErrorActionPreference = 'Stop'
if ([Runtime.InteropServices.RuntimeInformation]::ProcessArchitecture -ne 'X64') {
    throw 'Use o PowerShell x64 para instalar o Nemotron no Windows.'
}
$source = Join-Path (Split-Path -Parent $PSScriptRoot) 'native\nemotron.cpp'
if (!(Test-Path -LiteralPath $source -PathType Leaf)) { throw 'A ponte nativa do Nemotron não está no pacote.' }
$vswhere = Join-Path ([Environment]::GetEnvironmentVariable('ProgramFiles(x86)')) 'Microsoft Visual Studio\Installer\vswhere.exe'
if (!(Test-Path -LiteralPath $vswhere -PathType Leaf)) { throw 'Instale o Visual Studio Build Tools 2022 com ferramentas C++ x64 e o SDK do Windows.' }
$vs = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if ($LASTEXITCODE -or !$vs) { throw 'Instale as ferramentas de C++ x64 e o SDK do Windows.' }

New-Item -ItemType Directory -Force -Path $DataRoot | Out-Null
$root = (Resolve-Path -LiteralPath $DataRoot).Path
$runtime = Join-Path $root 'transcribe-0.6.0'
$downloads = Join-Path $root 'downloads'
$models = Join-Path $root 'models'
$name = 'nemotron-3.5-asr-streaming-0.6b-Q5_K_M.gguf'
$model = Join-Path $models $name
$bench = Join-Path $root "nemotron-bench\$name"
$modelHash = '86429e8c4f7fdcf9b3312269ad1ca6669478ba7805331c4aea7a2e33e9910d65'
$lock = [IO.File]::Open((Join-Path $root 'nemotron-install.lock'), 'OpenOrCreate', 'ReadWrite', 'None')
$token = [Guid]::NewGuid().ToString('N')
$staging = Join-Path $root "nemotron-stage-$token"
$previous = Join-Path $root "transcribe-0.6.0-previous-$token"

function Confirm-NemotronFile([string]$Path, [string]$Hash) {
    if ((Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash -ne $Hash) {
        throw "SHA-256 incorreto em $Path."
    }
}

function Get-NemotronFile([string]$Url, [string]$Path, [string]$Hash, [string]$FallbackUrl) {
    if (Test-Path -LiteralPath $Path) {
        Confirm-NemotronFile $Path $Hash
        return
    }
    $partial = Join-Path $staging ("download-" + [Guid]::NewGuid().ToString('N'))
    $curlOptions = @('-fsSL', '--retry', '2', '--retry-all-errors', '--connect-timeout', '15', '--speed-time', '30',
        '--speed-limit', '1024', '--max-time', '900', '--proto', '=https', '--proto-redir', '=https')
    & curl.exe @curlOptions -o $partial $Url
    if ($LASTEXITCODE -and $FallbackUrl) {
        & curl.exe @curlOptions -H 'Accept: application/octet-stream' -o $partial $FallbackUrl
    }
    if ($LASTEXITCODE) { throw "Não consegui baixar $Url." }
    Confirm-NemotronFile $partial $Hash
    [IO.File]::Move($partial, $Path)
}

try {
    $include = Join-Path $downloads 'transcribe-0.6.0-headers'
    New-Item -ItemType Directory -Force -Path $staging, "$include\transcribe", $downloads, $models | Out-Null
    $archiveName = 'transcribe-native-0.6.0-windows-x86_64-cpu-vulkan.tar.gz'
    $archive = Join-Path $downloads $archiveName
    $archiveHash = 'd30604227513b5b6545544940806379b5d4e2349efd47265d4db6611cdab453f'
    Get-NemotronFile "https://github.com/handy-computer/transcribe.cpp/releases/download/v0.6.0/$archiveName" $archive $archiveHash 'https://api.github.com/repos/handy-computer/transcribe.cpp/releases/assets/845978837?download=1'
    # O pacote inteiro foi validado antes de entregar seus caminhos ao extrator.
    tar.exe -xf $archive -C $staging
    if ($LASTEXITCODE) { throw 'Falha ao extrair o motor oficial do Nemotron.' }
    $bundle = Join-Path $staging 'transcribe-native-windows-x86_64-cpu-vulkan'
    $contract = Get-Content -LiteralPath "$bundle\contract.json" -Raw | ConvertFrom-Json
    if ($contract.version -ne '0.6.0' -or $contract.header_hash -ne 'bbf5386cbd965136' -or
        $contract.lane -ne 'cpu-vulkan' -or !(Test-Path -LiteralPath "$bundle\transcribe.dll" -PathType Leaf)) {
        throw 'O pacote do Nemotron não corresponde à versão da ponte.'
    }

    $headers = 'https://raw.githubusercontent.com/handy-computer/transcribe.cpp/v0.6.0/include'
    Get-NemotronFile "$headers/transcribe.h" "$include\transcribe.h" '0805c6208f32446bb9fea011861062c6557ca035c9d939146dd42b0c0a5b7312'
    Get-NemotronFile "$headers/transcribe/parakeet.h" "$include\transcribe\parakeet.h" 'cbd0bb327bff4553fdcebc3b5e3f0937a56d9f180b91c6a7df1ceefa3a5365c7'
    Import-Module "$vs\Common7\Tools\Microsoft.VisualStudio.DevShell.dll"
    Enter-VsDevShell -VsInstallPath $vs -SkipAutomaticLocation -DevCmdArguments '-arch=amd64 -host_arch=amd64' | Out-Null
    Push-Location -LiteralPath $staging
    try {
        & cl.exe /nologo /O2 /EHsc /std:c++17 /utf-8 "/I$include" $source "/Fe:$bundle\rw-nemotron-v1.exe"
        if ($LASTEXITCODE) { throw 'Falha ao compilar a ponte do Nemotron.' }
    } finally {
        Pop-Location
    }

    if (!(Test-Path -LiteralPath $model) -and (Test-Path -LiteralPath $bench -PathType Leaf)) {
        $copy = Join-Path $staging $name
        Copy-Item -LiteralPath $bench -Destination $copy
        Confirm-NemotronFile $copy $modelHash
        [IO.File]::Move($copy, $model)
    } else {
        $modelRepo = 'https://huggingface.co/handy-computer/nemotron-3.5-asr-streaming-0.6b-gguf/resolve/6d44e540bc31b0de1dbe174a3cea87f53a7f22fb'
        Get-NemotronFile "$modelRepo/$name" $model $modelHash
    }

    if (Test-Path -LiteralPath $runtime) {
        $destination = Get-Item -LiteralPath $runtime
        if (!$destination.PSIsContainer -or $destination.LinkType) { throw 'A pasta de instalação do motor não é um diretório comum.' }
        [IO.Directory]::Move($runtime, $previous)
    }
    try {
        [IO.Directory]::Move($bundle, $runtime)
    } catch {
        if (Test-Path -LiteralPath $previous) { [IO.Directory]::Move($previous, $runtime) }
        throw
    }
    Write-Output "Motor Nemotron pronto em $runtime"
} finally {
    try {
        if (Test-Path -LiteralPath $staging) {
            $path = Get-Item -LiteralPath $staging
            if ($path.Parent.FullName -eq $root -and $path.Name -eq "nemotron-stage-$token" -and !$path.LinkType) {
                Remove-Item -LiteralPath $path.FullName -Recurse -Force
            }
        }
    } finally {
        $lock.Dispose()
    }
}
