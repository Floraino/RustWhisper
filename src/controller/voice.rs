use super::*;
use rustwhisper::{cloud::Provider, language::Language, models::Model, recordings};

use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Default)]
pub struct Cancel(pub Arc<AtomicBool>);

impl Drop for Cancel {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

pub enum Final {
    Local(Vec<f32>, Option<Vec<u8>>),
    Cloud(Provider, Vec<u8>),
}

pub fn finish(cfg: Settings, samples: Vec<f32>) -> Result<Final> {
    engine::validate(&samples)?;
    Ok(match cfg.provider {
        Some(Provider::OpenRouter) => anyhow::bail!("Este serviço não transcreve áudio."),
        Some(provider) => Final::Cloud(provider, recordings::encode(&samples)?),
        None => {
            let wav = (cfg.retention > 0)
                .then(|| recordings::encode(&samples))
                .transpose()?;
            Final::Local(samples, wav)
        }
    })
}

pub enum Voice {
    Model(Model),
    Language(Language),
    Dictation(bool),
    Remove(Model),
    Idle(u32),
    Provider(Option<Provider>),
    Retention(u32, bool),
    Play(i64),
    Stop,
    Compare(i64, CompareModel, Sender<Result<String>>, Arc<AtomicBool>),
    Replace(i64, String),
}

#[derive(Clone, Copy, PartialEq)]
pub enum CompareModel {
    Whisper(Model),
    Nemotron,
}

impl CompareModel {
    pub fn name(self) -> &'static str {
        match self {
            Self::Whisper(model) => model.name,
            Self::Nemotron => "Nemotron Streaming 3.5 Q5",
        }
    }

    pub fn installed(self) -> bool {
        match self {
            Self::Whisper(model) => model.installed(),
            Self::Nemotron => engine::nemotron_available(),
        }
    }
}

