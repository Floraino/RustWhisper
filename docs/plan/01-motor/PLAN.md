# Execução da fase 01

1. Preparar dependências verificadas e ponte para a biblioteca, em scripts/setup.ps1 e native/. Testar entrada inválida, término e execução local.
2. Integrar o ciclo de vida Rust em src/engine.rs e medição em examples/ e scripts/. Testar recusa de áudio inválido, encerramento e repetição com voz artificial.
3. Revisão independente, registrar medições em REVIEW.md e atualizar STATUS.md.

A medição começa com o envio do áudio e termina com a resposta. Identificar separadamente a partida do processo. A voz sintética não comprova qualidade em ambiente ruidoso.
