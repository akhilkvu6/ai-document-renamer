use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::Path;
use thiserror::Error;

/// Default token-based naming pattern approved in SPEC.md.
pub const DEFAULT_NAMING_PATTERN: &str = "{course_code} {module} {part} {title}";
pub const DEFAULT_OLLAMA_ENDPOINT: &str = "http://127.0.0.1:11434";
pub const DEFAULT_OCR_LANGUAGE: &str = "eng";
pub const DEFAULT_SPLIT_RATIO: f64 = 0.62;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
}

/// Persisted local application settings stored in SQLite.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub naming_pattern: String,
    pub ollama_endpoint: String,
    pub ollama_model: String,
    pub ocr_language: String,
    pub split_ratio: f64,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            naming_pattern: DEFAULT_NAMING_PATTERN.to_string(),
            ollama_endpoint: DEFAULT_OLLAMA_ENDPOINT.to_string(),
            ollama_model: String::new(),
            ocr_language: DEFAULT_OCR_LANGUAGE.to_string(),
            split_ratio: DEFAULT_SPLIT_RATIO,
        }
    }
}

/// Thin SQLite persistence wrapper for application configuration.
pub struct Database {
    conn: Connection,
}

impl Database {
    /// Opens (or creates) the SQLite database at `path` and ensures schema exists.
    pub fn open(path: &Path) -> Result<Self, StorageError> {
        let conn = Connection::open(path)?;
        let db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    /// Opens an in-memory SQLite database (used for isolated unit tests).
    pub fn open_in_memory() -> Result<Self, StorageError> {
        let conn = Connection::open_in_memory()?;
        let db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&self) -> Result<(), StorageError> {
        self.conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS settings (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                naming_pattern TEXT NOT NULL,
                ollama_endpoint TEXT NOT NULL,
                ollama_model TEXT NOT NULL,
                ocr_language TEXT NOT NULL,
                split_ratio REAL NOT NULL,
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            );
            ",
        )?;

        let defaults = AppSettings::default();
        self.conn.execute(
            "
            INSERT OR IGNORE INTO settings (
                id, naming_pattern, ollama_endpoint, ollama_model, ocr_language, split_ratio
            ) VALUES (1, ?1, ?2, ?3, ?4, ?5);
            ",
            params![
                defaults.naming_pattern,
                defaults.ollama_endpoint,
                defaults.ollama_model,
                defaults.ocr_language,
                defaults.split_ratio
            ],
        )?;

        Ok(())
    }

    pub fn get_settings(&self) -> Result<AppSettings, StorageError> {
        let settings = self.conn.query_row(
            "SELECT naming_pattern, ollama_endpoint, ollama_model, ocr_language, split_ratio
             FROM settings WHERE id = 1;",
            [],
            |row| {
                Ok(AppSettings {
                    naming_pattern: row.get(0)?,
                    ollama_endpoint: row.get(1)?,
                    ollama_model: row.get(2)?,
                    ocr_language: row.get(3)?,
                    split_ratio: row.get(4)?,
                })
            },
        )?;
        Ok(settings)
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<(), StorageError> {
        let clamped_ratio = settings.split_ratio.clamp(0.35, 0.78);
        self.conn.execute(
            "
            UPDATE settings
            SET naming_pattern = ?1,
                ollama_endpoint = ?2,
                ollama_model = ?3,
                ocr_language = ?4,
                split_ratio = ?5,
                updated_at = datetime('now')
            WHERE id = 1;
            ",
            params![
                settings.naming_pattern,
                settings.ollama_endpoint,
                settings.ollama_model,
                settings.ocr_language,
                clamped_ratio
            ],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initializes_default_settings_and_persists_updates() {
        let db = Database::open_in_memory().expect("in-memory db should open");
        let initial = db.get_settings().expect("defaults should load");
        assert_eq!(initial, AppSettings::default());

        let updated = AppSettings {
            naming_pattern: "{date} {title}".to_string(),
            ollama_endpoint: "http://127.0.0.1:11434".to_string(),
            ollama_model: "qwen2.5:1.5b".to_string(),
            ocr_language: "eng+mal".to_string(),
            split_ratio: 0.9, // Should clamp to 0.78
        };
        db.save_settings(&updated).expect("save should succeed");

        let reloaded = db.get_settings().expect("reloaded settings should load");
        assert_eq!(reloaded.naming_pattern, "{date} {title}");
        assert_eq!(reloaded.ollama_model, "qwen2.5:1.5b");
        assert_eq!(reloaded.ocr_language, "eng+mal");
        assert!((reloaded.split_ratio - 0.78).abs() < f64::EPSILON);
    }
}
