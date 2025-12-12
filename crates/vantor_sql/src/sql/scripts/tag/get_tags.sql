SELECT
    entity_type,
    entity_id,
    key,
    value,
FROM vantor.tags
WHERE entity_type = $1
  AND entity_id = $2
ORDER BY key;