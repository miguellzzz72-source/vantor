SELECT
    trace_id,
    process_attributes
FROM vantor.traces
WHERE trace_id = $1;