import { invoke } from "@tauri-apps/api/core";

// ── Genetic types (mirrors Rust enums) ───────────────────────────────────────

export type BAllele = "B" | "b" | "b1";
export type DAllele = "D" | "d";
export type AAllele = "A" | "a";
export type TAllele = "Ti" | "Mc" | "Sp" | "mc";
export type OAllele = "O" | "o";
export type WAllele = "W" | "w";
export type SAllele = "S" | "s";
export type CAllele = "C" | "cb" | "cs" | "ca";
export type LAllele = "L" | "l";
export type IAllele = "I" | "i";

export type OGenotype =
  | { Male: OAllele }
  | { Female: [OAllele, OAllele] };

export interface Genotype {
  b: [BAllele, BAllele];
  d: [DAllele, DAllele];
  a: [AAllele, AAllele];
  t: [TAllele, TAllele];
  o: OGenotype;
  w: [WAllele, WAllele];
  s: [SAllele, SAllele];
  c: [CAllele, CAllele];
  l: [LAllele, LAllele];
  i: [IAllele, IAllele];
}

export type Sex = "male" | "female";

export interface Cat {
  id: string;
  name: string;
  sex: Sex;
  birth_date?: string;
  breed_code: string;
  registration_number?: string;
  genotype: Genotype;
  notes?: string;
  created_at: string;
  updated_at: string;
}

export interface NewCatInput {
  name: string;
  sex: Sex;
  birth_date?: string;
  breed_code: string;
  registration_number?: string;
  genotype: Genotype;
  notes?: string;
}

export interface UpdateCatInput {
  name?: string;
  birth_date?: string;
  breed_code?: string;
  registration_number?: string;
  genotype?: Genotype;
  notes?: string;
}

export interface CatFilter {
  sex?: Sex;
  breed_code?: string;
  name_contains?: string;
}

export interface PedigreeNode {
  cat: Cat;
  generation: number;
  sire?: PedigreeNode;
  dam?: PedigreeNode;
}

export interface PedigreeTree {
  root: PedigreeNode;
  max_generations: number;
}

export interface PhenotypeEntry {
  probability: number;
  probability_pct: string;
  description_pt: string;
  ems_code: string;
  sex: string;
  coat_length: string;
  colorpoint: string;
  carriers: string[];
}

export interface BreedingResponse {
  by_phenotype: PhenotypeEntry[];
  total_genotypic_combinations: number;
  total_probability_check: number;
}

// ── Typed command wrappers ────────────────────────────────────────────────────

export const api = {
  createCat: (input: NewCatInput) =>
    invoke<Cat>("create_cat", { input }),

  getCat: (id: string) =>
    invoke<Cat>("get_cat", { id }),

  listCats: (filter?: CatFilter) =>
    invoke<Cat[]>("list_cats", { filter: filter ?? null }),

  updateCat: (id: string, input: UpdateCatInput) =>
    invoke<Cat>("update_cat", { id, input }),

  deleteCat: (id: string) =>
    invoke<void>("delete_cat", { id }),

  setParents: (childId: string, sireId?: string, damId?: string) =>
    invoke<void>("set_parents", {
      childId,
      sireId: sireId ?? null,
      damId: damId ?? null,
    }),

  getPedigree: (catId: string, generations: number = 4) =>
    invoke<PedigreeTree>("get_pedigree", { catId, generations }),

  simulateBreeding: (sireId: string, damId: string) =>
    invoke<BreedingResponse>("simulate_breeding", { sireId, damId }),

  simulateHypothetical: (sireGenotype: Genotype, damGenotype: Genotype) =>
    invoke<BreedingResponse>("simulate_hypothetical", {
      sireGenotype,
      damGenotype,
    }),
};

// ── Default genotype helpers ─────────────────────────────────────────────────

export function defaultGenotype(sex: Sex): Genotype {
  return {
    b: ["B", "B"],
    d: ["D", "D"],
    a: ["a", "a"],
    t: ["Mc", "Mc"],
    o: sex === "male" ? { Male: "o" } : { Female: ["o", "o"] },
    w: ["w", "w"],
    s: ["s", "s"],
    c: ["C", "C"],
    l: ["L", "L"],
    i: ["i", "i"],
  };
}

export function genotypeFromSex(g: Genotype, sex: Sex): Genotype {
  const o: OGenotype =
    sex === "male"
      ? { Male: "o" }
      : { Female: ["o", "o"] };
  return { ...g, o };
}
