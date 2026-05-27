use serde::{Deserialize, Serialize};

use crate::genetics::genotype::{Genotype, Sex};

/// A cat record as stored/returned from the database.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cat {
    pub id: String,
    pub name: String,
    pub sex: Sex,
    pub birth_date: Option<String>,
    pub breed_code: String,
    pub registration_number: Option<String>,
    pub genotype: Genotype,
    pub notes: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Input for creating a new cat.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewCatInput {
    pub name: String,
    pub sex: Sex,
    pub birth_date: Option<String>,
    pub breed_code: String,
    pub registration_number: Option<String>,
    pub genotype: Genotype,
    pub notes: Option<String>,
}

/// Input for updating an existing cat (all fields optional).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCatInput {
    pub name: Option<String>,
    pub birth_date: Option<String>,
    pub breed_code: Option<String>,
    pub registration_number: Option<String>,
    pub genotype: Option<Genotype>,
    pub notes: Option<String>,
}

/// Filter parameters for listing cats.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CatFilter {
    pub sex: Option<Sex>,
    pub breed_code: Option<String>,
    pub name_contains: Option<String>,
}
