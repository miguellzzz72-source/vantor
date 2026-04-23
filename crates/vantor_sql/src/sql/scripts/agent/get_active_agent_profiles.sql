SELECT entity_id, profile
FROM vantor.drift_profile
WHERE active = true AND drift_type = 'Agent';
