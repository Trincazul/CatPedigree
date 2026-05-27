import { useState } from "react";
import { GenotypeEditor } from "./GenotypeEditor";
import { api, defaultGenotype } from "../lib/tauri";
import type { BreedingResponse, Cat, Genotype, PhenotypeEntry } from "../lib/tauri";

interface Props {
  cats: Cat[];
}

type Mode = "catalog" | "hypothetical";

function ProbBar({ pct }: { pct: number }) {
  return (
    <div className="h-1.5 rounded-full bg-gray-200 dark:bg-gray-700 overflow-hidden">
      <div
        className="h-full rounded-full bg-blue-500"
        style={{ width: `${Math.min(pct, 100)}%` }}
      />
    </div>
  );
}

function EntryRow({ e }: { e: PhenotypeEntry }) {
  const [expanded, setExpanded] = useState(false);
  return (
    <div className="border border-gray-200 dark:border-gray-700 rounded p-3 space-y-2">
      <div className="flex items-center gap-3">
        <span className="text-lg font-bold text-blue-600 dark:text-blue-400 w-14 shrink-0">
          {e.probability_pct}
        </span>
        <div className="flex-1 min-w-0">
          <p className="text-sm font-medium truncate">{e.description_pt}</p>
          <p className="text-xs font-mono text-gray-500 dark:text-gray-400">EMS: {e.ems_code}</p>
        </div>
        <div className="flex gap-1 shrink-0">
          <span className={`badge ${e.sex === "male"
            ? "bg-blue-100 text-blue-700 dark:bg-blue-900 dark:text-blue-300"
            : "bg-pink-100 text-pink-700 dark:bg-pink-900 dark:text-pink-300"}`}>
            {e.sex === "male" ? "♂" : "♀"}
          </span>
          {e.colorpoint !== "FullColor" && (
            <span className="badge bg-purple-100 text-purple-700 dark:bg-purple-900 dark:text-purple-300">
              {e.colorpoint}
            </span>
          )}
        </div>
      </div>
      <ProbBar pct={e.probability * 100} />
      {e.carriers.length > 0 && (
        <button
          onClick={() => setExpanded((x) => !x)}
          className="text-xs text-gray-500 hover:text-gray-700 dark:hover:text-gray-300"
        >
          {expanded ? "▲" : "▼"} portadores ({e.carriers.length})
        </button>
      )}
      {expanded && e.carriers.length > 0 && (
        <p className="text-xs text-gray-500 dark:text-gray-400">
          Porta: {e.carriers.join(", ")}
        </p>
      )}
    </div>
  );
}

export function BreedingSimulator({ cats }: Props) {
  const [mode, setMode] = useState<Mode>("catalog");
  const [sireId, setSireId] = useState("");
  const [damId, setDamId] = useState("");
  const [sireGeno, setSireGeno] = useState<Genotype>(defaultGenotype("male"));
  const [damGeno, setDamGeno] = useState<Genotype>(defaultGenotype("female"));
  const [result, setResult] = useState<BreedingResponse | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const males = cats.filter((c) => c.sex === "male");
  const females = cats.filter((c) => c.sex === "female");

  const simulate = async () => {
    setLoading(true);
    setError(null);
    try {
      let res: BreedingResponse;
      if (mode === "catalog") {
        if (!sireId || !damId) { setError("Selecione macho e fêmea."); return; }
        res = await api.simulateBreeding(sireId, damId);
      } else {
        res = await api.simulateHypothetical(sireGeno, damGeno);
      }
      setResult(res);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="space-y-4">
      {/* Mode selector */}
      <div className="flex gap-2">
        {(["catalog", "hypothetical"] as Mode[]).map((m) => (
          <button
            key={m}
            onClick={() => { setMode(m); setResult(null); }}
            className={mode === m ? "btn-primary" : "btn-secondary"}
          >
            {m === "catalog" ? "Gatos cadastrados" : "Genótipos hipotéticos"}
          </button>
        ))}
      </div>

      {mode === "catalog" ? (
        <div className="grid grid-cols-2 gap-4">
          <div>
            <label className="label">Macho (pai)</label>
            <select className="input" value={sireId} onChange={(e) => setSireId(e.target.value)}>
              <option value="">— selecione —</option>
              {males.map((c) => (
                <option key={c.id} value={c.id}>{c.name} ({c.breed_code})</option>
              ))}
            </select>
          </div>
          <div>
            <label className="label">Fêmea (mãe)</label>
            <select className="input" value={damId} onChange={(e) => setDamId(e.target.value)}>
              <option value="">— selecione —</option>
              {females.map((c) => (
                <option key={c.id} value={c.id}>{c.name} ({c.breed_code})</option>
              ))}
            </select>
          </div>
        </div>
      ) : (
        <div className="space-y-4">
          <div className="card space-y-3">
            <h3 className="text-sm font-semibold">Macho hipotético ♂</h3>
            <GenotypeEditor value={sireGeno} sex="male" onChange={setSireGeno} />
          </div>
          <div className="card space-y-3">
            <h3 className="text-sm font-semibold">Fêmea hipotética ♀</h3>
            <GenotypeEditor value={damGeno} sex="female" onChange={setDamGeno} />
          </div>
        </div>
      )}

      {error && (
        <p className="text-sm text-red-600 dark:text-red-400">{error}</p>
      )}

      <button className="btn-primary" onClick={simulate} disabled={loading}>
        {loading ? "Calculando…" : "Simular cruzamento"}
      </button>

      {result && (
        <div className="space-y-3">
          <div className="flex items-center gap-4 text-xs text-gray-500 dark:text-gray-400">
            <span>{result.total_genotypic_combinations} combinações genotípicas</span>
            <span>Σ probabilidade = {(result.total_probability_check * 100).toFixed(4)}%</span>
          </div>
          <div className="space-y-2">
            {result.by_phenotype.map((e, i) => (
              <EntryRow key={`${e.ems_code}-${e.sex}-${i}`} e={e} />
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
