# 09 — Ordem e verificação

1. Registrar o acordo e os limites de leitura no ADR 0009 e no escopo.
2. Leitura da cópia em src/history/openwhispr.rs. Provar com bases artificiais, inclusive incompletas e com exclusões.
3. Ações locais em src/correction.rs e src/correction/notes.rs. Testar respostas inválidas e o modelo instalado com texto artificial.
4. Edição e formatação em src/ui/editor.rs. Verificar seleção, acentos, tarefas e desfazer.
5. Persistência e importação em src/history.rs e src/history/notes*. Testar esquema antigo, busca, organização, reabertura, exclusão, repetição, falha e estatísticas.
6. Integrar editor, busca, prévia e IA em src/ui*, ditado no controlador e sessão. Conferir destino, falhas, salvamento, troca de nota e histórico.
7. Revisão independente, correções, formatação, Clippy, suíte completa, compilação otimizada, teste visual isolado e instalação preservando a versão anterior. Registrar resultados em REVIEW, README e STATUS.
