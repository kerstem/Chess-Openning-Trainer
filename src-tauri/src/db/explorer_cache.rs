use rusqlite::{Connection, OptionalExtension, params};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn get_cached(
    conn: &Connection,
    fen: &str,
    params_hash: &str,
) -> Result<Option<String>, rusqlite::Error> {
    conn.query_row(
        "SELECT data FROM explorer_cache WHERE fen = ?1 AND params_hash = ?2",
        params![fen, params_hash],
        |row| row.get(0),
    )
    .optional()
}

pub fn save_cache(
    conn: &Connection,
    fen: &str,
    params_hash: &str,
    data: &str,
) -> Result<(), rusqlite::Error> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    conn.execute(
        "INSERT INTO explorer_cache (fen, params_hash, data, updated_at)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(fen, params_hash) DO UPDATE SET
            data = excluded.data,
            updated_at = excluded.updated_at",
        params![fen, params_hash, data, now],
    )?;
    Ok(())
}
