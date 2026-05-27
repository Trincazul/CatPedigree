use serde::{Deserialize, Serialize};

use crate::domain::Cat;

/// A node in the pedigree tree. `sire` and `dam` are boxed to keep the
/// recursive type on the heap.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PedigreeNode {
    pub cat: Cat,
    /// 0 = focal cat, 1 = parent, 2 = grandparent, …
    pub generation: u8,
    pub sire: Option<Box<PedigreeNode>>,
    pub dam: Option<Box<PedigreeNode>>,
}

/// A fully-resolved pedigree tree up to `max_generations` deep.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PedigreeTree {
    pub root: PedigreeNode,
    pub max_generations: u8,
}
