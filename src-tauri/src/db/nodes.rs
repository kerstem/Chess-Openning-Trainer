// src-tauri/src/db/nodes.rs

use crate::models::{NewNode, Node, NodeTree};
use chess::{Board, ChessMove, Piece, Square};
use rusqlite::{Connection, OptionalExtension, params};
use std::str::FromStr;

/// Создать новый узел (добавить ход)
pub fn create_node(conn: &Connection, new_node: &NewNode) -> Result<Node, rusqlite::Error> {
    // 1. Проверяем, нет ли уже такого хода у этого родителя
    let existing: Option<Node> = conn
        .query_row(
            "SELECT id, repertoire_id, parent_id, fen, move_uci, move_san, is_player_move, color, depth, \
                    total_games, white_wins, draws, black_wins, frequency, engine_eval, engine_best_move, \
                    annotation, is_common_mistake, is_trap, is_bookmark, comment, created_at, updated_at \
             FROM nodes \
             WHERE repertoire_id = ?1 AND (parent_id IS ?2) AND move_uci = ?3",
            params![
                new_node.repertoire_id,
                new_node.parent_id,
                new_node.move_uci
            ],
            row_to_node,
        )
        .optional()?;

    if let Some(node) = existing {
        return Ok(node);
    }

    // 2. Родительский FEN
    let parent_fen = if let Some(parent_id) = new_node.parent_id {
        get_node_by_id(conn, parent_id)?
            .map(|n| n.fen)
            .ok_or(rusqlite::Error::QueryReturnedNoRows)?
    } else {
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1".to_string()
    };

    // 3. FEN после хода + SAN (если SAN не передан с фронта)
    let (new_fen, computed_san) = apply_move_to_fen(&parent_fen, &new_node.move_uci)
        .map_err(rusqlite::Error::InvalidParameterName)?;

    let san = new_node.move_san.clone().unwrap_or(computed_san);

    let color = if new_node.is_player_move {
        "white"
    } else {
        "black"
    };

    let depth = if let Some(parent_id) = new_node.parent_id {
        get_node_by_id(conn, parent_id)?
            .map(|n| n.depth + 1)
            .unwrap_or(0)
    } else {
        0
    };

    conn.execute(
        "INSERT INTO nodes (repertoire_id, parent_id, fen, move_uci, move_san, is_player_move, color, depth) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            new_node.repertoire_id,
            new_node.parent_id,
            new_fen,
            new_node.move_uci,
            san,
            new_node.is_player_move,
            color,
            depth,
        ],
    )?;

    let node_id = conn.last_insert_rowid();
    get_node_by_id(conn, node_id)?.ok_or(rusqlite::Error::QueryReturnedNoRows)
}

/// Получить узел по ID
pub fn get_node_by_id(conn: &Connection, node_id: i64) -> Result<Option<Node>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, repertoire_id, parent_id, fen, move_uci, move_san, is_player_move, color, depth,
                total_games, white_wins, draws, black_wins, frequency,
                engine_eval, engine_best_move,
                annotation, is_common_mistake, is_trap, is_bookmark, comment,
                created_at, updated_at
         FROM nodes WHERE id = ?1"
    )?;

    stmt.query_row(params![node_id], row_to_node).optional()
}

/// Получить все дочерние узлы
pub fn get_children(
    conn: &Connection,
    parent_id: Option<i64>,
    repertoire_id: i64,
) -> Result<Vec<Node>, rusqlite::Error> {
    let (sql, params_vec): (String, Vec<Box<dyn rusqlite::types::ToSql>>) = if let Some(pid) =
        parent_id
    {
        (
            "SELECT id, repertoire_id, parent_id, fen, move_uci, move_san, is_player_move, color, depth,
                    total_games, white_wins, draws, black_wins, frequency,
                    engine_eval, engine_best_move,
                    annotation, is_common_mistake, is_trap, is_bookmark, comment,
                    created_at, updated_at
             FROM nodes WHERE parent_id = ?1 AND repertoire_id = ?2
             ORDER BY total_games DESC, frequency DESC".to_string(),
            vec![Box::new(pid), Box::new(repertoire_id)]
        )
    } else {
        (
            "SELECT id, repertoire_id, parent_id, fen, move_uci, move_san, is_player_move, color, depth,
                    total_games, white_wins, draws, black_wins, frequency,
                    engine_eval, engine_best_move,
                    annotation, is_common_mistake, is_trap, is_bookmark, comment,
                    created_at, updated_at
             FROM nodes WHERE parent_id IS NULL AND repertoire_id = ?1
             ORDER BY total_games DESC, frequency DESC".to_string(),
            vec![Box::new(repertoire_id)]
        )
    };

    let mut stmt = conn.prepare(&sql)?;

    let params_refs: Vec<&dyn rusqlite::types::ToSql> =
        params_vec.iter().map(|p| p.as_ref()).collect();

    stmt.query_map(params_refs.as_slice(), row_to_node)?
        .collect::<Result<Vec<_>, _>>()
}

