// src-tauri/src/models/node.rs

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: i64,
    pub repertoire_id: i64,
    pub parent_id: Option<i64>,
    pub fen: String,
    pub move_uci: String,
    pub move_san: String,
    pub is_player_move: bool,
    pub color: String,
    pub depth: i32,

    pub total_games: i32,
    pub white_wins: i32,
    pub draws: i32,
    pub black_wins: i32,
    pub frequency: f64,

    pub engine_eval: Option<f64>,
    pub engine_best_move: Option<String>,

    pub annotation: Option<String>,
    pub is_common_mistake: bool,
    pub is_trap: bool,
    pub is_bookmark: bool,
    pub comment: Option<String>,

    pub created_at: String,
    pub updated_at: String,
}

/// Данные для добавления хода
#[derive(Debug, Deserialize)]
pub struct NewNode {
    pub repertoire_id: i64,
    pub parent_id: Option<i64>,
    pub move_uci: String,
    pub move_san: Option<String>, // <-- новое поле
    pub is_player_move: bool,
}

/// Узел с детьми (для отображения дерева)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeTree {
    #[serde(flatten)]
    pub node: Node,
    pub children: Vec<NodeTree>,
}
