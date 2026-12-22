// src-tauri/src/lib.rs

mod commands;
mod db;
mod engine;
mod models;

use rusqlite::Connection;
use std::sync::Mutex;
use tauri::Manager;

/// Состояние приложения
pub struct AppState {
    pub db: Mutex<Connection>,
    pub engine: Mutex<Option<engine::EngineProcess>>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_oauth::init())
        .setup(|app| {
            // Путь к базе данных
            let app_data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&app_data_dir)?;
            let db_path = app_data_dir.join("chess-trainer.db");

            println!("База данных: {:?}", db_path);

            // Открываем БД
            let conn = db::connection::open_db(&db_path).expect("Не удалось открыть базу данных");

            // Сохраняем в состояние
            app.manage(AppState {
                db: Mutex::new(conn),
                engine: Mutex::new(None),
            });

            println!("Приложение запущено успешно");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Users
            commands::users::get_users,
            commands::users::create_user,
            commands::users::delete_user,
            commands::users::link_lichess,
            // Repertoires
            commands::repertoires::get_repertoires,
            commands::repertoires::create_repertoire,
            commands::repertoires::delete_repertoire,
            commands::repertoires::update_repertoire,
            // Nodes
            commands::nodes::get_repertoire_tree,
            commands::nodes::get_children,
            commands::nodes::add_move,
            commands::nodes::delete_node,
            commands::nodes::update_node_comment,
            commands::nodes::update_node_annotation,
            // PGN
            commands::pgn::export_pgn,
            commands::pgn::import_pgn_tree,
            commands::pgn::read_text_file,
            commands::pgn::write_text_file,
            // Engine
            commands::settings::get_settings,
            commands::settings::set_setting,
            commands::engine::check_stockfish,
            commands::engine::start_engine,
            commands::engine::stop_engine,
            commands::engine::analyze_position,
            // Explorer
            commands::explorer::get_explorer_moves,
            commands::oauth::exchange_lichess_code,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
