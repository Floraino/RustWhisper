# Nemotron e Whisper Turbo no Windows

Ensaio de 21/12/2026 no Ryzen 7 7700X com RTX 5060 Ti de 8 GB, driver 621.47 e cerca de 15,1 GiB de RAM reconhecida pelo Windows. As duas configurações usaram a mesma placa em caminhos diferentes. Para o Nemotron, `transcribe.cpp 0.6.0`, como no Handy 0.10.3, com Vulkan, português brasileiro explícito e Nemotron Streaming 3.5 0.6B Q5_K_M. Para o Whisper, o motor `rw-engine-v4` do RustWhisper, com whisper.cpp b5907, CUDA, português e Large V3 Turbo Q5_0. [Versão do Handy](https://github.com/cjpais/Handy/releases/tag/v0.10.3) · [Modelo Nemotron](https://huggingface.co/handy-computer/nemotron-3.5-asr-streaming-0.6b-gguf)

## Resultado em lote

| Medida | Whisper Turbo Q5_0 | Nemotron Q5_K_M |
|---|---:|---:|
| Tempo para 118,67 s de áudio, mediana com modelo carregado | 1,621 s | 1,672 s |
| Velocidade em relação à duração do áudio | 73,2× | 71,0× |
| Erros de palavras em 244 palavras de referência | 9 (3,69%) | 4 (1,64%) |
| RAM residente privada, pico com modelo carregado | 288 MiB | 353 MiB |
| RAM residente total do processo, pico com modelo carregado | 412 MiB | 411 MiB |
| RAM residente total, maior valor amostrado incluindo carga | 412 MiB | 615 MiB |
| VRAM dedicada, leitura após aquecimento | 1.022 MiB | 568 MiB |
| Inicialização do processo até o modelo pronto | 1,512 s | 1,420 s |
| Primeira transcrição após carregar, arquivo de 32,36 s | 0,693 s | 0,539 s |

As medições aquecidas de cada rodada completa foram 1,625, 1,621 e 1,614 s para Whisper e 1,646, 1,672 e 1,841 s para Nemotron. Na primeira execução do ensaio, a primeira inferência de 32,36 s do Nemotron demorou 18,665 s após carregar. A repetição em outro processo levou 0,539 s. O teste não isolou a causa dessa diferença de primeira execução.

Ambos erraram na fala com RustWhisper, CUDA e Vulkan. O Whisper também perdeu cinco palavras na amostra longa, incluindo “discutir as diferenças e registrar”. O Nemotron preservou esse trecho. Os números de erro comparam palavras, sem pontuar qualidade de pontuação ou estilo.

## Nemotron incremental

A mediana foi 3,308 s de processamento para os mesmos 118,67 s de áudio, com quatro erros em 244 palavras. As 36 transcrições produziram texto preliminar após receber o primeiro bloco de 1.120 ms. O áudio foi alimentado sem esperar o relógio, com `att_context_right=13`. Isso mede a quantidade de áudio necessária para o primeiro texto nesse ensaio e o tempo de processamento dos blocos. Uma medição com microfone e janela exigiria um teste separado.

## Método e reprodução

Vozes sintéticas Microsoft Maria e Daniel em 12 arquivos PCM16 mono de 16 kHz. As duas configurações receberam os mesmos arquivos. Cada processo carregou o modelo, transcreveu uma amostra de 32,36 s para aquecer e executou três rodadas completas com ordem rotacionada. O tempo mede da escrita do pedido à leitura da resposta, incluindo a comunicação com o processo. As transcrições são do motor, sem revisão por IA, sem dicionário e sem cortes por pausa. A taxa de erro de palavras é a soma de inserções, substituições e omissões dividida pelas 244 palavras de referência. A comparação ignora caixa e pontuação e equipara números comuns do corpus escritos por extenso ou em algarismos, incluindo valores inteiros em reais.

O Windows amostrou a RAM residente por processo a cada 10 ms. A métrica total inclui páginas compartilháveis. O processo medido do Nemotron inclui a interface Python da biblioteca. A VRAM dedicada foi lida por processo fora das janelas cronometradas e corresponde a uma amostra, não ao máximo. A comparação mede os dois caminhos de execução no mesmo computador. A voz sintética, a amostra pequena e as diferenças de motor, interface de aceleração e quantização limitam a extrapolação.

Os [scripts](../../scripts/bench_nemotron.ps1) usam Python 3.12, `transcribe-cpp==0.6.0`, `transcribe-cpp-native==0.6.0` e as duas vozes locais. As dependências estão em `%LOCALAPPDATA%\RustWhisper\nemotron-bench\deps` neste PC. O diretório do ensaio preserva `whisper.json`, `batch.json`, `stream.json` e os arquivos da primeira medição em `primeira-medicao`. Nenhum áudio pessoal entrou no teste. Modelo Nemotron Q5_K_M conferido com SHA-256 `86429e8c4f7fdcf9b3312269ad1ca6669478ba7805331c4aea7a2e33e9910d65`. Modelo Whisper Turbo Q5_0 com SHA-256 `394221709cd5ad1f40c46e6031ca61bce88931e6e088c194c6d5a55ffa7e2`.

```powershell
./scripts/bench_nemotron.ps1
```
