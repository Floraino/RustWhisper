# Execução

1. Registrar escopo, decisões e critérios. Conferir a versão de referência e os serviços documentados.
2. Em paralelo, medir RAM dos processos do aplicativo em `src/memory.rs`, implementar reserva e contabilização em `src/cloud/budget.rs` e proteger a atualização em `src/settings.rs`. Testar identificação dos processos, migração, concorrência e ciclo de cobrança.
3. Integrar autorização, rota e transporte em `src/cloud`. Testar com servidores de loopback fictícios, incluindo cancelamento, troca permitida e resposta inválida.
4. Ligar a revisão do ditado, o chat e as prévias de notas e reuniões em `src/controller`, `src/correction`, `src/chat.rs` e `src/ui`. Exercitar isolamento da pergunta por voz, seleção do conteúdo, autorização e validação do retorno.
5. Integrar o painel nas preferências, verificar os totais, acesso por teclado e alertas. Revisar as alterações, executar formatação, testes, Clippy e compilação otimizada. Registrar os limites e o roteiro manual.
