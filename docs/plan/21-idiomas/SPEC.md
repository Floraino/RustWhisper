# 21 — Idioma da fala

A pessoa escolhe em que idioma fala e recebe o texto nesse idioma. [Decisão](../../decisions/0021-idiomas.md).

## Critérios de aceite

1. **Configurações → Voz → Idioma da fala** lista os idiomas e **Detectar automaticamente**. A escolha persiste. Quem atualiza continua em português do Brasil.
2. Nemotron e Whisper transcrevem no idioma escolhido, na prévia, no texto final e na comparação.
3. Trocar o idioma durante uma fala vale a partir da próxima. Um arquivo em andamento termina no idioma em que começou. Reuniões seguem o idioma atual a cada trecho, como já fazem com o modelo.
4. Áudio enviado à Groq ou à OpenAI leva o código do idioma escolhido. Na detecção automática, nenhum código é enviado.
5. Fora do português do Brasil, a revisão com tom não consulta o aplicativo em foco nem envia texto, e a tela avisa.
6. Todos os idiomas da lista são aceitos pelos dois motores. Idioma inválido no banco volta ao português.
7. Um motor sem o argumento de idioma continua em português.

## Fora de escopo

Tradução, interface em outros idiomas, idioma por aplicativo, idioma no backup, escritas fora dos alfabetos latino e cirílico.
