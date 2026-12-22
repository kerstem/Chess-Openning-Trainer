use crate::AppState;
use crate::models::User;
use serde::Deserialize;
use std::collections::HashMap;
use std::time::Duration;
use tauri::State;

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
}

#[derive(Deserialize)]
struct AccountPerf {
    rating: Option<i32>,
}

#[derive(Deserialize)]
struct AccountResponse {
    id: String,
    username: String,
    perfs: HashMap<String, AccountPerf>,
}

const USER_AGENT: &str =
    "ChessOpeningTrainer/0.1 (https://github.com/kerstem/Chess-Openning-Trainer)";

#[tauri::command]
pub async fn exchange_lichess_code(
    state: State<'_, AppState>,
    code: String,
    code_verifier: String,
    redirect_uri: String,
) -> Result<User, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .http1_only()
        .no_proxy()
        .max_tls_version(reqwest::tls::Version::TLS_1_2)
        .build()
        .map_err(|e| format!("Не удалось создать HTTP-клиент: {e}"))?;

    // 1. Меняем code на access_token
    let mut form = HashMap::new();
    form.insert("grant_type", "authorization_code");
    form.insert("code", code.as_str());
    form.insert("redirect_uri", redirect_uri.as_str());
    form.insert("client_id", "chess-opening-trainer");
    form.insert("code_verifier", code_verifier.as_str());

    let resp = client
        .post("https://lichess.org/api/token")
        .header("User-Agent", USER_AGENT)
        .header("Accept", "application/json")
        .form(&form)
        .send()
        .await
        .map_err(|e| format!("Ошибка обмена кода на токен: {e}"))?;

    let status = resp.status();
    let body = resp
        .text()
        .await
        .map_err(|e| format!("Не удалось прочитать ответ token: {e}"))?;

    if !status.is_success() {
        return Err(format!("Lichess вернул статус {}: {}", status, body));
    }

    let token_resp: TokenResponse = serde_json::from_str(&body)
        .map_err(|e| format!("Ошибка парсинга токена: {e}; тело ответа: {}", body))?;

    // 2. Запрашиваем аккаунт
    let resp = client
        .get("https://lichess.org/api/account")
        .header(
            "Authorization",
            format!("Bearer {}", token_resp.access_token),
        )
        .header("User-Agent", USER_AGENT)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| format!("Ошибка запроса аккаунта: {e}"))?;

    let status = resp.status();
    let body = resp
        .text()
        .await
        .map_err(|e| format!("Не удалось прочитать ответ account: {e}"))?;

    if !status.is_success() {
        return Err(format!("Lichess вернул статус {}: {}", status, body));
    }

    let account: AccountResponse = serde_json::from_str(&body)
        .map_err(|e| format!("Ошибка парсинга аккаунта: {e}; тело ответа: {}", body))?;

    // 3. Создаём/обновляем пользователя в БД
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    crate::db::users::upsert_lichess_user(
        &conn,
        &account.id,
        &account.username,
        &token_resp.access_token,
        account.perfs.get("blitz").and_then(|p| p.rating),
        account.perfs.get("rapid").and_then(|p| p.rating),
        account.perfs.get("bullet").and_then(|p| p.rating),
        account.perfs.get("classical").and_then(|p| p.rating),
    )
    .map_err(|e| e.to_string())
}
