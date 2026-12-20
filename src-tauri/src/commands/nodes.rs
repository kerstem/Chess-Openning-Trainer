// src-tauri/src/commands/nodes.rs

use crate::AppState;
use crate::db;
use crate::models::{NewNode, Node, NodeTree};
use tauri::State;

/// Получить всё дерево репертуара
#[tauri::command]
pub fn get_repertoire_tree(
    state: State<AppState>,
    repertoire_id: i64,
) -> Result<Vec<NodeTree>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::nodes::get_repertoire_tree(&conn, repertoire_id).map_err(|e| e.to_string())
}

/// Получить дочерние узлы
#[tauri::command]
pub fn get_children(
    state: State<AppState>,
    repertoire_id: i64,
    parent_id: Option<i64>,
) -> Result<Vec<Node>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::nodes::get_children(&conn, parent_id, repertoire_id).map_err(|e| e.to_string())
}

/// Добавить ход (создать узел)
#[tauri::command]
pub fn add_move(
    state: State<AppState>,
    repertoire_id: i64,
    parent_id: Option<i64>,
    move_uci: String,
    move_san: Option<String>, // <-- добавили
    is_player_move: bool,
) -> Result<Node, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let new_node = NewNode {
        repertoire_id,
        parent_id,
        move_uci,
        move_san,
        is_player_move,
    };
    db::nodes::create_node(&conn, &new_node).map_err(|e| e.to_string())
}

/// Удалить узел и всю ветку
#[tauri::command]
pub fn delete_node(state: State<AppState>, node_id: i64) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::nodes::delete_node(&conn, node_id).map_err(|e| e.to_string())
}

/// Обновить комментарий
#[tauri::command]
pub fn update_node_comment(
    state: State<AppState>,
    node_id: i64,
    comment: Option<String>,
) -> Result<Node, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::nodes::update_comment(&conn, node_id, comment.as_deref()).map_err(|e| e.to_string())
}

/// Обновить аннотацию
#[tauri::command]
pub fn update_node_annotation(
    state: State<AppState>,
    node_id: i64,
    annotation: Option<String>,
    is_common_mistake: bool,
    is_trap: bool,
    is_bookmark: bool,
) -> Result<Node, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::nodes::update_annotation(
        &conn,
        node_id,
        annotation.as_deref(),
        is_common_mistake,
        is_trap,
        is_bookmark,
    )
    .map_err(|e| e.to_string())
}
