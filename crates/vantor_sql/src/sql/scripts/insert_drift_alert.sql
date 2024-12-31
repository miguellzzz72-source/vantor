-- insert alerts into vantor.alerts
INSERT INTO vantor.drift_alerts (name, repository, version, feature, alert)
VALUES ($1, $2, $3, $4, $5)
ON CONFLICT DO NOTHING;