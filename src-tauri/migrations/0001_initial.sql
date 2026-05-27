-- CatPedigree initial schema

CREATE TABLE IF NOT EXISTS breeds (
    code TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    long_hair INTEGER NOT NULL DEFAULT 0
);

INSERT OR IGNORE INTO breeds (code, name, long_hair) VALUES
    ('ABY', 'Abissínio', 0),
    ('BEN', 'Bengal', 0),
    ('BIR', 'Birmanês', 1),
    ('BRI', 'British Shorthair', 0),
    ('BSH', 'British Shorthair', 0),
    ('CRX', 'Cornish Rex', 0),
    ('DRX', 'Devon Rex', 0),
    ('MCO', 'Maine Coon', 1),
    ('NFO', 'Floresta da Noruega', 1),
    ('OCI', 'Ocicat', 0),
    ('PER', 'Persa', 1),
    ('RAG', 'Ragdoll', 1),
    ('RUS', 'Azul Russo', 0),
    ('SBI', 'Sagrado da Birmânia', 1),
    ('SIA', 'Siamês', 0),
    ('SOM', 'Somali', 1),
    ('TUV', 'Turkish Van', 1),
    ('EUR', 'Europeu', 0);

CREATE TABLE IF NOT EXISTS cats (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    sex TEXT NOT NULL CHECK(sex IN ('male', 'female')),
    birth_date TEXT,
    breed_code TEXT NOT NULL REFERENCES breeds(code),
    registration_number TEXT,
    genotype_json TEXT NOT NULL,
    notes TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS parentage (
    child_id TEXT NOT NULL REFERENCES cats(id) ON DELETE CASCADE,
    parent_id TEXT NOT NULL REFERENCES cats(id) ON DELETE RESTRICT,
    parent_role TEXT NOT NULL CHECK(parent_role IN ('sire', 'dam')),
    PRIMARY KEY (child_id, parent_role)
);

CREATE INDEX IF NOT EXISTS idx_parentage_parent ON parentage(parent_id);
CREATE INDEX IF NOT EXISTS idx_cats_breed ON cats(breed_code);
CREATE INDEX IF NOT EXISTS idx_cats_sex ON cats(sex);
