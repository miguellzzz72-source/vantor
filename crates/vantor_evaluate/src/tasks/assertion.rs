use crate::tasks::evaluator::AssertionEvaluator;
use crate::{error::EvaluationError, tasks::traits::EvaluationTask};
use vantor_types::agent::AssertionResult;
use vantor_types::agent::AssertionTask;
use serde_json::Value;

impl EvaluationTask for AssertionTask {
    fn execute(&self, context: &Value) -> Result<AssertionResult, EvaluationError> {
        AssertionEvaluator::evaluate_assertion(context, self)
    }
}
