# 22 — Símbolo do programa e volta ao destino

A bolinha mostra em qual programa a fala vai cair, e o texto cai ali mesmo que a pessoa troque de janela. [Decisão](../../decisions/0022-volta-ao-destino.md).

## Critérios de aceite

1. Em repouso, a bolinha mostra o ícone do programa em foco. Durante o ditado, o do programa onde ele começou.
2. Área de trabalho, partes do Windows e o próprio RustWhisper mostram o símbolo do RustWhisper.
3. O ícone é legível nos temas claro e escuro.
4. Trocar de janela durante a fala mantém **Colar** e **Enviar**. O texto entra na janela original, inclusive se ela estiver minimizada.
5. Janela fechada, outra aba ou outro campo: nada é escrito, a mensagem indica **Copiar** e o texto fica no histórico.
6. Trocar de janela durante a escrita interrompe a escrita. Enter só no **Enviar**.

## Limites

Navegadores e aplicativos feitos com tecnologia web usam um só controle para a janela toda. Neles o aplicativo nota outra aba pelo título, mas não nota outro campo da mesma página.

## Fora de escopo

Ícone do site dentro do navegador, escolher outro destino pela bolinha, a mesma mudança no Mac.
