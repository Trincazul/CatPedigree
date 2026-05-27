-- Add inhibitor (silver/smoke) locus to existing genotype JSON records.
-- Cats without the field get ii (non-silver) as default.
UPDATE cats
SET genotype_json = json_set(genotype_json, '$.i', json('["i","i"]'))
WHERE json_extract(genotype_json, '$.i') IS NULL;
