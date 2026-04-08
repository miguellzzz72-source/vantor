-- Rename genai eval tables to agent eval tables
ALTER TABLE vantor.genai_eval_record RENAME TO agent_eval_record;
ALTER TABLE vantor.genai_eval_workflow RENAME TO agent_eval_workflow;
ALTER TABLE vantor.genai_eval_task RENAME TO agent_eval_task;

-- Rename template tables
ALTER TABLE vantor.template_vantor_genai_eval_record RENAME TO template_vantor_agent_eval_record;
ALTER TABLE vantor.template_vantor_genai_eval_task RENAME TO template_vantor_agent_eval_task;
ALTER TABLE vantor.template_vantor_genai_eval_workflow RENAME TO template_vantor_agent_eval_workflow;

-- Update drift_type values
UPDATE vantor.drift_profile SET drift_type = 'agent' WHERE drift_type = 'genai';
UPDATE vantor.drift_entities SET drift_type = 'agent' WHERE drift_type = 'genai';

-- Update entity_type in tags table
UPDATE vantor.tags SET entity_type = 'Agent' WHERE entity_type = 'GenAI';
