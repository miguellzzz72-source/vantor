-- Tables for traces, spans, and baggage in Vantor tracing module
CREATE TABLE IF NOT EXISTS vantor.traces (
    trace_id TEXT NOT NULL,
    created_at TIMESTAMPTZ DEFAULT NOW() NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT NOW() NOT NULL,
    
    -- Vantor entity correlation fields
    space TEXT NOT NULL,
    name TEXT NOT NULL,
    version TEXT NOT NULL,
    drift_type TEXT,
    
    -- Trace metadata
    service_name TEXT NOT NULL,
    operation_name TEXT,
    trace_state TEXT,
    
    -- Timing information
    start_time TIMESTAMPTZ NOT NULL,
    end_time TIMESTAMPTZ,
    duration_ms BIGINT,
    
    -- Status and flags
    status TEXT NOT NULL DEFAULT 'ok', -- ok, error, timeout
    root_span_id TEXT,
    span_count INTEGER DEFAULT 0,
    
    -- Resource attributes (store as JSONB for flexibility)
    resource_attributes JSONB DEFAULT '{}',
    
    -- Indexing and cleanup
    archived BOOLEAN DEFAULT FALSE,
    
    PRIMARY KEY (trace_id, created_at),
    UNIQUE (created_at, trace_id, space, name, version)
) PARTITION BY RANGE (created_at);

-- Spans table - stores individual span data
CREATE TABLE IF NOT EXISTS vantor.spans (
    span_id TEXT NOT NULL,
    trace_id TEXT NOT NULL,
    parent_span_id TEXT,
    created_at TIMESTAMPTZ DEFAULT NOW() NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT NOW() NOT NULL,
    
    -- Vantor entity correlation (denormalized for performance)
    space TEXT NOT NULL,
    name TEXT NOT NULL, 
    version TEXT NOT NULL,
    drift_type TEXT,
    
    -- Span core data
    operation_name TEXT NOT NULL,
    span_kind TEXT NOT NULL DEFAULT 'internal', -- server, client, producer, consumer, internal
    service_name TEXT NOT NULL,
    
    -- Timing
    start_time TIMESTAMPTZ NOT NULL,
    end_time TIMESTAMPTZ,
    duration_ms BIGINT,
    
    -- Status and error handling
    status_code TEXT NOT NULL DEFAULT 'ok',
    status_message TEXT,
    
    -- Attributes and events
    attributes JSONB DEFAULT '{}',
    events JSONB DEFAULT '[]',
    links JSONB DEFAULT '[]',
    
    -- Cleanup
    archived BOOLEAN DEFAULT FALSE,
    
    PRIMARY KEY (span_id, trace_id, created_at),
    UNIQUE (created_at, trace_id, span_id, space, name, version)
) PARTITION BY RANGE (created_at);

-- Baggage table - stores baggage key-value pairs
CREATE TABLE IF NOT EXISTS vantor.trace_baggage (
    trace_id TEXT NOT NULL,
    created_at TIMESTAMPTZ DEFAULT NOW() NOT NULL,
    
    -- Baggage data
    key TEXT NOT NULL,
    value TEXT NOT NULL,
    metadata JSONB DEFAULT '{}',
    
    space TEXT NOT NULL,
    name TEXT NOT NULL,
    version TEXT NOT NULL,
    
    PRIMARY KEY (trace_id, key, created_at),
    UNIQUE (created_at, trace_id, key, space, name, version)
) PARTITION BY RANGE (created_at);

-- Performance indexes for traces table
CREATE INDEX idx_traces_entity_lookup 
ON vantor.traces (space, name, version, created_at DESC);

CREATE INDEX idx_traces_service_time 
ON vantor.traces (service_name, start_time DESC);

CREATE INDEX idx_traces_status_time 
ON vantor.traces (status, created_at DESC) 
WHERE status != 'ok';

CREATE INDEX idx_traces_duration_analysis 
ON vantor.traces (space, name, version, duration_ms DESC) 
WHERE duration_ms IS NOT NULL;

CREATE INDEX idx_traces_resource_attributes 
ON vantor.traces USING GIN (resource_attributes);

