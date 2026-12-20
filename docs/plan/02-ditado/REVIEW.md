# Verificação da fase 02

20/12/2026. Versão 0.1.0 para Windows 11 x64. A prévia está pronta para o teste manual. Resultados do reconhecimento em [01](../01-motor/REVIEW.md).

| Critério da especificação | Resultado |
|---|---|
| 1. Interface e botões | Janela aberta com resposta normal. Imagens do próprio eframe conferidas em 740 × 610 no tema escuro e 470 × 570 no claro com histórico sintético de 18 palavras. Botões de gravação e navegação completa por teclado pendentes de teste manual. |
| 2. Atalho | Registro de Ctrl+Alt+F9 aceito durante o teste da janela. Eventos sintéticos passaram. Não foi enviado nenhum atalho ao desktop durante a verificação. |
| 3. Microfone e gravação | Conversão de mono e estéreo, formatos de amostras, limite pelo relógio e por amostras, falha, nível e falta de dados testados sem dispositivo. Permissão, latência ao iniciar e voz real pendentes. |
| 4. Inserção | A janela ativa e o foco são conferidos pelo Windows. Testados recusa de alvos incertos, mudança e volta, teclas modificadoras, eventos Unicode e caracteres de controle. Aguardando inserção real no editor. |
| 5. Histórico e contadores | Atendido com banco temporário e teste de integração. Após cancelar, uma entrega atrasada é descartada. Duas transcrições reais da frase artificial foram armazenadas em memória e a remoção de uma preservou os totais. A reabertura foi testada em arquivo sintético separado. |

## Saída dos testes

```text
cargo test --release --locked -- --include-ignored
lib     test result: ok. 25 passed; 0 failed; 0 ignored
main    test result: ok. 2 passed; 0 failed; 0 ignored
local   test portuguese_dictation_to_local_history ... ok
        test result: ok. 1 passed; 0 failed; 0 ignored
cargo build --release --locked
Finished `release` profile [optimized] target(s) in 0.28s
```

`cargo fmt --check` e `cargo clippy --release --all-targets -- -D warnings` saíram com código 0. Executável copiado para `%LOCALAPPDATA%\RustWhisper\RustWhisper.exe`, fora do OneDrive. Arquivos temporários de compilação e arquivo compactado de instalação removidos após validar a cópia.

## Consumo no PC

Prévia otimizada, motor desligado e base sintética de um ditado. Windows registrou 39,94 MiB de memória privada residente e 74,59 MiB de memória residente total. Variação de CPU de 0 ms em 5.803 ms observados. Nenhum processo filho do motor. A amostra em repouso cumpre a meta inicial. Não é medição do consumo enquanto transcreve nem comparação controlada com o OpenWhispr.

## Revisão independente e limites

Corrigidos aviso imediato de falha do motor, bloqueio após troca de janela, limite de tempo real, indisponibilidade da exclusão enquanto grava, recuperação de múltiplas falhas ao salvar e aviso de falha de exclusão sem inutilizar o ditado. A falha de escrita em disco não foi provocada na interface.

O Windows pode entregar o aviso de troca de foco com atraso e dois campos de navegador podem compartilhar o mesmo controle. Um aplicativo pode rejeitar o texto mesmo após o Windows aceitar os eventos. A prévia não confirma o conteúdo final do editor. O áudio não é guardado. O banco SQLite local não tem senha própria.

Seguir [teste manual](../../../README.md#primeiro-teste) antes da próxima fase.
