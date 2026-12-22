use crate::AppState;
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Debug, Deserialize)]
struct LichessMove {
    uci: String,
    san: String,
    white: u64,
    draws: u64,
    black: u64,
}

#[derive(Debug, Deserialize)]
struct LichessResponse {
    white: u64,
    draws: u64,
    black: u64,
    moves: Vec<LichessMove>,
}

#[derive(Debug, Serialize)]
pub struct ExplorerMoveInfo {
    pub uci: String,
    pub san: String,
    pub count: u64,
    pub frequency_pct: f64,
    pub white: u64,
    pub draws: u64,
    pub black: u64,
}

#[derive(Debug, Serialize)]
pub struct ExplorerResult {
    pub total: u64,
    pub white: u64,
    pub draws: u64,
    pub black: u64,
    pub moves: Vec<ExplorerMoveInfo>,
}

fn build_ratings(min: i32, max: i32) -> String {
    let groups = [1000, 1200, 1400, 1600, 1800, 2000, 2200, 2500];
    let selected: Vec<String> = groups
        .iter()
        .filter(|&&g| g >= min && g <= max)
        .map(|g| g.to_string())
        .collect();
    if selected.is_empty() {
        groups
            .iter()
            .map(|g| g.to_string())
            .collect::<Vec<_>>()
            .join(",")
    } else {
        selected.join(",")
    }
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn get_explorer_moves(
    state: State<'_, AppState>,
    user_id: i64,
    fen: String,
    speeds: String,
    rating_min: i32,
    rating_max: i32,
    moves: Option<u32>,
    min_frequency_pct: f64,
) -> Result<ExplorerResult, String> {
    let moves_count = moves.unwrap_or(12);
    let ratings = build_ratings(rating_min, rating_max);
    let hash = format!("{}_{}_{}", speeds, ratings, moves_count);
    let token: String = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        crate::db::users::get_user_by_id(&conn, user_id)
            .map_err(|e| e.to_string())?
            .and_then(|u| u.lichess_token)
            .unwrap_or_default()
    };

    if token.trim().is_empty() {
        return Err("Lichess токен не найден. Войдите через Lichess заново.".into());
    }

    // 1. Проверяем кэш
    let cached: Option<String> = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        crate::db::explorer_cache::get_cached(&conn, &fen, &hash).map_err(|e| e.to_string())?
    };

    let raw_json = if let Some(json) = cached {
        json
    } else {
        // 2. Запрос к Lichess
        let url = format!(
            "https://explorer.lichess.ovh/lichess?fen={}&speeds={}&ratings={}&moves={}",
            urlencoding::encode(&fen),
            urlencoding::encode(&speeds),
            urlencoding::encode(&ratings),
            moves_count
        );

        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .no_proxy()
            .build()
            .map_err(|e| format!("Не удалось создать HTTP-клиент: {e}"))?;

        let resp = client
            .get(&url)
            .header("Authorization", format!("Bearer {}", token))
            .header(
                "User-Agent",
                "ChessOpeningTrainer/0.1 (https://github.com/kerstem/Chess-Openning-Trainer)",
            )
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|e| format!("Ошибка запроса к Lichess: {e}"))?;

        let status = resp.status();

        let bytes = resp
            .bytes()
            .await
            .map_err(|e| format!("Ошибка чтения тела ответа Lichess (status {}): {e}", status))?;

        if !status.is_success() {
            let body = String::from_utf8_lossy(&bytes);
            return Err(format!("Lichess вернул статус {}: {}", status, body));
        }

        let text = String::from_utf8_lossy(&bytes).to_string();

        // 3. Сохраняем в кэш
        {
            let conn = state.db.lock().map_err(|e| e.to_string())?;
            crate::db::explorer_cache::save_cache(&conn, &fen, &hash, &text)
                .map_err(|e| e.to_string())?;
        }

        text
    };

    let parsed: LichessResponse = serde_json::from_str(&raw_json)
        .map_err(|e| format!("Ошибка парсинга ответа Lichess: {e}"))?;

    let white = parsed.white;
    let draws = parsed.draws;
    let black = parsed.black;
    let total = white + draws + black;
    let mut moves_info = Vec::new();

    for m in parsed.moves {
        let count = m.white + m.draws + m.black;
        let freq = if total > 0 {
            count as f64 / total as f64 * 100.0
        } else {
            0.0
        };
        if freq >= min_frequency_pct {
            moves_info.push(ExplorerMoveInfo {
                uci: m.uci,
                san: m.san,
                count,
                frequency_pct: freq,
                white: m.white,
                draws: m.draws,
                black: m.black,
            });
        }
    }

    moves_info.sort_by(|a, b| {
        b.frequency_pct
            .partial_cmp(&a.frequency_pct)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    Ok(ExplorerResult {
        total,
        white,
        draws,
        black,
        moves: moves_info,
    })
}
