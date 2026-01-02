SELECT 
'workflow_metric' AS metric,
AVG(pass_rate) AS value
FROM vantor.genai_eval_workflow
WHERE 1=1
  AND created_at > $1
  AND entity_id = $2