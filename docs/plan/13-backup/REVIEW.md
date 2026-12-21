# Revisão da fase 13 — Backup e restauração

Versão 0.10.0 para Windows 11, código `099bf04`. [Escopo da fase](SPEC.md), [decisões](../../decisions/0013-backup-portatil.md) e [roteiro de uso](../../../README.md#backup-e-restauração). Na conferência do [OpenWhispr](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/src/hooks/useCloudBackupActive.ts#L7-L13) o HEAD remoto correspondia a `34ff0ff1`. Os arquivos portáteis deste recurso são do RustWhisper.

## Aceite

| Item | Resultado observado |
|---|---|
| 1. Arquivo único com senha | Criação, leitura até o final, arquivo truncado, dados extras, alteração, senha errada, falha de escrita e tentativa de sobrescrita cobertos em testes. O aplicativo verifica a cópia temporária protegida antes de publicá-la com o nome escolhido. |
| 2. Conteúdo e preferências | Testes cobrem as 16 tabelas e as preferências permitidas. Reabri um segundo banco fictício e conferi originais, totais após exclusão, pastas, notas, chat arquivado e fontes, dicionário, reunião, nomes, perguntas, modelo e tarefa marcada. Provedor e retenção do primeiro perfil não foram ativados no segundo. |
| 3. Áudio opcional | Verificados os dois modos, expiração absoluta e exclusão de gravações vencidas durante a leitura e a gravação. O teste de integração usou o custo de senha da distribuição, um trecho sintético de 20 s e dois bancos em diretório temporário. |
| 4. Troca protegida | A prévia não alterou o perfil. Arquivo trocado ou dados modificados por outra conexão invalidaram a confirmação. Falha ao criar a cópia e erro simulado ao gravar as preferências preservaram o histórico. O teste de recuperação reabriu o perfil e restaurou a cópia automática, inclusive o áudio anterior. |
| 5. Integração | Uma prévia gerada a partir de dados fictícios passou pelos controles do egui em tema claro com 392 px e escuro com 672 px de largura útil. Sem confirmação, clicar em substituir não emitiu a ação. Cancelar descartou a prévia. A troca de aba por teclado limpou senha e áudio. Testes cobrem os bloqueios durante captura e análise e a decisão de ignorar o atalho em diálogo do próprio aplicativo. |

## Revisão e limites

- A primeira tentativa de restaurar com preferências ainda não inicializadas expôs uma transação dentro da outra. A migração passou a reutilizar a transação ativa. Um teste do cofre de credenciais do Windows falhou numa rodada concorrente. Passou isolado e ao executar os testes em série. Não determinei a causa dessa falha intermitente.
- A revisão independente encontrou segundos inválidos para SQLite, identificadores sem espaço para o próximo registro e transcrições com excesso de linhas. Os três casos entraram nos testes. Outra revisão identificou consultas concorrentes da tela durante a gravação, operações pendentes, atalho no seletor e controles antigos após restaurar. A tela de progresso evita consultar o histórico e o encerramento libera o atalho e a janela flutuante.
- O limite de 512 MiB conta textos e uma reserva de 256 bytes por registro. Cada campo de texto admite até 64 MiB, cada reunião até 250 mil falas. O arquivo guarda cada áudio selecionado mesmo depois que a cópia no banco expirar. A cópia automática anterior inclui os áudios válidos e usa a mesma senha da restauração. O banco de uso diário continua local sem senha própria.
- O teste usou dois perfis fictícios no mesmo computador. O seletor nativo, o atalho físico, o leitor de tela e a transferência entre máquinas ainda precisam de conferência manual. Nenhum backup do perfil pessoal foi criado ou restaurado.

## Verificação e instalação

Em 21/12/2026 passaram `cargo fmt --check`, `git diff --check`, `cargo clippy --release --locked --all-targets -- -D warnings` e `cargo build --release --locked`. Resultado de `cargo test --release --locked -- --include-ignored --test-threads=1` e `python -X utf8 native/test_engine.py` no Windows.

```text
test result: ok. 222 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 75.18s
test result: ok. 82 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.26s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.40s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
OK: sinal de prontidão e fim normal
OK: entrada vazia, truncada, excessiva ou inválida
```

Total de 308 testes Rust e duas verificações nativas. As três entregas isoladas foram comparadas com os respectivos commits e as cópias de trabalho foram removidas. A sessão aberta foi preservada. Usar **Sair** na bandeja e reabrir o aplicativo para iniciar a nova versão. Conferência SHA-256 dos executáveis em `%LOCALAPPDATA%\RustWhisper` após a instalação.

| Arquivo | Bytes | SHA-256 |
|---|---:|---|
| RustWhisper.exe (0.10.0) | 16.835.072 | `18A7C8A2AD35EA3FF45A9F6337E4671613124C4126938B952FD53AEF41B1D3DE` |
| RustWhisper-0.9.0.exe | 16.172.032 | `E585896E2F6D0C88B3C715CDA2C69D61EE7CAAF7CFCC6B680D276E21524D1F58` |
