import { useEffect, useState } from "react";
import { NavLink, Route, Routes } from "react-router-dom";
import { CatsPage } from "./pages/CatsPage";
import { BreedingPage } from "./pages/BreedingPage";
import { PedigreePage } from "./pages/PedigreePage";
import { CatDetailPage, CatEditPage, CatNewPage } from "./pages/CatDetailPage";

function Nav() {
  const base = "px-3 py-2 rounded text-sm font-medium transition-colors";
  const active = `${base} bg-blue-600 text-white`;
  const inactive = `${base} text-gray-600 dark:text-gray-300 hover:bg-gray-100 dark:hover:bg-gray-800`;

  return (
    <nav className="border-b border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-900 px-4">
      <div className="flex items-center gap-1 h-12">
        <span className="font-bold text-blue-600 dark:text-blue-400 mr-4 text-base">
          🐱 CatPedigree
        </span>
        <NavLink to="/" end className={({ isActive }) => isActive ? active : inactive}>
          Gatos
        </NavLink>
        <NavLink to="/breeding" className={({ isActive }) => isActive ? active : inactive}>
          Cruzamento
        </NavLink>
        <div className="flex-1" />
        <DarkModeToggle />
      </div>
    </nav>
  );
}

function DarkModeToggle() {
  const [dark, setDark] = useState(() =>
    document.documentElement.classList.contains("dark")
  );

  useEffect(() => {
    document.documentElement.classList.toggle("dark", dark);
  }, [dark]);

  return (
    <button
      onClick={() => setDark((d) => !d)}
      className="btn-secondary text-xs"
      title="Alternar tema"
    >
      {dark ? "☀ Claro" : "☾ Escuro"}
    </button>
  );
}

export default function App() {
  return (
    <div className="min-h-screen flex flex-col">
      <Nav />
      <main className="flex-1 p-4 max-w-5xl mx-auto w-full">
        <Routes>
          <Route path="/" element={<CatsPage />} />
          <Route path="/cats/new" element={<CatNewPage />} />
          <Route path="/cats/:id" element={<CatDetailPage />} />
          <Route path="/cats/:id/edit" element={<CatEditPage />} />
          <Route path="/pedigree/:id" element={<PedigreePage />} />
          <Route path="/breeding" element={<BreedingPage />} />
        </Routes>
      </main>
    </div>
  );
}