CREATE INDEX idx_spans_trace_hierarchy 
ON vantor.spans (trace_id, parent_span_id, start_time);

CREATE INDEX idx_spans_entity_lookup 
ON vantor.spans (space, name, version, created_at DESC);

CREATE INDEX idx_spans_operation_performance 
ON vantor.spans (operation_name, span_kind, duration_ms DESC) 
WHERE duration_ms IS NOT NULL;

CREATE INDEX idx_spans_error_analysis 
ON vantor.spans (space, name, version, status_code, created_at DESC) 
WHERE status_code != 'ok';

CREATE INDEX idx_spans_attributes 
ON vantor.spans USING GIN (attributes);

CREATE INDEX idx_spans_events 
ON vantor.spans USING GIN (events);

CREATE INDEX idx_baggage_entity_lookup 
ON vantor.trace_baggage (space, name, version, created_at DESC);

CREATE INDEX idx_baggage_key_lookup 
ON vantor.trace_baggage (key, created_at DESC);

-- Partitioning configuration
SELECT vantor.create_parent(
    'vantor.traces',
    'created_at', 
    '1 day'
);

SELECT vantor.create_parent(
    'vantor.spans',
    'created_at',
    '1 day' 
);

SELECT vantor.create_parent(
    'vantor.trace_baggage',
    'created_at',
    '1 day'
);

-- Configure 30-day retention for all tracing tables
UPDATE vantor.part_config SET retention = '30 days' 
WHERE parent_table IN ('vantor.traces', 'vantor.spans', 'vantor.trace_baggage');

-- Materialized views for common analytical queries
CREATE MATERIALIZED VIEW vantor.trace_analytics_daily AS
SELECT 
    DATE_TRUNC('day', created_at) as day,
    space,
    name, 
    version,
    service_name,
    COUNT(*) as trace_count,
    AVG(duration_ms) as avg_duration_ms,
    PERCENTILE_CONT(0.50) WITHIN GROUP (ORDER BY duration_ms) as p50_duration_ms,
    PERCENTILE_CONT(0.95) WITHIN GROUP (ORDER BY duration_ms) as p95_duration_ms,
    PERCENTILE_CONT(0.99) WITHIN GROUP (ORDER BY duration_ms) as p99_duration_ms,
    COUNT(*) FILTER (WHERE status = 'error') as error_count,
    COUNT(*) FILTER (WHERE status = 'error') * 100.0 / COUNT(*) as error_rate_percent
FROM vantor.traces 
WHERE created_at >= CURRENT_DATE - INTERVAL '30 days'
    AND duration_ms IS NOT NULL
GROUP BY 1, 2, 3, 4, 5;

CREATE UNIQUE INDEX idx_trace_analytics_daily_unique 
ON vantor.trace_analytics_daily (day, space, name, version, service_name);

-- Refresh materialized view daily
SELECT cron.schedule('refresh-trace-analytics', '0 1 * * *', 
    $$REFRESH MATERIALIZED VIEW CONCURRENTLY vantor.trace_analytics_daily$$);

-- Additional view for span performance analysis
CREATE MATERIALIZED VIEW vantor.span_performance_daily AS
SELECT 
    DATE_TRUNC('day', created_at) as day,
    space,
    name,
    version, 
    operation_name,
    span_kind,
    COUNT(*) as span_count,
    AVG(duration_ms) as avg_duration_ms,
    PERCENTILE_CONT(0.95) WITHIN GROUP (ORDER BY duration_ms) as p95_duration_ms,
    COUNT(*) FILTER (WHERE status_code = 'error') as error_count
FROM vantor.spans
WHERE created_at >= CURRENT_DATE - INTERVAL '30 days'
    AND duration_ms IS NOT NULL
GROUP BY 1, 2, 3, 4, 5, 6;

CREATE UNIQUE INDEX idx_span_performance_daily_unique 
ON vantor.span_performance_daily (day, space, name, version, operation_name, span_kind);

SELECT cron.schedule('refresh-span-performance', '0 1 * * *',
    $$REFRESH MATERIALIZED VIEW CONCURRENTLY vantor.span_performance_daily$$);