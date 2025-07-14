SELECT 
    uid,
    created_at, 
    name, 
    space, 
    version, 
    input, 
    response, 
    context, 
    prompt, 
    status, 
    id,
    updated_at,
    processing_started_at,
    processing_ended_at
FROM vantor.llm_drift_record 
WHERE 1=1
  AND space = $1
  AND name = $2
  AND version = $3