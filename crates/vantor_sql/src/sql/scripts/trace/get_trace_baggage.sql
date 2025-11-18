SELECT
    created_at,
    trace_id,
    scope,
    key,
    value
FROM vantor.trace_baggage
WHERE trace_id = $1;