param([Parameter(Mandatory)][string]$Ffmpeg)

$ErrorActionPreference = 'Stop'
$exe = (Get-Command -Name $Ffmpeg -CommandType Application -ErrorAction Stop).Source
Add-Type -AssemblyName System.Speech
$fixtures = [IO.Directory]::CreateTempSubdirectory('rustwhisper-media-')
$speech = [System.Speech.Synthesis.SpeechSynthesizer]::new()
try {
    $speech.SelectVoiceByHints('Female', 'Adult', 0, [cultureinfo]'pt-BR')
    if ($speech.Voice.Culture.Name -ne 'pt-BR') { throw 'Instale uma voz pt-BR para o teste.' }
    $format = [System.Speech.AudioFormat.SpeechAudioFormatInfo]::new(16000, 'Sixteen', 'Mono')
    $speech.SetOutputToWaveFile((Join-Path $fixtures.FullName 'fala.wav'), $format)
    $speech.Speak('A reunião começa amanhã às nove horas. Preciso revisar o relatório e enviar uma mensagem para a equipe.')
    $speech.SetOutputToNull()
} finally {
    $speech.Dispose()
}
Push-Location -LiteralPath $fixtures.FullName
try {
    $video = @('-f', 'lavfi', '-i', 'color=c=black:s=64x64:r=5', '-i', 'fala.wav', '-shortest')
    $variants = @(
        @('-i', 'fala.wav', '-ar', '44100', '-ac', '2', 'fala.mp3'),
        @('-i', 'fala.wav', '-ar', '44100', '-ac', '2', '-c:a', 'aac', 'fala.m4a'),
        @('-i', 'fala.wav', '-ar', '48000', '-c:a', 'libopus', 'fala.ogg'),
        ($video + @('-c:v', 'libx264', '-c:a', 'aac', 'fala.mp4')),
        ($video + @('-c:v', 'libx264', '-c:a', 'pcm_s16le', 'fala.mov')),
        ($video + @('-c:v', 'libvpx', '-c:a', 'libopus', 'fala.webm')),
        @('-f', 'lavfi', '-i', 'color=c=black:s=64x64:r=5:d=1', '-an', '-c:v', 'libx264', 'sem-audio.mp4'),
        @('-f', 'lavfi', '-i', 'anullsrc=r=16000:cl=mono', '-t', '1', 'silencio.wav'),
        @('-f', 'lavfi', '-i', 'anullsrc=r=16000:cl=mono', '-t', '7201', '-c:a', 'flac', 'longo.flac')
    )
    foreach ($variant in $variants) {
        & $exe -nostdin -hide_banner -loglevel error -n @variant
        if ($LASTEXITCODE) { throw "Falha ao gerar $($variant[-1])." }
    }
    Copy-Item -LiteralPath 'fala.ogg' -Destination 'fala.opus'
} finally {
    Pop-Location
}
$env:RUSTWHISPER_MEDIA_FIXTURES = $fixtures.FullName
if (-not $env:CARGO_TARGET_DIR) {
    $env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'RustWhisper\target'
}
cargo test --release --locked --test media -- --ignored --test-threads=1
if ($LASTEXITCODE) { throw 'Os testes de mídia falharam.' }
Write-Output "Mídia sintética disponível em $env:RUSTWHISPER_MEDIA_FIXTURES"
