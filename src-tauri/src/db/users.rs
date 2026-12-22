// src-tauri/src/db/users.rs

use crate::models::{NewUser, User};
use rusqlite::{Connection, OptionalExtension, Row, params};

fn row_to_user(row: &Row) -> rusqlite::Result<User> {
    Ok(User {
        id: row.get(0)?,
        name: row.get(1)?,
        lichess_username: row.get(2)?,
        lichess_token: row.get(3)?,
        lichess_id: row.get(4)?,
        rating_blitz: row.get(5)?,
        rating_rapid: row.get(6)?,
        rating_bullet: row.get(7)?,
        rating_classical: row.get(8)?,
        created_at: row.get(9)?,
    })
}

const USER_COLUMNS: &str = "id, name, lichess_username, lichess_token, lichess_id, \
    rating_blitz, rating_rapid, rating_bullet, rating_classical, created_at";

pub fn get_all_users(conn: &Connection) -> Result<Vec<User>, rusqlite::Error> {
    let mut stmt = conn.prepare(&format!("SELECT {} FROM users ORDER BY id", USER_COLUMNS))?;

    let users = stmt
        .query_map([], row_to_user)?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(users)
}

pub fn get_user_by_id(conn: &Connection, user_id: i64) -> Result<Option<User>, rusqlite::Error> {
    let mut stmt = conn.prepare(&format!("SELECT {} FROM users WHERE id = ?1", USER_COLUMNS))?;

    let user = stmt.query_row(params![user_id], row_to_user).optional()?;

    Ok(user)
}

pub fn create_user(conn: &Connection, new_user: &NewUser) -> Result<User, rusqlite::Error> {
    conn.execute(
        "INSERT INTO users (name, lichess_username) VALUES (?1, ?2)",
        params![new_user.name, new_user.lichess_username],
    )?;

    let user_id = conn.last_insert_rowid();

    get_user_by_id(conn, user_id)?.ok_or(rusqlite::Error::QueryReturnedNoRows)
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

    get_user_by_id(conn, user_id)?.ok_or(rusqlite::Error::QueryReturnedNoRows)
}

/// Создаёт или обновляет профиль по данным Lichess OAuth.
#[allow(clippy::too_many_arguments)]
pub fn upsert_lichess_user(
    conn: &Connection,
    lichess_id: &str,
    username: &str,
    token: &str,
    blitz: Option<i32>,
    rapid: Option<i32>,
    bullet: Option<i32>,
    classical: Option<i32>,
) -> Result<User, rusqlite::Error> {
    let existing: Option<User> = conn
        .query_row(
            &format!("SELECT {} FROM users WHERE lichess_id = ?1", USER_COLUMNS),
            params![lichess_id],
            row_to_user,
        )
        .optional()?;

    if let Some(mut u) = existing {
        conn.execute(
            "UPDATE users SET name = ?2, lichess_username = ?3, lichess_token = ?4,
                    rating_blitz = ?5, rating_rapid = ?6, rating_bullet = ?7, rating_classical = ?8
             WHERE id = ?1",
            params![
                u.id, username, username, token, blitz, rapid, bullet, classical
            ],
        )?;
        u.name = username.to_string();
        u.lichess_username = Some(username.to_string());
        u.lichess_token = Some(token.to_string());
        u.rating_blitz = blitz;
        u.rating_rapid = rapid;
        u.rating_bullet = bullet;
        u.rating_classical = classical;
        return Ok(u);
    }

    conn.execute(
        "INSERT INTO users (name, lichess_id, lichess_username, lichess_token,
                            rating_blitz, rating_rapid, rating_bullet, rating_classical)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            username, lichess_id, username, token, blitz, rapid, bullet, classical
        ],
    )?;

    let id = conn.last_insert_rowid();
    conn.query_row(
        &format!("SELECT {} FROM users WHERE id = ?1", USER_COLUMNS),
        params![id],
        row_to_user,
    )
}
