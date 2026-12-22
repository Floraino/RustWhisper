# Execução

1. `src/language.rs`, `src/settings.rs`: lista fechada e persistência, com testes.
2. `native/engine.cpp`, `native/nemotron.cpp`: argumento opcional de idioma.
3. `src/engine.rs`, `src/engine/nemotron.rs`, `src/controller*`: idioma junto do modelo, com teste da troca durante a fala.
4. `src/cloud.rs`, `src/controller/processing.rs`: código enviado e bloqueio da revisão, com testes antes do código.
5. `src/ui/catalog.rs`: seletor. Conferir na tela.
6. Testar os dois motores em todos os idiomas aceitos, com voz sintética em português e inglês. Gerar a versão 0.17.0, o instalador e os guias.
