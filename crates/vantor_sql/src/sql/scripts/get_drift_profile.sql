SELECT profile
FROM vantor.drift_profile
WHERE name = $1
  and repository = $2
  and version = $3;