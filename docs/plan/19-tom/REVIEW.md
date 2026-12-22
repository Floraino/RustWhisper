# 19 — Verificação do tom por aplicativo

| Critério do [SPEC](SPEC.md) | Resultado |
|---|---|
| 1. Quatro tons por aplicativo | Atendido. Testes cobrem os tons iniciais, a troca e a gravação. A tela Preferências foi aberta com um perfil temporário vazio e mostrou os dez seletores com nome acessível. |
| 2. Reconhecimento em navegadores | Atendido em títulos fictícios no formato usual. Divergência aceita no Edge, descrita no SPEC. Títulos reais dos sites não foram conferidos. Um Gmail corporativo com outro nome no título pode cair em Outros aplicativos. |
| 3. Sem alteração não chama a API | Atendido no código e em testes da decisão de envio. Destino ilegível ou foco que mudou também não envia. |
| 4. Só texto e tom no pedido | Atendido. Um teste confere o conteúdo exato do pedido. |
| 5. Conferência da resposta | Atendido para os itens listados, com limites abaixo. |
| 6. Qwen e Ollama retirados | Atendido no código, nas telas, nos instaladores e nos guias. Os arquivos foram apagados depois do teste de Pedro. |
| 7. Preferência antiga não autoriza envio | Atendido. A coluna antiga deixou de ser lida. |
| 8. Vozes e YouTube | Atendido. Passaram o teste com duas vozes sintéticas e o download público. |

## Revisão

O Codex parou por falta de créditos antes de concluir. Deixou só a indicação de dois caminhos em que Sem alteração ainda enviaria texto. A análise encontrou aplicativo não identificado e editores fora da lista, ambos corrigidos. Outro agente do Claude revisou o conjunto e apontou nove itens. Foram corrigidos os números compostos, sinal, ordinais, datas relativas, ordem dos nomes, assunto de e-mail parecido com o Discord, troca de foco no início, consoles clássicos, recusas de “tá” e repetição após vírgula, atraso do microfone e um arquivo gerado no repositório. A perda dos tons ao usar uma versão antiga ficou registrada no README. As correções posteriores à revisão passaram pelos testes, sem nova revisão independente.

## Limites

- A conferência não garante o sentido inteiro. Uma negação pode mudar de lugar na frase, e nomes no começo da frase não são reconhecidos como nomes.
- Aplicativos fora da lista não têm tom próprio. Editores ou terminais desconhecidos usam Outros aplicativos e podem enviar texto se a correção estiver ligada.
- Algumas reescritas corretas são recusadas. O texto original segue com aviso.

## Entrega e testes

- Windows, em `d1fa555`. Passaram `cargo fmt --check`, `cargo clippy --release --locked --all-targets -- -D warnings`, `cargo build --release --locked` e 392 testes Rust distintos. Foram 377 comuns, 12 com motores e arquivos sintéticos e 3 de rede, incluindo o download do Tiny. Nenhum ficou de fora. Passaram também as verificações do motor nativo.
- Instalação. Versão 0.16.0 no caminho habitual, SHA-256 `EFF3F46E92DBD1D45E5672FD39D3114ECDCDADE10BC8A5CCFE35AB17FA501A65`. A 0.15.0 ficou preservada com o SHA-256 conferido.
- Mac. O Clippy cruzado para Apple Silicon passou no código Rust. O Objective-C novo só foi lido, sem compilação. O ZIP `RustWhisper-Mac-0.16.0.zip` tem SHA-256 `31A613CD312C181416571C3064880A5FA9BB6CEC37839D7F0AFFEE22B747625A`. Os testes dos instaladores passaram após a extração.

Pedro testou a versão no Windows e informou que funcionou, sem detalhar os aplicativos e o serviço usados. Pendente a execução no Mac.
