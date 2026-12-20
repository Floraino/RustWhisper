# 0001 — Aplicativo local em Rust

Aceita em 20/12/2026. Windows 11 x64 primeiro. O núcleo em Rust e a interface egui/eframe podem ser compartilhados com macOS. Atalhos, inserção, permissões, bandeja e áudio do sistema têm integrações específicas. Não usar Electron, WebView ou React.

Usar [whisper.cpp](https://github.com/ggml-org/whisper.cpp/tree/b5907) com [Large V3 Turbo Q5](https://huggingface.co/ggerganov/whisper.cpp/blob/main/ggml-large-v3-turbo-q5_0.bin), multilíngue, idioma pt. CUDA no Windows, avaliar Metal no Mac. Começar a carregar ao iniciar a fala e reutilizar por cinco minutos de inatividade, com tempo configurável na entrega de preferências. Medir com voz sintética antes de concluir que é rápido.

Uma ponte mínima para a biblioteca nativa roda em processo filho com entrada e saída privadas. Sem porta de rede. Encerrá-lo libera também a memória do motor. Validar tamanhos, erros e texto recebidos. Manter a interface responsiva durante a carga e o reconhecimento.

SQLite no perfil local. Usar a fala original para contagem por espaços, preservar agregados ao apagar o texto e estimar economia em relação a 40 palavras por minuto, como na [referência](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/src/helpers/analytics.js#L16-L43). Não salvar áudio no repositório.

IA adicional por escolha do usuário. Ollama para chat e correção local, Groq e OpenAI para transcrição e chat, OpenRouter para chat. Sem mudança automática para serviços externos. Apenas chaves próprias pelo cofre do sistema.
