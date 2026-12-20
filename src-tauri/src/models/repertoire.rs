use serde::{Deserialize, Serialize};

/// Репертуар (например, "Блиц белые", "Рапид чёрные")
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Repertoire {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub color: String,                // "white" или "black"
    pub time_control: Option<String>, // "bullet", "blitz", "rapid", "classical"
    pub rating_min: i32,
    pub rating_max: i32,
    pub min_frequency: f64, // минимальная частота хода (0.01 = 1%)
    pub created_at: String,
}

/// Данные для создания нового репертуара
#[derive(Debug, Deserialize)]
pub struct NewRepertoire {
    pub user_id: i64,
    pub name: String,
    pub color: String,
    pub time_control: Option<String>,
    pub rating_min: Option<i32>,
    pub rating_max: Option<i32>,
    pub min_frequency: Option<f64>,
}
