pub mod alleles;
pub mod genotype;
pub mod phenotype;
pub mod punnett;

#[cfg(test)]
mod tests;

pub use alleles::*;
pub use genotype::{Genotype, OGenotype, Sex};
pub use phenotype::{derive_phenotype, Phenotype};
pub use punnett::{cross, BreedingResult, OffspringOutcome};

#[derive(Debug, thiserror::Error)]
pub enum GeneticsError {
    #[error("invalid genotype: {0}")]
    InvalidGenotype(String),
}
