$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Speech
$voice = [System.Speech.Synthesis.SpeechSynthesizer]::new()
try {
    $format = [System.Speech.AudioFormat.SpeechAudioFormatInfo]::new(16000,'Sixteen','Mono')
    $stream = [IO.MemoryStream]::new()
    $voice.SetOutputToAudioStream($stream, $format)
    $voice.SelectVoice('Microsoft Maria Desktop')
    $voice.Speak('Bom dia! Como estamos com o planejamento da equipe para a semana que vem?')
    $voice.SelectVoice('Microsoft Zira Desktop')
    $voice.Speak('Good morning! We are expecting a delivery on Wednesday morning at nine.')
    $voice.SelectVoice('Microsoft Maria Desktop')
    $voice.Speak('Podemos ajustar a data da entrega e marcar um encontro na quinta?')
    $voice.SelectVoice('Microsoft Zira Desktop')
    $voice.Speak('Absolutely! I will talk to the rest of our colleagues tomorrow and check.')
    [Console]::OpenStandardOutput().Write($stream.ToArray(), 0, $stream.Length)
} finally {
    $voice.Dispose()
}
