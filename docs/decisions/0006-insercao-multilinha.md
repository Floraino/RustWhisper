# 0006 — Inserção de atalhos com quebras de linha

Em 20/12/2026, a revisão de 07 identificou que a inserção por teclas Unicode rejeita quebras de linha e tabulações por segurança. Liberar teclas de controle ou simular Enter violaria a separação entre Colar e Enviar do ADR 0002. Colar por cima do conteúdo copiado também mudaria o comportamento aprovado.

Para os campos Edit e RichEdit do Windows com edição multilinha, substituir a seleção com EM_REPLACESEL. Verificar classe, permissão de escrita, foco, limite e tempo de resposta. A quebra de linha entra como parte do texto. Somente Enviar pode pedir Enter ao final. Os demais campos passam para revisão com a opção Copiar. O usuário decide quando substituir o que está na área de transferência.

Se o editor recusar a inserção, preservar o texto no histórico e avisar. A validação automática usa um controle de teste oculto, sem acessar o editor de trabalho do usuário.
