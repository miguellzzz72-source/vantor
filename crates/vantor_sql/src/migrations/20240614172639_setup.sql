-- Migrations

CREATE EXTENSION if not exists pg_partman SCHEMA vantor;
CREATE EXTENSION if not exists pg_cron;

CREATE TABLE IF NOT exists vantor.spc_drift (
  created_at TIMESTAMPTZ DEFAULT NOW() NOT NULL,
  name text,
  space text,
  feature text,
  value double precision,
  version text,
  updated_at TIMESTAMPTZ DEFAULT NOW() NOT NULL,
  archived boolean default false,
  UNIQUE (created_at,name,space,feature,value,version)
)
PARTITION BY RANGE (created_at);


CREATE INDEX idx_spc_drift_created_at_space_name_version_feature
ON vantor.spc_drift (created_at, space, name, version, feature);


SELECT vantor.create_parent(
    'vantor.spc_drift',
    'created_at',
    '1 day'
);

UPDATE vantor.part_config SET retention = '60 days' WHERE parent_table = 'vantor.spc_drift';

-- Create table for service drift configuration
CREATE table IF NOT exists vantor.drift_profile (
  uid TEXT PRIMARY KEY DEFAULT gen_random_uuid(),
  created_at TIMESTAMPTZ DEFAULT NOW() NOT NULL,
  updated_at TIMESTAMPTZ DEFAULT NOW() NOT NULL,
  name text,
  space text,
  version text,
  drift_type text,
  profile jsonb,
  active boolean default true,
  schedule  text,
  next_run TIMESTAMPTZ,
  previous_run TIMESTAMPTZ,
  status text NOT NULL default 'pending',
  processing_started_at TIMESTAMPTZ,
  vantor_version text not null default '0.1.0'
);

CREATE INDEX idx_drift_profile_job_queue 
ON vantor.drift_profile (next_run)
WHERE active = true;

CREATE INDEX idx_drift_profile_status 
ON vantor.drift_profile (next_run, status)
WHERE active = true;


-- Run maintenance every hour
SELECT  cron.schedule('partition-maintenance', '0 * * * *', $$CALL vantor.run_maintenance_proc()$$);

-- Run maintenance once a day at midnight utc with p_analyze set to true
SELECT  cron.schedule('partition-maintenance-analyze', '30 0 * * *', $$CALL vantor.run_maintenance_proc(0, true, true)$$);