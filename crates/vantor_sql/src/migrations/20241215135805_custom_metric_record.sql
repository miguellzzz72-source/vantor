CREATE TABLE IF NOT exists vantor.custom_metric (
    created_at timestamp not null default (timezone('utc', now())),
    name varchar(256) not null,
    space varchar(256) not null,
    version varchar(256) not null,
    metric varchar(256) not null,
    value double precision,
    UNIQUE (created_at,name,space,version)
)
PARTITION BY RANGE (created_at);

CREATE INDEX ON vantor.custom_metric (name, space, version, created_at, metric);

SELECT vantor.create_parent(
               'vantor.custom_metric',
               'created_at',
               '1 day'
);

UPDATE vantor.part_config SET retention = '7 days' WHERE parent_table = 'vantor.custom_metric';
