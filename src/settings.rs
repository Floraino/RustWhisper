use anyhow::{Result, ensure};
use rusqlite::{Connection, params};
use rustwhisper::{engine, windows::Shortcut};

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Settings {
    pub shortcut: Shortcut,
    pub hold: bool,
    pub pos: [f32; 2],
    pub dark: bool,
    pub correct: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            shortcut: Shortcut::default(),
            hold: false,
            pos: [1., 1.],
            dark: true,
            correct: false,
        }
    }
}

impl Settings {
    fn db() -> Result<Connection> {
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

    fn read(db: &Connection) -> Result<Self> {
        use rusqlite::OptionalExtension;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS settings (
            id INTEGER PRIMARY KEY CHECK(id=1), shortcut INTEGER NOT NULL,
            hold INTEGER NOT NULL, x REAL NOT NULL, y REAL NOT NULL, dark INTEGER NOT NULL
        )",
        )?;
        if !db.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('settings') WHERE name='correct')",
            [],
            |r| r.get::<_, bool>(0),
        )? {
            db.execute_batch("ALTER TABLE settings ADD COLUMN correct INTEGER NOT NULL DEFAULT 0")?;
        }
        let row = db
            .query_row(
                "SELECT shortcut,hold,x,y,dark,correct FROM settings WHERE id=1",
                [],
                |r| {
                    Ok((
                        r.get::<_, u32>(0)?,
                        r.get(1)?,
                        [r.get(2)?, r.get(3)?],
                        r.get(4)?,
                        r.get::<_, i64>(5)? == 1,
                    ))
                },
            )
            .optional()?;
        match row {
            None => Ok(Self::default()),
            Some((code, hold, pos, dark, correct)) => Self {
                shortcut: Shortcut::from_code(code)?,
                hold,
                pos,
                dark,
                correct,
            }
            .checked(),
        }
    }
    fn checked(self) -> Result<Self> {
        ensure!(
            self.pos.iter().all(|v| (0.0..=1.0).contains(v)),
            "Posição inválida."
        );
        Ok(self)
    }
    fn write(self, db: &Connection) -> Result<()> {
        self.checked()?;
        db.execute(
            "INSERT OR REPLACE INTO settings (id,shortcut,hold,x,y,dark,correct) VALUES (1,?1,?2,?3,?4,?5,?6)",
            params![
                self.shortcut.code(),
                self.hold,
                self.pos[0],
                self.pos[1],
                self.dark,self.correct
            ],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn older_settings_keep_theme_and_leave_correction_disabled() -> Result<()> {
        let db = Connection::open_in_memory()?;
        db.execute_batch("CREATE TABLE settings(id INTEGER PRIMARY KEY,shortcut INTEGER,hold INTEGER,x REAL,y REAL,dark INTEGER)")?;
        db.execute(
            "INSERT INTO settings VALUES (1,?1,1,0,1,0)",
            [Shortcut::default().code()],
        )?;
        let mut prefs = Settings::read(&db)?;
        assert!(prefs.hold && !prefs.dark && !prefs.correct);
        prefs.correct = true;
        prefs.write(&db)?;
        assert!(Settings::read(&db)?.correct);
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
            correct: true,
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
