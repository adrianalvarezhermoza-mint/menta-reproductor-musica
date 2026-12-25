//! Lo que Menta recuerda: ♥ y canciones ya escuchadas. Todo en un archivo local.
use std::{collections::HashSet, env, fs, path::PathBuf};

use rusqlite::{Connection, Result, params};

use crate::Track;

pub struct Store(Connection);

/// `~/.local/share/menta/menta.db`
fn default_path() -> Option<PathBuf> {
    let data = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))?;
    Some(data.join("menta/menta.db"))
}

impl Store {
    pub fn open() -> std::result::Result<Store, String> {
        let path = default_path().ok_or("no encuentro tu carpeta personal")?;
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        Connection::open(&path)
            .and_then(Store::prepare)
            .map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Sin archivo: se olvida al cerrar. Para las pruebas.
    pub fn in_memory() -> Result<Store> {
        Store::prepare(Connection::open_in_memory()?)
    }

    fn prepare(db: Connection) -> Result<Store> {
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS likes (
                 id TEXT PRIMARY KEY, track TEXT NOT NULL,
                 added_at INTEGER NOT NULL DEFAULT (unixepoch()));
             CREATE TABLE IF NOT EXISTS heard (
                 id TEXT PRIMARY KEY, artist TEXT NOT NULL, title TEXT NOT NULL,
                 at INTEGER NOT NULL DEFAULT (unixepoch()));",
        )?;
        Ok(Store(db))
    }

    /// Las más recientes primero.
    pub fn likes(&self) -> Result<Vec<Track>> {
        let mut query = self
            .0
            .prepare("SELECT track FROM likes ORDER BY added_at DESC, rowid DESC")?;
        let rows = query.query_map([], |row| row.get::<_, String>(0))?;
        Ok(rows
            .flatten()
            .filter_map(|json| serde_json::from_str(&json).ok())
            .collect())
    }

    /// Pone o quita el ♥; devuelve si ha quedado puesto.
    pub fn toggle_like(&self, track: &Track) -> Result<bool> {
        if self
            .0
            .execute("DELETE FROM likes WHERE id = ?1", [&track.id])?
            > 0
        {
            return Ok(false);
        }
        let json = serde_json::to_string(track).unwrap_or_default();
        self.0.execute(
            "INSERT INTO likes (id, track) VALUES (?1, ?2)",
            params![track.id, json],
        )?;
        Ok(true)
    }

    pub fn mark_heard(&self, track: &Track) -> Result<()> {
        self.0.execute(
            "INSERT OR REPLACE INTO heard (id, artist, title) VALUES (?1, ?2, ?3)",
            params![track.id, track.artist, track.title],
        )?;
        Ok(())
    }

    /// Lo que ya no hay que recomendar: escuchado o con ♥.
    pub fn known(&self) -> Result<HashSet<String>> {
        let mut query = self
            .0
            .prepare("SELECT id FROM heard UNION SELECT id FROM likes")?;
        query.query_map([], |row| row.get(0))?.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(id: &str) -> Track {
        Track {
            id: id.into(),
            title: "T".into(),
            artist: "A".into(),
            ..Track::default()
        }
    }

    #[test]
    fn likes_toggle_and_keep_the_whole_track() {
        let store = Store::in_memory().unwrap();
        let (a, b) = (
            Track {
                plays: 7,
                ..track("a")
            },
            track("b"),
        );
        assert!(store.toggle_like(&a).unwrap());
        assert!(store.toggle_like(&b).unwrap());
        assert_eq!(store.likes().unwrap(), [b.clone(), a]);
        assert!(!store.toggle_like(&b).unwrap());
        assert_eq!(store.likes().unwrap().len(), 1);
    }

    #[test]
    fn known_is_heard_plus_liked() {
        let store = Store::in_memory().unwrap();
        store.mark_heard(&track("a")).unwrap();
        store.mark_heard(&track("a")).unwrap();
        store.toggle_like(&track("b")).unwrap();
        assert_eq!(
            store.known().unwrap(),
            HashSet::from(["a".into(), "b".into()])
        );
    }
}
