# 0004 — Busca e início automático sem disparo duplo

20/12/2026. A revisão das fases 05 e 06 encontrou dois conflitos com o microfone.

O atalho do ditado é global. Se o usuário escolheu Ctrl+K, o painel passa a indicar e aceitar Ctrl+F para pesquisa. Essa regra conserva a tecla já salva. A pesquisa e a gravação compartilham a fila do controlador. Adiar a consulta enquanto há um ditado em curso evita atrasar o cancelamento ou a parada do gravador.

O início automático pode deixar uma cópia oculta quando a pessoa entra no Windows. Duas cópias poderiam reagir ao mesmo Ctrl direito. A partir da 0.3.0, um evento nomeado da sessão do Windows mantém uma única instância. Uma abertura manual sinaliza ao controle flutuante que deve mostrar o painel. Um segundo pedido de início oculto encerra só a cópia nova. A versão 0.2.0 antecede o mecanismo e deve estar encerrada antes de testar a 0.3.0.

A referência direta de cor continua nos destaques, nos ícones e no calendário. O fundo de Começar e Enviar usa um tom um pouco mais escuro para melhorar a leitura do texto branco. A captura do botão Começar passou de contraste 3,62 para 4,62 em relação ao branco.
