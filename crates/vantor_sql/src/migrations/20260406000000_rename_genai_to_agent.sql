-- Rename agent eval tables to agent eval tables
ALTER TABLE vantor.genai_eval_record RENAME TO agent_eval_record;
ALTER TABLE vantor.genai_eval_workflow RENAME TO agent_eval_workflow;
ALTER TABLE vantor.genai_eval_task RENAME TO agent_eval_task;

-- Update drift_type column values in profile and entity tables
UPDATE vantor.drift_profile SET drift_type = 'agent' WHERE drift_type = 'genai';
UPDATE vantor.drift_entities SET drift_type = 'agent' WHERE drift_type = 'genai';
UPDATE vantor.alert SET drift_type = 'agent' WHERE drift_type = 'genai';

-- Update entity_type in tags table
UPDATE vantor.tags SET entity_type = 'Agent' WHERE entity_type = 'GenAI';
