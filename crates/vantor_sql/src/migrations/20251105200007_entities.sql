-- drift entities table
CREATE TABLE IF NOT EXISTS vantor.drift_entities (
    id SERIAL PRIMARY KEY,
    uid TEXT UNIQUE DEFAULT gen_random_uuid(),
    space TEXT NOT NULL,
    name TEXT NOT NULL,
    version TEXT NOT NULL,
    drift_type TEXT,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE (space, name, version, drift_type)
);

CREATE INDEX IF NOT EXISTS idx_entities_lookup ON vantor.drift_entities (space, name, version, drift_type);

INSERT INTO vantor.drift_entities (space, name, version, drift_type)
SELECT DISTINCT space, name, version, drift_type FROM vantor.drift_profile
ON CONFLICT (space, name, version, drift_type) DO NOTHING;

UPDATE vantor.drift_entities e
SET uid = dp.uid
FROM vantor.drift_profile dp
WHERE e.space = dp.space AND e.name = dp.name AND e.version = dp.version;


DO $$
DECLARE
    entity_tables TEXT[] := ARRAY[
        'vantor.drift_profile',
        'vantor.observability_metric',
        'vantor.llm_drift',
        'vantor.llm_drift_record',
        'vantor.spc_drift',
        'vantor.drift_alert',
        'vantor.custom_drift',
        'vantor.psi_drift'
    ]::TEXT[];

    entity_template_tables TEXT[] := ARRAY[
        'vantor.template_vantor_custom_drift',
        'vantor.template_vantor_drift_alert',
        'vantor.template_vantor_llm_drift',
        'vantor.template_vantor_llm_drift_record',
        'vantor.template_vantor_observability_metric',
        'vantor.template_vantor_psi_drift',
        'vantor.template_vantor_spc_drift'
    ]::TEXT[];

    tbl TEXT;
    has_drift_type BOOLEAN;
    join_condition TEXT;
BEGIN
    -- Handle Entity Tables
    FOREACH tbl IN ARRAY entity_tables LOOP
        RAISE NOTICE 'Migrating Entity Table: %', tbl;

        -- 1. Add entity_id column
        EXECUTE format('ALTER TABLE %s ADD COLUMN IF NOT EXISTS entity_id INTEGER', tbl);

        -- 2. Check if table has drift_type column
        SELECT EXISTS (
            SELECT 1
            FROM information_schema.columns
            WHERE table_schema = split_part(tbl, '.', 1)
              AND table_name = split_part(tbl, '.', 2)
              AND column_name = 'drift_type'
        ) INTO has_drift_type;

        -- 3. Determine Join Condition based on column existence
        IF has_drift_type THEN
            join_condition := 'AND COALESCE(t.drift_type, '''') = COALESCE(e.drift_type, '''')';
        ELSE
            join_condition := 'AND e.drift_type IS NULL';
        END IF;

        -- 4. Backfill (Using Dynamic Join Condition)
        EXECUTE format($q$
            UPDATE %s t
            SET entity_id = e.id
            FROM vantor.drift_entities e
            WHERE t.space = e.space
              AND t.name = e.name
              AND t.version = e.version
              %s -- Injected Condition
              AND t.entity_id IS NULL
        $q$, tbl, join_condition);

        -- 5. Delete bad data and enforce NOT NULL
        EXECUTE format('DELETE FROM %s WHERE entity_id IS NULL', tbl);
        EXECUTE format('ALTER TABLE %s ALTER COLUMN entity_id SET NOT NULL', tbl);

        -- 6. Drop Old Columns
        BEGIN
            -- skip if scoute.drift_profile table (want to keep space/name for profile purposes)
            IF tbl != 'vantor.drift_profile' THEN
                EXECUTE format('ALTER TABLE %s DROP COLUMN IF EXISTS space, DROP COLUMN IF EXISTS name, DROP COLUMN IF EXISTS version CASCADE, DROP COLUMN IF EXISTS drift_type', tbl);
            END IF;
        EXCEPTION WHEN OTHERS THEN
            RAISE NOTICE 'Constraints dropping handled via CASCADE or manual cleanup for %', tbl;
        END;
    END LOOP;

    -- Handle Entity Template Tables
    FOREACH tbl IN ARRAY entity_template_tables LOOP
        RAISE NOTICE 'Updating Entity Template: %', tbl;
        EXECUTE format('ALTER TABLE %s ADD COLUMN IF NOT EXISTS entity_id INTEGER NOT NULL', tbl);
        EXECUTE format('ALTER TABLE %s DROP COLUMN IF EXISTS space, DROP COLUMN IF EXISTS name, DROP COLUMN IF EXISTS version CASCADE, DROP COLUMN IF EXISTS drift_type', tbl);
    END LOOP;

