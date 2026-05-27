#[cfg(test)]
mod tests {
    use crate::genetics::{
        alleles::*,
        genotype::{Genotype, OGenotype, Sex},
        phenotype::{
            derive_phenotype, BaseColor, CoatLength, CoatPattern, ColorpointModifier,
            EumelaninColor, SilverModifier, TabbyPattern, WhitePattern,
        },
        punnett::{cross, total_probability},
    };
    use std::collections::HashMap;

    // ── Helpers ───────────────────────────────────────────────────────────────

    fn default_male(o: OAllele) -> Genotype {
        Genotype::male(
            (BAllele::B, BAllele::B),
            (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al),
            (TAllele::Mc, TAllele::Mc),
            o,
            (WAllele::Wl, WAllele::Wl),
            (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C),
            (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        )
    }

    fn default_female(o1: OAllele, o2: OAllele) -> Genotype {
        Genotype::female(
            (BAllele::B, BAllele::B),
            (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al),
            (TAllele::Mc, TAllele::Mc),
            (o1, o2),
            (WAllele::Wl, WAllele::Wl),
            (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C),
            (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        )
    }

    fn b_distribution(results: &[crate::genetics::punnett::OffspringOutcome])
        -> HashMap<(BAllele, BAllele), f64>
    {
        let mut map = HashMap::new();
        for o in results {
            *map.entry(o.genotype.b).or_default() += o.probability;
        }
        map
    }

    fn l_distribution(results: &[crate::genetics::punnett::OffspringOutcome])
        -> HashMap<(LAllele, LAllele), f64>
    {
        let mut map = HashMap::new();
        for o in results {
            *map.entry(o.genotype.l).or_default() += o.probability;
        }
        map
    }

    fn c_distribution(results: &[crate::genetics::punnett::OffspringOutcome])
        -> HashMap<(CAllele, CAllele), f64>
    {
        let mut map = HashMap::new();
        for o in results {
            *map.entry(o.genotype.c).or_default() += o.probability;
        }
        map
    }

    // ── Test 1: BB × bb → 100 % Bb ───────────────────────────────────────────

    #[test]
    fn t01_bb_x_bl_bl_gives_all_b_bl() {
        let sire = Genotype::male(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let dam = Genotype::female(
            (BAllele::Bl, BAllele::Bl), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            (OAllele::Ol, OAllele::Ol),
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let res = cross(&sire, &dam).unwrap();
        let dist = b_distribution(&res.outcomes);
        assert_eq!(dist.len(), 1);
        let p = dist[&(BAllele::B, BAllele::Bl)];
        assert!((p - 1.0).abs() < 1e-9, "expected 100% Bb, got {p}");
    }

    // ── Test 2: Bb × Bb → 25% BB / 50% Bb / 25% bb ─────────────────────────

    #[test]
    fn t02_bl_cross_gives_mendelian_ratio() {
        let sire = Genotype::male(
            (BAllele::B, BAllele::Bl), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let dam = Genotype::female(
            (BAllele::B, BAllele::Bl), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            (OAllele::Ol, OAllele::Ol),
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let res = cross(&sire, &dam).unwrap();
        let dist = b_distribution(&res.outcomes);
        let bb = dist[&(BAllele::B, BAllele::B)];
        let bbl = dist[&(BAllele::B, BAllele::Bl)];
        let blbl = dist[&(BAllele::Bl, BAllele::Bl)];
        assert!((bb - 0.25).abs() < 1e-9, "BB={bb}");
        assert!((bbl - 0.50).abs() < 1e-9, "Bb={bbl}");
        assert!((blbl - 0.25).abs() < 1e-9, "bb={blbl}");
    }

    // ── Test 3: DD × dd → 100% Dd, dense phenotype ───────────────────────────

    #[test]
    fn t03_dd_x_dd_gives_dense_carriers() {
        let sire = Genotype::male(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let dam = Genotype::female(
            (BAllele::B, BAllele::B), (DAllele::Dl, DAllele::Dl),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            (OAllele::Ol, OAllele::Ol),
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let res = cross(&sire, &dam).unwrap();
        for o in &res.outcomes {
            assert_eq!(o.genotype.d, (DAllele::D, DAllele::Dl), "expected all Dd");
            assert!(
                !matches!(o.phenotype.base_color, BaseColor::Eumelanin(EumelaninColor::Blue)),
                "no offspring should be dilute"
            );
        }
        assert!((total_probability(&res) - 1.0).abs() < 1e-9);
    }

    // ── Test 4: solid black × red female → daughters tortie, sons red ────────

    #[test]
    fn t04_black_x_red_tortie_daughters_red_sons() {
        let sire = Genotype::male(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let dam = Genotype::female(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            (OAllele::O, OAllele::O),
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let res = cross(&sire, &dam).unwrap();

        for o in &res.outcomes {
            match o.genotype.sex() {
                Sex::Male => {
                    assert!(
                        matches!(o.phenotype.base_color, BaseColor::Red),
                        "sons must be red, got {:?}", o.phenotype.base_color
                    );
                }
                Sex::Female => {
                    assert!(
                        matches!(o.phenotype.base_color, BaseColor::Tortie(_)),
                        "daughters must be tortie, got {:?}", o.phenotype.base_color
                    );
                }
            }
        }
    }

    // ── Test 5: WW × ww → 100% Ww, all white ────────────────────────────────

    #[test]
    fn t05_ww_x_ww_all_dominant_white() {
        let sire = Genotype::male(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            OAllele::Ol,
            (WAllele::W, WAllele::W), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let dam = Genotype::female(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            (OAllele::Ol, OAllele::Ol),
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let res = cross(&sire, &dam).unwrap();
        for o in &res.outcomes {
            assert_eq!(o.genotype.w, (WAllele::W, WAllele::Wl), "all must be Ww");
            assert_eq!(o.phenotype.base_color, BaseColor::DominantWhite);
        }
        assert!((total_probability(&res) - 1.0).abs() < 1e-9);
    }

    // ── Test 6: Ll × Ll → 25% long hair ─────────────────────────────────────

    #[test]
    fn t06_ll_x_ll_quarter_long_hair() {
        let sire = Genotype::male(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::Ll),
            (IAllele::Il, IAllele::Il),
        );
        let dam = Genotype::female(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            (OAllele::Ol, OAllele::Ol),
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::Ll),
            (IAllele::Il, IAllele::Il),
        );
        let res = cross(&sire, &dam).unwrap();
        let dist = l_distribution(&res.outcomes);
        let long = dist[&(LAllele::Ll, LAllele::Ll)];
        assert!((long - 0.25).abs() < 1e-9, "25% long hair expected, got {long}");
    }

    // ── Test 7: cscs × cscs → 100% colorpoint ───────────────────────────────

    #[test]
    fn t07_cscs_x_cscs_all_colorpoint() {
        let sire = Genotype::male(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::Cs, CAllele::Cs), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let dam = Genotype::female(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            (OAllele::Ol, OAllele::Ol),
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::Cs, CAllele::Cs), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let res = cross(&sire, &dam).unwrap();
        let dist = c_distribution(&res.outcomes);
        assert_eq!(dist.len(), 1);
        let p = dist[&(CAllele::Cs, CAllele::Cs)];
        assert!((p - 1.0).abs() < 1e-9, "100% cscs expected, got {p}");
        for o in &res.outcomes {
            assert_eq!(o.phenotype.colorpoint, ColorpointModifier::Colorpoint);
        }
    }

    // ── Test 8: probability sum = 1.0 for any cross ──────────────────────────

    #[test]
    fn t08_probability_sums_to_one() {
        let sire = Genotype::male(
            (BAllele::B, BAllele::Bl),
            (DAllele::D, DAllele::Dl),
            (AAllele::A, AAllele::Al),
            (TAllele::Mc, TAllele::Mcc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl),
            (SAllele::S, SAllele::Sl),
            (CAllele::C, CAllele::Cs),
            (LAllele::L, LAllele::Ll),
            (IAllele::I, IAllele::Il),
        );
        let dam = Genotype::female(
            (BAllele::Bl, BAllele::B1),
            (DAllele::Dl, DAllele::Dl),
            (AAllele::A, AAllele::Al),
            (TAllele::Ti, TAllele::Mcc),
            (OAllele::O, OAllele::Ol),
            (WAllele::Wl, WAllele::Wl),
            (SAllele::S, SAllele::S),
            (CAllele::Cb, CAllele::Cs),
            (LAllele::Ll, LAllele::Ll),
            (IAllele::I, IAllele::Il),
        );
        let res = cross(&sire, &dam).unwrap();
        let total = total_probability(&res);
        assert!((total - 1.0).abs() < 1e-9, "probability sum = {total}");
    }

    // ── Test 9: invalid sex combination → error ───────────────────────────────

    #[test]
    fn t09_female_sire_returns_error() {
        let not_a_sire = default_female(OAllele::Ol, OAllele::Ol);
        let dam = default_female(OAllele::Ol, OAllele::Ol);
        let result = cross(&not_a_sire, &dam);
        assert!(result.is_err(), "cross with female sire must fail");
    }

    #[test]
    fn t09b_male_dam_returns_error() {
        let sire = default_male(OAllele::Ol);
        let not_a_dam = default_male(OAllele::Ol);
        let result = cross(&sire, &not_a_dam);
        assert!(result.is_err(), "cross with male dam must fail");
    }

    // ── Test 10: Russian Blue × Russian Blue → 100% blue solid ───────────────

    #[test]
    fn t10_russian_blue_cross() {
        let sire = Genotype::male(
            (BAllele::B, BAllele::B), (DAllele::Dl, DAllele::Dl),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let dam = Genotype::female(
            (BAllele::B, BAllele::B), (DAllele::Dl, DAllele::Dl),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            (OAllele::Ol, OAllele::Ol),
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let res = cross(&sire, &dam).unwrap();
        for o in &res.outcomes {
            assert_eq!(
                o.phenotype.base_color,
                BaseColor::Eumelanin(EumelaninColor::Blue),
                "expected blue solid, got {:?}", o.phenotype.base_color
            );
            assert_eq!(o.phenotype.pattern, CoatPattern::Solid);
        }
    }

    // ── Test 11: C × cscs → 100% Ccs, full color carriers ───────────────────

    #[test]
    fn t11_c_x_cscs_all_carriers() {
        let sire = Genotype::male(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let dam = Genotype::female(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            (OAllele::Ol, OAllele::Ol),
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::Cs, CAllele::Cs), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let res = cross(&sire, &dam).unwrap();
        for o in &res.outcomes {
            assert_eq!(o.genotype.c, (CAllele::C, CAllele::Cs));
            assert_eq!(o.phenotype.colorpoint, ColorpointModifier::FullColor);
            assert!(o.phenotype.carriers.iter().any(|c| c.contains("colorpoint")));
        }
    }

    // ── Test 12: cbcb × cscs → 100% cbcs (mink) ─────────────────────────────

    #[test]
    fn t12_cbcb_x_cscs_all_mink() {
        let sire = Genotype::male(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::Cb, CAllele::Cb), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let dam = Genotype::female(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            (OAllele::Ol, OAllele::Ol),
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::Cs, CAllele::Cs), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let res = cross(&sire, &dam).unwrap();
        for o in &res.outcomes {
            assert_eq!(o.genotype.c, (CAllele::Cb, CAllele::Cs));
            assert_eq!(o.phenotype.colorpoint, ColorpointModifier::Mink);
        }
    }

    // ── Test 13: XO male × oo female → sons all red, daughters all tortie ────

    #[test]
    fn t13_red_male_x_non_red_female_offspring() {
        let sire = default_male(OAllele::O);
        let dam = default_female(OAllele::Ol, OAllele::Ol);
        let res = cross(&sire, &dam).unwrap();
        for o in &res.outcomes {
            match o.genotype.sex() {
                Sex::Male => assert!(
                    matches!(o.phenotype.base_color, BaseColor::Red),
                    "sons of red sire × non-red dam inherit Xo → eumelanin"
                ),
                Sex::Female => assert!(
                    matches!(o.phenotype.base_color, BaseColor::Tortie(_)),
                    "daughters get sire's O → tortie"
                ),
            }
        }
    }

    // ── Test 14: probability = 1.0 for simple cross ───────────────────────────

    #[test]
    fn t14_simple_cross_sums_to_one() {
        let sire = default_male(OAllele::Ol);
        let dam = default_female(OAllele::Ol, OAllele::Ol);
        let res = cross(&sire, &dam).unwrap();
        let total = total_probability(&res);
        assert!((total - 1.0).abs() < 1e-9);
    }

    // ── Test 15: solid black male phenotype ──────────────────────────────────

    #[test]
    fn t15_solid_black_male_phenotype() {
        let g = default_male(OAllele::Ol);
        let ph = derive_phenotype(&g);
        assert_eq!(ph.sex, Sex::Male);
        assert_eq!(ph.base_color, BaseColor::Eumelanin(EumelaninColor::Black));
        assert_eq!(ph.pattern, CoatPattern::Solid);
        assert_eq!(ph.white_pattern, WhitePattern::None);
        assert_eq!(ph.colorpoint, ColorpointModifier::FullColor);
        assert_eq!(ph.coat_length, CoatLength::Short);
        assert_eq!(ph.silver, SilverModifier::None);
    }

    // ── Test 16: tortie female phenotype ─────────────────────────────────────

    #[test]
    fn t16_tortie_female_phenotype() {
        let g = default_female(OAllele::O, OAllele::Ol);
        let ph = derive_phenotype(&g);
        assert_eq!(ph.sex, Sex::Female);
        assert!(matches!(ph.base_color, BaseColor::Tortie(EumelaninColor::Black)));
    }

    // ── Test 17: blue colorpoint phenotype ───────────────────────────────────

    #[test]
    fn t17_blue_colorpoint_phenotype() {
        let g = Genotype::male(
            (BAllele::B, BAllele::B), (DAllele::Dl, DAllele::Dl),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::Cs, CAllele::Cs), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let ph = derive_phenotype(&g);
        assert_eq!(ph.base_color, BaseColor::Eumelanin(EumelaninColor::Blue));
        assert_eq!(ph.colorpoint, ColorpointModifier::Colorpoint);
        assert_eq!(ph.ems_code, "a 31");
    }

    // ── Test 18: ticked tabby phenotype ──────────────────────────────────────

    #[test]
    fn t18_ticked_tabby_phenotype() {
        let g = Genotype::male(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::A, AAllele::Al), (TAllele::Ti, TAllele::Mcc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let ph = derive_phenotype(&g);
        assert_eq!(ph.pattern, CoatPattern::Tabby(TabbyPattern::Ticked));
        assert_eq!(ph.ems_code, "n 24");
    }

    // ── Test 19: classic tabby ────────────────────────────────────────────────

    #[test]
    fn t19_classic_tabby_phenotype() {
        let g = Genotype::female(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::A, AAllele::Al), (TAllele::Mcc, TAllele::Mcc),
            (OAllele::Ol, OAllele::Ol),
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let ph = derive_phenotype(&g);
        assert_eq!(ph.pattern, CoatPattern::Tabby(TabbyPattern::Classic));
        assert_eq!(ph.ems_code, "n 21");
    }

    // ── Test 20: bicolor (Ss) ────────────────────────────────────────────────

    #[test]
    fn t20_bicolor_phenotype() {
        let g = Genotype::male(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl), (SAllele::S, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let ph = derive_phenotype(&g);
        assert_eq!(ph.white_pattern, WhitePattern::Bicolor);
        assert!(ph.ems_code.contains("03"));
    }

    // ── Test 21: high white (SS) ─────────────────────────────────────────────

    #[test]
    fn t21_high_white_ss_phenotype() {
        let g = Genotype::male(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl), (SAllele::S, SAllele::S),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let ph = derive_phenotype(&g);
        assert_eq!(ph.white_pattern, WhitePattern::HighWhite);
        assert!(ph.ems_code.contains("09"));
    }

    // ── Test 22: dominant white epistatic ────────────────────────────────────

    #[test]
    fn t22_dominant_white_epistatic() {
        let g = Genotype::male(
            (BAllele::B, BAllele::Bl),
            (DAllele::D, DAllele::Dl),
            (AAllele::A, AAllele::Al),
            (TAllele::Mc, TAllele::Mcc),
            OAllele::Ol,
            (WAllele::W, WAllele::Wl),
            (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::Cs),
            (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let ph = derive_phenotype(&g);
        assert_eq!(ph.base_color, BaseColor::DominantWhite);
        assert_eq!(ph.ems_code, "w");
        assert!(ph.carriers.iter().any(|c| c.contains("chocolate")), "should carry chocolate");
        assert!(ph.carriers.iter().any(|c| c.contains("colorpoint")), "should carry colorpoint");
    }

    // ── Test 23: long hair phenotype ─────────────────────────────────────────

    #[test]
    fn t23_long_hair_phenotype() {
        let g = Genotype::female(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            (OAllele::Ol, OAllele::Ol),
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::Ll, LAllele::Ll),
            (IAllele::Il, IAllele::Il),
        );
        let ph = derive_phenotype(&g);
        assert_eq!(ph.coat_length, CoatLength::Long);
        assert!(ph.description_pt.contains("pelo longo"));
    }

    // ── Test 24: mink (cbcs) phenotype ───────────────────────────────────────

    #[test]
    fn t24_mink_phenotype() {
        let g = Genotype::male(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::Cb, CAllele::Cs), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let ph = derive_phenotype(&g);
        assert_eq!(ph.colorpoint, ColorpointModifier::Mink);
        assert_eq!(ph.ems_code, "n 32");
    }

    // ── Test 25: chocolate solid ──────────────────────────────────────────────

    #[test]
    fn t25_chocolate_solid_phenotype() {
        let g = Genotype::male(
            (BAllele::Bl, BAllele::Bl), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let ph = derive_phenotype(&g);
        assert_eq!(ph.base_color, BaseColor::Eumelanin(EumelaninColor::Chocolate));
        assert_eq!(ph.ems_code, "b");
    }

    // ── Test 26: cinnamon solid ───────────────────────────────────────────────

    #[test]
    fn t26_cinnamon_solid_phenotype() {
        let g = Genotype::male(
            (BAllele::B1, BAllele::B1), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let ph = derive_phenotype(&g);
        assert_eq!(ph.base_color, BaseColor::Eumelanin(EumelaninColor::Cinnamon));
        assert_eq!(ph.ems_code, "o");
    }

    // ── Test 27: fawn (cinnamon + dilute) ────────────────────────────────────

    #[test]
    fn t27_fawn_phenotype() {
        let g = Genotype::male(
            (BAllele::B1, BAllele::B1), (DAllele::Dl, DAllele::Dl),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let ph = derive_phenotype(&g);
        assert_eq!(ph.base_color, BaseColor::Eumelanin(EumelaninColor::Fawn));
        assert_eq!(ph.ems_code, "p");
    }

    // ── Test 28: cream male ───────────────────────────────────────────────────

    #[test]
    fn t28_cream_male_phenotype() {
        let g = Genotype::male(
            (BAllele::B, BAllele::B), (DAllele::Dl, DAllele::Dl),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            OAllele::O,
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let ph = derive_phenotype(&g);
        assert_eq!(ph.base_color, BaseColor::Cream);
    }

    // ── Test 29: blue tortie female ──────────────────────────────────────────

    #[test]
    fn t29_blue_tortie_phenotype() {
        let g = Genotype::female(
            (BAllele::B, BAllele::B), (DAllele::Dl, DAllele::Dl),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            (OAllele::O, OAllele::Ol),
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let ph = derive_phenotype(&g);
        assert_eq!(ph.base_color, BaseColor::Tortie(EumelaninColor::Blue));
        assert_eq!(ph.ems_code, "g");
    }

    // ── Test 30: albino phenotype ─────────────────────────────────────────────

    #[test]
    fn t30_albino_phenotype() {
        let g = Genotype::male(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::Cl, CAllele::Cl), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let ph = derive_phenotype(&g);
        assert_eq!(ph.base_color, BaseColor::Albino);
        assert_eq!(ph.ems_code, "w");
    }

    // ── Test 31: sepia (cbcb) phenotype ──────────────────────────────────────

    #[test]
    fn t31_sepia_phenotype() {
        let g = Genotype::male(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::Cb, CAllele::Cb), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let ph = derive_phenotype(&g);
        assert_eq!(ph.colorpoint, ColorpointModifier::Sepia);
        assert_eq!(ph.ems_code, "n 33");
    }

    // ── Test 32: carriers reported correctly ─────────────────────────────────

    #[test]
    fn t32_carriers_reported() {
        let g = Genotype::male(
            (BAllele::B, BAllele::Bl),
            (DAllele::D, DAllele::Dl),
            (AAllele::Al, AAllele::Al),
            (TAllele::Mc, TAllele::Mc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl),
            (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::Cs),
            (LAllele::L, LAllele::Ll),
            (IAllele::Il, IAllele::Il),
        );
        let ph = derive_phenotype(&g);
        let carriers = &ph.carriers;
        assert!(carriers.iter().any(|c| c.contains("chocolate")));
        assert!(carriers.iter().any(|c| c.contains("diluído")));
        assert!(carriers.iter().any(|c| c.contains("colorpoint")));
        assert!(carriers.iter().any(|c| c.contains("pelo longo")));
    }

    // ── Test 33: no carriers for homozygous dominant ──────────────────────────

    #[test]
    fn t33_no_false_carriers() {
        let g = Genotype::male(
            (BAllele::B, BAllele::B),
            (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al),
            (TAllele::Mc, TAllele::Mc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl),
            (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C),
            (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let ph = derive_phenotype(&g);
        assert!(ph.carriers.is_empty(), "no carriers expected, got {:?}", ph.carriers);
    }

    // ── Test 34: prob sum for maximally heterozygous parents = 1.0 ───────────

    #[test]
    fn t34_prob_sum_max_heterozygous() {
        let sire = Genotype::male(
            (BAllele::B, BAllele::B1),
            (DAllele::D, DAllele::Dl),
            (AAllele::A, AAllele::Al),
            (TAllele::Ti, TAllele::Sp),
            OAllele::O,
            (WAllele::W, WAllele::Wl),
            (SAllele::S, SAllele::Sl),
            (CAllele::C, CAllele::Cb),
            (LAllele::L, LAllele::Ll),
            (IAllele::I, IAllele::Il),
        );
        let dam = Genotype::female(
            (BAllele::Bl, BAllele::B1),
            (DAllele::D, DAllele::Dl),
            (AAllele::A, AAllele::Al),
            (TAllele::Mc, TAllele::Mcc),
            (OAllele::O, OAllele::Ol),
            (WAllele::Wl, WAllele::Wl),
            (SAllele::S, SAllele::Sl),
            (CAllele::Cs, CAllele::Cl),
            (LAllele::Ll, LAllele::Ll),
            (IAllele::I, IAllele::Il),
        );
        let res = cross(&sire, &dam).unwrap();
        let total = total_probability(&res);
        assert!((total - 1.0).abs() < 1e-9, "total={total}");
    }

    // ── Test 35: red female always shows tabby ────────────────────────────────

    #[test]
    fn t35_red_female_always_tabby() {
        let g = Genotype::female(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mcc, TAllele::Mcc),
            (OAllele::O, OAllele::O),
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::Il, IAllele::Il),
        );
        let ph = derive_phenotype(&g);
        assert_eq!(ph.base_color, BaseColor::Red);
        assert!(matches!(ph.pattern, CoatPattern::Tabby(_)), "red must always be tabby");
    }

    // ── Test 36: black smoke phenotype (I_ + aa) ─────────────────────────────

    #[test]
    fn t36_black_smoke_phenotype() {
        let g = Genotype::male(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mc, TAllele::Mc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::I, IAllele::Il),
        );
        let ph = derive_phenotype(&g);
        assert_eq!(ph.silver, SilverModifier::Smoke);
        assert!(ph.ems_code.ends_with("s"), "EMS should end with s, got {}", ph.ems_code);
        assert!(ph.description_pt.contains("smoke"));
    }

    // ── Test 37: black silver tabby (I_ + A_) ────────────────────────────────

    #[test]
    fn t37_black_silver_tabby_phenotype() {
        let g = Genotype::male(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::A, AAllele::Al), (TAllele::Mcc, TAllele::Mcc),
            OAllele::Ol,
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::I, IAllele::I),
        );
        let ph = derive_phenotype(&g);
        assert_eq!(ph.silver, SilverModifier::Silver);
        assert!(ph.ems_code.ends_with("s"), "EMS should end with s, got {}", ph.ems_code);
        assert!(ph.description_pt.contains("silver"));
    }

    // ── Test 38: cameo (I_ + red) ────────────────────────────────────────────

    #[test]
    fn t38_cameo_phenotype() {
        let g = Genotype::male(
            (BAllele::B, BAllele::B), (DAllele::D, DAllele::D),
            (AAllele::Al, AAllele::Al), (TAllele::Mcc, TAllele::Mcc),
            OAllele::O,
            (WAllele::Wl, WAllele::Wl), (SAllele::Sl, SAllele::Sl),
            (CAllele::C, CAllele::C), (LAllele::L, LAllele::L),
            (IAllele::I, IAllele::Il),
        );
        let ph = derive_phenotype(&g);
        assert_eq!(ph.silver, SilverModifier::Cameo);
        assert!(ph.description_pt.contains("cameo"));
    }

    // ── Test 39: ii non-silver = SilverModifier::None ────────────────────────

    #[test]
    fn t39_non_silver_no_modifier() {
        let g = default_male(OAllele::Ol);
        let ph = derive_phenotype(&g);
        assert_eq!(ph.silver, SilverModifier::None);
        assert!(!ph.ems_code.contains('s'), "non-silver EMS must not contain s");
    }
}
