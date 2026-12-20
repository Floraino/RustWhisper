# 0003 — Interface do OpenWhispr em Rust

Em 20/12/2026, Pedro aprovou usar diretamente o código público da versão 1.12.7 e as oito telas como referência para toda a interface. Trocar o tema menta pelo preto neutro e azul, incluindo controle de voz e avisos. Preservar o uso local do ADR 0001 e as ações do ADR 0002. A interface de origem usa React e Electron. Aqui os componentes e cálculos serão traduzidos para Rust e egui com os controles nativos do Windows.

Referência fixada em [34ff0ff](https://github.com/OpenWhispr/openwhispr/tree/34ff0ff1f924b51e448237483fc3c46e6e3b1b23). Preservar a licença MIT da origem. As fontes comerciais Yowza e Yowza Soft não estão no código público. Usar Noto Sans, a alternativa declarada na origem. Não importar dados, contas ou chaves do OpenWhispr.

A ordem do quadro muda para cobrir a busca, as estatísticas e o início automático adiados. Mostrar apenas ações de fato disponíveis. As demais telas da referência acompanham as fases de seus recursos. Ao ativar a opção de início com o Windows, abrir na bandeja com o microfone desligado. A opção começa desligada. Manter a variante clara e a redução de movimento.
