mod py_vantor;
use crate::py_vantor::_vantor::{CustomDrifter, PsiDrifter};
use py_vantor::_vantor::{VantorProfiler, SpcDrifter};
use pyo3::prelude::*;
use vantor::core::cron::{
    CommonCron, Every12Hours, Every15Minutes, Every1Minute, Every30Minutes, Every5Minutes,
    Every6Hours, EveryDay, EveryHour, EveryWeek,
};
use vantor::core::dispatch::types::AlertDispatchType;
use vantor::core::drift::base::{DriftType, RecordType, ServerRecord, ServerRecords};
use vantor::core::drift::custom::types::{AlertCondition, CustomComparisonMetric, CustomComparisonMetricAlertConfig, CustomDriftProfile, CustomMetricBaseAlertConfig, CustomMetricDriftConfig, CustomMetricEntry, CustomThresholdMetric, CustomThresholdMetricAlertConfig};
use vantor::core::drift::psi::feature_queue::PsiFeatureQueue;
use vantor::core::drift::psi::types::{
    Bin, PsiAlertConfig, PsiDriftConfig, PsiDriftMap, PsiDriftProfile, PsiFeatureDriftProfile,
    PsiServerRecord,
};
use vantor::core::drift::spc::feature_queue::SpcFeatureQueue;
use vantor::core::drift::spc::types::{
    AlertZone, SpcAlert, SpcAlertConfig, SpcAlertRule, SpcAlertType, SpcDriftConfig, SpcDriftMap,
    SpcDriftProfile, SpcFeatureAlert, SpcFeatureAlerts, SpcFeatureDrift, SpcFeatureDriftProfile,
    SpcServerRecord,
};
use vantor::core::observe::observer::{
    LatencyMetrics, ObservabilityMetrics, Observer, RouteMetrics,
};
use vantor::core::profile::types::{DataProfile, Distinct, FeatureProfile, Histogram};
use vantor::core::utils::FeatureMap;

#[pymodule]
fn _vantor(m: &Bound<'_, PyModule>) -> PyResult<()> {
    tracing_subscriber::fmt::init();

    m.add_class::<SpcDrifter>()?;
    m.add_class::<VantorProfiler>()?;
    m.add_class::<SpcDriftProfile>()?;
    m.add_class::<SpcFeatureDriftProfile>()?;
    m.add_class::<DataProfile>()?;
    m.add_class::<FeatureProfile>()?;
    m.add_class::<Distinct>()?;
    m.add_class::<Histogram>()?;
    m.add_class::<SpcDriftMap>()?;
    m.add_class::<SpcFeatureDrift>()?;
    m.add_class::<SpcDriftConfig>()?;
    m.add_class::<SpcAlertType>()?;
    m.add_class::<AlertZone>()?;
    m.add_class::<SpcAlert>()?;
    m.add_class::<PsiDriftConfig>()?;
    m.add_class::<SpcFeatureAlerts>()?;
    m.add_class::<SpcFeatureAlert>()?;
    m.add_class::<SpcAlertRule>()?;
    m.add_class::<Every1Minute>()?;
    m.add_class::<Every5Minutes>()?;
    m.add_class::<Every15Minutes>()?;
    m.add_class::<Every30Minutes>()?;
    m.add_class::<EveryHour>()?;
    m.add_class::<Every6Hours>()?;
    m.add_class::<Every12Hours>()?;
    m.add_class::<EveryDay>()?;
    m.add_class::<EveryWeek>()?;
    m.add_class::<CommonCron>()?;
    m.add_class::<SpcAlertConfig>()?;
    m.add_class::<AlertDispatchType>()?;
    m.add_class::<FeatureMap>()?;
    m.add_class::<SpcFeatureQueue>()?;
    m.add_class::<PsiFeatureQueue>()?;
    m.add_class::<DriftType>()?;
    m.add_class::<RecordType>()?;
    m.add_class::<ServerRecords>()?;
    m.add_class::<SpcServerRecord>()?;
    m.add_class::<PsiServerRecord>()?;
    m.add_class::<ServerRecord>()?;
    m.add_class::<Observer>()?;
    m.add_class::<RouteMetrics>()?;
    m.add_class::<LatencyMetrics>()?;
    m.add_class::<ObservabilityMetrics>()?;
    m.add_class::<PsiAlertConfig>()?;
    m.add_class::<Bin>()?;
    m.add_class::<PsiFeatureDriftProfile>()?;
    m.add_class::<PsiDriftProfile>()?;
    m.add_class::<PsiDriftMap>()?;
    m.add_class::<PsiDrifter>()?;
    m.add_class::<CustomComparisonMetricAlertConfig>()?;
    m.add_class::<CustomThresholdMetricAlertConfig>()?;
    m.add_class::<CustomMetricBaseAlertConfig>()?;
    m.add_class::<CustomMetricDriftConfig>()?;
    m.add_class::<CustomMetricEntry>()?;
    m.add_class::<CustomThresholdMetric>()?;
    m.add_class::<CustomComparisonMetric>()?;
    m.add_class::<AlertCondition>()?;
    m.add_class::<CustomDriftProfile>()?;
    m.add_class::<CustomDrifter>()?;
    Ok(())
}
