use serde::{Deserialize, Serialize};

use super::alleles::{AAllele, BAllele, CAllele, DAllele, IAllele, LAllele, OAllele, SAllele, TAllele, WAllele};
use super::genotype::{Genotype, OGenotype, Sex};

// ── Color components ─────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EumelaninColor {
    Black,
    Blue,
    Chocolate,
    Lilac,
    Cinnamon,
    Fawn,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BaseColor {
    Eumelanin(EumelaninColor),
    Red,
    Cream,
    /// Heterozygous-O female: eumelanin patches + red/cream patches.
    Tortie(EumelaninColor),
    DominantWhite,
    Albino,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TabbyPattern {
    Ticked,
    Mackerel,
    Spotted,
    Classic,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CoatPattern {
    Solid,
    Tabby(TabbyPattern),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WhitePattern {
    None,
    /// Ss — piebald / bicolor.
    Bicolor,
    /// SS — high-white (van / harlequin).
    HighWhite,
    /// W_ — dominant white masks the entire coat.
    DominantWhite,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ColorpointModifier {
    FullColor,
    /// cbcb
    Sepia,
    /// cbcs
    Mink,
    /// cscs (or cs + ca)
    Colorpoint,
    /// ca ca
    Albino,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CoatLength {
    Short,
    Long,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SilverModifier {
    /// ii — normal pigmentation
    None,
    /// I_ + aa — undercoat inhibited, solid base (smoke)
    Smoke,
    /// I_ + A_ — banded hair shaft on tabby (silver tabby / shaded / chinchilla)
    Silver,
    /// I_ + red/cream base (cameo)
    Cameo,
}

// ── Phenotype ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Phenotype {
    pub sex: Sex,
    pub base_color: BaseColor,
    pub pattern: CoatPattern,
    pub white_pattern: WhitePattern,
    pub colorpoint: ColorpointModifier,
    pub coat_length: CoatLength,
    /// Human-readable description in Portuguese.
    pub description_pt: String,
    /// FIFe EMS color/pattern code (breed code excluded).
    pub ems_code: String,
    /// Recessive alleles silently carried.
    pub carriers: Vec<String>,
    pub silver: SilverModifier,
}

// ── Derivation logic ──────────────────────────────────────────────────────────

pub fn derive_phenotype(g: &Genotype) -> Phenotype {
    let sex = g.sex();

    // Dominant white short-circuits everything.
    if g.has_dominant_white() {
        return dominant_white_phenotype(sex, g);
    }

    // C locus — check albino first.
    let colorpoint = derive_colorpoint(g.c);
    if colorpoint == ColorpointModifier::Albino {
        return albino_phenotype(sex, g, colorpoint);
    }

    let is_dilute = g.is_dilute();
    let eumelanin = derive_eumelanin(g.b, is_dilute);
    let (base_color, _is_tortie) = derive_base_color(sex, &g.o, eumelanin, is_dilute);
    let pattern = derive_pattern(&base_color, g.a, g.t);
    let white_pattern = derive_white_pattern(g.s);
    let coat_length = derive_coat_length(g.l);
    let silver = derive_silver(g.i, &base_color, g.a);
    let carriers = find_carriers(g);
    let ems_code = build_ems_code(&base_color, &pattern, &colorpoint, &white_pattern, &silver);
    let description_pt = build_description_pt(
        sex, &base_color, &pattern, &colorpoint, &white_pattern, &coat_length, &silver,
    );

    Phenotype {
        sex,
        base_color,
        pattern,
        white_pattern,
        colorpoint,
        coat_length,
        description_pt,
        ems_code,
        carriers,
        silver,
    }
}

fn dominant_white_phenotype(sex: Sex, g: &Genotype) -> Phenotype {
    Phenotype {
        sex,
        base_color: BaseColor::DominantWhite,
        pattern: CoatPattern::Solid,
        white_pattern: WhitePattern::DominantWhite,
        colorpoint: ColorpointModifier::FullColor,
        coat_length: derive_coat_length(g.l),
        description_pt: format!("{} branco dominante (W)", sex_pt(sex)),
        ems_code: "w".to_string(),
        carriers: find_carriers(g),
        silver: SilverModifier::None,
    }
}

fn albino_phenotype(sex: Sex, g: &Genotype, cp: ColorpointModifier) -> Phenotype {
    Phenotype {
        sex,
        base_color: BaseColor::Albino,
        pattern: CoatPattern::Solid,
        white_pattern: WhitePattern::None,
        colorpoint: cp,
        coat_length: derive_coat_length(g.l),
        description_pt: format!("{} albino", sex_pt(sex)),
        ems_code: "w".to_string(),
        carriers: find_carriers(g),
        silver: SilverModifier::None,
    }
}

fn derive_eumelanin(b: (BAllele, BAllele), is_dilute: bool) -> EumelaninColor {
    // Canonical pair: first allele ≤ second (most-dominant first).
    let dense = match b.0 {
        BAllele::B => EumelaninColor::Black,
        BAllele::Bl => EumelaninColor::Chocolate,
        BAllele::B1 => EumelaninColor::Cinnamon,
    };
    if is_dilute {
        match dense {
            EumelaninColor::Black => EumelaninColor::Blue,
            EumelaninColor::Chocolate => EumelaninColor::Lilac,
            EumelaninColor::Cinnamon => EumelaninColor::Fawn,
            other => other,
        }
    } else {
        dense
    }
}

fn derive_base_color(
    sex: Sex,
    o: &OGenotype,
    eumelanin: EumelaninColor,
    is_dilute: bool,
) -> (BaseColor, bool) {
    let red_color = if is_dilute { BaseColor::Cream } else { BaseColor::Red };

    match (sex, o) {
        (Sex::Male, OGenotype::Male(OAllele::O)) => (red_color, false),
        (Sex::Male, OGenotype::Male(OAllele::Ol)) => (BaseColor::Eumelanin(eumelanin), false),
        (Sex::Female, OGenotype::Female(OAllele::O, OAllele::O)) => (red_color, false),
        (Sex::Female, OGenotype::Female(OAllele::Ol, OAllele::Ol)) => {
            (BaseColor::Eumelanin(eumelanin), false)
        }
        // Canonical tortie: (O, Ol) — O < Ol in canonical order.
        (Sex::Female, OGenotype::Female(OAllele::O, OAllele::Ol)) => {
            (BaseColor::Tortie(eumelanin), true)
        }
        _ => (BaseColor::Eumelanin(eumelanin), false),
    }
}

fn derive_pattern(base: &BaseColor, a: (AAllele, AAllele), t: (TAllele, TAllele)) -> CoatPattern {
    let tabby_pattern = match t.0 {
        TAllele::Ti => TabbyPattern::Ticked,
        TAllele::Mc => TabbyPattern::Mackerel,
        TAllele::Sp => match t.1 {
            TAllele::Sp | TAllele::Mcc => TabbyPattern::Spotted,
            _ => TabbyPattern::Mackerel,
        },
        TAllele::Mcc => TabbyPattern::Classic,
    };

    match base {
        // Red and cream always display tabby (feomelanin has no solid).
        BaseColor::Red | BaseColor::Cream => CoatPattern::Tabby(tabby_pattern),
        // Tortie: eumelanin patches follow A locus.
        // aa tortie = "tortie" (EMS: f/g/h/…), A_ tortie = "torbie" (EMS: f 22/21/…).
        // Red patches always show tabby, but that doesn't add a tabby EMS code unless the
        // eumelanin patches also show tabby (i.e., agouti).
        BaseColor::Tortie(_) => {
            if a.0 == AAllele::A {
                CoatPattern::Tabby(tabby_pattern) // torbie
            } else {
                CoatPattern::Solid // plain tortie
            }
        }
        BaseColor::DominantWhite | BaseColor::Albino => CoatPattern::Solid,
        BaseColor::Eumelanin(_) => {
            if a.0 == AAllele::A {
                CoatPattern::Tabby(tabby_pattern)
            } else {
                CoatPattern::Solid
            }
        }
    }
}

fn derive_colorpoint(c: (CAllele, CAllele)) -> ColorpointModifier {
    match c {
        (CAllele::C, _) => ColorpointModifier::FullColor,
        (CAllele::Cb, CAllele::Cb) => ColorpointModifier::Sepia,
        (CAllele::Cb, CAllele::Cs) => ColorpointModifier::Mink,
        (CAllele::Cb, CAllele::Cl) => ColorpointModifier::Sepia,
        (CAllele::Cs, CAllele::Cs) => ColorpointModifier::Colorpoint,
        (CAllele::Cs, CAllele::Cl) => ColorpointModifier::Colorpoint,
        (CAllele::Cl, CAllele::Cl) => ColorpointModifier::Albino,
        _ => ColorpointModifier::FullColor,
    }
}

fn derive_white_pattern(s: (SAllele, SAllele)) -> WhitePattern {
    match s {
        (SAllele::S, SAllele::S) => WhitePattern::HighWhite,
        (SAllele::S, SAllele::Sl) => WhitePattern::Bicolor,
        _ => WhitePattern::None,
    }
}

fn derive_coat_length(l: (LAllele, LAllele)) -> CoatLength {
    if l == (LAllele::Ll, LAllele::Ll) {
        CoatLength::Long
    } else {
        CoatLength::Short
    }
}

fn derive_silver(i: (IAllele, IAllele), base: &BaseColor, a: (AAllele, AAllele)) -> SilverModifier {
    if i.0 != IAllele::I {
        return SilverModifier::None;
    }
    match base {
        BaseColor::Red | BaseColor::Cream => SilverModifier::Cameo,
        BaseColor::Tortie(_) => {
            if a.0 == AAllele::A { SilverModifier::Silver } else { SilverModifier::Smoke }
        }
        _ => {
            if a.0 == AAllele::A { SilverModifier::Silver } else { SilverModifier::Smoke }
        }
    }
}

fn find_carriers(g: &Genotype) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();

    match g.b {
        (BAllele::B, BAllele::Bl) => v.push("chocolate".into()),
        (BAllele::B, BAllele::B1) => v.push("cinnamon".into()),
        (BAllele::Bl, BAllele::B1) => v.push("cinnamon (sob chocolate)".into()),
        _ => {}
    }
    if g.d == (DAllele::D, DAllele::Dl) {
        v.push("diluído".into());
    }
    if g.a == (AAllele::A, AAllele::Al) {
        v.push("solid/não-agouti".into());
    }
    match g.c {
        (CAllele::C, CAllele::Cb) => v.push("sepia (Burmese)".into()),
        (CAllele::C, CAllele::Cs) => v.push("colorpoint".into()),
        (CAllele::C, CAllele::Cl) => v.push("albino".into()),
        (CAllele::Cb, CAllele::Cs) => v.push("colorpoint (sob mink)".into()),
        (CAllele::Cb, CAllele::Cl) => v.push("albino (sob sepia)".into()),
        (CAllele::Cs, CAllele::Cl) => v.push("albino (sob colorpoint)".into()),
        _ => {}
    }
    if g.l == (LAllele::L, LAllele::Ll) {
        v.push("pelo longo".into());
    }
    v
}

// ── EMS code builder ──────────────────────────────────────────────────────────

fn build_ems_code(
    base: &BaseColor,
    pattern: &CoatPattern,
    cp: &ColorpointModifier,
    white: &WhitePattern,
    silver: &SilverModifier,
) -> String {
    if matches!(base, BaseColor::DominantWhite | BaseColor::Albino) {
        return "w".to_string();
    }

    let color = match base {
        BaseColor::Eumelanin(EumelaninColor::Black) => "n",
        BaseColor::Eumelanin(EumelaninColor::Blue) => "a",
        BaseColor::Eumelanin(EumelaninColor::Chocolate) => "b",
        BaseColor::Eumelanin(EumelaninColor::Lilac) => "c",
        BaseColor::Eumelanin(EumelaninColor::Cinnamon) => "o",
        BaseColor::Eumelanin(EumelaninColor::Fawn) => "p",
        BaseColor::Red => "d",
        BaseColor::Cream => "e",
        BaseColor::Tortie(EumelaninColor::Black) => "f",
        BaseColor::Tortie(EumelaninColor::Blue) => "g",
        BaseColor::Tortie(EumelaninColor::Chocolate) => "h",
        BaseColor::Tortie(EumelaninColor::Lilac) => "j",
        BaseColor::Tortie(EumelaninColor::Cinnamon) => "q",
        BaseColor::Tortie(EumelaninColor::Fawn) => "r",
        _ => "n",
    };

    let tab = match pattern {
        CoatPattern::Solid => None,
        CoatPattern::Tabby(TabbyPattern::Classic) => Some("21"),
        CoatPattern::Tabby(TabbyPattern::Mackerel) => Some("22"),
        CoatPattern::Tabby(TabbyPattern::Spotted) => Some("23"),
        CoatPattern::Tabby(TabbyPattern::Ticked) => Some("24"),
    };

    let pt = match cp {
        ColorpointModifier::FullColor => None,
        ColorpointModifier::Sepia => Some("33"),
        ColorpointModifier::Mink => Some("32"),
        ColorpointModifier::Colorpoint => Some("31"),
        ColorpointModifier::Albino => None,
    };

    let wh = match white {
        WhitePattern::Bicolor => Some("03"),
        WhitePattern::HighWhite => Some("09"),
        _ => None,
    };

    let sv = match silver {
        SilverModifier::None => None,
        SilverModifier::Smoke | SilverModifier::Silver | SilverModifier::Cameo => Some("s"),
    };

    let mut parts = vec![color.to_string()];
    if let Some(t) = tab { parts.push(t.to_string()); }
    if let Some(p) = pt { parts.push(p.to_string()); }
    if let Some(w) = wh { parts.push(w.to_string()); }
    if let Some(s) = sv { parts.push(s.to_string()); }
    parts.join(" ")
}

// ── Portuguese description ────────────────────────────────────────────────────

fn sex_pt(sex: Sex) -> &'static str {
    match sex {
        Sex::Male => "macho",
        Sex::Female => "fêmea",
    }
}

fn color_pt(base: &BaseColor) -> String {
    match base {
        BaseColor::Eumelanin(EumelaninColor::Black) => "preto".into(),
        BaseColor::Eumelanin(EumelaninColor::Blue) => "azul".into(),
        BaseColor::Eumelanin(EumelaninColor::Chocolate) => "chocolate".into(),
        BaseColor::Eumelanin(EumelaninColor::Lilac) => "lilás".into(),
        BaseColor::Eumelanin(EumelaninColor::Cinnamon) => "cinnamon".into(),
        BaseColor::Eumelanin(EumelaninColor::Fawn) => "fawn".into(),
        BaseColor::Red => "vermelho".into(),
        BaseColor::Cream => "creme".into(),
        BaseColor::Tortie(EumelaninColor::Black) => "tartaruga preta".into(),
        BaseColor::Tortie(EumelaninColor::Blue) => "tartaruga azul (blue cream)".into(),
        BaseColor::Tortie(EumelaninColor::Chocolate) => "tartaruga chocolate".into(),
        BaseColor::Tortie(EumelaninColor::Lilac) => "tartaruga lilás".into(),
        BaseColor::Tortie(EumelaninColor::Cinnamon) => "tartaruga cinnamon".into(),
        BaseColor::Tortie(EumelaninColor::Fawn) => "tartaruga fawn".into(),
        BaseColor::DominantWhite => "branco dominante".into(),
        BaseColor::Albino => "albino".into(),
    }
}

fn pattern_pt(pattern: &CoatPattern) -> Option<String> {
    match pattern {
        CoatPattern::Solid => None,
        CoatPattern::Tabby(TabbyPattern::Ticked) => Some("ticked tabby".into()),
        CoatPattern::Tabby(TabbyPattern::Mackerel) => Some("tabby mackerel".into()),
        CoatPattern::Tabby(TabbyPattern::Spotted) => Some("tabby spotted".into()),
        CoatPattern::Tabby(TabbyPattern::Classic) => Some("tabby classic".into()),
    }
}

fn cp_pt(cp: &ColorpointModifier) -> Option<String> {
    match cp {
        ColorpointModifier::FullColor => None,
        ColorpointModifier::Sepia => Some("sepia".into()),
        ColorpointModifier::Mink => Some("mink".into()),
        ColorpointModifier::Colorpoint => Some("colorpoint".into()),
        ColorpointModifier::Albino => None,
    }
}

fn white_pt(white: &WhitePattern) -> Option<String> {
    match white {
        WhitePattern::None | WhitePattern::DominantWhite => None,
        WhitePattern::Bicolor => Some("bicolor".into()),
        WhitePattern::HighWhite => Some("alto branco".into()),
    }
}

fn coat_pt(coat: &CoatLength) -> &'static str {
    match coat {
        CoatLength::Short => "pelo curto",
        CoatLength::Long => "pelo longo",
    }
}

fn silver_pt(silver: &SilverModifier, pattern: &CoatPattern) -> Option<String> {
    match silver {
        SilverModifier::None => None,
        SilverModifier::Smoke => Some("smoke".into()),
        SilverModifier::Cameo => Some("cameo".into()),
        SilverModifier::Silver => match pattern {
            CoatPattern::Solid => Some("smoke".into()),
            CoatPattern::Tabby(_) => Some("silver".into()),
        },
    }
}

fn build_description_pt(
    sex: Sex,
    base: &BaseColor,
    pattern: &CoatPattern,
    cp: &ColorpointModifier,
    white: &WhitePattern,
    coat: &CoatLength,
    silver: &SilverModifier,
) -> String {
    if matches!(base, BaseColor::DominantWhite) {
        return format!("{} branco dominante {}", sex_pt(sex), coat_pt(coat));
    }
    if matches!(base, BaseColor::Albino) {
        return format!("{} albino {}", sex_pt(sex), coat_pt(coat));
    }

    let mut parts = vec![sex_pt(sex).to_string(), color_pt(base)];
    if let Some(s) = silver_pt(silver, pattern) { parts.push(s); }
    if let Some(p) = pattern_pt(pattern) { parts.push(p); }
    if let Some(c) = cp_pt(cp) { parts.push(c); }
    if let Some(w) = white_pt(white) { parts.push(w); }
    parts.push(coat_pt(coat).to_string());
    parts.join(" ")
}
