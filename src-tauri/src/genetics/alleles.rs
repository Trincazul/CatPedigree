use serde::{Deserialize, Serialize};

/// B locus — brown pigmentation. B > b > b1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum BAllele {
    #[serde(rename = "B")]
    B,
    #[serde(rename = "b")]
    Bl,
    #[serde(rename = "b1")]
    B1,
}

/// D locus — dilution. D (dense) > d (dilute).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DAllele {
    #[serde(rename = "D")]
    D,
    #[serde(rename = "d")]
    Dl,
}

/// A locus — agouti. A (tabby) > a (solid/non-agouti).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum AAllele {
    #[serde(rename = "A")]
    A,
    #[serde(rename = "a")]
    Al,
}

/// T locus — tabby pattern. Ti > Mc > Sp > mc.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TAllele {
    /// Ticked (Abyssinian). Dominant over all other patterns.
    #[serde(rename = "Ti")]
    Ti,
    /// Mackerel tabby.
    #[serde(rename = "Mc")]
    Mc,
    /// Spotted — variant of mackerel.
    #[serde(rename = "Sp")]
    Sp,
    /// Classic / blotched tabby (mc). Recessive.
    #[serde(rename = "mc")]
    Mcc,
}

/// O locus allele — orange pigmentation. X-linked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum OAllele {
    #[serde(rename = "O")]
    O,
    #[serde(rename = "o")]
    Ol,
}

/// W locus — dominant white. W (masks all color) > w.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum WAllele {
    #[serde(rename = "W")]
    W,
    #[serde(rename = "w")]
    Wl,
}

/// S locus — white spotting / piebald. Codominant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SAllele {
    #[serde(rename = "S")]
    S,
    #[serde(rename = "s")]
    Sl,
}

/// C locus — colorpoint / albino series. C > cb > cs > c.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CAllele {
    /// Full color (wild-type).
    #[serde(rename = "C")]
    C,
    /// Burmese / sepia.
    #[serde(rename = "cb")]
    Cb,
    /// Siamese / colorpoint.
    #[serde(rename = "cs")]
    Cs,
    /// Albino (recessive, no pigmentation).
    #[serde(rename = "ca")]
    Cl,
}

/// L locus — hair length. L (short) > l (long).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum LAllele {
    #[serde(rename = "L")]
    L,
    #[serde(rename = "l")]
    Ll,
}

/// I locus — inhibitor / silver. I (silver/smoke) dominant over i.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum IAllele {
    #[serde(rename = "I")]
    I,
    #[serde(rename = "i")]
    Il,
}

/// Returns (a, b) sorted so that a ≤ b (most dominant allele first).
pub fn sorted_pair<A: Ord + Copy>(a: A, b: A) -> (A, A) {
    if a <= b { (a, b) } else { (b, a) }
}
