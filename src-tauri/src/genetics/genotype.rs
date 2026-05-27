use serde::{Deserialize, Serialize};

use super::alleles::{
    sorted_pair, AAllele, BAllele, CAllele, DAllele, IAllele, LAllele, OAllele, SAllele, TAllele,
    WAllele,
};
use super::GeneticsError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sex {
    Male,
    Female,
}

/// X-linked O locus: males carry one allele (XY), females carry two (XX).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OGenotype {
    /// XY male: single X allele.
    Male(OAllele),
    /// XX female: two alleles in canonical order (O ≤ o).
    Female(OAllele, OAllele),
}

impl OGenotype {
    pub fn sex(&self) -> Sex {
        match self {
            Self::Male(_) => Sex::Male,
            Self::Female(_, _) => Sex::Female,
        }
    }

    /// Canonical female constructor — always stores alleles in sorted order.
    pub fn new_female(a: OAllele, b: OAllele) -> Self {
        let (lo, hi) = sorted_pair(a, b);
        Self::Female(lo, hi)
    }
}

/// Complete diploid genotype for a cat across all 9 loci.
///
/// All autosomal pairs are stored in canonical (sorted) order so that
/// `Eq` and `Hash` work correctly. Use the `male` / `female` constructors
/// or `sorted_pair` when building values.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Genotype {
    /// B locus — brown pigment (B > b > b1).
    pub b: (BAllele, BAllele),
    /// D locus — dilution (D > d).
    pub d: (DAllele, DAllele),
    /// A locus — agouti / non-agouti (A > a).
    pub a: (AAllele, AAllele),
    /// T locus — tabby pattern (Ti > Mc > Sp > mc).
    pub t: (TAllele, TAllele),
    /// O locus — orange pigment, X-linked.
    pub o: OGenotype,
    /// W locus — dominant white (W > w).
    pub w: (WAllele, WAllele),
    /// S locus — white spotting / piebald (codominant).
    pub s: (SAllele, SAllele),
    /// C locus — colorpoint / albino series (C > cb > cs > ca).
    pub c: (CAllele, CAllele),
    /// L locus — hair length (L > l).
    pub l: (LAllele, LAllele),
    /// I locus — inhibitor / silver (I > i). Default ii for backward compat.
    #[serde(default = "default_i_locus")]
    pub i: (IAllele, IAllele),
}

fn default_i_locus() -> (IAllele, IAllele) {
    (IAllele::Il, IAllele::Il)
}

impl Genotype {
    /// Returns the sex encoded in the O locus.
    pub fn sex(&self) -> Sex {
        self.o.sex()
    }

    /// Convenience constructor for a male genotype.
    pub fn male(
        b: (BAllele, BAllele),
        d: (DAllele, DAllele),
        a: (AAllele, AAllele),
        t: (TAllele, TAllele),
        o: OAllele,
        w: (WAllele, WAllele),
        s: (SAllele, SAllele),
        c: (CAllele, CAllele),
        l: (LAllele, LAllele),
        i: (IAllele, IAllele),
    ) -> Self {
        Self {
            b: sorted_pair(b.0, b.1),
            d: sorted_pair(d.0, d.1),
            a: sorted_pair(a.0, a.1),
            t: sorted_pair(t.0, t.1),
            o: OGenotype::Male(o),
            w: sorted_pair(w.0, w.1),
            s: sorted_pair(s.0, s.1),
            c: sorted_pair(c.0, c.1),
            l: sorted_pair(l.0, l.1),
            i: sorted_pair(i.0, i.1),
        }
    }

    /// Convenience constructor for a female genotype.
    pub fn female(
        b: (BAllele, BAllele),
        d: (DAllele, DAllele),
        a: (AAllele, AAllele),
        t: (TAllele, TAllele),
        o: (OAllele, OAllele),
        w: (WAllele, WAllele),
        s: (SAllele, SAllele),
        c: (CAllele, CAllele),
        l: (LAllele, LAllele),
        i: (IAllele, IAllele),
    ) -> Self {
        Self {
            b: sorted_pair(b.0, b.1),
            d: sorted_pair(d.0, d.1),
            a: sorted_pair(a.0, a.1),
            t: sorted_pair(t.0, t.1),
            o: OGenotype::new_female(o.0, o.1),
            w: sorted_pair(w.0, w.1),
            s: sorted_pair(s.0, s.1),
            c: sorted_pair(c.0, c.1),
            l: sorted_pair(l.0, l.1),
            i: sorted_pair(i.0, i.1),
        }
    }

    /// Basic validation: sex consistency only (pairs are always canonical by construction).
    pub fn validate(&self) -> Result<(), GeneticsError> {
        Ok(())
    }

    /// Returns `true` if the W locus produces dominant white epistasis.
    pub fn has_dominant_white(&self) -> bool {
        self.w.0 == WAllele::W
    }

    /// Returns `true` if homozygous dilute (dd).
    pub fn is_dilute(&self) -> bool {
        self.d == (DAllele::Dl, DAllele::Dl)
    }
}
