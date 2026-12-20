use crate::models::{NewRepertoire, Repertoire};
use rusqlite::{Connection, OptionalExtension, params};

/// Получить все репертуары пользователя
pub fn get_user_repertoires(
    conn: &Connection,
    user_id: i64,
) -> Result<Vec<Repertoire>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, user_id, name, color, time_control, rating_min, rating_max, min_frequency, created_at 
         FROM repertoires WHERE user_id = ?1 ORDER BY id"
    )?;

    let repertoires = stmt
        .query_map(params![user_id], |row| {
            Ok(Repertoire {
                id: row.get(0)?,
                user_id: row.get(1)?,
                name: row.get(2)?,
                color: row.get(3)?,
                time_control: row.get(4)?,
                rating_min: row.get(5)?,
                rating_max: row.get(6)?,
                min_frequency: row.get(7)?,
                created_at: row.get(8)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(repertoires)
}

/// Создать новый репертуар
pub fn create_repertoire(
    conn: &Connection,
    new_rep: &NewRepertoire,
) -> Result<Repertoire, rusqlite::Error> {
    conn.execute(
        "INSERT INTO repertoires (user_id, name, color, time_control, rating_min, rating_max, min_frequency) 
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            new_rep.user_id,
            new_rep.name,
            new_rep.color,
            new_rep.time_control,
            new_rep.rating_min.unwrap_or(1000),
            new_rep.rating_max.unwrap_or(2500),
            new_rep.min_frequency.unwrap_or(0.01),
        ],
    )?;

    let rep_id = conn.last_insert_rowid();
    get_repertoire_by_id(conn, rep_id)?.ok_or_else(|| rusqlite::Error::QueryReturnedNoRows)
}

/// Получить репертуар по ID
pub fn get_repertoire_by_id(
    conn: &Connection,
    rep_id: i64,
) -> Result<Option<Repertoire>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, user_id, name, color, time_control, rating_min, rating_max, min_frequency, created_at 
         FROM repertoires WHERE id = ?1"
    )?;

    let rep = stmt
        .query_row(params![rep_id], |row| {
            Ok(Repertoire {
                id: row.get(0)?,
                user_id: row.get(1)?,
                name: row.get(2)?,
                color: row.get(3)?,
                time_control: row.get(4)?,
                rating_min: row.get(5)?,
                rating_max: row.get(6)?,
                min_frequency: row.get(7)?,
                created_at: row.get(8)?,
            })
        })
        .optional()?;

    Ok(rep)
}

/// Удалить репертуар
pub fn delete_repertoire(conn: &Connection, rep_id: i64) -> Result<(), rusqlite::Error> {
    conn.execute("DELETE FROM repertoires WHERE id = ?1", params![rep_id])?;
    Ok(())
}
