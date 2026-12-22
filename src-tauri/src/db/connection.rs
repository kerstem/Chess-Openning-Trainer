// src-tauri/src/db/connection.rs

use rusqlite::Connection;
use std::path::Path;

pub fn init_db(conn: &Connection) -> Result<(), rusqlite::Error> {
    conn.execute_batch(
        "
        -- Локальные пользователи
        CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            lichess_username TEXT,
            lichess_token TEXT,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP
        );

        -- Репертуары
        CREATE TABLE IF NOT EXISTS repertoires (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id INTEGER NOT NULL,
            name TEXT NOT NULL,
            color TEXT NOT NULL CHECK(color IN ('white', 'black')),
            time_control TEXT,
            rating_min INTEGER DEFAULT 1000,
            rating_max INTEGER DEFAULT 2500,
            min_frequency REAL DEFAULT 0.01,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
        );

        -- Корни репертуара (начальные ходы)
        CREATE TABLE IF NOT EXISTS repertoire_roots (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            repertoire_id INTEGER NOT NULL,
            fen TEXT NOT NULL,              -- позиция ДО нашего первого хода
            move_uci TEXT,                   -- наш первый ход (например 'b2b4')
            response_to_move TEXT,           -- если играем за чёрных, против чего (например 'e2e4')
            comment TEXT,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (repertoire_id) REFERENCES repertoires(id) ON DELETE CASCADE
        );

        -- Узлы дерева позиций
        CREATE TABLE IF NOT EXISTS nodes (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            repertoire_id INTEGER NOT NULL,
            parent_id INTEGER,
            fen TEXT NOT NULL,               -- позиция ПОСЛЕ хода
            move_uci TEXT NOT NULL,          -- ход в UCI (например 'e2e4')
            move_san TEXT NOT NULL,          -- ход в SAN (например 'e4')
            is_player_move BOOLEAN NOT NULL, -- это ход игрока?
            color TEXT NOT NULL,             -- 'white' или 'black'
            depth INTEGER DEFAULT 0,
            
            -- Статистика из Lichess
            total_games INTEGER DEFAULT 0,
            white_wins INTEGER DEFAULT 0,
            draws INTEGER DEFAULT 0,
            black_wins INTEGER DEFAULT 0,
            frequency REAL DEFAULT 0.0,
            
            -- Оценка движка
            engine_eval REAL,
            engine_best_move TEXT,
            
            -- Пометки
            annotation TEXT,
            is_common_mistake BOOLEAN DEFAULT FALSE,
            is_trap BOOLEAN DEFAULT FALSE,
            is_bookmark BOOLEAN DEFAULT FALSE,
            comment TEXT,
            
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            
            FOREIGN KEY (repertoire_id) REFERENCES repertoires(id) ON DELETE CASCADE,
            FOREIGN KEY (parent_id) REFERENCES nodes(id) ON DELETE CASCADE,
            UNIQUE(repertoire_id, parent_id, move_uci)
        );

        -- Статистика тренировки (FSRS)
        CREATE TABLE IF NOT EXISTS training_stats (
            node_id INTEGER PRIMARY KEY,
            stability REAL DEFAULT 0.0,
            difficulty REAL DEFAULT 0.0,
            interval_days REAL DEFAULT 0.0,
            due_date DATETIME,
            last_review DATETIME,
            review_count INTEGER DEFAULT 0,
            fail_count INTEGER DEFAULT 0,
            success_rate REAL DEFAULT 0.0,
            FOREIGN KEY (node_id) REFERENCES nodes(id) ON DELETE CASCADE
        );

        PRAGMA foreign_keys = ON;
        
        -- Индексы
        CREATE INDEX IF NOT EXISTS idx_nodes_repertoire ON nodes(repertoire_id);
        CREATE INDEX IF NOT EXISTS idx_nodes_parent ON nodes(parent_id);
        CREATE INDEX IF NOT EXISTS idx_nodes_fen ON nodes(fen);
        CREATE INDEX IF NOT EXISTS idx_training_due ON training_stats(due_date);

        -- Настройки приложения
        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );

        -- Кэш
        CREATE TABLE IF NOT EXISTS explorer_cache (
            fen TEXT NOT NULL,
            params_hash TEXT NOT NULL,
            data TEXT NOT NULL,
            updated_at INTEGER NOT NULL,
            PRIMARY KEY (fen, params_hash)
        );
        ",
    )?;

    log::info!("База данных инициализирована");
    Ok(())
}

pub fn open_db(path: &Path) -> Result<Connection, rusqlite::Error> {
    let conn = Connection::open(path)?;
    init_db(&conn)?;
    Ok(conn)
}
