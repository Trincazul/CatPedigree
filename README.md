# CatPedigree

> 💛 *Este programa foi criado com muito carinho para minha mãe, uma grande amante de gatos persas, que sempre quis saber que tipo de filhotinhos seus gatinhos poderiam ter. Cada linha de código foi feita pensando nela.*

---

Aplicativo desktop para gerenciamento de pedigrees de gatos e simulação genética de cruzamentos.
Funciona **100% offline**, sem login, sem servidor.

**Stack:** Tauri 2.x · Rust 2021 · React 18 · TypeScript · Vite · TailwindCSS · SQLite (sqlx 0.8)

---

## Como rodar do zero (Windows)

### 1. Instalar Rust

```powershell
Invoke-WebRequest -Uri https://win.rustup.rs -OutFile rustup-init.exe
.\rustup-init.exe
```

Aceite as opções padrão. **Feche e reabra o terminal** após a instalação para que `cargo` fique disponível no PATH.

Verifique:
```powershell
cargo --version   # ex: cargo 1.78.0
```

### 2. Instalar Node.js (se ainda não tiver)

Baixe o instalador LTS em https://nodejs.org e siga o assistente.

Verifique:
```powershell
node --version   # ex: v20.x
```

### 3. Instalar pnpm

```powershell
npm install -g pnpm
```

Verifique:
```powershell
pnpm --version   # ex: 9.x
```

### 4. Instalar dependências do projeto

```powershell
cd C:\workspace\CatPedigree
pnpm install
```

### 5. Rodar em modo desenvolvimento

```powershell
pnpm tauri dev
```

Na primeira execução o Tauri compila o backend Rust (pode demorar 1-3 min). O banco SQLite é criado automaticamente em:

```
%APPDATA%\catpedigree\catpedigree.db
```

A janela do app abre com hot-reload: alterações no frontend (`src/`) refletem instantaneamente; alterações no backend (`src-tauri/`) recompilam o Rust.

---

## Testes

```powershell
# Rodar os 39 testes do motor genético (não precisa do Tauri nem da UI)
cd src-tauri
cargo test

# Verificar lint sem warnings
cargo clippy -- -D warnings

# Rodar testes com saída detalhada
cargo test -- --nocapture
```

---

## Build de produção (gera instalador)

```powershell
cd C:\workspace\CatPedigree
pnpm tauri build
```

O instalador `.msi` (Windows) é gerado em:
```
src-tauri\target\release\bundle\msi\
```

---

## Como executar em outro computador

### Opção 1 — Instalar pelo `.msi` (recomendado)

1. No computador de desenvolvimento, gere o instalador com `pnpm tauri build`
2. Copie o arquivo `.msi` de `src-tauri\target\release\bundle\msi\` para o outro computador
3. Dê dois cliques no `.msi` e siga o assistente de instalação
4. O app ficará disponível no menu Iniciar como qualquer outro programa

> O instalador já cuida do WebView2 automaticamente — se o Windows não tiver, ele baixa e instala sozinho.

### Opção 2 — Executável direto (só para testes rápidos)

O `.exe` compilado fica em `src-tauri\target\release\catpedigree.exe` após o `tauri build`.
Ele pode ser copiado diretamente, mas **exige** que o computador destino já tenha o **Microsoft WebView2 Runtime** instalado.

### Requisito: Microsoft WebView2 Runtime

| Sistema | Situação |
|---|---|
| Windows 11 | Já vem instalado por padrão |
| Windows 10 | Baixar em [microsoft.com/edge/webview2](https://developer.microsoft.com/microsoft-edge/webview2/) |

---

## Pré-requisitos resumidos

| Ferramenta | Versão mínima | Instalação |
|---|---|---|
| Rust + Cargo | 1.77+ | `rustup-init.exe` (passo 1) |
| Node.js | 18+ | nodejs.org (passo 2) |
| pnpm | 9+ | `npm i -g pnpm` (passo 3) |
| WebView2 | — | já incluso no Windows 11 |

> **Windows 10:** se o WebView2 não estiver instalado, baixe o Evergreen Runtime em https://developer.microsoft.com/microsoft-edge/webview2/

---

## Arquitetura

```
catpedigree/
├── src-tauri/
│   ├── src/
│   │   ├── genetics/     # Motor puro — sem I/O, sem Tauri, testável isolado
│   │   │   ├── alleles.rs    # Enums dos 9 loci com ordem de dominância
│   │   │   ├── genotype.rs   # Struct Genotype (diplóide + O X-linked)
│   │   │   ├── phenotype.rs  # Derivação genótipo → fenótipo + EMS
│   │   │   ├── punnett.rs    # Cruzamento por produto cartesiano dos loci
│   │   │   └── tests.rs      # 36 testes canônicos
│   │   ├── db/           # Acesso SQLite via sqlx (sem ORM)
│   │   ├── domain/       # Tipos Cat, Breed, filtros
│   │   ├── commands/     # Handlers IPC expostos ao frontend
│   │   └── pedigree/     # Árvore genealógica recursiva
│   └── migrations/
│       ├── 0001_initial.sql
│       └── 0002_add_i_locus.sql
├── src/                  # Frontend React
│   ├── components/       # GenotypeEditor, PedigreeTree, BreedingSimulator, CatForm
│   ├── pages/            # CatsPage, PedigreePage, BreedingPage, CatDetailPage
│   └── lib/tauri.ts      # Wrappers tipados de todos os commands IPC
└── README.md
```

### Modelo genético — 10 loci implementados

| Locus | Alelos (dominância) | Efeito fenotípico |
|---|---|---|
| **B** | B > b > b1 | Cor eumelanina: preto / chocolate / cinnamon |
| **D** | D > d | Diluição: dd → azul, lilás, fawn, creme |
| **A** | A > a | Agouti (tabby visível) vs solid (não-agouti) |
| **T** | Ti > Mc > Sp > mc | Padrão tabby: ticked / mackerel / spotted / classic |
| **O** | O / o (X-linked) | Vermelho/laranja; fêmea Oo → tartaruga |
| **W** | W > w | Branco dominante — epistático, oculta tudo |
| **S** | S / s | Manchas brancas: Ss = bicolor, SS = alto branco |
| **C** | C > cb > cs > ca | Colorpoint / mink / sepia / albino |
| **L** | L > l | Comprimento do pelo: ll = pelo longo |
| **I** | I > i | Inibidor: I_ + aa = smoke; I_ + A_ = silver tabby; I_ + laranja = cameo |

### Regra inegociável do código

O módulo `genetics/` **não importa nada** de `sqlx`, `tauri` ou `tokio`. É código Rust puro, 100% testável com `cargo test` isolado.

---

## Funcionalidades

- **CRUD de gatos** com genótipo completo (10 loci) e fenótipo derivado em tempo real
- **Árvore genealógica** até 4 gerações, visualização interativa — clique em qualquer ancestral para abrir o gato
- **Simulador de cruzamento** — distribuição probabilística dos filhotes por fenótipo, ordenada por probabilidade
- Modo **genótipos hipotéticos** (macho/fêmea fictícios, sem precisar de cadastro)
- Código EMS (FIFe) gerado automaticamente para cada fenótipo
- Carriers (portadores recessivos) listados por gato
- Soma de probabilidades validada internamente (deve ser exatamente 100%)
