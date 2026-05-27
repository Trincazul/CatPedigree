import { useNavigate } from "react-router-dom";
import type { PedigreeNode, PedigreeTree as PedigreeTreeData } from "../lib/tauri";

interface Props {
  data: PedigreeTreeData;
}

// ── Single cell ───────────────────────────────────────────────────────────────

function CatCell({ node, onSelect }: { node: PedigreeNode; onSelect: (id: string) => void }) {
  return (
    <button
      onClick={() => onSelect(node.cat.id)}
      className="border border-gray-300 dark:border-gray-600 rounded p-1.5 text-left
                 bg-white dark:bg-gray-900 hover:bg-blue-50 dark:hover:bg-gray-800
                 transition-colors min-w-[120px] max-w-[160px] w-full"
    >
      <p className="font-semibold text-xs truncate">{node.cat.name}</p>
      <p className="text-xs text-gray-500 dark:text-gray-400">
        {node.cat.breed_code} · {node.cat.sex === "male" ? "♂" : "♀"}
      </p>
      {node.cat.birth_date && (
        <p className="text-xs text-gray-400">{node.cat.birth_date.slice(0, 4)}</p>
      )}
    </button>
  );
}

function UnknownCell({ label }: { label: string }) {
  return (
    <div className="border border-dashed border-gray-200 dark:border-gray-700 rounded p-2
                    min-w-[120px] max-w-[160px] text-xs text-gray-400 italic">
      {label}
    </div>
  );
}

// ── Recursive ancestor column ─────────────────────────────────────────────────
// Each level renders ancestors recursively to the left.

function AncestorBlock({
  node,
  depth,
  maxDepth,
  onSelect,
}: {
  node: PedigreeNode | undefined;
  depth: number;
  maxDepth: number;
  onSelect: (id: string) => void;
}) {
  if (!node) {
    return (
      <div className="flex flex-col gap-1.5 justify-around">
        <UnknownCell label="desconhecido" />
        {depth < maxDepth && <UnknownCell label="desconhecido" />}
      </div>
    );
  }

  if (depth >= maxDepth) {
    return <CatCell node={node} onSelect={onSelect} />;
  }

  return (
    <div className="flex gap-1.5 items-stretch">
      {/* Recurse into grandparents */}
      <div className="flex flex-col justify-around gap-1.5">
        <AncestorBlock node={node.sire} depth={depth + 1} maxDepth={maxDepth} onSelect={onSelect} />
        <AncestorBlock node={node.dam} depth={depth + 1} maxDepth={maxDepth} onSelect={onSelect} />
      </div>
      {/* Vertical connector */}
      <div className="flex flex-col justify-around w-3 shrink-0">
        <div className="flex-1 border-t border-r border-gray-300 dark:border-gray-600 rounded-tr" />
        <div className="flex-1 border-b border-r border-gray-300 dark:border-gray-600 rounded-br" />
      </div>
      {/* This cat */}
      <div className="flex items-center">
        <CatCell node={node} onSelect={onSelect} />
      </div>
    </div>
  );
}

// ── Main export ───────────────────────────────────────────────────────────────

export function PedigreeTree({ data }: Props) {
  const { root, max_generations } = data;
  const navigate = useNavigate();
  const onSelect = (id: string) => navigate(`/cats/${id}`);

  return (
    <div className="overflow-x-auto">
      <div className="flex flex-row-reverse gap-3 items-center min-w-max p-4">
        {/* Focal cat on the right */}
        <div className="flex items-center">
          <CatCell node={root} onSelect={onSelect} />
        </div>

        {max_generations > 0 && (
          <>
            {/* Connector to focal */}
            <div className="flex flex-col justify-around w-3 shrink-0 self-stretch">
              <div className="flex-1 border-t border-r border-gray-300 dark:border-gray-600 rounded-tr" />
              <div className="flex-1 border-b border-r border-gray-300 dark:border-gray-600 rounded-br" />
            </div>

            {/* Sire / dam column */}
            <div className="flex flex-col gap-3 justify-around">
              <AncestorBlock
                node={root.sire}
                depth={1}
                maxDepth={max_generations}
                onSelect={onSelect}
              />
              <AncestorBlock
                node={root.dam}
                depth={1}
                maxDepth={max_generations}
                onSelect={onSelect}
              />
            </div>
          </>
        )}
      </div>
      <p className="text-xs text-gray-400 px-4 pb-2">← ancestrais · focal →</p>
    </div>
  );
}
