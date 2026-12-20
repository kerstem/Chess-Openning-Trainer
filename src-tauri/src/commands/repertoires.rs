// src-tauri/src/commands/repertoires.rs

use crate::AppState;
use crate::db;
use crate::models::{NewRepertoire, Repertoire};
use tauri::State;

#[tauri::command]
pub fn get_repertoires(state: State<AppState>, user_id: i64) -> Result<Vec<Repertoire>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::repertoires::get_user_repertoires(&conn, user_id).map_err(|e| e.to_string())
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn create_repertoire(
    state: State<AppState>,
    user_id: i64,
    name: String,
    color: String,
    time_control: Option<String>,
    rating_min: Option<i32>,
    rating_max: Option<i32>,
    min_frequency: Option<f64>,
) -> Result<Repertoire, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let new_rep = NewRepertoire {
        user_id,
        name,
        color,
        time_control,
        rating_min,
        rating_max,
        min_frequency,
    };
    db::repertoires::create_repertoire(&conn, &new_rep).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_repertoire(state: State<AppState>, rep_id: i64) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::repertoires::delete_repertoire(&conn, rep_id).map_err(|e| e.to_string())
}
