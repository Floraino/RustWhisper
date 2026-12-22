use crate::{
    cloud::Provider,
    engine,
    language::Language,
    models::{self, Model},
    platform::Shortcut,
    tone::Tones,
};
use anyhow::{Result, ensure};
use rusqlite::{Connection, params};
pub const IDLE: [u32; 5] = [1, 5, 15, 30, 0];

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Settings {
    pub shortcut: Shortcut,
    pub hold: bool,
    pub pos: [f32; 2],
    pub dark: bool,
    pub detect: bool,
    pub tones: Tones,
    pub model: Model,
    pub language: Language,
    pub nemotron: Option<bool>,
    pub idle: u32,
    pub retention: u32,
    pub provider: Option<Provider>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            shortcut: Shortcut::default(),
            hold: false,
            pos: [1., 1.],
            dark: true,
            detect: true,
            tones: Tones::default(),
            model: models::DEFAULT,
            language: Language::default(),
            nemotron: None,
            idle: 5,
            retention: 0,
            provider: None,
        }
    }
}

impl Settings {
    pub fn speech(self) -> engine::Speech {
        (self.model, self.language)
    }

    pub fn uses_nemotron(self) -> bool {
        self.uses_nemotron_if(engine::nemotron_available())
    }

    fn uses_nemotron_if(self, installed: bool) -> bool {
        cfg!(windows) && self.nemotron.unwrap_or(installed)
    }

    pub(crate) fn db() -> Result<Connection> {
        let root = engine::data_dir()?;
        std::fs::create_dir_all(&root)?;
        Ok(Connection::open(root.join("history.sqlite3"))?)
    }
    pub fn load() -> Result<Self> {
        Self::read(&Self::db()?)
    }
    pub fn save(self) -> Result<()> {
        self.write(&Self::db()?)
    }

    // Lista fechada para que uma preferência nova não viaje sem revisão.
    pub(crate) fn portable(self) -> Result<Vec<u8>> {
        self.checked()?;
        Ok(serde_json::to_vec(&(
            self.shortcut.code(),
            self.hold,
            self.pos,
            self.dark,
            self.idle,
        ))?)
    }

    pub(crate) fn with_portable(self, bytes: &[u8]) -> Result<Self> {
        let (code, hold, pos, dark, idle) = serde_json::from_slice(bytes)?;
        Self {
            shortcut: Shortcut::from_code(code)?,
            hold,
            pos,
            dark,
            idle,
            ..self
        }
        .checked()
    }

