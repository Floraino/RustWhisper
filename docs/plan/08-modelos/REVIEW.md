# 08 — Verificação no Windows 11

## Aceite

| Item | Resultado | Evidência |
|---|---|---|
| 1. Catálogo | Conferido no código e com dois modelos no PC | Oito entradas da referência 1.12.7, tamanho e SHA-256 fixados. Tiny baixado por HTTPS em pasta temporária, 77.691.713 bytes. Testes de interrupção, conteúdo incorreto, troca e proteção do ativo. Turbo Q5 original mantido. Os seis modelos restantes não foram executados. |
| 2. Memória | Atendido na amostra | Testes das cinco opções e do tempo já transcorrido. Em teste isolado do motor, permaneceu ativo por 62,10 s em Nunca. A troca para 1 minuto já transcorrido liberou o processo em cerca de 73 ms. |
| 3. Gravações | Atendido nos testes | Bases antigas e em memória, opção desligada por padrão, 7 e 90 dias, dados inválidos, vencimento, remoção e preservação das estatísticas. A troca do prazo vale para os novos ditados. A limpeza começa na abertura e se repete a cada minuto. O SQLite pode reutilizar as páginas liberadas. |
| 4. Ouvir e comparar | Parcialmente verificado | Reamostragem em memória e validação de WAV, inclusive 44,1 kHz e dez minutos. Em perfil isolado, fala artificial → Turbo Q5 → WAV → Tiny → substituir → excluir. Continuou com 1 ditado e 18 palavras, sem entrega adicional. Cancelamento na fila e durante o carregamento coberto por testes. Falta ouvir pelo dispositivo físico. |
| 5. Nuvem e chaves | Contrato testado localmente | Campos e modelos consultados nas referências do ADR 0007. Chave fictícia criada, trocada e apagada em destino de teste do cofre. Servidor local de teste conferiu os dois pedidos, tamanho, redirecionamento, erro e resposta inválida. Sem chamada paga. OpenRouter não transcreve. |
| 6. Repouso e interface | Atendido na amostra | Janela 1192 × 800 sem moldura, cantos DWM 2 e bolinha 64 × 64 sobreposta sem tomar foco. Conferência visual em 490 e 1192 px nos dois temas. Fechar, manter a bolinha, reabrir e iniciar pela bandeja verificados em cópia com perfil isolado, sinal próprio e microfone e atalho inativos. |

## Revisão independente

Houve duas rodadas de leitura de código. Corrigimos o tratamento de falhas da prévia com nuvem escolhida, a interrupção do envio e da comparação, a reabertura da base mesmo em falha de limpeza e as opções de voz durante o ditado. A reprodução passou a ter parada explícita. Parar e Ditar têm identificadores distintos para que soltar um clique no instante em que o áudio acaba não inicie o microfone. O envio que já saiu do PC não pode ser revogado.

## Execução

Em repouso, com o painel oculto, o uso de CPU caiu de 3.422 ms para 0 ms em uma amostra de 3,5 s. No teste separado de início na bandeja, 40,83 MiB de memória física privada e nenhum processo de transcrição até o primeiro uso. São medições pontuais.

No primeiro teste de compilação final, a verificação dos identificadores detectou uma cópia de teste na pasta de saída compartilhada. Não foi instalada. Recompilamos o projeto principal com as capturas encerradas. Conferimos o sinal de instância do aplicativo, a ausência dos marcadores de teste e o resumo SHA-256 antes e depois da substituição.

```text
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
    Finished `release` profile [optimized] target(s) in 2.29s

cargo test --release --locked -- --include-ignored --nocapture --test-threads=1
test result: ok. 100 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.16s
test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.17s
Carga e cancelamento em 808 ms
Prévia de 750 ms em 311 ms
Prévia de 3000 ms em 130 ms
Prévia de 7000 ms em 168 ms
Prévia de 9000 ms em 176 ms
Final em 185 ms
Aquecimento em 8667 ms
Correção em 193 ms
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.55s

cargo build --release --locked
    Finished `release` profile [optimized] target(s) in 0.50s

python -X utf8 native/test_engine.py
OK: sinal de prontidão e fim normal
OK: entrada vazia, truncada, excessiva ou inválida
```

O tempo da prévia mede o processamento do trecho já capturado, sem a espera para acumular a fala. O tempo de aquecimento do Qwen é separado do Whisper.

## Entrega e parada

Versão 0.5.0 em `%LOCALAPPDATA%\RustWhisper\RustWhisper.exe`, 14.115.840 bytes, SHA-256 `627B365554739EF3AD94EC6D87B9DB3CB90B679B653C69F1A62566BA6369E3A5`. Versão anterior preservada em `RustWhisper-0.4.0.exe`. O processo antigo continuou em execução. Para carregar a nova versão, sair pela bandeja e abrir o executável principal.

Teste manual de Pedro antes da fase 09. Conferir microfone, inserção no editor, áudio na saída física e [comparação de modelos](../../../README.md#modelos-e-gravações). As chaves reais e os serviços pagos não foram utilizados.
