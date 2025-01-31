-- Migrations

CREATE EXTENSION if not exists pg_partman SCHEMA vantor;
CREATE EXTENSION if not exists pg_cron;

CREATE TABLE IF NOT exists vantor.drift (
  created_at timestamp not null default (timezone('utc', now())),
  name varchar(256),
  repository varchar(256),
  feature varchar(256),
  value double precision,
  version varchar(256),
  UNIQUE (created_at,name,repository,feature,value,version)
)
PARTITION BY RANGE (created_at);

CREATE INDEX ON vantor.drift (name, repository, version, created_at);

SELECT vantor.create_parent(
    'vantor.drift',
    'created_at',
    '1 day'
);

UPDATE vantor.part_config SET retention = '7 days' WHERE parent_table = 'vantor.drift';

-- Create table for service drift configuration
CREATE table IF NOT exists vantor.drift_profile (
  created_at timestamp not null default (timezone('utc', now())),
  updated_at timestamp not null default (timezone('utc', now())),
  name varchar(256),
  repository varchar(256),
  version varchar(256),
  drift_type varchar(64),
  profile jsonb,
  active boolean default true,
  schedule  varchar(256),
  next_run timestamp,
  previous_run timestamp,
  vantor_version varchar(256) not null default '0.1.0',
  PRIMARY KEY (name, repository, version, drift_type)
);

-- Run maintenance every hour
SELECT  cron.schedule('partition-maintenance', '0 * * * *', $$CALL vantor.run_maintenance_proc()$$);

-- Run maintenance once a day at midnight utc with p_analyze set to true
SELECT  cron.schedule('partition-maintenance-analyze', '30 0 * * *', $$CALL vantor.run_maintenance_proc(0, true, true)$$);