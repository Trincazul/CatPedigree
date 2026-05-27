import type {
  AAllele, BAllele, CAllele, DAllele, Genotype, IAllele, LAllele,
  OAllele, SAllele, Sex, TAllele, WAllele,
} from "../lib/tauri";

interface Props {
  value: Genotype;
  sex: Sex;
  onChange: (g: Genotype) => void;
}

// ── Option definitions ────────────────────────────────────────────────────────

const B_OPTS: { value: BAllele; label: string }[] = [
  { value: "B",  label: "B (preto)" },
  { value: "b",  label: "b (chocolate)" },
  { value: "b1", label: "b1 (cinnamon)" },
];

const D_OPTS: { value: DAllele; label: string }[] = [
  { value: "D", label: "D (denso)" },
  { value: "d", label: "d (diluído)" },
];

const A_OPTS: { value: AAllele; label: string }[] = [
  { value: "A", label: "A (agouti/tabby)" },
  { value: "a", label: "a (solid)" },
];

const T_OPTS: { value: TAllele; label: string }[] = [
  { value: "Ti", label: "Ti (ticked)" },
  { value: "Mc", label: "Mc (mackerel)" },
  { value: "Sp", label: "Sp (spotted)" },
  { value: "mc", label: "mc (classic)" },
];

const O_OPTS: { value: OAllele; label: string }[] = [
  { value: "O", label: "O (laranja)" },
  { value: "o", label: "o (não-laranja)" },
];

const W_OPTS: { value: WAllele; label: string }[] = [
  { value: "W", label: "W (branco dominante)" },
  { value: "w", label: "w (normal)" },
];

const S_OPTS: { value: SAllele; label: string }[] = [
  { value: "S", label: "S (manchas brancas)" },
  { value: "s", label: "s (sem manchas)" },
];

const C_OPTS: { value: CAllele; label: string }[] = [
  { value: "C",  label: "C (cor completa)" },
  { value: "cb", label: "cb (sepia/Burmese)" },
  { value: "cs", label: "cs (colorpoint/Siamês)" },
  { value: "ca", label: "ca (albino)" },
];

const L_OPTS: { value: LAllele; label: string }[] = [
  { value: "L", label: "L (pelo curto)" },
  { value: "l", label: "l (pelo longo)" },
];

const I_OPTS: { value: IAllele; label: string }[] = [
  { value: "I", label: "I (silver/smoke)" },
  { value: "i", label: "i (normal)" },
];

// ── Sub-components ────────────────────────────────────────────────────────────

function PairSelect<A extends string>({
  label,
  locus,
  pair,
  opts,
  onChange,
}: {
  label: string;
  locus: string;
  pair: [A, A];
  opts: { value: A; label: string }[];
  onChange: (pair: [A, A]) => void;
}) {
  return (
    <div className="flex flex-col gap-1">
      <span className="label">{label}</span>
      <div className="flex gap-1">
        {([0, 1] as const).map((idx) => (
          <select
            key={idx}
            value={pair[idx]}
            onChange={(e) => {
              const next = [...pair] as [A, A];
              next[idx] = e.target.value as A;
              onChange(next);
            }}
            className="input flex-1"
            aria-label={`${locus} allele ${idx + 1}`}
          >
            {opts.map((o) => (
              <option key={o.value} value={o.value}>
                {o.value}
              </option>
            ))}
          </select>
        ))}
      </div>
      <p className="text-xs text-gray-400">
        {pair.map((a) => opts.find((o) => o.value === a)?.label.split(" ")[0] ?? a).join(" / ")}
      </p>
    </div>
  );
}

function OEditor({
  sex,
  value,
  onChange,
}: {
  sex: Sex;
  value: Genotype["o"];
  onChange: (o: Genotype["o"]) => void;
}) {
  const getVal = (idx: 0 | 1): OAllele => {
    if ("Male" in value) return value.Male;
    return value.Female[idx];
  };

  const setVal = (idx: 0 | 1, a: OAllele) => {
    if (sex === "male") {
      onChange({ Male: a });
    } else {
      const cur = "Female" in value ? value.Female : ([value.Male, value.Male] as [OAllele, OAllele]);
      const next: [OAllele, OAllele] = [...cur];
      next[idx] = a;
      onChange({ Female: next });
    }
  };

  return (
    <div className="flex flex-col gap-1">
      <span className="label">O — laranja (ligado ao X)</span>
      <div className="flex gap-1">
        <select
          value={getVal(0)}
          onChange={(e) => setVal(0, e.target.value as OAllele)}
          className="input flex-1"
        >
          {O_OPTS.map((o) => (
            <option key={o.value} value={o.value}>{o.value}</option>
          ))}
        </select>
        {sex === "female" && (
          <select
            value={getVal(1)}
            onChange={(e) => setVal(1, e.target.value as OAllele)}
            className="input flex-1"
          >
            {O_OPTS.map((o) => (
              <option key={o.value} value={o.value}>{o.value}</option>
            ))}
          </select>
        )}
        {sex === "male" && (
          <div className="input flex-1 flex items-center justify-center text-gray-400 text-xs">
            Y (macho)
          </div>
        )}
      </div>
    </div>
  );
}

// ── Main component ────────────────────────────────────────────────────────────

export function GenotypeEditor({ value, sex, onChange }: Props) {
  const set = <K extends keyof Genotype>(key: K, v: Genotype[K]) =>
    onChange({ ...value, [key]: v });

  return (
    <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
      <PairSelect label="B — pigmento marrom" locus="B" pair={value.b} opts={B_OPTS}
        onChange={(v) => set("b", v)} />
      <PairSelect label="D — diluição" locus="D" pair={value.d} opts={D_OPTS}
        onChange={(v) => set("d", v)} />
      <PairSelect label="A — agouti" locus="A" pair={value.a} opts={A_OPTS}
        onChange={(v) => set("a", v)} />
      <PairSelect label="T — padrão tabby" locus="T" pair={value.t} opts={T_OPTS}
        onChange={(v) => set("t", v)} />
      <OEditor sex={sex} value={value.o} onChange={(v) => set("o", v)} />
      <PairSelect label="W — branco dominante" locus="W" pair={value.w} opts={W_OPTS}
        onChange={(v) => set("w", v)} />
      <PairSelect label="S — manchas brancas" locus="S" pair={value.s} opts={S_OPTS}
        onChange={(v) => set("s", v)} />
      <PairSelect label="C — colorpoint / albino" locus="C" pair={value.c} opts={C_OPTS}
        onChange={(v) => set("c", v)} />
      <PairSelect label="L — comprimento do pelo" locus="L" pair={value.l} opts={L_OPTS}
        onChange={(v) => set("l", v)} />
      <PairSelect label="I — inibidor (silver/smoke)" locus="I" pair={value.i} opts={I_OPTS}
        onChange={(v) => set("i", v)} />
    </div>
  );
}
