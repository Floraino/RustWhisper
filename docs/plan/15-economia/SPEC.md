# 15 — Modo econômico

O ditado deve funcionar sem carregar o modelo de texto. Pedro confirmou em 21/12/2026 as escolhas do [ADR 0015](../../decisions/0015-modo-economico.md).

1. Na primeira execução e na atualização, usar áudio local, sem pré-carregar o Qwen. Preservar dados, atalhos e dicionário. Permitir escolher IA local offline.
2. Oferecer OpenRouter gratuito com restrição de coleta e preço zero, Groq declarada gratuita ou as duas. Tentar apenas destinos autorizados, sem envio após cancelamento nem troca para pago. Se a revisão falhar ou demorar, manter o ditado.
3. Autorizar separadamente a correção automática apenas do texto final. Começar desligada. Chat, ações de notas e de reuniões com prévia do conteúdo e destino, confirmação individual e validação das respostas. Nenhum áudio para os modelos de texto.
4. Acesso pago de texto só com escolha explícita e teto mensal local positivo. Barrar pedidos concorrentes que excedam o saldo estimado. Proteger contra reinício, resposta inválida e falta de contabilização. Exibir o risco da declaração de plano da Groq.
5. Exibir memória, pedidos e custo estimado localmente. Não guardar conteúdo ou chaves no medidor. Não transportar permissões e gastos por backup.
6. Validar os limites com dados sintéticos, suíte de regressão e compilação no Windows. Testes de qualidade, cobranças reais e execução física no Mac ficam para Pedro.

Ficam fora desta fase o cadastro automático em serviços, repasse de chaves, assinatura de planos e sincronização de orçamentos.
