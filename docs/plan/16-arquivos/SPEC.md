# 16 — Transcrever arquivos em Notas

Pedro confirmou a fase 16 e suas quatro escolhas em 21/12/2026. Ele quer abrir uma gravação que já possui e recuperar suas falas pela busca e pelo chat.

1. Em Notas, **Transcrever arquivo** permite escolher ou arrastar um arquivo local. Aceitar WAV, MP3, M4A, OGG/Opus, MP4, MOV e WebM com faixas compatíveis. Para vídeo, usar apenas a faixa de áudio. Explicar mídia sem áudio, incompatível, ilegível ou silenciosa em português.
2. Reusar o Whisper local e o modelo escolhido no aplicativo. Processar um arquivo por vez, até duas horas, com áudio lido em trechos e memória limitada. Preferir uma pausa próxima de 20 segundos e manter um corte de 20 segundos quando a fala contínua não oferece pausa. Indicar andamento e permitir cancelar. O processamento de arquivos compartilha o motor, cede a vez ao ditado e à reunião e roda fora da interface.
3. Gravar automaticamente uma nota editável por arquivo concluído, com nome de arquivo como título, horários aproximados de início dos trechos e texto na ordem da gravação. Variar os cortes sem descartar amostras ou deslocar a posição na mídia. Os horários podem divergir em MP4 ou MOV com cortes definidos por metadados. Usar a pasta escolhida ao iniciar. Sem nota vazia ou parcial em falha, cancelamento ou ausência de fala. A nota aparece na busca, no chat e no backup já existente.
4. Ler o original sem modificar, guardar só a nota e não armazenar caminho absoluto, áudio, vídeo nem estatísticas de ditado. Sem envio pelo aplicativo, microfone, Qwen ou serviço externo para transcrever arquivos.
5. Validar no Windows com mídia sintética nos formatos descritos, cancelamento, notas e regressões. Preparar o mesmo recurso para Apple Silicon. Depois da fase 16, fechar o ciclo de testes manuais das fases 15 e 16.

Links, lista de vários arquivos em espera, conversão de vídeos, identificação de pessoas e resumos automáticos ficam fora da fase.

Comparação local pedida após a entrega inicial. Medir no mesmo PC o Nemotron Streaming 3.5 em português no motor do Handy e o Whisper Turbo já usado no RustWhisper. Usar áudios artificiais iguais, referências escritas, tempo de transcrição e memória do processo. O ensaio não muda o modelo padrão do app.
