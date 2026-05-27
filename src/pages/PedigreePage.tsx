import { useCallback, useEffect, useState } from "react";
import { useNavigate, useParams } from "react-router-dom";
import { PedigreeTree } from "../components/PedigreeTree";
import { api } from "../lib/tauri";
import type { Cat, PedigreeTree as PedigreeTreeType } from "../lib/tauri";

export function PedigreePage() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const [pedigree, setPedigree] = useState<PedigreeTreeType | null>(null);
  const [cats, setCats] = useState<Cat[]>([]);
  const [sireId, setSireId] = useState<string>("");
  const [damId, setDamId] = useState<string>("");
  const [generations, setGenerations] = useState(4);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const loadPedigree = useCallback(async () => {
    if (!id) return;
    setLoading(true);
    setError(null);
    try {
      const p = await api.getPedigree(id, generations);
      setPedigree(p);
      // Prefill sire/dam selects.
      setSireId(p.root.sire?.cat.id ?? "");
      setDamId(p.root.dam?.cat.id ?? "");
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  }, [id, generations]);

  useEffect(() => { loadPedigree(); }, [loadPedigree]);

  useEffect(() => {
    api.listCats().then(setCats).catch(() => {});
  }, []);

  const saveParents = async () => {
    if (!id) return;
    try {
      await api.setParents(id, sireId || undefined, damId || undefined);
      await loadPedigree();
    } catch (e) {
      setError(String(e));
    }
  };

  const cat = pedigree?.root.cat;
  const males = cats.filter((c) => c.sex === "male" && c.id !== id);
  const females = cats.filter((c) => c.sex === "female" && c.id !== id);

  return (
    <div className="space-y-6">
      <div className="flex items-center gap-3">
        <button className="btn-secondary text-xs" onClick={() => navigate(-1)}>← Voltar</button>
        <h1 className="text-xl font-bold">
          Pedigree: {cat?.name ?? "…"}
        </h1>
      </div>

      {error && <p className="text-sm text-red-600 dark:text-red-400">{error}</p>}

      {/* Parent assignment */}
      <div className="card space-y-3">
        <h2 className="text-sm font-semibold text-gray-600 dark:text-gray-400 uppercase tracking-wide">
          Configurar pais
        </h2>
        <div className="grid grid-cols-2 gap-4">
          <div>
            <label className="label">Pai (sire)</label>
            <select className="input" value={sireId} onChange={(e) => setSireId(e.target.value)}>
              <option value="">— sem pai registrado —</option>
              {males.map((c) => (
                <option key={c.id} value={c.id}>{c.name} ({c.breed_code})</option>
              ))}
            </select>
          </div>
          <div>
            <label className="label">Mãe (dam)</label>
            <select className="input" value={damId} onChange={(e) => setDamId(e.target.value)}>
              <option value="">— sem mãe registrada —</option>
              {females.map((c) => (
                <option key={c.id} value={c.id}>{c.name} ({c.breed_code})</option>
              ))}
            </select>
          </div>
        </div>
        <button className="btn-primary" onClick={saveParents}>Salvar pais</button>
      </div>

      {/* Generations selector */}
      <div className="flex items-center gap-3">
        <label className="label mb-0">Gerações:</label>
        {[1, 2, 3, 4].map((g) => (
          <button
            key={g}
            onClick={() => setGenerations(g)}
            className={generations === g ? "btn-primary py-1" : "btn-secondary py-1"}
          >
            {g}
          </button>
        ))}
      </div>

      {/* Tree */}
      <div className="card overflow-hidden">
        {loading ? (
          <p className="text-sm text-gray-400">Carregando…</p>
        ) : pedigree ? (
          <PedigreeTree data={pedigree} />
        ) : null}
      </div>
    </div>
  );
}
