use crate::AppState;
use rusqlite::{Connection, OptionalExtension, params};
use serde::Deserialize;
use std::fs;
use tauri::State;

#[derive(Debug, Deserialize)]
pub struct ImportNode {
    pub move_uci: String,
    pub move_san: String,
    pub fen: String,
    pub is_player_move: bool,
    #[serde(default)]
    pub comment: Option<String>,
    #[serde(default)]
    pub children: Vec<ImportNode>,
}

#[derive(Debug)]
struct ExportNode {
    move_san: String,
    comment: Option<String>,
    depth: i32,
    children: Vec<ExportNode>,
}

fn get_export_children(
    conn: &Connection,
    repertoire_id: i64,
    parent_id: Option<i64>,
) -> Result<Vec<ExportNode>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, COALESCE(move_san, move_uci), comment, depth
         FROM nodes
         WHERE repertoire_id = ?1 AND (parent_id IS ?2)
         ORDER BY id",
    )?;

    let rows = stmt.query_map(params![repertoire_id, parent_id], |row| {
        let id: i64 = row.get(0)?;
        let move_san: String = row.get(1)?;
        let comment: Option<String> = row.get(2)?;
        let depth: i32 = row.get(3)?;
        Ok((id, move_san, comment, depth))
    })?;

    let mut result = Vec::new();
    for row in rows {
        let (id, move_san, comment, depth) = row?;
        let children = get_export_children(conn, repertoire_id, Some(id))?;
        result.push(ExportNode {
            move_san,
            comment,
            depth,
            children,
        });
    }
    Ok(result)
}

fn emit_node(node: &ExportNode, out: &mut String) {
    let num = node.depth / 2 + 1;
    if node.depth % 2 == 0 {
        out.push_str(&format!("{}. ", num));
    } else {
        out.push_str(&format!("{}... ", num));
    }
    out.push_str(&node.move_san);
    if let Some(c) = node.comment.as_deref().filter(|c| !c.is_empty()) {
        let safe = c.replace('}', ")").replace('\n', " ");
        out.push_str(&format!(" {{{}}}", safe));
    }
    out.push(' ');
}

fn emit_after(node: &ExportNode, out: &mut String) {
    if node.children.is_empty() {
        return;
    }

    let main = &node.children[0];
    emit_node(main, out);

    for alt in node.children.iter().skip(1) {
        out.push('(');
        emit_node(alt, out);
        emit_after(alt, out);
        out.push_str(") ");
    }

    emit_after(main, out);
}

fn build_movetext(roots: &[ExportNode]) -> String {
    if roots.is_empty() {
        return String::new();
    }

    let mut out = String::new();
    let main = &roots[0];
    emit_node(main, &mut out);

    for alt in roots.iter().skip(1) {
        out.push('(');
        emit_node(alt, &mut out);
        emit_after(alt, &mut out);
        out.push_str(") ");
    }

    emit_after(main, &mut out);
    out.trim_end().to_string()
}

#[tauri::command]
pub fn export_pgn(state: State<AppState>, repertoire_id: i64) -> Result<String, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;

    let name: String = conn
        .query_row(
            "SELECT name FROM repertoires WHERE id = ?1",
            params![repertoire_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?
        .unwrap_or_else(|| "Repertoire".to_string());

    let roots = get_export_children(&conn, repertoire_id, None).map_err(|e| e.to_string())?;
    let movetext = build_movetext(&roots);

    let header = format!(
        "[Event \"{}\"]\n[Site \"Chess Opening Trainer\"]\n[Date \"????.??.??\"]\n[Round \"-\"]\n[White \"?\"]\n[Black \"?\"]\n[Result \"*\"]\n\n",
        name.replace('"', "'")
    );

    if movetext.is_empty() {
        Ok(header)
    } else {
        Ok(format!("{}{} *\n", header, movetext))
    }
}

fn insert_import_node(
    conn: &Connection,
    repertoire_id: i64,
    parent_id: Option<i64>,
    node: &ImportNode,
) -> Result<i64, rusqlite::Error> {
    let existing: Option<i64> = conn
        .query_row(
            "SELECT id FROM nodes
             WHERE repertoire_id = ?1 AND (parent_id IS ?2) AND move_uci = ?3
             LIMIT 1",
            params![repertoire_id, parent_id, node.move_uci],
            |row| row.get(0),
        )
        .optional()?;

    let id = if let Some(id) = existing {
        id
    } else {
        let depth: i32 = if let Some(pid) = parent_id {
            conn.query_row(
                "SELECT depth FROM nodes WHERE id = ?1",
                params![pid],
                |row| row.get(0),
            )
            .optional()?
            .unwrap_or(0)
                + 1
        } else {
            0
        };

        let turn_after = node.fen.split(' ').nth(1).unwrap_or("w");
        let color = if turn_after == "b" { "white" } else { "black" };

        conn.execute(
            "INSERT INTO nodes
             (repertoire_id, parent_id, fen, move_uci, move_san, is_player_move, color, depth, comment)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                repertoire_id,
                parent_id,
                &node.fen,
                &node.move_uci,
                &node.move_san,
                node.is_player_move,
                color,
                depth,
                node.comment.as_deref(),
            ],
        )?;

        conn.last_insert_rowid()
    };

    for child in &node.children {
        insert_import_node(conn, repertoire_id, Some(id), child)?;
    }

    Ok(id)
}

#[tauri::command]
pub fn import_pgn_tree(
    state: State<AppState>,
    repertoire_id: i64,
    nodes: Vec<ImportNode>,
) -> Result<(), String> {
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;

    for node in &nodes {
        insert_import_node(&tx, repertoire_id, None, node).map_err(|e| e.to_string())?;
    }

    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn read_text_file(path: String) -> Result<String, String> {
    fs::read_to_string(&path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn write_text_file(path: String, content: String) -> Result<(), String> {
    fs::write(&path, content).map_err(|e| e.to_string())
}
