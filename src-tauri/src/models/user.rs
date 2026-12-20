use serde::{Deserialize, Serialize};

/// Локальный пользователь приложения
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub lichess_username: Option<String>,
    pub lichess_token: Option<String>,
    pub created_at: String,
}

/// Данные для создания нового пользователя
#[derive(Debug, Deserialize)]
pub struct NewUser {
    pub name: String,
    pub lichess_username: Option<String>,
}
