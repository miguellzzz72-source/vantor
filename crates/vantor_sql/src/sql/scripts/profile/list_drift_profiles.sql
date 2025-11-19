SELECT
    active,
    profile
FROM vantor.drift_profile
WHERE 1=1
    AND space = $1
    AND name = $2
    AND version = $3