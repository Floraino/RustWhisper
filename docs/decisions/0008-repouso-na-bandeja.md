# 0008 — Repouso com o painel oculto

Na verificação de 08, a janela aberta consumiu 0 ms de CPU na amostra de 2,5 s. Após ocultá-la, o processo de teste consumiu 3.422 ms em 3,5 s. A meta de leveza também vale na bandeja.

O laço do eframe 0.33.3 espera que a solicitação de desenho gere um evento de pintura. O Windows pode não gerar esse evento para uma janela oculta. Reproduzimos o problema e testamos a entrega explícita de WM_PAINT. A amostra oculta caiu para 0 ms em 3,5 s.

A implementação entrega a pintura pendente ao esconder o painel, inclusive na inicialização pela bandeja. Enquanto oculto, o painel recebe atualizações de estado e termina os quadros pendentes, sem desenhar os controles. A bolinha mantém sua janela própria. Sem temporizador de pintura permanente. Conferir novamente se o eframe ou o winit mudarem.
