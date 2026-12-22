use serde::{Deserialize, Serialize};

/// Локальный пользователь приложения
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub lichess_username: Option<String>,
    pub lichess_token: Option<String>,
    pub lichess_id: Option<String>,
    pub rating_blitz: Option<i32>,
    pub rating_rapid: Option<i32>,
    pub rating_bullet: Option<i32>,
    pub rating_classical: Option<i32>,
    pub created_at: String,
}

/// Данные для создания нового пользователя
#[derive(Debug, Deserialize)]
pub struct NewUser {
    pub name: String,
    pub lichess_username: Option<String>,
}
