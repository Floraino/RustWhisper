$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Speech
$folder = Join-Path $env:LOCALAPPDATA 'RustWhisper\bench'
[IO.Directory]::CreateDirectory($folder) | Out-Null
$wav = Join-Path $folder 'pt.wav'
$temp = Join-Path $folder ([IO.Path]::GetRandomFileName())
$voice = [System.Speech.Synthesis.SpeechSynthesizer]::new()
try {
    $voice.SelectVoiceByHints('Female', 'Adult', 0, [cultureinfo]'pt-BR')
    if ($voice.Voice.Culture.Name -ne 'pt-BR') { throw 'Instale uma voz em português do Brasil no Windows.' }
    $format = [System.Speech.AudioFormat.SpeechAudioFormatInfo]::new(16000, 'Sixteen', 'Mono')
    $voice.SetOutputToWaveFile($temp, $format)
    $voice.Speak('A reunião começa amanhã às nove horas. Preciso revisar o relatório e enviar uma mensagem para a equipe.')
    $voice.SetOutputToNull()
    if ((Get-Item -LiteralPath $temp).Length -le 46) { throw 'A síntese gerou um áudio vazio.' }
    if (-not (Test-Path -LiteralPath $wav)) {
        [IO.File]::Move($temp, $wav)
    } elseif ((Get-FileHash -LiteralPath $wav).Hash -ne (Get-FileHash -LiteralPath $temp).Hash) {
        throw "Já existe um áudio diferente em $wav. Mova-o antes de repetir o teste."
    }
} finally {
    $voice.Dispose()
    if (Test-Path -LiteralPath $temp) { Remove-Item -LiteralPath $temp }
}

$target = Join-Path $env:LOCALAPPDATA 'RustWhisper\target'
cargo run --release --target-dir $target --example bench '--' $wav
if ($LASTEXITCODE -ne 0) { throw "Falha na medição (código $LASTEXITCODE)." }
