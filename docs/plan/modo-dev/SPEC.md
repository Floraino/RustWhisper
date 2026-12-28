# Modo Dev

Transforma um pedido falado num prompt melhor para IA de programação. Decisões aceitas por Pedro em 2026-12-27.

**Público desde a 0.19.0, a pedido de Pedro. O [ADR 0024](../../decisions/0024-modo-dev-publico.md) substitui as decisões 1 e 2 e o critério 1.**

## Decisões

1. Sem login agora. O modo fica escondido e só aparece num PC com o arquivo de ativação. Login com Google, Microsoft ou e-mail, com segunda etapa, só quando houver cobrança ou sincronização.
2. O código e a base de palavras ficam só no PC de Pedro, neste ramo, e devem entrar no backup dele.
3. Liga e desliga por um botão e age apenas nos programas escolhidos, como Claude, Codex, Cursor e VS Code.
4. A base local reconhece o assunto e traz termos e listas prontas. A IA da chave de Pedro junta tudo. Sem internet, saem a fala e a lista pronta. O texto vai para a empresa da chave e pode custar.
5. A IA não inventa pedidos. O pedido vem primeiro, com o mesmo sentido. Melhorias ficam numa lista separada, **Sugestões**.
6. Pedro vê antes, edita, desmarca sugestões ou usa a fala original. Nada é enviado sozinho.
7. A primeira versão cobre front-end e UI/UX. "Aquela janelinha que abre por cima" vira modal, "aviso que some sozinho" vira toast. Ele pode acrescentar palavras.
8. Resposta em português, com termo técnico em inglês quando for o mais usado.

## Critérios de aceite

1. Sem `%LOCALAPPDATA%\RustWhisper\modo-dev.json` nada do Modo Dev aparece. Arquivo inválido mantém o modo desligado, avisa e não é sobrescrito.
2. Ligado, age só nos programas marcados. Em notas, perguntas por voz e outros programas o ditado não muda.
3. Todo ditado do Modo Dev para na conferência, mesmo que a pessoa conclua pelo atalho ou em **Enviar**. Nada é inserido sem um novo comando, dado no painel. A bolinha e o atalho não entregam a proposta.
4. O painel mostra pedido editável, sugestões com caixa de marcar e a fala original. Voltar à fala original desmarca as sugestões.
5. O texto final sai em uma linha, porque os campos de Claude, ChatGPT e VS Code não aceitam quebras sem risco de enviar.
6. A fala só vai à IA depois de uma autorização própria do Modo Dev, ligada ao destino escolhido em **IA e consumo**. Trocar o destino, desligar o modo ou desmarcar o programa durante a fala impede o envio. Sem IA autorizada, sem internet, sem saldo no teto, com erro ou após 20 segundos, saem a fala e a lista local, com aviso.
7. A OpenAI usa `gpt-6-luna` no Modo Dev. As outras funções mantêm o modelo que já tinham.
8. Se a IA mudar números, links ou negações, o painel avisa.
9. O texto do ditado e o prompt não vão para registros. O histórico guarda a fala e o texto final, como nos outros ditados.

## Divergências do que foi aceito

- Pedro vai testar só com o GPT. O Claude como serviço de IA fica para quando houver chave para testar. A Groq já existia no aplicativo e funciona com o modelo atual.
- Atalhos de texto do Dicionário não são expandidos no Modo Dev.
- No navegador, o programa é reconhecido pelo nome do site no título. Uma conversa cujo título não traga "ChatGPT" ou "Claude" fica de fora.
- O aviso de mudança compara números, datas, links e negações na ordem em que aparecem. Ele não entende o sentido: um "não" que troca de lugar na frase pode passar. A conferência de Pedro continua necessária.
- O título do navegador não prova o endereço. Uma página cujo nome seja só "Claude" ou "ChatGPT" também ativa o modo.
- Vale para português do Brasil e para a detecção automática de idioma.
- As palavras próprias ficam em `modo-dev.json`, fora do backup do aplicativo. O arquivo precisa ser copiado à parte.

## Ampliação: mil palavras (0.18.2)

Pedido de Pedro em 2026-12-27: pesquisar as mil palavras mais usadas em prompts e dar inteligência ao Modo Dev, com categorias, exemplos e pesquisa com filtro. [Pesquisa](../../research/23-palavras-em-prompts.md).

1. Mil palavras únicas em dez categorias, cada uma com um exemplo que usa a própria palavra.
2. A tela pesquisa por palavra ou assunto, sem diferenciar acentos, e filtra por categoria. Cada categoria traz a orientação de melhor uso.
3. A IA recebe até 12 exemplos ligados às palavras ditas e a ordem de não copiar deles assunto, número ou requisito.
4. O pedido começa pelo verbo da ação e segue contexto, limites e critério de pronto, só com o que foi dito.
5. Palavra vaga de aparência ou desempenho gera a sugestão de definir um critério. Pedido de mudança sem menção a teste gera a sugestão de testar e contar o que mudou.
6. O modo passa a atender pedidos em geral, não só front-end e UI/UX. As listas prontas de elementos continuam sendo de interface.

## Sobreposição de conferência (0.18.3)

Pedido de Pedro em 2026-12-27. Substitui a conferência que ficava no painel (critérios 3 e 4).

1. A proposta abre uma janela sem bordas que cobre o monitor da janela em foco. Os outros monitores ficam como estão.
2. O fundo é uma imagem reduzida e desfocada da tela, só na memória, descartada ao fechar. O desfoque é leve (0.18.4): dá para reconhecer as janelas atrás. Se a captura falhar, fica uma cor lisa.
3. O cartão central é opaco, com metade da largura do monitor, entre 520 e 860 pontos, e até 80% da altura. O conteúdo longo rola e os botões continuam visíveis.
4. A mensagem só é enviada pelo botão **Enviar** ou pelo Enter. O Enter vale com o foco na mensagem, para onde ele sempre volta, 500 ms depois de a janela receber o foco, e nunca com a tecla segurada. Em outro botão ou caixa, o Enter aciona aquele item.
5. **Enviar** é o único botão da sobreposição, a pedido de Pedro. A mensagem é editada na própria caixa. A fala original continua visível em **O que você falou**, e **Descartar** fica no painel. Isto substitui a volta à fala original em um clique (item 6 das decisões e critério 4).
6. Esc esconde sem perder a mensagem. A bolinha ou **Conferir**, no painel, abre de novo.
7. Todo item com foco tem contorno visível. Texto e botão principal têm contraste de pelo menos 4,5 para 1 nos dois temas.

## Apps à escolha, caixas de marcar e colagem (0.18.5)

1. T3 Code entra na lista fixa. A comparação ignora o que vem entre parênteses no fim do nome, como "(Beta)".
2. **Adicionar app ou página** mostra as janelas abertas, lidas só nesse clique, e aceita um nome escrito. Página é reconhecida pelo fim do título da aba. Desmarcar um item acrescentado tira ele da lista.
3. Os itens ficam em `outros`, no arquivo do Modo Dev. Arquivos sem o campo continuam válidos.
4. Todas as caixas de marcar do aplicativo usam um só componente: 20 pontos, borda e foco visíveis, linha inteira clicável e texto que quebra sozinho.
5. Enviar cola o texto de uma vez. Ver ADR 0023.
