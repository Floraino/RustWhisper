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
| 8. Licenças | Atendido. MIT, 315 bibliotecas Rust e componentes externos em `licencas`. |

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
