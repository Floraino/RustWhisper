use anyhow::{Result, ensure};
use rusqlite::{Connection, params};
use rustwhisper::{engine, windows::Shortcut};

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Settings {
    pub shortcut: Shortcut,
    pub hold: bool,
    pub pos: [f32; 2],
    pub dark: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            shortcut: Shortcut::default(),
            hold: false,
            pos: [1., 1.],
            dark: true,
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
        let row = db
            .query_row(
                "SELECT shortcut,hold,x,y,dark FROM settings WHERE id=1",
                [],
                |r| {
                    Ok((
                        r.get::<_, u32>(0)?,
                        r.get(1)?,
                        [r.get(2)?, r.get(3)?],
                        r.get(4)?,
                    ))
                },
            )
            .optional()?;
        match row {
            None => Ok(Self::default()),
            Some((code, hold, pos, dark)) => Self {
                shortcut: Shortcut::from_code(code)?,
                hold,
                pos,
                dark,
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
            "INSERT OR REPLACE INTO settings (id,shortcut,hold,x,y,dark) VALUES (1,?1,?2,?3,?4,?5)",
            params![
                self.shortcut.code(),
                self.hold,
                self.pos[0],
                self.pos[1],
                self.dark
            ],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_shortcut_and_position_between_launches() -> Result<()> {
        let db = Connection::open_in_memory()?;
        assert_eq!(Settings::read(&db)?, Settings::default());
        let custom = Settings {
            shortcut: Shortcut::new(false, false, false, 0xA3)?,
            hold: true,
            pos: [0.25, 0.75],
            dark: false,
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
