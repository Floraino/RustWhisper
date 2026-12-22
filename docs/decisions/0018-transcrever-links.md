# 0018 — Transcrição local de mídia por link

Em 21/12/2026, Pedro escolheu incluir links diretos HTTPS e vídeos públicos individuais do YouTube em Notas, um por vez, até duas horas e 500 MB. De um link, guardar apenas título e transcrição com horários. A mídia é temporária e a URL completa não é gravada.

O [OpenWhispr](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/src/components/notes/UploadAudioView.tsx#L980-L1078) separa andamento do download e da transcrição. O [download de referência](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/src/helpers/urlAudioDownloader.js) valida URLs e usa um auxiliar no caso do YouTube. Reaproveitar a fila local e a gravação de notas da fase 16. O download é a única operação de rede e a transcrição continua no Whisper do dispositivo.
