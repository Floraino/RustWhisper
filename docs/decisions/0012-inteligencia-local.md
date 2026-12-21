# 0012 — Atribuição de falas limitada à reunião

Pedro aprovou em 21/12/2026 o download dos modelos locais e o uso temporário do áudio para separar vozes. A atribuição identifica uma voz dentro da reunião. A pessoa corrige, nomeia ou une os rótulos. Não manter características de voz no histórico. O texto original e as anotações continuam disponíveis. As gravações que o usuário decidir conservar seguem o prazo da fase 11.

Oferecer resumo estruturado em português a pedido, com Qwen local e formatos editáveis. A pergunta dentro da reunião consulta apenas o material dessa reunião e tem referências navegáveis. Sem envio externo implícito. O chat geral mantém o ADR 0010.

Referências do [motor de identificação](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/src/helpers/diarization.js), da [edição de pessoas](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/src/components/notes/MeetingSpeakerControls.tsx) e dos [modelos de resumo](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/src/helpers/builtinActions.js).
