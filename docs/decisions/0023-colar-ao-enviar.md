# 0023: Colar o texto de uma vez ao enviar

Data: 2026-12-27. Pedido de Pedro.

No Windows, **Enviar** passa a colar o texto com Ctrl+V e só depois pedir o Enter. Antes, o texto era escrito letra por letra para não tocar na área de transferência. Esta decisão substitui essa regra só para Enviar. **Colar**, os campos com várias linhas e o Mac continuam como estavam.

- O conteúdo copiado é guardado na memória e devolvido em seguida, com texto, imagens em DIB e listas de arquivos. Se a pessoa copiar outra coisa nesse intervalo, vale a dela.
- O texto pede para ficar fora do histórico e da nuvem da área de transferência do Windows.
- Se o conteúdo copiado não puder ser guardado, ou passar de 64 MB, o texto é escrito como antes.
- Mintty, WezTerm, Alacritty, PuTTY e Kitty não colam com Ctrl+V e continuam recebendo o texto escrito.
- O foco é conferido antes de colar e de novo antes do Enter.

Limite: o Windows não avisa quando o destino terminou de ler. O Enter espera 250 ms e a devolução, mais 500 ms. Um programa travado por mais tempo pode colar o conteúdo antigo.
