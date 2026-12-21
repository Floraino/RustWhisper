# Execução da fase 13

1. Registrar escolhas, referência e limites. Preparar dependências e contratos comuns em Cargo.toml, Cargo.lock, src/history e src/ui.
2. Trabalhar em cópias Git separadas no arquivo protegido (src/history/backup/archive.rs), nos dados portáteis (src/history/backup/rows.rs e subpasta) e no formulário (src/ui/backup.rs). Escrever testes antes da lógica crítica. Integrar uma entrega de cada vez e rodar a suíte a cada incorporação.
3. Ligar preferências, prévia, cópia de segurança, confirmação e transação em src/history/backup.rs e src/settings.rs. Testar ida e volta entre perfis fictícios, retenção, troca de arquivo e falha sem perda.
4. Integrar seletor de arquivo, controlador e painel em src/desktop.rs, src/controller.rs e src/ui. Verificar bloqueio durante escrita, retomada após erro e encerramento limpo após troca.
5. Revisão independente, correções e validação com testes, formatação, Clippy e compilação otimizada. Documentar uso e limites no README, instalar com cópia de segurança do executável e registrar REVIEW e STATUS.
