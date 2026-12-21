# 17 — Verificação do Nemotron no ditado

O Nemotron Streaming 3.5 Q5 foi integrado ao ditado do Windows. Em [Configurações → Voz](../../../README.md#modelos-e-gravações), é possível escolher Whisper ou Nemotron. A instalação com o modelo presente usa Nemotron por padrão até a primeira escolha explícita.

## Critérios do [SPEC](SPEC.md)

| Requisito | Evidência |
|---|---|
| Motor padrão e escolha persistente | O teste de configuração verificou o padrão com e sem runtime, a escolha explícita na base em memória e a compatibilidade com preferências antigas. |
| Prévia, finalização e descarte | O motor integrado recebeu fala sintética pt-BR em blocos e devolveu texto antes do fim. O cancelamento descartou a sessão e a seguinte começou limpa. Uma falha simulada na prévia acionou uma única transcrição do áudio completo com o Nemotron. |
| Arquivos, reuniões e privacidade | Os testes de arquivos e reuniões continuaram passando com Whisper. O controlador do ditado com Nemotron mantém áudio local mesmo se houver provedor salvo para Whisper. A revisão do código conferiu a troca de processos e o descarregamento por inatividade. |
| Áudio guardado e comparação | O teste com motores reais transcreveu o mesmo WAV sintético nos dois modelos. O teste em base isolada verificou o uso da gravação guardada e a preservação do texto e das preferências durante a comparação. |
| Windows e Mac | O teste Rust no Windows usou os dois motores locais. A checagem de código para Apple Silicon e os três testes do instalador passaram. A edição Mac continua com Whisper. |

A revisão independente apontou a ausência de um quadro de erro no carregamento do motor e avisos que ainda mostravam envio de áudio enquanto Nemotron estava selecionado. A ponte passou a sinalizar a falha. As telas e o controlador agora limitam a ativação de envio de áudio ao modo Whisper.

O ensaio da fase anterior tem medições de velocidade, precisão e memória com 12 amostras sintéticas. Os tempos são do processamento de áudio em arquivo e de blocos simulados. [Resultados e método](../../research/16-nemotron-vs-turbo.md).

## Verificação nativa

```text
python -B -X utf8 native/test_nemotron.py <ponte> <GGUF> <WAV sintético>
OK: sinal de prontidão e fim normal
OK: ordem inválida, tamanho, amplitude e EOF truncado
OK: prévia, descarte, final pt-BR, final vazio e comparação local

python -B -X utf8 native/test_engine.py
OK: sinal de prontidão e fim normal
OK: entrada vazia, truncada, excessiva ou inválida
OK: inferência de um segundo de silêncio e resposta em UTF-8
```

## Compilação e instalação

No Windows, `cargo fmt --check`, `cargo clippy --release --locked --all-targets -- -D warnings` e `cargo build --release --locked` passaram. A suíte com `--include-ignored --test-threads=1 --skip models::tests::tiny_download` passou com 382 testes. O teste de atualização da bolinha, executado em seguida, passou. Foram 383 testes Rust distintos. O teste de download do Whisper Tiny, que ficou sem resposta na fase anterior, foi omitido da suíte.

No Apple Silicon, o Clippy cruzado dos alvos Rust passou com a compilação dos arquivos Objective-C delegada ao instalador. O `test_setup_macos.py` passou com três testes. O ZIP extraído contém 200 arquivos e o manifesto resolve para 0.14.0. SHA-256 do ZIP `954833EFCD77FAF8BA9E5609516FAD8C7C26D8E928DB2F31283F809CDBB9DEBF`.

A versão 0.14.0 foi instalada no Windows em 21/12/2026. SHA-256 do executável instalado `94E0A64CC2893C7E71CD1D76BB083B7C46F357E9D3664420A4FFAB290E724EF7`. A versão 0.13.1 foi preservada e seu hash foi conferido. O modelo Nemotron instalado tem SHA-256 `86429E8C4F7FDCF9B3312269AD1CA6669478BA7805331C4AEA7A2E33E9910D65` e a ponte tem SHA-256 `C30B8A8EAAC8F47E0D18C8A255C1C4D9EEB8426E94CE88033B14C821DE3D8A7D`. Nenhum microfone físico ou conteúdo do perfil entrou nos testes.

O primeiro teste com o microfone físico deve incluir a prévia na bolinha, alternância entre os motores e colagem no Bloco de Notas. A checagem no Windows do código para Apple Silicon não valida a compilação ou o uso em um Mac físico.
