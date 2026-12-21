# Execução

1. Registrar escolhas no escopo, na decisão e no estado das fases. Conferir Handy 0.10.3 e a tela de arquivos da revisão aprovada do OpenWhispr.
2. Em paralelo e em cópias Git isoladas, trabalhar no leitor `src/media/`, no seletor nativo `src/desktop.rs`, `src/desktop_macos.rs` e `native/MacWindow.m`, e na gravação da nota em `src/history/notes.rs` e seus testes. Validar leitor com mídia gerada, caminhos no seletor e criação da nota com banco sintético.
3. Ligar o leitor ao motor compartilhado, com fila de um trecho em andamento, pausa para captura prioritária e cancelamento. Montar horários, progresso e tratamento de silêncio. Exercitar processamento longo e descarte em falha.
4. Integrar botão e arrastar em Notas, mensagens, concorrência com backup e abertura da nota concluída sem sobrescrever rascunho. Conferir os temas e a janela estreita. Atualizar README e instruções do Mac.
5. Revisar em separado, executar formatação, testes, Clippy, compilação otimizada e conferência de tipos no Mac. Entregar a prévia e registrar o teste manual pendente.
