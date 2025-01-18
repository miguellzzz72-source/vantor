INSERT INTO drift_profile (name, repository, version, drift_type, vantor_version, profile, drift_type, active, schedule, next_run, previous_run)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
ON CONFLICT DO NOTHING;