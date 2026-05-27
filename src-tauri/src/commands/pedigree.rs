use tauri::State;

use crate::db::pedigree_repo;
use crate::pedigree::tree::PedigreeTree;
use crate::{AppError, AppState};

#[tauri::command]
pub async fn set_parents(
    state: State<'_, AppState>,
    child_id: String,
    sire_id: Option<String>,
    dam_id: Option<String>,
) -> Result<(), AppError> {
    pedigree_repo::set_parents(
        &state.pool,
        &child_id,
        sire_id.as_deref(),
        dam_id.as_deref(),
    )
    .await
}

#[tauri::command]
pub async fn get_pedigree(
    state: State<'_, AppState>,
    cat_id: String,
    generations: u8,
) -> Result<PedigreeTree, AppError> {
    pedigree_repo::get_pedigree(&state.pool, &cat_id, generations).await
}
