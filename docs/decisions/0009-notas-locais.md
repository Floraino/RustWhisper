# 0009 — Notas locais e leitura opcional da origem

Em 20/12/2026 Pedro autorizou a importação opcional prevista no escopo. Esta decisão atualiza apenas a parte do ADR 0003 sobre dados. A interface de importação exige ação e confirmação explícitas. Desenvolvimento e testes continuam sem acesso à base pessoal.

O OpenWhispr 1.12.7 guarda conteúdo, versão aprimorada e transcrição separadamente em transcriptions.db. Um arquivo de texto pode omitir parte delas. Usar uma cópia consistente, sem alterar o original. Ao clicar para conferir, abrir o arquivo local fechado somente para leitura, impedir escrita concorrente e usar a API de backup do SQLite para gerar uma cópia temporária em memória. Recusar arquivos auxiliares de alterações pendentes. Limitar a 512 MiB no arquivo, 100 mil registros e 64 MiB de textos. O teste de regressão de download do Tiny é independente e não recebe conteúdo do usuário. Restringir a um contexto pessoal por importação. A prévia é a própria seleção congelada a gravar. Não copiar segredos, contas, áudios ou contagens. Guardar identificadores de origem para proteger edições e impedir duplicidade.

Usar Markdown para formatação local, como na referência. Separar a sugestão de IA do texto da nota. O conteúdo da nota nunca é enviado a um provedor externo. As regras da fase 08 continuam valendo para o áudio final de um ditado.
