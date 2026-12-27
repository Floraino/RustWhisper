# Verificação — 2026-12-27

| Critério | Situação | Prova |
|---|---|---|
| 1. Ícone em repouso e no ditado | Atendido no desenho | Teste automático e imagens com os ícones instalados de Claude, ChatGPT e Brave. Falta ver no aplicativo em uso |
| 2. Partes do Windows sem ícone | Atendido por código | Lista fechada em `src/windows/icon.rs` |
| 3. Legível nos dois temas | Atendido nos três ícones conferidos | ChatGPT, escuro, ganhou um disco claro no tema escuro |
| 4. Volta à janela original | Atendido | Ensaio com duas janelas reais, em segundo plano e minimizada: 6 de 6 na versão final |
| 5. Destino perdido não recebe texto | Atendido | Janela fechada no ensaio; outra janela, controle, processo e aba no teste das regras |
| 6. Troca durante a escrita | Regra anterior preservada | Testes existentes |

`cargo test --release`: 283 + 101 passaram. `cargo fmt` e `clippy` sem avisos. A checagem de tipos para `aarch64-apple-darwin` passou em cópia temporária.

## O que o ensaio ensinou

- O Windows recusa a troca de janela pedida por quem não recebeu a última entrada. Um movimento de mouse simulado não bastou.
- Logo após voltar, a janela descarta as primeiras teclas. Por isso a espera de 200 ms com o foco parado.

## Revisão independente (Codex)

| Achado | Resultado |
|---|---|
| Outra aba na mesma janela em foco recebia o texto | Corrigido. O título é conferido em navegadores mesmo sem perda de foco |
| Títulos que só diferem em números eram iguais | Corrigido. Só contadores entre parênteses são ignorados |
| Restaurar janela travada podia prender o ditado | Corrigido. A restauração é assíncrona, em outra linha de execução |
| No Mac a mensagem dizia que a janela fechou | Corrigido |
| Ícone claro pouco visível no tema claro | Corrigido com limite menor |
| Foco pode mudar entre a última conferência e a tecla | Aceito. Já existia, é o limite do envio de teclas do Windows |
| Ativação atrasada depois da desistência | Aceito. Exigiria a linha de execução demorar 1,2 s para iniciar |
| Ícone muito antigo, sem transparência, aparece num quadrado | Aceito. Efeito só visual |

## Não testado

Claude, ChatGPT e navegadores reais recebendo o texto, microfone, programa aberto como administrador e Mac.
