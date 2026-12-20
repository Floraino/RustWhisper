# Estado do RustWhisper

| Fase | Situação | Próximo passo |
|---|---|---|
| [01 — Motor local](01-motor/REVIEW.md) | Concluída | Motor liberado após cinco minutos em repouso |
| [02 — Ditado no Windows](02-ditado/REVIEW.md) | Prévia pronta, aguardando Pedro | [Teste manual com microfone e editor](../../README.md#primeiro-teste) |
| 03 — Ao vivo | Em execução | Motor e atalhos |
| 04 — Painel | Integração nativa em paralelo | Painel e controle flutuante |

## Log

- 2026-12-20 — Pedro avaliou a prévia e aprovou as mudanças para 03 e 04 com três referências. A validação do microfone e da inserção em editores permanece pendente.

- 2026-12-20 — Fase 02, executável em `%LOCALAPPDATA%\RustWhisper\RustWhisper.exe`. Passaram 28 testes. Memória privada em repouso de 39,94 MiB. Seguimos no primeiro ponto de teste manual. Não houve captura de voz pessoal nem inserção em outro aplicativo durante o desenvolvimento.

- 2026-12-20 — Fase 01, placa de vídeo e reconhecimento verificados com frase artificial. Carga de 743 ms e quatro repetições entre 157 e 189 ms. Fase 02 iniciada durante a espera da liberação por inatividade.

- 2026-12-20 — Escopo confirmado nas duas rodadas. Repositório local iniciado. Sem publicação remota.