/// Получить всё дерево репертуара
pub fn get_repertoire_tree(
    conn: &Connection,
    repertoire_id: i64,
) -> Result<Vec<NodeTree>, rusqlite::Error> {
    let roots = get_children(conn, None, repertoire_id)?;
    let mut tree = Vec::new();

    for root in roots {
        tree.push(build_tree(conn, root)?);
    }

    Ok(tree)
}

/// Рекурсивно построить дерево
fn build_tree(conn: &Connection, node: Node) -> Result<NodeTree, rusqlite::Error> {
    let children_nodes = get_children(conn, Some(node.id), node.repertoire_id)?;
    let mut children = Vec::new();

    for child in children_nodes {
        children.push(build_tree(conn, child)?);
    }

    Ok(NodeTree { node, children })
}

/// Удалить узел и всю его ветку
pub fn delete_node(conn: &Connection, node_id: i64) -> Result<(), rusqlite::Error> {
    conn.execute("DELETE FROM nodes WHERE id = ?1", params![node_id])?;
    Ok(())
}

/// Обновить комментарий
pub fn update_comment(
    conn: &Connection,
    node_id: i64,
    comment: Option<&str>,
) -> Result<Node, rusqlite::Error> {
    conn.execute(
        "UPDATE nodes SET comment = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
        params![comment, node_id],
    )?;

    get_node_by_id(conn, node_id)?.ok_or(rusqlite::Error::QueryReturnedNoRows)
}

/// Обновить аннотацию
pub fn update_annotation(
    conn: &Connection,
    node_id: i64,
    annotation: Option<&str>,
    is_common_mistake: bool,
    is_trap: bool,
    is_bookmark: bool,
) -> Result<Node, rusqlite::Error> {
    conn.execute(
        "UPDATE nodes SET annotation = ?1, is_common_mistake = ?2, is_trap = ?3, is_bookmark = ?4, 
         updated_at = CURRENT_TIMESTAMP WHERE id = ?5",
        params![annotation, is_common_mistake, is_trap, is_bookmark, node_id],
    )?;

    get_node_by_id(conn, node_id)?.ok_or(rusqlite::Error::QueryReturnedNoRows)
}

/// Применить ход к FEN и получить новый FEN + SAN
fn apply_move_to_fen(fen: &str, move_uci: &str) -> Result<(String, String), String> {
    let board = Board::from_str(fen).map_err(|e| format!("Invalid FEN: {}", e))?;

    // Парсим UCI ход (например "e2e4" или "e7e8q" для превращения)
    let from_sq =
        Square::from_str(&move_uci[0..2]).map_err(|e| format!("Invalid from square: {}", e))?;
    let to_sq =
        Square::from_str(&move_uci[2..4]).map_err(|e| format!("Invalid to square: {}", e))?;

    let promotion = if move_uci.len() == 5 {
        match &move_uci[4..5] {
            "q" => Some(Piece::Queen),
            "r" => Some(Piece::Rook),
            "b" => Some(Piece::Bishop),
            "n" => Some(Piece::Knight),
            _ => None,
        }
    } else {
        None
    };

    let chess_move = ChessMove::new(from_sq, to_sq, promotion);

    if !board.legal(chess_move) {
        return Err(format!("Illegal move: {}", move_uci));
    }

    let new_board = board.make_move_new(chess_move);
    let new_fen = format!("{}", new_board);

    // Генерируем SAN
    let san = move_uci.to_string();

    Ok((new_fen, san))
}

fn row_to_node(row: &rusqlite::Row) -> Result<Node, rusqlite::Error> {
    Ok(Node {
        id: row.get(0)?,
        repertoire_id: row.get(1)?,
        parent_id: row.get(2)?,
        fen: row.get(3)?,
        move_uci: row.get(4)?,
        move_san: row.get(5)?,
        is_player_move: row.get(6)?,
        color: row.get(7)?,
        depth: row.get(8)?,
        total_games: row.get(9)?,
        white_wins: row.get(10)?,
        draws: row.get(11)?,
        black_wins: row.get(12)?,
        frequency: row.get(13)?,
        engine_eval: row.get(14)?,
        engine_best_move: row.get(15)?,
        annotation: row.get(16)?,
        is_common_mistake: row.get(17)?,
        is_trap: row.get(18)?,
        is_bookmark: row.get(19)?,
        comment: row.get(20)?,
        created_at: row.get(21)?,
        updated_at: row.get(22)?,
    })
}
