import React, { useEffect, useState } from "react";
import { GenotypeEditor } from "./GenotypeEditor";
import { api, defaultGenotype } from "../lib/tauri";
import type { Cat, Genotype, NewCatInput, Sex, UpdateCatInput } from "../lib/tauri";


interface Props {
  cat?: Cat;
  onSave: (cat: Cat) => void;
  onCancel: () => void;
}

export function CatForm({ cat, onSave, onCancel }: Props) {
  const [name, setName] = useState(cat?.name ?? "");
  const [sex, setSex] = useState<Sex>(cat?.sex ?? "male");
  const [breedCode] = useState("PER");
  const [birthDate, setBirthDate] = useState(cat?.birth_date ?? "");
  const [regNum, setRegNum] = useState(cat?.registration_number ?? "");
  const [notes, setNotes] = useState(cat?.notes ?? "");
  const [genotype, setGenotype] = useState<Genotype>(cat?.genotype ?? defaultGenotype("male"));
  const [phenoPreview, setPhenoPreview] = useState<string>("");
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // Keep O locus consistent when sex changes.
  // Guard: skip if already the right shape (avoids clobbering existing female genotype on mount).
  useEffect(() => {
    setGenotype((g) => {
      const isMaleGeno = "Male" in g.o;
      if (sex === "male" && isMaleGeno) return g;
      if (sex === "female" && !isMaleGeno) return g;
      const firstAllele = isMaleGeno
        ? (g.o as { Male: import("../lib/tauri").OAllele }).Male
        : (g.o as { Female: [import("../lib/tauri").OAllele, import("../lib/tauri").OAllele] }).Female[0];
      if (sex === "male") {
        return { ...g, o: { Male: firstAllele } };
      }
      return { ...g, o: { Female: [firstAllele, firstAllele] } };
    });
  }, [sex]);

  // Compute phenotype preview via backend whenever genotype changes.
  useEffect(() => {
    // For preview, do a hypothetical breeding with itself is not right.
    // We just describe the genotype directly from what we know.
    // (We don't have a direct derive_phenotype IPC command, so we compute a mock description.)
    const isLong = genotype.l[0] === "l" && genotype.l[1] === "l";
    const isDilute = genotype.d[0] === "d" && genotype.d[1] === "d";
    const hasDomWhite = genotype.w[0] === "W" || genotype.w[1] === "W";
    const isPoint = genotype.c[0] === "cs" && genotype.c[1] === "cs";
    const bExpr = genotype.b[0]; // dominant allele
    const baseColor = hasDomWhite ? "branco" :
      bExpr === "B" ? (isDilute ? "azul" : "preto") :
      bExpr === "b" ? (isDilute ? "lilás" : "chocolate") :
      (isDilute ? "fawn" : "cinnamon");
    const colorpoint = isPoint ? " colorpoint" : "";
    const coat = isLong ? " pelo longo" : "";
    setPhenoPreview(`${sex === "male" ? "♂" : "♀"} ${baseColor}${colorpoint}${coat} (prévia aproximada)`);
  }, [genotype, sex]);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!name.trim()) { setError("Nome é obrigatório."); return; }
    setSaving(true);
    setError(null);
    try {
      let saved: Cat;
      if (cat) {
        const input: UpdateCatInput = {
          name: name.trim(),
          birth_date: birthDate || undefined,
          breed_code: breedCode,
          registration_number: regNum || undefined,
          genotype,
          notes: notes || undefined,
        };
        saved = await api.updateCat(cat.id, input);
      } else {
        const input: NewCatInput = {
          name: name.trim(),
          sex,
          birth_date: birthDate || undefined,
          breed_code: breedCode,
          registration_number: regNum || undefined,
          genotype,
          notes: notes || undefined,
        };
        saved = await api.createCat(input);
      }
      onSave(saved);
    } catch (err) {
      setError(String(err));
    } finally {
      setSaving(false);
    }
  };

  return (
    <form onSubmit={handleSubmit} className="space-y-6">
      {error && (
        <div className="rounded border border-red-300 bg-red-50 px-3 py-2 text-sm text-red-700
                        dark:border-red-700 dark:bg-red-950 dark:text-red-300">
          {error}
        </div>
      )}

      <section className="card space-y-4">
        <h2 className="font-semibold text-sm text-gray-600 dark:text-gray-400 uppercase tracking-wide">
          Dados básicos
        </h2>
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
          <div>
            <label className="label">Nome *</label>
            <input className="input" value={name} onChange={(e) => setName(e.target.value)}
              placeholder="Nome do gato" required />
          </div>
          <div>
            <label className="label">Sexo</label>
            <select className="input" value={sex}
              onChange={(e) => setSex(e.target.value as Sex)}
              disabled={!!cat}>
              <option value="male">Macho ♂</option>
              <option value="female">Fêmea ♀</option>
            </select>
            {cat && <p className="text-xs text-gray-400 mt-1">Sexo não pode ser alterado.</p>}
          </div>
          <div>
            <label className="label">Data de nascimento</label>
            <input className="input" type="date" value={birthDate}
              onChange={(e) => setBirthDate(e.target.value)} />
          </div>
          <div>
            <label className="label">Nº de registro</label>
            <input className="input" value={regNum} onChange={(e) => setRegNum(e.target.value)}
              placeholder="Pedigree / SRD" />
          </div>
        </div>
        <div>
          <label className="label">Notas</label>
          <textarea className="input resize-none" rows={2} value={notes}
            onChange={(e) => setNotes(e.target.value)}
            placeholder="Observações sobre este gato" />
        </div>
      </section>

      <section className="card space-y-4">
        <div className="flex items-center justify-between">
          <h2 className="font-semibold text-sm text-gray-600 dark:text-gray-400 uppercase tracking-wide">
            Genótipo — 10 loci
          </h2>
          {phenoPreview && (
            <span className="text-xs bg-blue-50 dark:bg-blue-950 text-blue-700 dark:text-blue-300
                             border border-blue-200 dark:border-blue-800 rounded px-2 py-0.5">
              {phenoPreview}
            </span>
          )}
        </div>
        <GenotypeEditor value={genotype} sex={sex} onChange={setGenotype} />
      </section>

      <div className="flex gap-2 justify-end">
        <button type="button" className="btn-secondary" onClick={onCancel}>
          Cancelar
        </button>
        <button type="submit" className="btn-primary" disabled={saving}>
          {saving ? "Salvando…" : cat ? "Salvar alterações" : "Criar gato"}
        </button>
      </div>
    </form>
  );
}
