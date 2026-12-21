# 09 — Notas e importação

Em 20/12/2026 Pedro confirmou as cinco escolhas para escrever por voz ou teclado, organizar notas e aproveitar o histórico pessoal anterior.

1. Notas na lateral, Nova nota no cabeçalho, título e corpo editáveis, pastas e subpastas, formatação básica, tarefas, busca global e salvamento automático. Preservar edição pendente em caso de erro. Confirmar exclusões. Manter a interface em pt-BR nos dois temas, com teclado, movimento opcional e janela estreita.
2. Ditar no editor e criar nota de qualquer ditado do histórico sem apagar o ditado nem contá-lo de novo. Nunca inserir em outra nota ou programa por engano.
3. Resumir, organizar ou melhorar só por comando com Qwen3 4B local. Conservar o original e separar o resultado. Falha, troca de nota ou resposta inválida não substitui a edição.
4. Importar opcionalmente de uma cópia local do OpenWhispr 1.12.7. Mostrar prévia antes de gravar. Preservar notas, pastas, textos dos ditados, datas, resumos e transcrições. Excluir apagados, áreas de terceiros, áudios, contas e chaves. Não alterar a origem. Repetir a operação não duplica nem sobrescreve edições. Uma falha de gravação desfaz o lote.
5. Manter os totais do RustWhisper separados do histórico importado. Preservar a ordem por data e os textos já existentes.

Testes apenas com dados sintéticos, sem microfone pessoal, IA externa ou acesso à base real. A suíte herdada verifica o download do modelo público Tiny separadamente. A fase não inclui o chat de 10, gravação de reuniões, sincronização nem macOS.
