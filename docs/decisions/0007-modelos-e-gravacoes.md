# 0007 — Controle local do áudio e da transcrição

Aceita em 20/12/2026. A prévia usa o Whisper escolhido no PC. Só uma seleção explícita de provedor após aviso permite enviar o WAV final. Falha da nuvem pode recorrer ao PC. Falha no PC nunca aciona um serviço externo. Credenciais separadas por serviço no [cofre do Windows](https://learn.microsoft.com/en-us/windows/win32/api/wincred/nf-wincred-credwritew). OpenRouter fica reservado para chat.

Usar os serviços de [transcrição da Groq](https://console.groq.com/docs/speech-to-text) e [da OpenAI](https://developers.openai.com/api/docs/guides/speech-to-text) com HTTPS e limites de tamanho e duração. Downloads do [catálogo Whisper](https://huggingface.co/ggerganov/whisper.cpp) exigem tamanho e resumo SHA-256 corretos antes de disponibilizar o arquivo.

O WAV mono de 16 kHz só persiste com autorização, no SQLite local vinculado ao ditado por chave estrangeira. O prazo é medido em dias de 24 horas. Remover vencidos na abertura e durante a execução. A transcrição de comparação usa o PC e só muda o texto após confirmação. Os totais continuam medindo a fala original.
