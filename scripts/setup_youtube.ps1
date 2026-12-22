[CmdletBinding()]
param([string]$DataRoot = (Join-Path $env:LOCALAPPDATA 'RustWhisper'))

$ErrorActionPreference = 'Stop'
if ([Runtime.InteropServices.RuntimeInformation]::ProcessArchitecture -ne 'X64') {
    throw 'Use o PowerShell x64 para instalar a ferramenta de links do YouTube.'
}

$version = '2026.12.12'
$sha256 = '4ecf269cf8d492df9a1e5c8b52658a2b531bb18cb7739045229707fa3d8c76b6'
$folder = Join-Path $DataRoot 'youtube-tools'
New-Item -ItemType Directory -Force -Path $folder | Out-Null
$folderItem = Get-Item -LiteralPath $folder
if (!$folderItem.PSIsContainer -or $folderItem.LinkType) {
    throw 'A pasta da ferramenta de links precisa ser um diretório comum.'
}

$target = Join-Path $folderItem.FullName 'yt-dlp.exe'
$stage = Join-Path $folderItem.FullName ('yt-dlp-' + [Guid]::NewGuid().ToString('N') + '.exe')
if (Test-Path -LiteralPath $target) {
    $item = Get-Item -LiteralPath $target
    if ($item.PSIsContainer -or $item.LinkType) {
        throw 'O caminho da ferramenta de links não aponta para um arquivo comum.'
    }
}

try {
    $existing = Test-Path -LiteralPath $target
    $verified = $existing -and (Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash -eq $sha256
    if ($verified) {
        $binary = $target
    } else {
        $url = "https://github.com/yt-dlp/yt-dlp/releases/download/$version/yt-dlp.exe"
        $options = @('-q', '--fail', '--silent', '--show-error', '--location', '--max-redirs', '5',
            '--connect-timeout', '15', '--max-time', '120', '--max-filesize', '30000000',
            '--proto', '=https', '--proto-redir', '=https', '--output', $stage)
        & (Join-Path $env:WINDIR 'System32/curl.exe') @options $url
        if ($LASTEXITCODE -ne 0) { throw 'Falha ao baixar a ferramenta de links do GitHub.' }
        if ((Get-FileHash -LiteralPath $stage -Algorithm SHA256).Hash -ne $sha256) {
            throw 'A ferramenta de links recebida é diferente da versão esperada.'
        }
        $binary = $stage
    }

    $installedVersion = & $binary --ignore-config --no-plugin-dirs --version
    if ($LASTEXITCODE -ne 0 -or ($installedVersion -join "`n").Trim() -ne $version) {
        throw 'A ferramenta de links não confirmou a versão esperada.'
    }

    if (!$verified) {
        if ($existing) {
            [IO.File]::Replace($stage, $target, [NullString]::Value)
        } else {
            [IO.File]::Move($stage, $target)
        }
    }
    Write-Output "Ferramenta de links instalada. Versão $version."
} finally {
    if (Test-Path -LiteralPath $stage -PathType Leaf) {
        Remove-Item -LiteralPath $stage -Force
    }
}
