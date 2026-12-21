# Fase 14 — Verificação da prévia 0.11.0

O código e o instalador pessoal estão prontos para o primeiro teste em Apple Silicon. Validação parcial em 21/12/2026. Sem Mac ou SDK Apple no ambiente Windows. Não houve execução do .app, acesso a notas pessoais nem abertura do microfone para testes.

| Critério do SPEC | Resultado | Evidência e pendência |
|---|---|---|
| 1. Mesma interface nos dois sistemas | Parcial | Painel e animações compartilhados. O menu, a janela sem foco e os seletores usam AppKit. Conferir desenho, cliques, tela cheia e reabertura no Mac. |
| 2. Ditado local, atalho e destino | Parcial | Motor Windows recompilado e testado em pasta isolada. Regras do Globo e da entrega passaram com alvos fictícios. Faltam Metal, permissão, tecla física, texto em português e foco entre aplicativos no Mac. Onde não for possível confirmar a inserção, copiar pelo histórico. |
| 3. Reunião somente após confirmação | Parcial | Testes distinguem uso próprio, externo, desconhecido, silêncio e falha. Falta conferir permissão negada, convite, captura simultânea, pausa e troca de dispositivo no Mac. Em saídas com vários fluxos o adaptador usa o primeiro. |
| 4. Backup nos dois sentidos | Parcial | Formato da fase 13 preservado. Perfis temporários, senha, áudio, cópia anterior e validação de atalhos exercitados. Falta a ida e volta entre computadores. Não restaurar em perfil pessoal para fazer o teste. |
| 5. Instalação pessoal | Parcial | ZIP verificado com código e instalador. O Mac deve compilar, testar, assinar localmente e instalar o .app. Ainda não há executável Apple verificado. |

## Comandos e resultados

No Windows, com o diretório de compilação fora do OneDrive. Integrações individuais passaram pela suíte padrão em série. Revisões independentes cobriram integrações nativas e instalação. Foram corrigidos o gesto Fn combinado, o estado após autorizar o início automático e o encerramento dos processos privados do Ollama. A correção por IA tem teste separado para que uma frase variável ou lenta não bloqueie a instalação.

```text
cargo fmt --check
saída 0
cargo clippy --release --locked --all-targets -- -D warnings
Finished `release` profile [optimized] target(s) in 12.20s
cargo test --release --locked -- --include-ignored --test-threads=1
test result: ok. 229 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 73.50s
test result: ok. 82 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 18.21s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.39s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.16s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
cargo build --release --locked
Finished `release` profile [optimized] target(s) in 0.55s
python -X utf8 native/test_engine.py <executável Windows de teste>
OK: sinal de prontidão e fim normal
OK: entrada vazia, truncada, excessiva ou inválida
OK: inferência de um segundo de silêncio e resposta em UTF-8
python -B -X utf8 scripts/test_setup_macos.py
Ran 3 tests in 0.008s
OK
```

O primeiro `cargo check --target aarch64-apple-darwin` parou em `failed to find tool "cc"` no aws-lc-sys. Para conferir os tipos do Rust e as dependências Apple, usei uma cópia temporária sem build.rs nem a dependência de compilação cc. Nela, usei os tipos pré-gerados de aws-lc-sys para esse destino e a opção de SQLite externo `LIBSQLITE3_SYS_USE_PKG_CONFIG=1`. Uma primeira chamada Windows herdou essa variável e falhou em `sqlite3.lib`. A rodada Windows acima foi repetida com SQLite embutido no ambiente normal.

```text
cargo clippy --offline --target aarch64-apple-darwin --all-targets (cópia temporária, sem linkedição) -- -D warnings
Finished `dev` profile [unoptimized + debuginfo] target(s) in 3.92s
rustc --edition=2024 --test (regras isoladas de atalhos, foco, coordenadas e seleção)
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
tree-sitter-objc
native/MacAudio.m OK
native/MacInput.m OK
native/MacWindow.m OK
```

A análise de sintaxe não compila Objective-C. O motor Apple, a integração com as Chaves do Mac, os processos privados, o carregamento do modelo e a assinatura ainda dependem de execução no destino. O instalador faz testes Rust, backup com perfil temporário, protocolo e inferência de silêncio. O relógio e o consumo no equipamento ainda não foram medidos.

## Pacote e checkpoint 13–14

O ZIP pessoal `RustWhisper-Mac-0.11.0.zip` foi gerado de `c2d4314` com os arquivos de compilação, testes, recursos e [guia](../../../MACOS.md). Conferidos os 171 arquivos após extração, os testes Python e a leitura de Cargo.lock no destino Apple. Sem histórico, gravações, credenciais ou modelos no ZIP. SHA-256 `1837B18E785308C48C6683A977298EAD7691EED5B687CA23C0DB3CFD0A779CDE`.

Conferidos os hashes do whisper.cpp b5907, Turbo Q5, Ollama para Mac e manifesto do Qwen3 4B. Extração de teste do Sherpa arm64 e conferência dos quatro componentes usados. Para avançar, seguir [o teste no Mac e a transferência de volta](../../../MACOS.md#primeiro-teste). A versão instalada no Windows foi preservada.
