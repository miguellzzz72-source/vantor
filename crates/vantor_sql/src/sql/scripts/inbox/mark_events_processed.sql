-- Bind: $1 = bigint[] (event ids from the claimed batch)
UPDATE vantor.trace_commit_event
SET processed_at = now()
WHERE id = ANY($1);
