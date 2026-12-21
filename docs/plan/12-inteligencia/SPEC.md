# 12 — Inteligência de reuniões

Pedro confirmou as seis escolhas em 21/12/2026. Referência no [registro do levantamento](../STATUS.md) e [ADR 0012](../../decisions/0012-inteligencia-local.md). Quem terminou a chamada precisa localizar quem disse algo, o que ficou decidido e o que precisa fazer.

1. Separar automaticamente até oito vozes localmente após a captura, aproveitando os modelos de referência. Se o motor falhar, preservar texto, horários, canais e edição manual.
2. Usar áudio temporário local para a análise e limpá-lo inclusive em falha. Recuperar sobras de interrupção no próximo início. Preservar a retenção opcional da fase 11 e o histórico antigo. Sem perfil biométrico persistente.
3. Oferecer rótulos por reunião, renomear uma pessoa, corrigir uma atribuição e juntar duas pessoas. Preservar a transcrição original e a nota.
4. Oferecer resumo local a pedido após o término com síntese, assuntos, decisões, tarefas marcáveis, responsáveis e prazos quando citados e questões abertas. Não modificar a nota ao gerar. Tratar reunião sem conteúdo, falha e respostas inválidas.
5. Oferecer modelos geral, individual, diária, vendas, entrevista e personalizados persistentes.
6. Permitir perguntar dentro da reunião, com fontes daquela reunião e salto ao trecho com o horário. Dizer quando faltam evidências. Respeitar o ADR 0010. Garantir uso em português nos dois temas e navegação por teclado.

Sem compartilhamento, identificação automática do nome, perfil entre reuniões, ações externas ou migração de áudio pessoal. O teste físico, com participantes autorizados, é o ponto de verificação manual após as fases 11 e 12.
