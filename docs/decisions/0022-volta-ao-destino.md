# ADR 0022 — O texto volta para onde a fala começou

Em 2026-12-27 Pedro pediu que a bolinha mostre o símbolo do programa em que ele está falando e que o texto vá para onde a fala começou. Antes, qualquer janela que aparecesse por um instante cancelava o destino e obrigava a copiar e colar. Esta decisão substitui essa parte do [ADR 0002](0002-ditado-ao-vivo.md).

- No Windows, trocar de janela não cancela mais o destino. Ao colar ou enviar, o aplicativo traz a janela original para a frente e escreve nela.
- Antes de escrever, ele confere janela, processo, controle em foco e título, e espera o foco ficar parado por 200 ms. Se algo diferir, nada é escrito e o texto fica no histórico. Contadores entre parênteses, como "(3)", são ignorados porque mudam sozinhos.
- Num navegador, o título é conferido mesmo que a janela nunca tenha perdido o foco, porque a aba pode ter mudado. Nos outros programas ele só conta na volta, pois muitos o alteram sozinhos.
- Durante a escrita vale a regra antiga: qualquer troca de janela interrompe a digitação.
- O Enter continua saindo apenas no **Enviar**.
- O ícone vem do próprio programa instalado. Nenhuma marca de terceiros entra no repositório. Num site aparece o ícone do navegador, pois o Windows não informa o símbolo da página.
- No Mac nada muda por enquanto: a regra de destino é a anterior e a bolinha mantém o símbolo do RustWhisper.
