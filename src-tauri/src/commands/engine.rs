use crate::AppState;
use crate::engine;
use tauri::State;

fn setting_u32(conn: &rusqlite::Connection, key: &str, default: u32) -> u32 {
    crate::db::settings::get_setting(conn, key)
        .ok()
        .flatten()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

#[tauri::command(async)]
pub fn check_stockfish(path: String) -> Result<String, String> {
    let (mut proc, version) = engine::spawn_engine(&path, 16, 1)?;
    engine::kill_engine(&mut proc);
    Ok(version)
}

#[tauri::command(async)]
pub fn start_engine(state: State<AppState>) -> Result<String, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let path = crate::db::settings::get_setting(&conn, "stockfish_path")
        .map_err(|e| e.to_string())?
        .unwrap_or_default();

    if path.trim().is_empty() {
        return Err("Путь к Stockfish не задан".into());
    }

    let hash_mb = setting_u32(&conn, "stockfish_hash_mb", 256);
    let threads = setting_u32(&conn, "stockfish_threads", 1);
    drop(conn);

    let mut guard = state.engine.lock().map_err(|e| e.to_string())?;
    if let Some(mut old) = guard.take() {
        engine::kill_engine(&mut old);
    }

    let (proc, version) = engine::spawn_engine(&path, hash_mb, threads)?;
    *guard = Some(proc);
    Ok(version)
}

#[tauri::command]
pub fn stop_engine(state: State<AppState>) -> Result<(), String> {
    let mut guard = state.engine.lock().map_err(|e| e.to_string())?;
    if let Some(mut old) = guard.take() {
        engine::kill_engine(&mut old);
    }
    Ok(())
}

#[tauri::command(async)]
pub fn analyze_position(state: State<AppState>, fen: String) -> Result<engine::EvalResult, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let depth = setting_u32(&conn, "stockfish_depth", 14);
    let path = crate::db::settings::get_setting(&conn, "stockfish_path")
        .map_err(|e| e.to_string())?
        .unwrap_or_default();
    let hash_mb = setting_u32(&conn, "stockfish_hash_mb", 256);
    let threads = setting_u32(&conn, "stockfish_threads", 1);
    drop(conn);

    if path.trim().is_empty() {
        return Err("Путь к Stockfish не задан".into());
    }

    let mut guard = state.engine.lock().map_err(|e| e.to_string())?;

    if guard.is_none() {
        let (proc, _) = engine::spawn_engine(&path, hash_mb, threads)?;
        *guard = Some(proc);
    }

    let proc = guard.as_mut().unwrap();
    engine::analyze(proc, &fen, depth)
}