impl Voice {
    pub(super) fn apply(
        self,
        live: &mut Live,
        history: &History,
        player: &mut recordings::Player,
        engine: &Sender<Request>,
    ) -> Result<bool> {
        let mut cfg = live.settings;
        let mut purge = false;
        match self {
            Self::Stop => {
                player.stop();
                live.playing = None;
                return Ok(false);
            }
            Self::Play(id) => {
                player.stop();
                if live.playing.take() != Some(id) {
                    let wav = history.recording(id).context("Gravação indisponível.")?;
                    player.play(wav)?;
                    live.playing = Some(id);
                }
                return Ok(false);
            }
            Self::Compare(id, model, reply, flag) => {
                if flag.load(Ordering::Relaxed) {
                    return Ok(false);
                }
                let result = history
                    .recording(id)
                    .and_then(|wav| recordings::decode(&wav));
                match result {
                    Ok(samples) => {
                        let request = match model {
                            CompareModel::Whisper(model) => {
                                let hints = vocabulary::hints(&history.rules()?);
                                Request::Compare((model, cfg.language), samples, hints, reply, flag)
                            }
                            CompareModel::Nemotron => {
                                Request::CompareNemotron(samples, reply, flag)
                            }
                        };
                        engine
                            .send(request)
                            .map_err(|_| anyhow::anyhow!("Motor indisponível."))?;
                    }
                    Err(_) => {
                        let _ = reply
                            .send(Err(anyhow::anyhow!("A gravação não está mais disponível.")));
                    }
                }
                return Ok(false);
            }
            Self::Replace(id, text) => {
                history.replace(id, &text, &text)?;
                return Ok(true);
            }
            Self::Model(model) => {
                anyhow::ensure!(model.installed(), "Baixe este modelo primeiro.");
                cfg.model = model;
            }
            Self::Language(language) => cfg.language = language,
            Self::Dictation(nemotron) => {
                anyhow::ensure!(
                    !nemotron || engine::nemotron_available(),
                    "Instale o Nemotron antes de escolher este motor."
                );
                cfg.nemotron = Some(nemotron);
            }
            Self::Remove(model) => {
                model.remove(cfg.model)?;
                return Ok(false);
            }
            Self::Idle(minutes) => cfg.idle = minutes,
            Self::Retention(days, erase) => {
                cfg.retention = days;
                purge = erase && days == 0;
            }
            Self::Provider(option) => {
                if let Some(p) = option {
                    anyhow::ensure!(
                        !cfg.uses_nemotron(),
                        "Selecione Whisper em Voz antes de ativar o envio de áudio."
                    );
                    anyhow::ensure!(
                        p != Provider::OpenRouter && p.has_key()?,
                        "Salve a chave antes de ativar."
                    );
                    rustwhisper::cloud::Route::disable_automatic()?;
                }
                cfg.provider = option;
            }
        }
        cfg.save()
            .context("Não consegui salvar a preferência de voz.")?;
        let configure = live.settings.speech() != cfg.speech() || live.settings.idle != cfg.idle;
        let switched = live.settings.uses_nemotron() != cfg.uses_nemotron();
        live.settings = cfg;
        if switched {
            engine
                .send(Request::DropModels)
                .map_err(|_| anyhow::anyhow!("Reabra o aplicativo para trocar o modelo."))?;
        }
        if configure {
            engine
                .send(Request::Configure(cfg.speech(), cfg.idle))
                .map_err(|_| anyhow::anyhow!("Reabra o aplicativo para trocar o modelo."))?;
        }
        if purge {
            player.stop();
            live.playing = None;
            history
                .clear_recordings()
                .context("Desativei a gravação, mas não consegui apagar os áudios.")?;
        }
        Ok(purge)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closing_a_comparison_drops_the_job_without_changing_the_entry() -> Result<()> {
        let mut h = History::open(std::path::Path::new(":memory:"))?;
        let wav = recordings::encode(&[0.2; 16000])?;
        h.save_with_audio("primeira", "Primeira", 1000, Some((&wav, 7)))?;
        let entry = h.recent()?[0].id;
        let totals = h.totals()?;
        let mut live = Live::default();
        live.settings.provider = Some(Provider::OpenAI);
        let mut player = recordings::Player::default();
        let (engine, rx) = mpsc::channel();
        let (reply, _) = mpsc::channel();
        let cancel = Cancel::default();
        let action = Voice::Compare(
            entry,
            CompareModel::Whisper(rustwhisper::models::MODELS[0]),
            reply,
            cancel.0.clone(),
        );
        assert!(!action.apply(&mut live, &h, &mut player, &engine)?);
        let Request::Compare((model, _), _, _, _, flag) = rx.try_recv()? else {
            panic!()
        };
        assert_eq!(model.id, "tiny");
        drop(cancel);
        assert!(flag.load(Ordering::Relaxed));
        assert_eq!(h.recent()?[0].text, "Primeira");
        assert!(Voice::Replace(entry, "Segunda leitura".into()).apply(
            &mut live,
            &h,
            &mut player,
            &engine
        )?);
        assert_eq!(h.recent()?[0].text, "Segunda leitura");
        assert_eq!(h.totals()?, totals);
        assert!(rx.try_recv().is_err());
        Ok(())
    }

    #[test]
    fn nemotron_comparison_reuses_saved_audio_without_changing_preferences() -> Result<()> {
        let mut history = History::open(std::path::Path::new(":memory:"))?;
        let wav = recordings::encode(&[0.25; 16_000])?;
        history.save_with_audio("frase teste", "Frase teste.", 1000, Some((&wav, 7)))?;
        let id = history.recent()?[0].id;
        let mut live = Live::default();
        live.settings.nemotron = Some(false);
        let settings = live.settings;
        let (engine, requested) = mpsc::channel();
        let (reply, _result) = mpsc::channel();
        let cancel = Cancel::default();
        Voice::Compare(id, CompareModel::Nemotron, reply, cancel.0.clone()).apply(
            &mut live,
            &history,
            &mut recordings::Player::default(),
            &engine,
        )?;
        let Request::CompareNemotron(samples, _, flag) = requested.try_recv()? else {
            anyhow::bail!("A comparação usou outro motor.");
        };
        assert_eq!(samples, vec![0.25; 16_000]);
        assert!(Arc::ptr_eq(&cancel.0, &flag));
        assert_eq!(live.settings, settings);
        assert_eq!(history.recent()?[0].text, "Frase teste.");
        Ok(())
    }

    #[test]
    fn only_explicit_cloud_selection_prepares_an_upload() -> Result<()> {
        let mut cfg = Settings::default();
        let samples = vec![0.1; 16000];
        assert!(matches!(
            finish(cfg, samples.clone())?,
            Final::Local(_, None)
        ));
        cfg.retention = 7;
        let Final::Local(_, Some(wav)) = finish(cfg, samples.clone())? else {
            panic!()
        };
        assert_eq!(recordings::decode(&wav)?.len(), 16000);
        cfg.retention = 0;
        cfg.provider = Some(Provider::Groq);
        assert!(matches!(
            finish(cfg, samples.clone())?,
            Final::Cloud(Provider::Groq, _)
        ));
        assert!(finish(cfg, vec![0.; 16000]).is_err());
        cfg.provider = Some(Provider::OpenRouter);
        assert!(finish(cfg, samples).is_err());
        Ok(())
    }
}
