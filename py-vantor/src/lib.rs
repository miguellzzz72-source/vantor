mod py_vantor;
use py_vantor::_vantor::{VantorDrifter, VantorProfiler};
use pyo3::prelude::*;
use vantor::queue::feature_queue::FeatureQueue;
use vantor::utils::cron::{
    CommonCron, Every12Hours, Every30Minutes, Every6Hours, EveryDay, EveryHour, EveryWeek,
};
use vantor::utils::types::{
    Alert, AlertConfig, AlertDispatchType, AlertRule, AlertType, AlertZone, DataProfile, Distinct,
    DriftConfig, DriftMap, DriftProfile, DriftServerRecord, DriftServerRecords, FeatureAlert,
    FeatureAlerts, FeatureDrift, FeatureDriftProfile, FeatureMap, FeatureProfile, Histogram,
    PercentageAlertRule, ProcessAlertRule,
};

#[pymodule]
fn _vantor(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<VantorDrifter>()?;
    m.add_class::<VantorProfiler>()?;
    m.add_class::<DriftProfile>()?;
    m.add_class::<FeatureDriftProfile>()?;
    m.add_class::<DataProfile>()?;
    m.add_class::<FeatureProfile>()?;
    m.add_class::<Distinct>()?;
    m.add_class::<Histogram>()?;
    m.add_class::<DriftMap>()?;
    m.add_class::<FeatureDrift>()?;
    m.add_class::<DriftConfig>()?;
    m.add_class::<AlertType>()?;
    m.add_class::<AlertZone>()?;
    m.add_class::<Alert>()?;
    m.add_class::<DriftConfig>()?;
    m.add_class::<FeatureAlerts>()?;
    m.add_class::<FeatureAlert>()?;
    m.add_class::<ProcessAlertRule>()?;
    m.add_class::<PercentageAlertRule>()?;
    m.add_class::<Every30Minutes>()?;
    m.add_class::<EveryHour>()?;
    m.add_class::<Every6Hours>()?;
    m.add_class::<Every12Hours>()?;
    m.add_class::<EveryDay>()?;
    m.add_class::<EveryWeek>()?;
    m.add_class::<CommonCron>()?;
    m.add_class::<DriftServerRecord>()?;
    m.add_class::<DriftServerRecords>()?;
    m.add_class::<AlertConfig>()?;
    m.add_class::<AlertDispatchType>()?;
    m.add_class::<AlertRule>()?;
    m.add_class::<FeatureMap>()?;
    m.add_class::<FeatureQueue>()?;
    Ok(())
}
