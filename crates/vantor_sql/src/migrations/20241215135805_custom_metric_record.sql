CREATE TABLE IF NOT exists vantor.custom_metric (
    created_at TIMESTAMPTZ DEFAULT NOW() NOT NULL,
    name text not null,
    space text not null,
    version text not null,
    metric text not null,
    value double precision,
    updated_at TIMESTAMPTZ DEFAULT NOW() NOT NULL,
    archived boolean default false,
    UNIQUE (created_at,name,space,version)
)
PARTITION BY RANGE (created_at);

CREATE INDEX ON vantor.custom_metric (name, space, version, created_at, metric);

SELECT vantor.create_parent(
               'vantor.custom_metric',
               'created_at',
               '1 day'
);

UPDATE vantor.part_config SET retention = '60 days' WHERE parent_table = 'vantor.custom_metric';
