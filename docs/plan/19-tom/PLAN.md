# Execução

1. Registrar decisão, escopo e plano.
2. `src/tone.rs`: tons, lista de aplicativos, reconhecimento por executável e título, escolhas salvas. TDD.
3. `src/correction.rs`: instrução por tom e conferência da resposta. TDD.
4. `src/windows.rs`, `src/macos.rs`, `native/MacInput.m`: aplicativo em foco. Ligar no controlador.
5. Mover o controle de processos auxiliares para `src/process.rs` e retirar Qwen e Ollama de correção, chat, notas, reuniões, memória, instaladores e testes.
6. Telas: seletor de tom em Preferências, mensagens sem destino e opções locais removidas.
7. Guias, `cargo fmt`, `clippy`, suíte completa, checagem de tipos para Apple Silicon, testes dos instaladores e revisão independente.
8. Instalar a 0.16.0 no Windows preservando a 0.15.0, gerar o ZIP do Mac e atualizar REVIEW e STATUS.
