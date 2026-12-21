# 15 — Verificação do modo econômico

Em 21/12/2026 a prévia 0.12.0 foi instalada no Windows. A sessão anterior continuou aberta. Para usar a atualização, escolher **Sair** na bandeja e reabrir o RustWhisper. [Roteiro de configuração e limites](../../../README.md#modo-econômico-e-ia-de-texto).

## Critérios do [SPEC](SPEC.md)

| Item | Resultado | Evidência |
|---|---|---|
| 1. Ditado econômico | Atendido | O teste de atualização inicialmente encontrou `Some(Groq)` onde esperava `None`. Agora a migração desliga envio de áudio e correção automática uma vez, preserva as demais preferências e aceita a reativação manual. Ditado sintético em português, dicionário, atalhos e ações locais com Qwen passaram. |
| 2. Escolha gratuita | Atendido em servidor de teste | Conferidos modelo gratuito, preço máximo zero, restrições de coleta e retenção e declaração da Groq. Só HTTP 429 permite a segunda tentativa no outro destino gratuito já autorizado. Cancelamento, redirecionamento e falha não levam a outro serviço. A revisão pode esperar até três segundos e preserva o ditado em caso de falha. |
| 3. Autorização | Atendido em servidor de teste | A correção automática exige opção separada e usa somente o texto final. Perguntas por voz ficam como rascunho local. Chat, notas e reuniões conferem o conteúdo e o destino da prévia. Testados cancelamento, revogação da chave, descarte de respostas tardias e validação das citações e da ata. |
| 4. Limite | Atendido para a estimativa local | Com teto zero, o pedido pago foi barrado antes da conexão. Duas solicitações simultâneas não reutilizam o mesmo saldo. Testados persistência, virada do mês UTC, cálculo por serviço e reserva integral em caso de uso ausente ou incoerente. O aviso da Groq informa que a conta pode mudar de plano. |
| 5. Painel | Atendido | Medição de um processo real de teste e separação dos motores em árvore sintética. Conferidos valores em centavos, permissões durante uma consulta e largura de 340 pontos nos temas claro e escuro. O registro de consumo guarda contagens e valores sem conteúdo nem chaves. Backup e restauração passaram com perfis temporários e sem transferir permissões ou orçamento. |
| 6. Verificação | Atendido no Windows | Testes Rust, motor nativo, instalador, formatação, Clippy e compilação otimizada passaram. A execução no Mac e a avaliação dos provedores reais permanecem manuais. |

As duas rodadas de revisão independente levaram a mudanças cobertas por testes. A autorização é reconferida após a espera pela reserva. Uma soma contraditória de tokens mantém o valor reservado. Sair da reunião interrompe o envio das próximas partes. A pergunta por voz não é encaminhada a outro campo. Conferidas as cinco cópias isoladas com os commits integrados antes de removê-las.

## Testes no Windows

Saída da suíte com dados sintéticos, incluindo integrações locais e testes normalmente ignorados.

```text
cargo test --release --locked -- --include-ignored --test-threads=1
test result: ok. 256 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 70.63s
test result: ok. 91 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.27s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.20s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.22s
```

Após os 351 testes, foi acrescentado o teste de largura do painel. A repetição do grupo abaixo inclui dois testes já contados, totalizando 352 testes Rust distintos.

```text
cargo test --release --locked --bin rustwhisper ui::economy
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 89 filtered out; finished in 0.00s

python -B -X utf8 native/test_engine.py
OK: sinal de prontidão e fim normal
OK: entrada vazia, truncada, excessiva ou inválida
OK: inferência de um segundo de silêncio e resposta em UTF-8

python -B -X utf8 scripts/test_setup_macos.py
Ran 3 tests in 0.006s
OK
```

Comandos concluídos com código de saída zero no Windows.

```powershell
cargo fmt --check
cargo clippy --release --locked --all-targets -- -D warnings
cargo build --release --locked
```

## Arquivos conferidos

| Arquivo | Bytes | SHA-256 |
|---|---:|---|
| RustWhisper.exe (0.12.0) | 16.985.600 | `4CA4A8B211085328719E07B299F8729D1F69F051F3A74C3432FF0AEDEE7857EC` |
| RustWhisper-0.10.0.exe (anterior) | 16.835.072 | `18A7C8A2AD35EA3FF45A9F6337E4671613124C4126938B952FD53AEF41B1D3DE` |
| RustWhisper-Mac-0.12.0.zip | 1.491.813 | `69EF45B0035A4AAE4FAA99FBD311CC801D1030FB3A1F5430CF87C50B92FAB4E5` |

Os executáveis estão em `%LOCALAPPDATA%\RustWhisper`. O ZIP em Downloads contém código, recursos, testes, [guia](../../../MACOS.md) e instalador do commit `369f395`. A lista dos 182 arquivos extraídos coincide com a seleção do Git. Os três testes Python do instalador e a leitura dos metadados do Cargo com destino Apple Silicon passaram após a extração.

A verificação de tipos Rust para `aarch64-apple-darwin` passou em cópia isolada com interfaces pré-geradas e sem a etapa de compilação nativa. O pacote ainda precisa ser compilado e executado no Mac. Não foram usados microfone físico, histórico pessoal, chaves reais nem serviços pagos. O valor estimado cobre apenas IA de texto neste dispositivo. A declaração de plano gratuito da Groq depende da conta do usuário.
