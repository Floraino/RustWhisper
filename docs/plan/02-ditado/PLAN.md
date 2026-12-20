# Execução da fase 02

1. Adicionar dependências do aplicativo em Cargo.toml e Cargo.lock. Preparar compilações fora do OneDrive.
2. Implementar o microfone em src/audio.rs. Testar conversão, limite e falhas com amostras geradas.
3. Implementar atalho e inserção em src/windows.rs. Testar decisões de foco, teclas e caracteres sem tocar na sessão do usuário.
4. Implementar histórico em src/history.rs. Testar gravação, contagem, exclusão e reabertura em base temporária.
5. Integrar interface, fluxo de ditado e documentação em src/main.rs, src/ui.rs e README.md. Validar com o reconhecimento real do áudio sintético, SQLite temporário e versão otimizada. Conferir visualmente a tela e o consumo em repouso.
6. Revisão independente, correções, suíte completa, REVIEW.md, STATUS.md e teste manual de Pedro.

Tarefas 2 a 4 em worktrees separadas. Interfaces públicas de teste: a entrada de áudio verifica formato e tamanho, a entrega verifica destino autorizado, o histórico preserva os totais. O teste sintético não mede ruído, latência do dispositivo ou compatibilidade de cada editor.
