use tauri::State;

use crate::db::cats_repo;
use crate::domain::{Cat, CatFilter, NewCatInput, UpdateCatInput};
use crate::{AppError, AppState};

#[tauri::command]
pub async fn create_cat(
    state: State<'_, AppState>,
    input: NewCatInput,
) -> Result<Cat, AppError> {
    cats_repo::insert_cat(&state.pool, input).await
}

#[tauri::command]
pub async fn get_cat(
    state: State<'_, AppState>,
    id: String,
) -> Result<Cat, AppError> {
    cats_repo::fetch_cat(&state.pool, &id).await
}

#[tauri::command]
pub async fn list_cats(
    state: State<'_, AppState>,
    filter: Option<CatFilter>,
) -> Result<Vec<Cat>, AppError> {
    cats_repo::fetch_all_cats(&state.pool, filter).await
}

#[tauri::command]
pub async fn update_cat(
    state: State<'_, AppState>,
    id: String,
    input: UpdateCatInput,
) -> Result<Cat, AppError> {
    cats_repo::update_cat(&state.pool, &id, input).await
}

#[tauri::command]
pub async fn delete_cat(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), AppError> {
    cats_repo::delete_cat(&state.pool, &id).await
}
