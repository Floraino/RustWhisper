# 0019 — Tom por aplicativo e IA de texto somente por API

Em 21/12/2026 Pedro pediu o tom por aplicativo e a retirada do modelo local de texto, por causa do peso (4,7 GB em disco e cerca de 3 GB de memória de vídeo com ele carregado). Confirmou as sete recomendações da rodada de perguntas. Esta decisão substitui o uso do Qwen e do Ollama nos ADRs 0005, 0009, 0010, 0012 e 0015. As regras de autorização, confirmação por envio e teto do ADR 0015 continuam.

- **Texto só por API.** Correção de ditados, chat, notas e reuniões deixam de ter IA local. Sem destino configurado, essas ações explicam como ligar. Chat, notas e reuniões mantêm a prévia e a confirmação a cada envio.
- **Voz continua local.** Whisper, Nemotron e a separação de vozes ficam no computador. O envio opcional de áudio do ADR 0007 não muda.
- **Tom médio.** Formal, Casual e Neutro podem remover vícios de fala, corrigir concordância e trocar palavras. Sem alteração não chama a API. O original fica no histórico.
- **Conferência antes de aceitar.** Números, links, e-mails, negações, nomes no meio da frase e termos do dicionário precisam sobreviver. Respostas fora do tamanho esperado ou sem relação com o ditado são recusadas. Isso reduz o risco e não garante o sentido inteiro.
- **Privacidade do destino.** O aplicativo em foco é identificado no computador. O título da janela só é lido em navegadores, no início de um ditado com correção ativa, e não é guardado, registrado nem enviado. A API recebe o texto e a instrução do tom.
- **Falha não perde ditado.** Limite de 2,6 segundos por revisão. Depois disso, o texto segue sem ela e com aviso.
- **Arquivos já instalados.** As pastas `ollama` e `ollama-models` só podem ser apagadas depois do teste da versão nova por Pedro.

A nuvem própria do RustWhisper exige contas, servidor e custo mensal. Em 2026-12-21, Pedro decidiu abrir o código e descartar essa nuvem. Cada pessoa usa a própria chave.
