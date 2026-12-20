# Estado do RustWhisper

| Fase | Situação | Próximo passo |
|---|---|---|
| [01 — Motor local](01-motor/REVIEW.md) | Concluída | Motor liberado após cinco minutos em repouso |
| [02 — Ditado no Windows](02-ditado/REVIEW.md) | Prévia pronta, aguardando Pedro | [Teste manual com microfone e editor](../../README.md#primeiro-teste) |
| [03 — Ao vivo](03-ao-vivo/REVIEW.md) | Integrada em 0.2.0 | Validar voz e teclado físicos com Pedro |
| [04 — Painel](04-painel/REVIEW.md) | Prévia instalada, aguardando Pedro | [Testar bolinha, atalho, revisão e editores](../../README.md#primeiro-teste) |
| 05 — Interface | Em andamento | Busca, painel e sobreposição |
| 06 — Estatísticas | Em andamento | Calendário, totais e início opcional |

## Log

- 2026-12-20 — Pedro aprovou avançar com a referência direta do OpenWhispr. O ADR 0003 registra a nova ordem e a mudança visual.

- 2026-12-20 — Fases 03 e 04, prévia 0.2.0 em `%LOCALAPPDATA%\RustWhisper\RustWhisper.exe`, anterior em `RustWhisper-0.1.0.exe`. Prévia parcial, barra integrada, controle flutuante animado, revisão, Colar, Enviar com Enter, bandeja e atalho configurável. 55 testes passaram e a amostra em repouso mediu 53,1 MiB de memória física privada. Correções de foco, área de envio, teclas, queda do motor e encerramento com painel oculto. Sem entrada em editor real ou uso do microfone. Parada para teste manual de Pedro.

- 2026-12-20 — Pedro avaliou a prévia e aprovou as mudanças para 03 e 04 com três referências. A validação do microfone e da inserção em editores permanece pendente.

- 2026-12-20 — Fase 02, executável em `%LOCALAPPDATA%\RustWhisper\RustWhisper.exe`. Passaram 28 testes. Memória privada em repouso de 39,94 MiB. Seguimos no primeiro ponto de teste manual. Não houve captura de voz pessoal nem inserção em outro aplicativo durante o desenvolvimento.

- 2026-12-20 — Fase 01, placa de vídeo e reconhecimento verificados com frase artificial. Carga de 743 ms e quatro repetições entre 157 e 189 ms. Fase 02 iniciada durante a espera da liberação por inatividade.

- 2026-12-20 — Escopo confirmado nas duas rodadas. Repositório local iniciado. Sem publicação remota.
