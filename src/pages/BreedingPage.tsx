import { useEffect, useState } from "react";
import { BreedingSimulator } from "../components/BreedingSimulator";
import { api } from "../lib/tauri";
import type { Cat } from "../lib/tauri";

export function BreedingPage() {
  const [cats, setCats] = useState<Cat[]>([]);

  useEffect(() => {
    api.listCats().then(setCats).catch(() => {});
  }, []);

  return (
    <div className="space-y-4">
      <h1 className="text-xl font-bold">Simulador de Cruzamento</h1>
      <p className="text-sm text-gray-500 dark:text-gray-400">
        Selecione um macho e uma fêmea cadastrados, ou insira genótipos hipotéticos,
        para calcular a distribuição probabilística dos filhotes.
      </p>
      <BreedingSimulator cats={cats} />
    </div>
  );
}
