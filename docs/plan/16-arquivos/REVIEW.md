# 16 — Verificação da transcrição de arquivos

A prévia 0.13.0 foi instalada no Windows em 21/12/2026 com a versão 0.12.0 preservada. O ZIP para Apple Silicon contém código e instalador. [Guia de uso](../../../README.md#transcrever-arquivos-em-notas).

## Critérios do [SPEC](SPEC.md)

| Item | Resultado | Evidência |
|---|---|---|
| 1. Arquivos locais em Notas | Atendido em teste automatizado | O seletor compila no Windows. O código do seletor Mac tem os mesmos oito filtros. A seleção por arraste rejeita vários arquivos e conteúdo que não entrega um caminho. O Whisper transcreveu mídia sintética em WAV, MP3, M4A, OGG, Opus, MP4, MOV e WebM. Um MP4 sem áudio foi recusado. A interação física com o seletor e o arraste permanece manual. |
| 2. Progresso, limite e prioridade | Atendido | Leituras por trechos de 20 segundos e descarte de trechos silenciosos sem perder seus horários. Testados cancelamento, mais de duas horas por metadados e por conversão, retomada da fila após captura prioritária e impedimento de duas gravações do mesmo resultado. |
| 3. Uma nota editável ao terminar | Atendido | O teste da fila percorreu o arquivo, o pedido ao motor e o salvamento na pasta escolhida. Banco em memória comprovou busca e fontes do chat, rejeição de pasta removida e preservação das notas anteriores. Nenhuma nota em falha ou cancelamento antes de salvar. Os horários são aproximados. |
| 4. Privacidade e estatísticas | Atendido | O caminho de transcrição usa leitura do arquivo, decodificação local, o motor Whisper compartilhado e a gravação de texto em Notas. Sem cópia da mídia, sem caminho absoluto na nota e sem envio de conteúdo. Os oito arquivos transcritos preservaram os totais do histórico. |
| 5. Verificação e entrega | Atendido no Windows | A suíte Rust otimizada, Clippy, compilação e verificações do motor passaram. Checagem de tipos e testes do instalador passaram para a entrega de código Apple Silicon. Compilação, seletor e execução em um Mac físico continuam pendentes. |

A revisão independente encontrou um erro em trechos inteiramente silenciosos. Antes da correção, o teste de silêncio seguido de fala falhou com `Não detectei áudio. Confira o microfone.` Depois, a fala surgiu no horário de 20 segundos. O cancelamento e o início do salvamento se excluem. Abrir a nota importada só troca de nota se o rascunho atual estiver salvo.

Os horários apontam o início do trecho, com variação em MP4 e MOV que usam listas de edição. A leitura por trechos limita as amostras de áudio mantidas em memória. O contêiner pode exigir memória adicional para seus próprios pacotes. Se um formato não informar a duração esperada, um arquivo cortado pode terminar sem sinal de erro.

## Saídas no Windows

```text
cargo test --release --locked -- --include-ignored --test-threads=1
test result: ok. 270 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 76.34s
test result: ok. 96 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.42s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.18s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.05s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.77s

python -B -X utf8 native/test_engine.py
OK: sinal de prontidão e fim normal
OK: entrada vazia, truncada, excessiva ou inválida
OK: inferência de um segundo de silêncio e resposta em UTF-8

python -B -X utf8 scripts/test_setup_macos.py
Ran 3 tests in 0.006s
OK
```

Passaram 372 testes Rust. `cargo fmt --check`, `cargo clippy --release --locked --all-targets -- -D warnings` e `cargo build --release --locked` retornaram zero. O [teste de mídia](../../../scripts/test_media.ps1) gerou voz e vídeo sintéticos com FFmpeg apenas para a suíte e executou os dois casos de integração. Os testes usaram perfis fictícios.

## Arquivos conferidos

| Arquivo | Bytes | SHA-256 |
|---|---:|---|
| RustWhisper.exe (0.13.0) | 19.021.312 | `A804D159B09041FA8E985F4B7FCB1AD868FE10C1592A6B14098D9ED18EFB5F6A` |
| RustWhisper-0.12.0.exe (anterior) | 16.985.600 | `4CA4A8B211085328719E07B299F8729D1F69F051F3A74C3432FF0AEDEE7857EC` |
| RustWhisper-Mac-0.13.0.zip | 1.511.978 | `807E83074527C29655E77AF6882190BBFFB87A6C4A064EAF0A3F1543F9B570DB` |

Os executáveis estão em `%LOCALAPPDATA%\RustWhisper`. O ZIP está em Downloads. Os 192 arquivos extraídos correspondem à seleção do commit `14bd40c`. A versão 0.13.0 foi conferida nos metadados do Cargo e os três testes Python do instalador passaram após a extração. O Clippy para Apple Silicon passou com interfaces pré-geradas e a etapa nativa retirada de uma cópia de teste. Foram conferidas e removidas as três cópias de trabalho usadas em paralelo.

O checkpoint das fases 15 e 16 está aberto. No Windows, testar **Notas → Transcrever arquivo** por seleção e arraste, conferir a nota e repetir com **Cancelar transcrição**. Verificar também o [modo econômico](../../../README.md#modo-econômico-e-ia-de-texto) com um ditado. No Mac, seguir o [guia local](../../../MACOS.md#primeiro-teste).

## Revisão 0.13.1

O [ensaio no PC](../../research/16-nemotron-vs-turbo.md) comparou os motores em 12 áudios sintéticos de português brasileiro, com tempo, erros de palavras, RAM e VRAM. Foi feito separadamente dos testes do leitor.

O teste inicialmente encontrou 320.000 amostras no primeiro trecho, com a pausa a 304.000 amostras. Agora o leitor procura intervalos quietos entre 16 e 24 segundos em torno do corte de 20 segundos. Os testes verificam pausas antes e depois do alvo, corte fixo quando não há silêncio suficiente, progressão pelos dados entregues e igualdade entre o áudio de entrada e os trechos concatenados. A verificação independente confirmou os limites do buffer e o uso da contagem de amostras para os horários. Ruído de fundo alto e voz muito baixa limitam esse detector.

O pacote `RustWhisper-Mac-0.13.1.zip` foi conferido em 195 arquivos e três testes Python do instalador após a extração. A checagem de tipos para Apple Silicon voltou a passar em cópia isolada com interfaces pré-geradas. A execução física no Mac continua pendente.

```text
cargo test --release --locked -- --include-ignored --test-threads=1 --skip models::tests::tiny_download
test result: ok. 271 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 68.66s
test result: ok. 96 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.37s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.18s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.74s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.85s
```

Passaram 373 testes Rust, formatação, Clippy, compilação otimizada e as três verificações do motor nativo. O teste externo de download do Tiny foi interrompido após dois minutos sem dados recebidos e excluído da repetição. Os dois testes de integração com arquivos de áudio e vídeo passaram.

Instalada a versão 0.13.1 no Windows, com 19.023.872 bytes e SHA-256 `E8DC749A5CC1324D2BB654222E60655E42A410901655857FE241A1564FF44135`. A versão 0.13.0 permanece guardada. O pacote Mac gerado de `d9ac510` tem 1.519.390 bytes e SHA-256 `0C31D34F7F8709B687127D7ACB7EFFD290768A2BE1F16CC1043A883EC749CB9A`.
