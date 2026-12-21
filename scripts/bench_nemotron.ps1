param(
    [string]$Root = (Join-Path $env:LOCALAPPDATA 'RustWhisper\nemotron-bench'),
    [switch]$GenerateOnly,
    [string]$Only
)

$ErrorActionPreference = 'Stop'
$corpus = New-Item -ItemType Directory -Path (Join-Path $Root 'corpus') -Force
Add-Type -AssemblyName System.Speech
$manifest = @()
$sentences = @(
    'A reunião começa amanhã às nove horas. Preciso revisar o relatório e enviar uma mensagem para a equipe.',
    'Na terça-feira, o João combinou de levar os documentos para a Ana antes do almoço.',
    'O orçamento ficou em trinta e sete reais. O prazo termina no dia vinte e sete de março.',
    'Em dois mil e vinte e seis, vamos testar o aplicativo no Windows e no Mac.',
    'O ônibus passou pela Praça da Sé e seguiu direto para o aeroporto de Guarulhos.',
    'Se o volume estiver baixo, aumente o ganho do microfone e confira a gravação.',
    'A Júlia instalou o RustWhisper e pediu para comparar CUDA com Vulkan no mesmo computador.',
    'Não apague a pasta de fotos. Eu só quero mover a planilha para a pasta de arquivos.',
    'A temperatura chegou a quinze graus em Florianópolis. No Rio de Janeiro fazia vinte e sete.',
    'O pedido tem três caixas, doze cadernos e cento e vinte folhas de papel.',
    'Olha, eu queria, eu queria confirmar se vocês receberam o aviso. Se faltou alguém, me liga, por favor.',
    'O projeto de extensão começou no semestre passado. Primeiro conversamos com os pesquisadores da universidade para entender o problema. Depois montamos um protótipo que lê páginas em português, marca os trechos úteis e exporta as anotações. Agora precisamos repetir os testes com uma amostra maior. Quando a equipe terminar de ler o relatório, vamos comparar as respostas, discutir as diferenças e registrar as decisões em uma nota.'
)
$voices = @('Microsoft Maria Desktop', 'Microsoft Daniel')
$voice = [System.Speech.Synthesis.SpeechSynthesizer]::new()
try {
    $format = [System.Speech.AudioFormat.SpeechAudioFormatInfo]::new(16000, 'Sixteen', 'Mono')
    for ($i = 0; $i -lt $sentences.Count; $i++) {
        $speaker = $voices[$i % $voices.Count]
        $voice.SelectVoice($speaker)
        $voice.Rate = @(-1, 0, 1)[$i % 3]
        $id = 'pt-{0:00}' -f ($i + 1)
        $file = "$id.wav"
        $path = Join-Path $corpus.FullName $file
        if (!(Test-Path -LiteralPath $path)) {
            $voice.SetOutputToWaveFile($path, $format)
            $voice.Speak($sentences[$i])
            $voice.SetOutputToNull()
        }
        if ((Get-Item -LiteralPath $path).Length -le 46) { throw "Áudio vazio em $file." }
        $manifest += [pscustomobject]@{ id=$id; file=$file; voice=$speaker; rate=$voice.Rate; reference=$sentences[$i] }
    }
} finally {
    $voice.Dispose()
}
$manifest | ConvertTo-Json -Depth 3 | Set-Content -LiteralPath (Join-Path $corpus.FullName 'manifest.json') -Encoding utf8NoBOM
if ($GenerateOnly) { return }
$env:PYTHONPATH = Join-Path $Root 'deps'
$args = @('-B', '-X', 'utf8', (Join-Path $PSScriptRoot 'bench_nemotron.py'), '--root', $Root)
if ($Only) { $args += @('--only', $Only) }
python @args
if ($LASTEXITCODE) { throw 'A comparação falhou.' }
