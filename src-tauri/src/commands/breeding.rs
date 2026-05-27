use serde::{Deserialize, Serialize};
use tauri::State;

use crate::db::cats_repo::fetch_cat;
use crate::genetics::genotype::Genotype;
use crate::genetics::punnett::{cross, BreedingResult};
use crate::{AppError, AppState};

/// Flattened result sent over IPC — avoids exposing internal Phenotype details.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BreedingResponse {
    pub by_phenotype: Vec<PhenotypeEntry>,
    pub total_genotypic_combinations: usize,
    pub total_probability_check: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhenotypeEntry {
    pub probability: f64,
    pub probability_pct: String,
    pub description_pt: String,
    pub ems_code: String,
    pub sex: String,
    pub coat_length: String,
    pub colorpoint: String,
    pub carriers: Vec<String>,
}

fn to_response(r: BreedingResult) -> BreedingResponse {
    let total_check: f64 = r.outcomes.iter().map(|o| o.probability).sum();

    let by_phenotype = r
        .by_phenotype
        .into_iter()
        .map(|(ph, prob)| PhenotypeEntry {
            probability: prob,
            probability_pct: format!("{:.1}%", prob * 100.0),
            description_pt: ph.description_pt,
            ems_code: ph.ems_code,
            sex: format!("{:?}", ph.sex).to_lowercase(),
            coat_length: format!("{:?}", ph.coat_length),
            colorpoint: format!("{:?}", ph.colorpoint),
            carriers: ph.carriers,
        })
        .collect();

    BreedingResponse {
        by_phenotype,
        total_genotypic_combinations: r.total_genotypic_combinations,
        total_probability_check: total_check,
    }
}

#[tauri::command]
pub async fn simulate_breeding(
    state: State<'_, AppState>,
    sire_id: String,
    dam_id: String,
) -> Result<BreedingResponse, AppError> {
    let sire = fetch_cat(&state.pool, &sire_id).await?;
    let dam = fetch_cat(&state.pool, &dam_id).await?;
    let result = cross(&sire.genotype, &dam.genotype)?;
    Ok(to_response(result))
}

#[tauri::command]
pub async fn simulate_hypothetical(
    sire_genotype: Genotype,
    dam_genotype: Genotype,
) -> Result<BreedingResponse, AppError> {
    let result = cross(&sire_genotype, &dam_genotype)?;
    Ok(to_response(result))
}
