// src-tauri/src/commands/users.rs

use crate::AppState;
use crate::db;
use crate::models::{NewUser, User};
use tauri::State;

#[tauri::command]
pub fn get_users(state: State<AppState>) -> Result<Vec<User>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::users::get_all_users(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_user(state: State<AppState>, name: String) -> Result<User, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let new_user = NewUser {
        name,
        lichess_username: None,
    };
    db::users::create_user(&conn, &new_user).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_user(state: State<AppState>, user_id: i64) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::users::delete_user(&conn, user_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn link_lichess(
    state: State<AppState>,
    user_id: i64,
    lichess_username: String,
) -> Result<User, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::users::link_lichess(&conn, user_id, &lichess_username).map_err(|e| e.to_string())
}
