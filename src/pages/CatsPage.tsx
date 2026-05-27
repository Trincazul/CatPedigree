import { useCallback, useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";
import { api } from "../lib/tauri";
import type { Cat, CatFilter } from "../lib/tauri";

export function CatsPage() {
  const navigate = useNavigate();
  const [cats, setCats] = useState<Cat[]>([]);
  const [filter, setFilter] = useState<CatFilter>({});
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const data = await api.listCats(filter);
      setCats(data);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  }, [filter]);

  useEffect(() => { load(); }, [load]);

  const handleDelete = async (id: string, name: string) => {
    if (!window.confirm(`Excluir "${name}"? Esta ação não pode ser desfeita.`)) return;
    try {
      await api.deleteCat(id);
      setCats((prev) => prev.filter((c) => c.id !== id));
    } catch (e) {
      alert(String(e));
    }
  };

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between">
        <h1 className="text-xl font-bold">Gatos</h1>
        <button className="btn-primary" onClick={() => navigate("/cats/new")}>
          + Novo gato
        </button>
      </div>

      {/* Filters */}
      <div className="card flex flex-wrap gap-3 items-end">
        <div>
          <label className="label">Nome</label>
          <input
            className="input w-40"
            placeholder="Buscar…"
            value={filter.name_contains ?? ""}
            onChange={(e) => setFilter((f) => ({ ...f, name_contains: e.target.value || undefined }))}
          />
        </div>
        <div>
          <label className="label">Sexo</label>
          <select
            className="input w-32"
            value={filter.sex ?? ""}
            onChange={(e) =>
              setFilter((f) => ({ ...f, sex: (e.target.value as Cat["sex"]) || undefined }))
            }
          >
            <option value="">Todos</option>
            <option value="male">Macho ♂</option>
            <option value="female">Fêmea ♀</option>
          </select>
        </div>
        <div>
          <label className="label">Raça</label>
          <input
            className="input w-24"
            placeholder="BRI, PER…"
            value={filter.breed_code ?? ""}
            onChange={(e) =>
              setFilter((f) => ({ ...f, breed_code: e.target.value.toUpperCase() || undefined }))
            }
          />
        </div>
        <button className="btn-secondary" onClick={load}>Filtrar</button>
      </div>

      {error && <p className="text-sm text-red-600 dark:text-red-400">{error}</p>}

      {loading ? (
        <p className="text-sm text-gray-400">Carregando…</p>
      ) : cats.length === 0 ? (
        <p className="text-sm text-gray-400 py-8 text-center">
          Nenhum gato cadastrado.{" "}
          <button className="text-blue-600 underline" onClick={() => navigate("/cats/new")}>
            Criar o primeiro
          </button>
        </p>
      ) : (
        <div className="overflow-x-auto">
          <table className="w-full text-sm border-collapse">
            <thead>
              <tr className="border-b border-gray-200 dark:border-gray-700 text-left">
                <th className="py-2 pr-3 font-medium text-gray-600 dark:text-gray-400">Nome</th>
                <th className="py-2 pr-3 font-medium text-gray-600 dark:text-gray-400">Sexo</th>
                <th className="py-2 pr-3 font-medium text-gray-600 dark:text-gray-400">Raça</th>
                <th className="py-2 pr-3 font-medium text-gray-600 dark:text-gray-400">Nascimento</th>
                <th className="py-2 pr-3 font-medium text-gray-600 dark:text-gray-400">Registro</th>
                <th className="py-2" />
              </tr>
            </thead>
            <tbody>
              {cats.map((cat) => (
                <tr
                  key={cat.id}
                  className="border-b border-gray-100 dark:border-gray-800 hover:bg-gray-50 dark:hover:bg-gray-900"
                >
                  <td className="py-2 pr-3 font-medium">{cat.name}</td>
                  <td className="py-2 pr-3">
                    <span className={`badge ${cat.sex === "male"
                      ? "bg-blue-100 text-blue-700 dark:bg-blue-900 dark:text-blue-300"
                      : "bg-pink-100 text-pink-700 dark:bg-pink-900 dark:text-pink-300"}`}>
                      {cat.sex === "male" ? "♂ Macho" : "♀ Fêmea"}
                    </span>
                  </td>
                  <td className="py-2 pr-3 font-mono text-xs">{cat.breed_code}</td>
                  <td className="py-2 pr-3 text-gray-500">{cat.birth_date ?? "—"}</td>
                  <td className="py-2 pr-3 text-gray-500">{cat.registration_number ?? "—"}</td>
                  <td className="py-2">
                    <div className="flex gap-2">
                      <button
                        className="btn-secondary text-xs py-1"
                        onClick={() => navigate(`/cats/${cat.id}`)}
                      >
                        Ver
                      </button>
                      <button
                        className="btn-secondary text-xs py-1"
                        onClick={() => navigate(`/cats/${cat.id}/edit`)}
                      >
                        Editar
                      </button>
                      <button
                        className="btn-danger text-xs py-1"
                        onClick={() => handleDelete(cat.id, cat.name)}
                      >
                        Excluir
                      </button>
                    </div>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
