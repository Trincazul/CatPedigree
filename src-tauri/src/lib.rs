pub mod commands;
pub mod db;
pub mod domain;
pub mod genetics;
pub mod pedigree;

use sqlx::SqlitePool;

pub struct AppState {
    pub pool: SqlitePool,
}

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("database error: {0}")]
    Database(String),

    #[error("not found: {id}")]
    NotFound { id: String },

    #[error("validation error: {0}")]
    Validation(String),

    #[error("genetics error: {0}")]
    Genetics(String),

    #[error("internal error: {0}")]
    Internal(String),
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        AppError::Database(e.to_string())
    }
}

impl From<genetics::GeneticsError> for AppError {
    fn from(e: genetics::GeneticsError) -> Self {
        AppError::Genetics(e.to_string())
    }
}

// Tauri commands must return serializable errors.
impl serde::Serialize for AppError {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}
