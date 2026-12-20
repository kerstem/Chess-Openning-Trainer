// src-tauri/src/db/users.rs

use crate::models::{NewUser, User};
use rusqlite::{Connection, OptionalExtension, params};

pub fn get_all_users(conn: &Connection) -> Result<Vec<User>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, name, lichess_username, lichess_token, created_at FROM users ORDER BY id",
    )?;

    let users = stmt
        .query_map([], |row| {
            Ok(User {
                id: row.get(0)?,
                name: row.get(1)?,
                lichess_username: row.get(2)?,
                lichess_token: row.get(3)?,
                created_at: row.get(4)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(users)
}

pub fn get_user_by_id(conn: &Connection, user_id: i64) -> Result<Option<User>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, name, lichess_username, lichess_token, created_at FROM users WHERE id = ?1",
    )?;

    let user = stmt
        .query_row(params![user_id], |row| {
            Ok(User {
                id: row.get(0)?,
                name: row.get(1)?,
                lichess_username: row.get(2)?,
                lichess_token: row.get(3)?,
                created_at: row.get(4)?,
            })
        })
        .optional()?;

    Ok(user)
}

pub fn create_user(conn: &Connection, new_user: &NewUser) -> Result<User, rusqlite::Error> {
    conn.execute(
        "INSERT INTO users (name, lichess_username) VALUES (?1, ?2)",
        params![new_user.name, new_user.lichess_username],
    )?;

    let user_id = conn.last_insert_rowid();

    get_user_by_id(conn, user_id)?.ok_or_else(|| rusqlite::Error::QueryReturnedNoRows)
}

pub fn delete_user(conn: &Connection, user_id: i64) -> Result<(), rusqlite::Error> {
    conn.execute("DELETE FROM users WHERE id = ?1", params![user_id])?;
    Ok(())
}

pub fn link_lichess(
    conn: &Connection,
    user_id: i64,
    lichess_username: &str,
) -> Result<User, rusqlite::Error> {
    conn.execute(
        "UPDATE users SET lichess_username = ?1 WHERE id = ?2",
        params![lichess_username, user_id],
    )?;

    get_user_by_id(conn, user_id)?.ok_or_else(|| rusqlite::Error::QueryReturnedNoRows)
}
