use crate::error::CoreResult;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Setting {
    pub key: String,
    /// JSON text. The UI parses it.
    pub value_json: String,
    /// `local`, or `imported_unconfirmed` until the user confirms a value that came from an import.
    pub trust: String,
    pub updated_at: String,
}

pub fn get(conn: &Connection, key: &str) -> CoreResult<Option<Setting>> {
    Ok(conn
        .query_row(
            "SELECT key, value_json, trust, updated_at FROM application_settings WHERE key = ?1",
            [key],
            |r| {
                Ok(Setting {
                    key: r.get(0)?,
                    value_json: r.get(1)?,
                    trust: r.get(2)?,
                    updated_at: r.get(3)?,
                })
            },
        )
        .optional()?)
}

pub fn upsert(
    conn: &Connection,
    key: &str,
    value_json: &str,
    trust: &str,
    now: &str,
) -> CoreResult<()> {
    conn.execute(
        "INSERT INTO application_settings (key, value_json, trust, updated_at) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, trust = excluded.trust, updated_at = excluded.updated_at",
        params![key, value_json, trust, now],
    )?;
    Ok(())
}

pub fn delete(conn: &Connection, key: &str) -> CoreResult<()> {
    conn.execute("DELETE FROM application_settings WHERE key = ?1", [key])?;
    Ok(())
}
