-- Add migration script here
-- =================================================================
-- Simple pg_partman Configuration Update
-- =================================================================

DELETE FROM vantor.part_config WHERE parent_table = 'vantor.spans';
DELETE FROM vantor.part_config WHERE parent_table = 'vantor.trace_baggage';
DELETE FROM vantor.part_config WHERE parent_table = 'vantor.tags';

SELECT vantor.create_parent(
    'vantor.spans',
    'created_at',
    '1 day'
);

UPDATE vantor.part_config
SET
    retention = '30 days',
    optimize_constraint = 10,
    retention_keep_table = FALSE
WHERE parent_table = 'vantor.spans';

SELECT vantor.create_parent(
    'vantor.trace_baggage',
    'created_at',
    '1 day'
);

UPDATE vantor.part_config
SET
    premake = 7,
    retention = '30 days',
    retention_keep_table = FALSE
WHERE parent_table = 'vantor.trace_baggage';

SELECT vantor.create_parent(
    'vantor.tags',
    'created_at',
    '7 days'
);

UPDATE vantor.part_config
SET
    premake = 4,
    retention = '90 days',
    retention_keep_table = FALSE
WHERE parent_table = 'vantor.tags';

UPDATE vantor.part_config SET retention_keep_table = FALSE WHERE parent_table = 'vantor.spc_drift';
UPDATE vantor.part_config SET retention_keep_table = FALSE WHERE parent_table = 'vantor.drift_alert';
UPDATE vantor.part_config SET retention_keep_table = FALSE WHERE parent_table = 'vantor.observability_metric';
UPDATE vantor.part_config SET retention_keep_table = FALSE WHERE parent_table = 'vantor.psi_drift';
UPDATE vantor.part_config SET retention_keep_table = FALSE WHERE parent_table = 'vantor.custom_drift';
UPDATE vantor.part_config SET retention_keep_table = FALSE WHERE parent_table = 'vantor.llm_drift';
UPDATE vantor.part_config SET retention_keep_table = FALSE WHERE parent_table = 'vantor.llm_drift_record';




