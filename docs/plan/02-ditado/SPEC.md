# 02 — Primeiro ditado no Windows

Pedro precisa poder testar o caminho completo e recuperar o texto caso a inserção falhe. Este é o primeiro ponto de teste manual. A primeira versão de uso diário continua nas fases 03 e 04.

1. Executável Rust nativo com interface em pt-BR, tema claro e escuro, navegação por teclado, indicação de gravação e botões para iniciar, parar, cancelar e copiar.
2. Atalho global inicial Ctrl+Alt+F9 para alternar sem disputar o padrão do OpenWhispr. Em conflito, avisar e manter botões. Não alterar o OpenWhispr nem a inicialização do sistema.
3. Microfone padrão somente após ação, liberar na parada ou no cancelamento. Processamento em segundo plano e envio de áudio mono ao motor. Mostrar erro de dispositivo ou de motor. Limite temporário de 10 minutos explícito e parada ao atingi-lo.
4. Inserir automaticamente apenas por atalho e se o destino continuou ativo. Se mudou, não enviar o texto para outra janela. Evitar usar a área de transferência para a inserção inicial. Sem pressionar Enter. Oferecer cópia manual.
5. Histórico local SQLite, textos mais recentes visíveis e copiáveis, totais de ditados e palavras, exclusão de texto mantendo totais. Ignorar erros e cancelamentos. Nenhum áudio guardado nesta prévia.

Não cobre ainda todos os editores, janelas elevadas, atalhos personalizados, barra flutuante, bandeja, gravação por pressão contínua, painel estatístico completo, importação, correção por IA ou retenção configurável de áudio. Não usar dados pessoais nem microfone real em testes automatizados.
