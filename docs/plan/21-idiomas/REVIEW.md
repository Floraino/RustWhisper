# 21 — Verificação do idioma da fala

| Critério do [SPEC](SPEC.md) | Resultado |
|---|---|
| 1. Seletor e persistência | Atendido. Escolha de inglês feita na tela em pasta isolada e gravada no banco. Atualização da 0.16.0 manteve as preferências e começou em português. |
| 2. Dois motores no idioma escolhido | Atendido em português e inglês com voz sintética, incluindo a prévia ao vivo do Nemotron. Em inglês, com o idioma antigo, o Whisper traduzia parte da fala. Com o idioma certo ou a detecção, transcreveu tudo. |
| 3. Troca de idioma | Corrigido em 2026-12-27. O registro anterior dizia que a troca funcionava durante a fala e a reunião. A tela e o controlador bloqueiam a troca nesses momentos, e o teste cobria só o motor. O SPEC e o guia foram ajustados ao comportamento real. |
| 4. Código enviado aos serviços | Atendido em servidor local de teste. Nenhum envio real foi feito. |
| 5. Revisão com tom só em português do Brasil | Atendido por teste automático. |
| 6. Idiomas aceitos | Atendido. As 27 opções iniciaram e responderam nos dois motores. A fonte contém as 237 letras conferidas. |
| 7. Motor sem argumento | Atendido. Testes nativos anteriores passaram sem mudança. |

A precisão só foi observada em português e inglês, com uma frase sintética em cada. O Windows deste computador não tem vozes dos outros 21 idiomas. Sem verificação no Mac. A [revisão independente](../20-instalador/REVIEW.md#revisão-independente) cobriu as fases 20 e 21.

`RustWhisper-Setup-0.17.0.exe`, SHA-256 `251fd968b39a4d93da002b01445a1fb01a4c60b1d1b8618680124ac094ba91ab`.
