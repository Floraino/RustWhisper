# ADR 0021 — Idioma da fala

Em 2026-12-22 Pedro pediu que o RustWhisper transcreva vários idiomas.

- Um só idioma da fala vale para ditado, notas, arquivos, links, reuniões e pergunta por voz. O início continua em português do Brasil, para ninguém notar mudança ao atualizar.
- **Detectar automaticamente** é uma opção, não o padrão. Falas curtas e prévias dão pouco contexto e podem errar o idioma.
- A lista traz só idiomas que o Nemotron instalado declara, que o Whisper também aceita e cujas letras a fonte do aplicativo desenha. Árabe, hindi, japonês, coreano e chinês ficam fora até haver fonte, direção de escrita e contagem de palavras adequadas.
- O motor recebe o idioma ao iniciar. Trocar o idioma recarrega o motor. Sem o argumento, os motores continuam em português, então um motor antigo segue funcionando nesse idioma.
- O tom por aplicativo só atua em português do Brasil. A conferência que protege números, datas e negações foi escrita para esse idioma. Nos outros, nenhum texto é enviado para revisão.
- A interface e as respostas da IA continuam em português.
