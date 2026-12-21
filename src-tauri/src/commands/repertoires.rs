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

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn update_repertoire(
    state: State<AppState>,
    id: i64,
    name: Option<String>,
    color: Option<String>,
    time_control: Option<String>,
    rating_min: Option<i32>,
    rating_max: Option<i32>,
    min_frequency: Option<f64>,
) -> Result<Repertoire, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;

    conn.execute(
        "UPDATE repertoires SET
            name = COALESCE(?2, name),
            color = COALESCE(?3, color),
            time_control = COALESCE(?4, time_control),
            rating_min = COALESCE(?5, rating_min),
            rating_max = COALESCE(?6, rating_max),
            min_frequency = COALESCE(?7, min_frequency)
         WHERE id = ?1",
        rusqlite::params![
            id,
            name,
            color,
            time_control,
            rating_min,
            rating_max,
            min_frequency,
        ],
    )
    .map_err(|e| e.to_string())?;

    crate::db::repertoires::get_repertoire_by_id(&conn, id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Репертуар не найден".to_string())
}
