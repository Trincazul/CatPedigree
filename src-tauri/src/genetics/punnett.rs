use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::alleles::{sorted_pair, AAllele, BAllele, CAllele, DAllele, IAllele, LAllele, OAllele, SAllele, TAllele, WAllele};
use super::genotype::{Genotype, OGenotype, Sex};
use super::phenotype::{derive_phenotype, Phenotype};
use super::GeneticsError;

// ── Output types ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OffspringOutcome {
    pub genotype: Genotype,
    pub probability: f64,
    pub phenotype: Phenotype,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BreedingResult {
    /// One entry per distinct offspring genotype, ordered by probability desc.
    pub outcomes: Vec<OffspringOutcome>,
    /// Aggregated by phenotype (ems_code + sex), ordered by probability desc.
    pub by_phenotype: Vec<(Phenotype, f64)>,
    pub total_genotypic_combinations: usize,
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// Cross a single autosomal locus and return (genotype_pair → probability).
fn cross_locus<A>(p1: (A, A), p2: (A, A)) -> Vec<((A, A), f64)>
where
    A: Copy + Eq + std::hash::Hash + Ord,
{
    let raw = [
        (p1.0, p2.0),
        (p1.0, p2.1),
        (p1.1, p2.0),
        (p1.1, p2.1),
    ];
    let mut map: HashMap<(A, A), f64> = HashMap::new();
    for (a, b) in raw {
        *map.entry(sorted_pair(a, b)).or_default() += 0.25;
    }
    map.into_iter().collect()
}

/// Male offspring inherit Y from sire, one X from dam.
fn cross_o_male(dam_o: &OGenotype) -> Vec<(OGenotype, f64)> {
    match dam_o {
        OGenotype::Female(a, b) => {
            if a == b {
                vec![(OGenotype::Male(*a), 1.0)]
            } else {
                vec![(OGenotype::Male(*a), 0.5), (OGenotype::Male(*b), 0.5)]
            }
        }
        OGenotype::Male(_) => panic!("dam must be female"),
    }
}

/// Female offspring inherit X from sire + one X from dam.
fn cross_o_female(sire_o: &OGenotype, dam_o: &OGenotype) -> Vec<(OGenotype, f64)> {
    let sire_allele = match sire_o {
        OGenotype::Male(a) => *a,
        OGenotype::Female(_, _) => panic!("sire must be male"),
    };
    let (da, db) = match dam_o {
        OGenotype::Female(a, b) => (*a, *b),
        OGenotype::Male(_) => panic!("dam must be female"),
    };
    let mut map: HashMap<(OAllele, OAllele), f64> = HashMap::new();
    for (dam_allele, p) in [(da, 0.5), (db, 0.5)] {
        let key = sorted_pair(sire_allele, dam_allele);
        *map.entry(key).or_default() += p;
    }
    map.into_iter()
        .map(|((a, b), p)| (OGenotype::Female(a, b), p))
        .collect()
}

// ── Public API ────────────────────────────────────────────────────────────────

/// Compute the full offspring distribution for a sire × dam crossing.
pub fn cross(sire: &Genotype, dam: &Genotype) -> Result<BreedingResult, GeneticsError> {
    if !matches!(sire.o, OGenotype::Male(_)) {
        return Err(GeneticsError::InvalidGenotype("sire must be male".into()));
    }
    if !matches!(dam.o, OGenotype::Female(_, _)) {
        return Err(GeneticsError::InvalidGenotype("dam must be female".into()));
    }

    let b_dist = cross_locus(sire.b, dam.b);
    let d_dist = cross_locus(sire.d, dam.d);
    let a_dist = cross_locus(sire.a, dam.a);
    let t_dist = cross_locus(sire.t, dam.t);
    let w_dist = cross_locus(sire.w, dam.w);
    let s_dist = cross_locus(sire.s, dam.s);
    let c_dist = cross_locus(sire.c, dam.c);
    let l_dist = cross_locus(sire.l, dam.l);
    let i_dist = cross_locus(sire.i, dam.i);

    let o_male = cross_o_male(&dam.o);
    let o_female = cross_o_female(&sire.o, &dam.o);

    let mut geno_map: HashMap<Genotype, f64> = HashMap::new();

    for (b, pb) in &b_dist {
    for (d, pd) in &d_dist {
    for (a, pa) in &a_dist {
    for (t, pt) in &t_dist {
    for (w, pw) in &w_dist {
    for (s, ps) in &s_dist {
    for (c, pc) in &c_dist {
    for (l, pl) in &l_dist {
    for (i, pi) in &i_dist {
        let auto_p = pb * pd * pa * pt * pw * ps * pc * pl * pi;

        // Male offspring (sex probability = 0.5)
        for (o, po) in &o_male {
            let p = 0.5 * auto_p * po;
            let g = Genotype {
                b: *b, d: *d, a: *a, t: *t,
                o: o.clone(),
                w: *w, s: *s, c: *c, l: *l, i: *i,
            };
            *geno_map.entry(g).or_default() += p;
        }

        // Female offspring (sex probability = 0.5)
        for (o, po) in &o_female {
            let p = 0.5 * auto_p * po;
            let g = Genotype {
                b: *b, d: *d, a: *a, t: *t,
                o: o.clone(),
                w: *w, s: *s, c: *c, l: *l, i: *i,
            };
            *geno_map.entry(g).or_default() += p;
        }
    }}}}}}}}}

    let total = geno_map.len();
    let mut outcomes: Vec<OffspringOutcome> = geno_map
        .into_iter()
        .map(|(g, p)| {
            let phenotype = derive_phenotype(&g);
            OffspringOutcome { probability: p, phenotype, genotype: g }
        })
        .collect();
    outcomes.sort_by(|a, b| b.probability.partial_cmp(&a.probability).unwrap_or(std::cmp::Ordering::Equal));

    // Group by phenotype key (ems_code + sex description).
    let mut pheno_map: HashMap<String, (Phenotype, f64)> = HashMap::new();
    for o in &outcomes {
        let key = format!("{:?}:{}", o.phenotype.sex, o.phenotype.ems_code);
        let entry = pheno_map.entry(key).or_insert_with(|| (o.phenotype.clone(), 0.0));
        entry.1 += o.probability;
    }
    let mut by_phenotype: Vec<(Phenotype, f64)> = pheno_map.into_values().collect();
    by_phenotype.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    Ok(BreedingResult {
        outcomes,
        by_phenotype,
        total_genotypic_combinations: total,
    })
}

/// Returns the sum of all probabilities in a result (must be ~1.0).
pub fn total_probability(result: &BreedingResult) -> f64 {
    result.outcomes.iter().map(|o| o.probability).sum()
}
