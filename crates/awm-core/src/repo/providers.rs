use crate::error::CoreResult;
use rusqlite::Connection;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Provider {
    pub id: String,
    pub name: String,
    pub supported_domains: Vec<String>,
    pub is_builtin: bool,
}

pub fn list(conn: &Connection) -> CoreResult<Vec<Provider>> {
    let mut stmt =
        conn.prepare("SELECT id, name, supported_domains, is_builtin FROM providers ORDER BY is_builtin DESC, name")?;
    let rows = stmt.query_map([], |r| {
        let domains: String = r.get(2)?;
        Ok(Provider {
            id: r.get(0)?,
            name: r.get(1)?,
            // The column is CHECKed as valid JSON; an unexpected shape degrades to "no domains".
            supported_domains: serde_json::from_str(&domains).unwrap_or_default(),
            is_builtin: r.get::<_, i64>(3)? == 1,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}
