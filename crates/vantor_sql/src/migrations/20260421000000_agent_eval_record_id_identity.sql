CREATE SEQUENCE IF NOT EXISTS vantor.agent_eval_record_id_seq;

ALTER TABLE vantor.agent_eval_record
    ALTER COLUMN id SET DEFAULT nextval('vantor.agent_eval_record_id_seq');

SELECT setval(
    'vantor.agent_eval_record_id_seq',
    COALESCE(MAX(id), 1),
    MAX(id) IS NOT NULL
)
FROM vantor.agent_eval_record;
