# Execução da fase 14

1. Registrar escolhas, fontes e limites em SPEC, ADR, ESCOPO e STATUS.
2. Separar integrações por sistema em Cargo, build.rs, lib, main, janelas, preferências e backup. Testar códigos portáteis e validação de entradas.
3. Integrar atalho, destino, colagem, inicialização e instância única em src/macos e native/MacInput.m. Testar repetição, pausa e perda de foco.
4. Integrar captura e detecção em src/capture, src/detection e native/MacAudio.m. Testar tratamento de sinais e falhas sem abrir microfone.
5. Integrar painel, arquivos, menu e indicador em src/desktop_macos.rs, src/float_window_macos.rs e native/MacWindow.m. Conferir coordenadas e ações.
6. Adaptar pastas, cofre, importação e programas locais em engine, calendar, cloud, history, correction, diarization e native. Validar separação e falhas.
7. Preparar instalação local, motor Metal, verificação e instruções em scripts, native e README. Conferir identificadores, versões e integridade dos artefatos.
8. Revisão independente e correções. Executar formatação, Clippy, suíte Rust, compilação e testes nativos disponíveis. Registrar evidências em REVIEW e STATUS. Parar para o teste manual do par 13–14.

As tarefas 3, 4 e 5 usam cópias independentes. Integrar uma por vez com a suíte completa entre elas. Usar dados fictícios e diretórios de compilação fora do OneDrive. A verificação no Windows não substitui o teste físico no Mac.