END $$;

-- 2.5: Add entity_uid to LLM tables
ALTER TABLE vantor.llm_drift RENAME COLUMN record_uid TO uid;

-- service entity table
CREATE TABLE IF NOT EXISTS vantor.service_entities (
    id SERIAL PRIMARY KEY,
    service_name TEXT UNIQUE NOT NULL,
    created_at TIMESTAMPTZ DEFAULT NOW() NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT NOW() NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_service_entities_name ON vantor.service_entities (service_name);

-- 3.2: Helper function to get or create service_id
CREATE OR REPLACE FUNCTION vantor.get_or_create_service_id(p_service_name TEXT)
RETURNS INTEGER
LANGUAGE plpgsql
AS $$
DECLARE
    v_service_id INTEGER;
BEGIN
    IF p_service_name IS NULL THEN
        RETURN NULL;
    END IF;

    SELECT id INTO v_service_id
    FROM vantor.service_entities
    WHERE service_name = p_service_name;

    IF v_service_id IS NULL THEN
        INSERT INTO vantor.service_entities (service_name)
        VALUES (p_service_name)
        ON CONFLICT (service_name) DO UPDATE
        SET updated_at = NOW()
        RETURNING id INTO v_service_id;
    END IF;

    RETURN v_service_id;
END;
$$;

-- update entity tables

-- OBSERVABILITY METRIC
DROP INDEX IF EXISTS vantor.observability_metric_created_at_space_name_version_idx;
ALTER TABLE vantor.observability_metric DROP CONSTRAINT IF EXISTS observability_metric_created_at_name_space_version_key;
ALTER TABLE vantor.observability_metric ADD UNIQUE (created_at, entity_id);

-- LLM DRIFT
DROP INDEX IF EXISTS vantor.idx_llm_drift_created_at_space_name_version_metric;
ALTER TABLE vantor.llm_drift DROP CONSTRAINT IF EXISTS llm_drift_created_at_space_name_version_key;
ALTER TABLE vantor.llm_drift ADD UNIQUE (created_at, entity_id);

-- LLM DRIFT RECORD
DROP INDEX IF EXISTS vantor.idx_llm_drift_record_created_at_space_name_version;
DROP INDEX IF EXISTS vantor.idx_llm_drift_record_pagination;
ALTER TABLE vantor.llm_drift_record DROP CONSTRAINT IF EXISTS llm_drift_record_created_at_name_space_version_key;

-- SPC DRIFT
DROP INDEX IF EXISTS vantor.idx_spc_drift_created_at_space_name_version_feature;
ALTER TABLE vantor.spc_drift DROP CONSTRAINT IF EXISTS spc_drift_created_at_name_space_feature_value_version_key;
ALTER TABLE vantor.spc_drift ADD UNIQUE (created_at, entity_id, feature, value);

-- CUSTOM DRIFT
DROP INDEX IF EXISTS vantor.idx_custom_drift_created_at_space_name_version_metric;
ALTER TABLE vantor.custom_drift DROP CONSTRAINT IF EXISTS custom_drift_created_at_name_space_version_key;
ALTER TABLE vantor.custom_drift ADD UNIQUE (created_at, entity_id);

-- PSI DRIFT
DROP INDEX IF EXISTS vantor.idx_psi_drift_created_at_space_name_version_feature;
ALTER TABLE vantor.psi_drift DROP CONSTRAINT IF EXISTS psi_drift_created_at_name_space_version_feature_bin_id_key;
ALTER TABLE vantor.psi_drift ADD UNIQUE (created_at, entity_id, feature, bin_id);

-- DRIFT ALERT
DROP INDEX IF EXISTS vantor.idx_drift_alert_created_at_space_name_version;
ALTER TABLE vantor.drift_alert DROP CONSTRAINT IF EXISTS drift_alert_created_at_name_space_version_key;
ALTER TABLE vantor.drift_alert ADD UNIQUE (entity_id, created_at);


-- Drift records
CREATE INDEX IF NOT EXISTS idx_llm_drift_lookup ON vantor.llm_drift (created_at, entity_id);
CREATE INDEX IF NOT EXISTS idx_llm_drift_record_lookup ON vantor.llm_drift_record (entity_id, created_at);
CREATE INDEX IF NOT EXISTS idx_llm_drift_record_pagination ON vantor.llm_drift_record (entity_id, id DESC);
CREATE INDEX IF NOT EXISTS idx_observability_lookup ON vantor.observability_metric (created_at, entity_id);