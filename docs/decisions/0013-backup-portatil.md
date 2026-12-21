# 0013 — Arquivo portátil protegido por senha

Em 21/12/2026, Pedro aprovou backup manual local protegido por senha, áudio optativo, prévia e substituição com cópia de segurança. A [referência do OpenWhispr](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/src/hooks/useCloudBackupActive.ts#L7-L13) condiciona o backup em nuvem a conta, plano e permissão.

Usar a biblioteca age em fluxo no arquivo .rwb e um formato de dados versionado. Aceitar só campos conhecidos e parâmetros de inserção nas tabelas do próprio aplicativo. Não executar SQL do arquivo. A prévia valida a leitura até o fim e identifica o conteúdo. Confirmar só esse conteúdo e substituir numa transação SQLite. Proteger a cópia anterior com a mesma senha, verificar a leitura antes da troca e mantê-la no diretório local de backups.

Tema, posição, modo de ditado, atalho e tempo de repouso são portáteis. Manter no destino as decisões sobre serviços externos, retenção, detecção, IA e inicialização. Gravações mantêm a validade original. O arquivo externo pode sobreviver à expiração, inclusive a cópia de segurança. A senha não tem mecanismo de recuperação.
