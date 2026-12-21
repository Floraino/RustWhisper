# 05 — Painel, busca e sobreposição

Pedro quer a mesma aparência e movimentos do OpenWhispr em Rust.

1. Janela sem título extra com cantos arredondados ao restaurar, área interna de raio 12, barra de título integrada, controles de janela, pesquisa e lateral recolhível. Replicar tons, proporções, tipografia disponível e movimentos da origem no tema escuro. Conservar tema claro, atalhos e janela estreita.
2. Início com os ditados reais por dia, horário, copiar, confirmar exclusão e iniciar ditado. Buscar no histórico inteiro por Ctrl+K sem limitar aos 50 visíveis. Usar Ctrl+F quando Ctrl+K já inicia o ditado. A pesquisa fica disponível ao concluir a gravação. Resultados vazios, caracteres acentuados e pesquisa literal cobertos. Sem leitura da base pessoal em testes.
3. Bolinha, expansão, onda, painel de fala, avisos de falha e retorno visual baseados nos componentes da versão 1.12.7. Manter os quatro cantos, revisão, ausência de foco, cancelamento e Enter só em Enviar. Movimento reduzido mantém o conteúdo.
4. Configurações com controles atuais e navegação animada. Nenhuma rota simulada, sincronização ou conta. Portar as telas dos demais recursos junto com as fases correspondentes.
