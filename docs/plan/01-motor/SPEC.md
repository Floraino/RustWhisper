# 01 — Motor local

Objetivo de Pedro: medir a espera após parar de falar. A entrada é áudio mono f32 de 16 kHz. A saída é o texto em português ou um erro visível. O tempo de colagem e a qualidade da voz real serão avaliados separadamente.

- Preparação local repetível com arquivos verificados. Modelo e binários fora do OneDrive.
- Iniciar o motor quando o ditado começa, reutilizar para os próximos e liberar após cinco minutos sem novo uso. Não interromper uma gravação ativa.
- Recusar áudio vazio, silencioso, não finito ou grande demais, resposta inválida ou erro do motor. Não persistir áudio, abrir portas ou chamar nuvem.
- Medir partida e pelo menos três repetições com uma frase sintética pt-BR. Comparar com a execução isolada. Informar as condições reais.

Fora desta fase ficam microfone, colagem, telas e previsão de latência para voz humana.
