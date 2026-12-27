# 20 — Verificação do instalador do Windows

Ensaio com registro próprio no Windows e pasta isolada, sem tocar no aplicativo nem no histórico de Pedro.

| Critério do [SPEC](SPEC.md) | Resultado |
|---|---|
| 1. Arquivo único em português, sem administrador | Atendido. 49,5 MB. Telas de licença, componentes, atalho e resumo conferidas. Não testado num Windows sem ferramentas de programação. |
| 2. Nemotron funciona após instalar | Atendido. Transcreveu voz sintética pela pasta instalada, com as bibliotecas do Visual C++ carregadas dela. A separação de duas vozes e o Whisper também passaram. |
| 3. Downloads conferidos | Atendido. Nemotron, Whisper, motor CUDA e yt-dlp baixados de verdade. Um arquivo com soma diferente foi recusado e não ficou no disco. |
| 4. Whisper só com NVIDIA | Atendido no código, pela presença de `nvcuda.dll`. O caminho sem placa não foi executado. |
| 5. Atualizar preserva dados | Atendido. Nemotron não foi baixado de novo, um yt-dlp danificado foi reposto e o histórico fictício ficou igual. |
| 6. Aplicativo aberto | Atendido. Instalar e desinstalar pararam sem mudar arquivos. |
| 7. Desinstalar | Atendido. Restaram só histórico, backups e arquivos alheios. O início com o Windows sai apenas se apontar para esta instalação. |
| 8. Licenças | Atendido desde a 0.17.1. Antes faltavam as de quatro fontes. MIT, 315 bibliotecas Rust e componentes externos em `licencas`. |

Arquivo `RustWhisper-Setup-0.16.0.exe`, SHA-256 `0EBC9355E55FF15AE28F8F459A4153DDE36F1E660723BCFDCF4DC332E276908B`. Recompilado em 2026-12-22, antes da publicação, para retirar o caminho da pasta do usuário e incluir os textos Apache-2.0 e MIT dos componentes de voz. O mesmo executável passou por instalação isolada, transcrição, abertura na bandeja e desinstalação. A suíte passou com as mesmas opções de compilação. Sem assinatura digital e sem revisão independente.

## Memória dos motores

Medição de 2026-12-21, em RTX 5060 Ti e PC com 16 GB, com 58 segundos de voz sintética. Valores em MiB.

| | RAM privada residente | Pico | Memória da placa |
|---|---|---|---|
| Aplicativo aberto | 57 | não medido | não medida |
| Nemotron | 169 | 172 | 596 |
| Whisper Turbo Q5 | 299 | 303 | 1.022 |
| Os dois motores juntos | 465 | não medido | 1.618 |

O pico do conjunto total do Nemotron, que inclui o arquivo do modelo durante a carga, chegou a 618. Sem placa de vídeo, o modelo passa a ocupar a RAM. Esse caso não foi medido.

## Revisão independente

Feita pelo Codex em 2026-12-27, só leitura, sobre as fases 20 e 21. Cada achado foi conferido no código. As correções saíram na 0.17.1, abaixo.

| Achado | Conferência |
|---|---|
| Faltam as licenças de quatro fontes embutidas pelo egui | Confirmado ao gerar a lista. `licenses.py` só lê a raiz da dependência e os textos estão em `fonts/`. |
| Cancelar a atualização nos downloads deixa app novo com motor antigo | Confirmado pela ordem em `[Files]`. Não reproduzido. |
| Desinstalar apaga todo `.bin` e `.gguf` de `models` e tudo em `b5907\Release` | Confirmado. Atinge só arquivos que a pessoa colocar nessas pastas. |
| Falha no download do Nemotron permite ignorar e concluir | Confirmado pelas mensagens do Inno. Exige escolher a opção marcada como não recomendada. |
| Idioma bloqueado em ditado e reunião | Confirmado. A documentação estava errada e foi corrigida. |
| App reaberto entre a checagem e a cópia ou remoção | Plausível, janela curta. Não reproduzido. |
| Pacote montado com motores antigos | Risco para as próximas versões. Os motores da 0.17.0 foram recompilados antes do pacote. |
| Espaço em disco do Whisper subestimado na extração | Confirmado no cálculo. |
| DLL corrompida com o mesmo tamanho não é reparada | Confirmado. Caso raro. |
| Instalador de ensaio usa o mesmo nome e a pasta real por padrão | Confirmado. Afeta só quem monta o pacote. |
| Idioma gravado como binário no banco | Descartado. O app nunca grava esse formato. |
| Caminho pessoal no pacote | Não encontrado nos motores. O executável do app deu zero logo após gerar o pacote e só voltou a ter o caminho ao ser recompilado pelos testes. O instalador em si não foi aberto. |
| `nvcuda.dll` sem placa utilizável | Não verificado. |

## Correções da 0.17.1

Ensaiadas em 2026-12-27 com registro e pasta próprios, com o aplicativo de Pedro aberto e sem mudança nele.

| Correção | Prova |
|---|---|
| Os textos das quatro fontes entram na lista de licenças, e a montagem para se faltarem | Textos de Ubuntu, SIL e Bitstream Vera encontrados no pacote instalado |
| Tudo é baixado e conferido antes de mudar o aplicativo. Cancelar fica desligado na cópia final | Cancelei pela janela durante o download do Whisper. App e motor antigos ficaram iguais |
| Falha no modelo obrigatório encerra a instalação | Endereço inexistente e soma trocada: saída 7, nada mudou |
| A desinstalação apaga só arquivos conhecidos, inclusive para quem vem da 0.17.0 | Instalei a 0.17.0, atualizei e desinstalei. Modelo alheio, backup e histórico ficaram |
| O instalador segura o evento que o aplicativo usa ao abrir | Evento visto durante a cópia e liberado no fim. Não abri o aplicativo de verdade nesse intervalo |
| As DLLs do Whisper são conferidas por SHA-256 | Uma DLL com bytes trocados e mesmo tamanho foi reposta |
| O espaço do Whisper inclui a extração | Valor calculado dos arquivos. Disco cheio não foi ensaiado |
| O ensaio usa pasta e arquivo próprios, e o instalador recusa outra pasta | `/DIR` diferente: saída 7, nada criado |
| Os motores são compilados na montagem, e o pacote é recusado se tiver a pasta do usuário | Nenhum caminho pessoal em 81 arquivos instalados. Os dois motores transcreveram |

`RustWhisper-Setup-0.17.1.exe`, SHA-256 `673EC5EAA91C959BF8D11B0D6FE136352FAE43DFED5A22FD0E6E98A56D601D51`. Suíte com 380 testes, sem falhas. `nvcuda.dll` sem placa utilizável continua sem verificação.
