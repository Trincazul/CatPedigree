import { useEffect, useState } from "react";
import { useNavigate, useParams } from "react-router-dom";
import { CatForm } from "../components/CatForm";
import { api } from "../lib/tauri";
import type { Cat } from "../lib/tauri";

export function CatDetailPage() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const [cat, setCat] = useState<Cat | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!id) return;
    api.getCat(id)
      .then(setCat)
      .catch((e) => setError(String(e)))
      .finally(() => setLoading(false));
  }, [id]);

  if (loading) return <p className="text-gray-400">Carregando…</p>;
  if (error) return <p className="text-red-600 dark:text-red-400">{error}</p>;
  if (!cat) return <p className="text-gray-400">Gato não encontrado.</p>;

  return (
    <div className="space-y-4">
      <div className="flex items-center gap-3">
        <button className="btn-secondary text-xs" onClick={() => navigate(-1)}>← Voltar</button>
        <h1 className="text-xl font-bold">{cat.name}</h1>
        <span className={`badge ${cat.sex === "male"
          ? "bg-blue-100 text-blue-700 dark:bg-blue-900 dark:text-blue-300"
          : "bg-pink-100 text-pink-700 dark:bg-pink-900 dark:text-pink-300"}`}>
          {cat.sex === "male" ? "♂ Macho" : "♀ Fêmea"}
        </span>
        <span className="badge bg-gray-100 text-gray-700 dark:bg-gray-700 dark:text-gray-300">
          {cat.breed_code}
        </span>
      </div>

      <div className="flex gap-2">
        <button className="btn-secondary" onClick={() => navigate(`/cats/${cat.id}/edit`)}>
          Editar
        </button>
        <button className="btn-secondary" onClick={() => navigate(`/pedigree/${cat.id}`)}>
          Ver pedigree
        </button>
        <button className="btn-secondary" onClick={() => navigate("/breeding")}>
          Simular cruzamento
        </button>
      </div>

      <div className="card space-y-2 text-sm">
        <div className="grid grid-cols-2 gap-x-6 gap-y-1">
          <div><span className="text-gray-500">Nascimento:</span> {cat.birth_date ?? "—"}</div>
          <div><span className="text-gray-500">Registro:</span> {cat.registration_number ?? "—"}</div>
          <div><span className="text-gray-500">Criado:</span> {cat.created_at.slice(0, 10)}</div>
          <div><span className="text-gray-500">Atualizado:</span> {cat.updated_at.slice(0, 10)}</div>
        </div>
        {cat.notes && (
          <p className="text-gray-600 dark:text-gray-400 border-t border-gray-100 dark:border-gray-800 pt-2 mt-2">
            {cat.notes}
          </p>
        )}
      </div>

      <div className="card">
        <h2 className="text-sm font-semibold text-gray-600 dark:text-gray-400 uppercase tracking-wide mb-3">
          Genótipo
        </h2>
        <pre className="text-xs font-mono bg-gray-50 dark:bg-gray-900 rounded p-3 overflow-x-auto">
          {JSON.stringify(cat.genotype, null, 2)}
        </pre>
      </div>
    </div>
  );
}

export function CatEditPage() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const [cat, setCat] = useState<Cat | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    if (!id) return;
    api.getCat(id).then(setCat).finally(() => setLoading(false));
  }, [id]);

  if (loading) return <p className="text-gray-400">Carregando…</p>;

  return (
    <div className="space-y-4">
      <div className="flex items-center gap-3">
        <button className="btn-secondary text-xs" onClick={() => navigate(-1)}>← Voltar</button>
        <h1 className="text-xl font-bold">
          {cat ? `Editar: ${cat.name}` : "Novo gato"}
        </h1>
      </div>
      <CatForm
        cat={cat ?? undefined}
        onSave={(saved) => navigate(`/cats/${saved.id}`)}
        onCancel={() => navigate(-1)}
      />
    </div>
  );
}

export function CatNewPage() {
  const navigate = useNavigate();
  return (
    <div className="space-y-4">
      <div className="flex items-center gap-3">
        <button className="btn-secondary text-xs" onClick={() => navigate(-1)}>← Voltar</button>
        <h1 className="text-xl font-bold">Novo gato</h1>
      </div>
      <CatForm
        onSave={(saved) => navigate(`/cats/${saved.id}`)}
        onCancel={() => navigate(-1)}
      />
    </div>
  );
}
