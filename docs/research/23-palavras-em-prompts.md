# Palavras mais usadas em pedidos a uma IA

2026-12-27. Base do Modo Dev em `src/dev/words.txt`.

## O que não existe pronto

Não encontrei uma lista publicada das mil palavras mais usadas em prompts, nem um conjunto aberto de pedidos de front-end em português. Por isso a contagem foi feita aqui.

## Fonte e contagem

- [WildChat-1M](https://huggingface.co/datasets/allenai/WildChat-1M), da Ai2, licença ODC-BY 1.0: conversas reais com o ChatGPT. Usada a parte marcada como português, pela API pública de consulta.
- 21.481 pedidos de 2.170 pessoas. Desses, 1.821 pedidos de 420 pessoas falam de programação, site ou aplicativo.
- A medida é o número de **pessoas** que usaram a palavra, para um usuário repetitivo não distorcer a lista. "Pessoa" é um identificador anônimo de endereço, então é aproximado.
- Conversas tóxicas ficaram fora. Só as contagens foram guardadas, nenhum texto.
- Formas da mesma palavra contam juntas: criar, crie, criando.

## Escolha das mil

A lista não é o topo cru da contagem. Ficaram fora palavras de ligação, como "de" e "que", e assuntos sem relação com pedir algo à IA. 959 entradas apareceram em pelo menos 5 pessoas. 41 apareceram menos e entraram pela utilidade, como modal, deploy e acessibilidade. A tela mostra essa diferença.

Limites: a contagem ignora acentos, e palavras escritas igual somam juntas. A amostra traz português de Portugal e provas escolares, e é anterior aos agentes de programação atuais.

## Melhores usos

Os exemplos e as orientações foram escritos para o aplicativo. As regras vêm dos guias oficiais:

- [OpenAI, guia do GPT-6](https://openai.com/index/practical-guide-building-gpt-6/): resultado desejado, contexto, limites, o que conta como pronto e uma entrega final curta com o que foi verificado.
- [Anthropic, boas práticas](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices): pedir a ação diretamente, porque "pode sugerir" tende a gerar só sugestões; explicar o motivo; usar exemplos.
