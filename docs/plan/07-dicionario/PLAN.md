# Trabalho da fase 07

1. Registrar escopo, contratos, versão e dependências. Preparar Ollama portátil e modelo fora da árvore sincronizada.
2. Em cópias isoladas e com testes antes da implementação, adaptar o motor em src/engine.rs e native/, implementar o vocabulário em src/history/vocabulary* e a correção em src/correction*. Integrar individualmente e conferir cada diff e suíte.
3. Com testes em memória, adaptar src/history.rs para texto original e final, contagem e busca. Em src/controller.rs, src/session.rs e src/windows/multiline.rs, integrar a entrega e os avisos, sem bloquear cancelamento e sem perder a janela destino.
4. Atualizar src/ui*, histórico, preferências e página Dicionário. Conferir exemplos, erros e ações nas duas larguras e nos temas claro e escuro.
5. Revisão independente, fmt, Clippy, testes com voz artificial e modelo local, execução com perfil temporário, documentação, REVIEW, entrega e STATUS.
