#Requires -Version 7.0
$ErrorActionPreference = 'Stop'
$root = Join-Path $env:LOCALAPPDATA 'RustWhisper'
$ai = Join-Path $root 'ollama'
$exe = Join-Path $ai 'ollama.exe'
$zip = "$root\downloads\ollama-windows-amd64-0.40.25.zip"
$url = 'https://github.com/ollama/ollama/releases/download/v0.40.25/ollama-windows-amd64.zip'
$sha256 = '200af8fb0c11526e1f35fff6302edd18908e571da77d30a228eeed49a73b0ec1'
$digest = '359d7dd4bcdab3d86b87d73ac27966f4dbb9f5efdfcc75d34a8764a09474fae7'
$model = 'qwen3:4b'

New-Item -ItemType Directory -Force -Path $ai, "$root\downloads", "$root\ollama-models" | Out-Null
if (!(Test-Path -LiteralPath $zip)) {
    curl.exe -fsSL --retry 3 --proto '=https' --proto-redir '=https' -o "$zip.partial" $url
    if ($LASTEXITCODE -or (Get-FileHash -LiteralPath "$zip.partial").Hash -ne $sha256) {
        throw 'Falha no download ou SHA256 incorreto do Ollama.'
    }
    Move-Item -LiteralPath "$zip.partial" -Destination $zip
} elseif ((Get-FileHash -LiteralPath $zip).Hash -ne $sha256) {
    throw "SHA256 incorreto em $zip"
}
if (!(Test-Path -LiteralPath $exe)) {
    tar.exe -xf $zip -C $ai
    if ($LASTEXITCODE) { throw 'Falha ao extrair o Ollama.' }
}
if ((Get-FileHash -LiteralPath $exe).Hash -ne '78B3535503C3A79D6B8CD6EB1AE5819497B31B4CE73EAC458A7C0BB1BE1130FF') {
    throw 'O executável do Ollama difere da versão esperada.'
}

function Get-ModelDigest {
    $tags = Invoke-RestMethod -Uri "$env:OLLAMA_HOST/api/tags" -NoProxy -TimeoutSec 10
    ($tags.models | Where-Object name -eq $model).digest
}

# A porta padrão e a chave pessoal do Ollama podem pertencer a outra instalação.
$listener = [Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback, 0)
$listener.Start()
try { $port = $listener.LocalEndpoint.Port } finally { $listener.Stop() }
$previous = $env:OLLAMA_HOST, $env:OLLAMA_MODELS, $env:OLLAMA_NO_CLOUD, $env:USERPROFILE, $env:HOME
$server = $null
try {
    $env:OLLAMA_HOST = "http://127.0.0.1:$port"
    $env:OLLAMA_MODELS = "$root\ollama-models"
    $env:OLLAMA_NO_CLOUD = '1'
    $env:USERPROFILE = $env:HOME = $ai
    $server = Start-Process -FilePath $exe -ArgumentList 'serve' -WorkingDirectory $ai -WindowStyle Hidden -PassThru
    for ($i = 0; $i -lt 60; $i++) {
        if ($server.WaitForExit(250)) { throw 'O Ollama encerrou antes de ficar pronto.' }
        $ready = Get-NetTCPConnection -LocalAddress 127.0.0.1 -LocalPort $port -State Listen -OwningProcess $server.Id -ErrorAction SilentlyContinue
        if ($ready) { break }
    }
    if (!$ready) { throw 'O Ollama demorou demais para iniciar.' }
    if ((Get-ModelDigest) -ne $digest) {
        & $exe pull $model
        if ($LASTEXITCODE -or (Get-ModelDigest) -ne $digest) {
            throw "Falha ao baixar $model ou modelo diferente do esperado."
        }
    }
} finally {
    $env:OLLAMA_HOST, $env:OLLAMA_MODELS, $env:OLLAMA_NO_CLOUD, $env:USERPROFILE, $env:HOME = $previous
    if ($server -and !$server.HasExited) {
        Stop-Process -InputObject $server -Force
        $server.WaitForExit()
    }
}
Write-Host "Ollama e $model verificados. A correção continua opcional."