    pub(crate) fn read(db: &Connection) -> Result<Self> {
        use rusqlite::OptionalExtension;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS settings (
            id INTEGER PRIMARY KEY CHECK(id=1), shortcut INTEGER NOT NULL,
            hold INTEGER NOT NULL, x REAL NOT NULL, y REAL NOT NULL, dark INTEGER NOT NULL
        )",
        )?;
        if !db.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('settings') WHERE name='tones')",
            [],
            |r| r.get::<_, bool>(0),
        )? {
            db.execute_batch("ALTER TABLE settings ADD COLUMN tones TEXT NOT NULL DEFAULT ''")?;
        }
        if !db.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('settings') WHERE name='model')",
            [],
            |r| r.get::<_, bool>(0),
        )? {
            // A restauração já protege a migração com a transação do histórico.
            let tx = db
                .is_autocommit()
                .then(|| db.unchecked_transaction())
                .transpose()?;
            db.execute_batch(
                "ALTER TABLE settings ADD COLUMN model TEXT NOT NULL DEFAULT 'turbo-q5';
            ALTER TABLE settings ADD COLUMN idle INTEGER NOT NULL DEFAULT 5;
            ALTER TABLE settings ADD COLUMN retention INTEGER NOT NULL DEFAULT 0;
            ALTER TABLE settings ADD COLUMN provider TEXT NOT NULL DEFAULT '';",
            )?;
            if let Some(tx) = tx {
                tx.commit()?;
            }
        }
        if !db.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('settings') WHERE name='detect')",
            [],
            |r| r.get::<_, bool>(0),
        )? {
            db.execute_batch("ALTER TABLE settings ADD COLUMN detect INTEGER NOT NULL DEFAULT 1")?;
        }
        if !db.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('settings') WHERE name='nemotron')",
            [],
            |r| r.get::<_, bool>(0),
        )? {
            db.execute_batch(
                "ALTER TABLE settings ADD COLUMN nemotron INTEGER CHECK(nemotron IN (0,1))",
            )?;
        }
        if !db.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('settings') WHERE name='language')",
            [],
            |r| r.get::<_, bool>(0),
        )? {
            db.execute_batch(
                "ALTER TABLE settings ADD COLUMN language TEXT NOT NULL DEFAULT 'pt-BR'",
            )?;
        }
        // As permissões da versão antiga não valem para o modo econômico.
        if !db.table_exists(None, "text_policy")? {
            let tx = db
                .is_autocommit()
                .then(|| db.unchecked_transaction())
                .transpose()?;
            db.execute_batch(
                "CREATE TABLE text_policy (
                    id INTEGER PRIMARY KEY CHECK(id=1), route TEXT NOT NULL,
                    automatic INTEGER NOT NULL CHECK(automatic IN (0,1)), binding BLOB NOT NULL
                );
                UPDATE settings SET provider='';",
            )?;
            if let Some(tx) = tx {
                tx.commit()?;
            }
        }
        let row = db
            .query_row(
                "SELECT shortcut,hold,x,y,dark,tones,model,idle,retention,provider,detect,nemotron,language FROM settings WHERE id=1",
                [],
                |r| {
                    Ok((
                        r.get::<_, u32>(0)?,
                        r.get(1)?,
                        [r.get(2)?, r.get(3)?],
                        r.get(4)?,
                        Tones::decode(&r.get::<_, String>(5)?),
                        Model::from_id(&r.get::<_,String>(6)?).unwrap_or(models::DEFAULT),
                        r.get::<_,u32>(7).ok().filter(|n|IDLE.contains(n)).unwrap_or(5),
                        r.get::<_,u32>(8).ok().filter(|n|*n<=90).unwrap_or(0),
                        match r.get::<_,String>(9)?.as_str(){
                            "groq"=>Some(Provider::Groq),
                            "openai"=>Some(Provider::OpenAI),
                            _=>None
                        },
                        r.get::<_,i64>(10)?==1,
                        r.get::<_,Option<bool>>(11)?,
                        Language::from_tag(&r.get::<_, String>(12)?).unwrap_or_default(),
                    ))
                },
            )
            .optional()?;
        match row {
            None => Ok(Self::default()),
            Some((
                code,
                hold,
                pos,
                dark,
                tones,
                model,
                idle,
                retention,
                provider,
                detect,
                nemotron,
                language,
            )) => Self {
                shortcut: Shortcut::from_code(code)?,
                hold,
                pos,
                dark,
                tones,
                model,
                language,
                nemotron,
                idle,
                retention,
                provider,
                detect,
            }
            .checked(),
        }
    }
    fn checked(self) -> Result<Self> {
        ensure!(
            self.pos.iter().all(|v| (0.0..=1.0).contains(v)),
            "Posição inválida."
        );
        ensure!(
            IDLE.contains(&self.idle)
                && self.retention <= 90
                && self.provider != Some(Provider::OpenRouter),
            "Preferências de voz inválidas."
        );
        Ok(self)
    }
    pub(crate) fn write(self, db: &Connection) -> Result<()> {
        self.checked()?;
        db.execute(
            "INSERT OR REPLACE INTO settings (id,shortcut,hold,x,y,dark,tones,model,idle,retention,provider,detect,nemotron,language) VALUES (1,?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
            params![
                self.shortcut.code(),
                self.hold,
                self.pos[0],
                self.pos[1],
                self.dark,self.tones.encode(),self.model.id,self.idle,self.retention,match self.provider{Some(Provider::Groq)=>"groq",Some(Provider::OpenAI)=>"openai",_=>""},self.detect,self.nemotron,self.language.tag
            ],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tone::Tone;

    fn custom_tones() -> Tones {
        let mut tones = Tones::default();
        tones.set(0, Tone::Original);
        tones
    }

    #[test]
    fn dictation_engine_defaults_to_nemotron_only_when_available_and_keeps_explicit_whisper()
    -> Result<()> {
        let db = Connection::open_in_memory()?;
        let mut settings = Settings::read(&db)?;
        assert!(!settings.uses_nemotron_if(false));
        assert_eq!(settings.uses_nemotron_if(true), cfg!(windows));
        let model = settings.model;
        settings.nemotron = Some(false);
        settings.write(&db)?;
        let saved = Settings::read(&db)?;
        assert!(!saved.uses_nemotron_if(true));
        assert_eq!(saved.model, model);
        assert_eq!(
            saved.with_portable(&settings.portable()?)?.nemotron,
            Some(false)
        );
        Ok(())
    }

    #[test]
    fn upgrade_keeps_preferences_but_stops_old_correction_and_audio_upload_once() -> Result<()> {
        let db = Connection::open_in_memory()?;
        db.execute_batch("CREATE TABLE settings(id INTEGER PRIMARY KEY,shortcut INTEGER,hold INTEGER,x REAL,y REAL,dark INTEGER,correct INTEGER,model TEXT,idle INTEGER,retention INTEGER,provider TEXT,detect INTEGER)")?;
        db.execute(
            "INSERT INTO settings VALUES(1,?1,1,1,0,0,1,'tiny',15,14,'groq',0)",
            [Shortcut::default().code()],
        )?;
        let mut cfg = Settings::read(&db)?;
        assert_eq!(cfg.provider, None);
        assert!(cfg.hold && !cfg.dark && !cfg.detect);
        assert_eq!((cfg.model.id, cfg.idle, cfg.retention), ("tiny", 15, 14));
        cfg.tones.set(2, Tone::Formal);
        cfg.write(&db)?;
        assert_eq!(Settings::read(&db)?, cfg);
        Ok(())
    }

    #[test]
    fn phase_13_shortcuts_keep_their_wire_format() -> Result<()> {
        let here = Settings::default();
        let special = here.with_portable(b"[10682368,true,[1,1],true,5]")?;
        assert_eq!(special.shortcut.code(), 0xa3 << 16);
        #[cfg(target_os = "macos")]
        assert_eq!(special.shortcut, Shortcut::default());
        let combo = here.with_portable(b"[7864323,false,[1,1],true,5]")?;
        assert_eq!(combo.shortcut, Shortcut::new(true, true, false, 0x78)?);
        assert!(here.with_portable(b"[10682369,true,[1,1],true,5]").is_err());
        Ok(())
    }

    #[test]
    fn only_portable_choices_cross_devices() -> Result<()> {
        let source = Settings {
            hold: true,
            pos: [0.2, 0.7],
            dark: false,
            shortcut: Shortcut::new(false, false, false, 0xA3)?,
            idle: 30,
            tones: custom_tones(),
            detect: true,
            model: Model::from_id("tiny").unwrap(),
            language: Language::from_tag("en-US").unwrap(),
            nemotron: Some(true),
            retention: 14,
            provider: Some(Provider::Groq),
        };
        let here = Settings {
            detect: false,
            ..Settings::default()
        };
        let restored = here.with_portable(&source.portable()?)?;
        assert_eq!(
            restored,
            Settings {
                hold: true,
                pos: [0.2, 0.7],
                dark: false,
                shortcut: source.shortcut,
                idle: 30,
                ..here
            }
        );
        for bad in [
            r#"[0,false,[1,1],false,5]"#,
            r#"[10682368,true,[2,0],true,5]"#,
            r#"[10682368,true,[1,0],true,5,"groq"]"#,
            r#"[10682368,true,[1,0],true,60]"#,
        ] {
            assert!(here.with_portable(bad.as_bytes()).is_err());
        }
        Ok(())
    }

    #[test]
    fn voice_choices_are_private_until_enabled_and_validate_on_read() -> Result<()> {
        let db = Connection::open_in_memory()?;
        let default = Settings::read(&db)?;
        assert_eq!(default.model.id, "turbo-q5");
        assert_eq!(
            (default.idle, default.retention, default.provider),
            (5, 0, None)
        );
        let enabled = Settings {
            model: Model::from_id("tiny").unwrap(),
            language: Language::from_tag("en-US").unwrap(),
            idle: 0,
            retention: 90,
            provider: Some(Provider::Groq),
            ..default
        };
        enabled.write(&db)?;
        assert_eq!(Settings::read(&db)?, enabled);
        for bad in [
            Settings {
                retention: 91,
                ..enabled
            },
            Settings {
                idle: 59,
                ..enabled
            },
            Settings {
                provider: Some(Provider::OpenRouter),
                ..enabled
            },
        ] {
            assert!(bad.write(&db).is_err());
        }
        db.execute(
            "UPDATE settings SET provider='other',retention=200,model='missing',idle=2,language='xx'",
            [],
        )?;
        assert_eq!(Settings::read(&db)?, default);
        Ok(())
    }

    #[test]
    fn older_settings_keep_theme_and_start_with_default_tones() -> Result<()> {
        let db = Connection::open_in_memory()?;
        db.execute_batch("CREATE TABLE settings(id INTEGER PRIMARY KEY,shortcut INTEGER,hold INTEGER,x REAL,y REAL,dark INTEGER)")?;
        db.execute(
            "INSERT INTO settings VALUES (1,?1,1,0,1,0)",
            [Shortcut::default().code()],
        )?;
        let mut prefs = Settings::read(&db)?;
        assert!(prefs.hold && !prefs.dark && prefs.tones == Tones::default());
        assert_eq!((prefs.retention, prefs.provider), (0, None));
        assert_eq!(prefs.language, Language::default());
        assert!(prefs.detect);
        prefs.detect = false;
        prefs.tones = custom_tones();
        prefs.write(&db)?;
        assert_eq!(Settings::read(&db)?.tones, custom_tones());
        assert!(!Settings::read(&db)?.detect);
        Ok(())
    }

    #[test]
    fn keeps_shortcut_and_position_between_launches() -> Result<()> {
        let db = Connection::open_in_memory()?;
        assert_eq!(Settings::read(&db)?, Settings::default());
        let custom = Settings {
            shortcut: Shortcut::new(false, false, false, 0xA3)?,
            hold: true,
            pos: [0.25, 0.75],
            dark: false,
            tones: custom_tones(),
            ..Default::default()
        };
        custom.write(&db)?;
        assert_eq!(Settings::read(&db)?, custom);
        let broken = Settings {
            pos: [1.01, 0.0],
            ..custom
        };
        assert!(broken.write(&db).is_err());
        assert_eq!(Settings::read(&db)?, custom);
        Ok(())
    }
}
