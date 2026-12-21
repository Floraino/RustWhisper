# 13 — Backup e restauração local

Pedro confirmou as quatro escolhas em 21/12/2026. Transferir os dados de um PC para outro manualmente, sem conta e sem serviço externo. [Comparação com o OpenWhispr](../../research/11-reunioes-e-paridade.md) e [ADR 0013](../../decisions/0013-backup-portatil.md).

1. Criar e abrir um único arquivo protegido por senha em Configurações → Privacidade e dados. Pedir a senha duas vezes ao criar, avisar sobre perda da senha e impedir sobrescrita. Não gravar segredos em logs ou arquivos temporários abertos.
2. Incluir ditados, originais, totais independentes, notas e pastas, controle de importações, chats e fontes, dicionário, atalhos, reuniões, participantes, tarefas, resumos, perguntas e modelos pessoais. Levar preferências portáteis sem levar chaves, permissões, agenda, provedores ou arquivos dos motores de IA.
3. Áudio desmarcado inicialmente. Só incluir gravações vigentes quando solicitado. Preservar a data limite, pular vencidas ao restaurar e explicar que o arquivo guardado não se apaga sozinho.
4. Mostrar prévia antes de trocar os dados. Permitir cancelar sem alterar o histórico. Exigir confirmação da substituição e guardar uma cópia protegida e verificada do destino, inclusive gravações vigentes. Se a cópia falhar, interromper. Em caso de erro, preservar o destino. Bloquear arquivo trocado após a prévia, senha incorreta, formato desconhecido, corrupção e dados inconsistentes.
5. Concluir salvamentos antes da troca, evitar operações simultâneas e uso de dados antigos após restaurar. Interface em português, dois temas e teclado. Validar com perfis fictícios.

Fora desta fase ficam mesclagem, sincronização automática, recuperação de senha, publicação e versão macOS.
