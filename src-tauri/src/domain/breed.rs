use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Breed {
    pub code: String,
    pub name: String,
    pub long_hair: bool,
}
