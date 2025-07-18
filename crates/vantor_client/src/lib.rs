pub mod data_utils;
pub mod drifter;
pub mod error;
pub mod http;
pub mod profiler;

pub use drifter::vantor::PyDrifter;
pub use profiler::vantor::DataProfiler;
pub use vantor_settings::HTTPConfig;
pub use vantor_types::{
    alert::{Alert, Alerts},
    create_feature_map,
    cron::*,
    custom::{
        AlertThreshold, BinnedCustomMetric, BinnedCustomMetricStats, BinnedCustomMetrics,
        CustomDriftProfile, CustomMetric, CustomMetricAlertCondition, CustomMetricAlertConfig,
        CustomMetricDriftConfig,
    },
    psi::{
        Bin, BinnedPsiFeatureMetrics, BinnedPsiMetric, PsiAlertConfig, PsiChiSquareThreshold,
        PsiDriftConfig, PsiDriftMap, PsiDriftProfile, PsiFeatureDriftProfile, PsiFixedThreshold,
        PsiNormalThreshold,
    },
    spc::{
        AlertZone, SpcAlert, SpcAlertConfig, SpcAlertRule, SpcAlertType, SpcDriftConfig,
        SpcDriftFeature, SpcDriftFeatures, SpcDriftProfile, SpcFeatureAlert, SpcFeatureAlerts,
        SpcFeatureDriftProfile,
    },
    AlertDispatchType, ConsoleDispatchConfig, CustomMetricServerRecord, DataType, Doane,
    DriftAlertRequest, DriftProfile, DriftRequest, DriftType, EntityType, EqualWidthBinning,
    Feature, FeatureMap, Features, FreedmanDiaconis, GetProfileRequest, LatencyMetrics, Manual,
    Metric, Metrics, ObservabilityMetrics, OpsGenieDispatchConfig, ProfileRequest,
    ProfileStatusRequest, PsiServerRecord, QuantileBinning, RecordType, Rice, RouteMetrics, Scott,
    VantorResponse, VantorServerError, ServerRecord, ServerRecords, SlackDispatchConfig,
    SpcServerRecord, SquareRoot, Sturges, TerrellScott, TimeInterval, UpdateAlertResponse,
    UpdateAlertStatus,
};

pub use crate::http::{PyVantorClient, VantorClient};

pub use vantor_drift::{
    psi::PsiMonitor,
    spc::{generate_alerts, SpcDriftMap, SpcFeatureDrift, SpcMonitor},
    utils::CategoricalFeatureHelpers,
};
pub use vantor_events::error::PyEventError;
pub use vantor_events::producer::{
    kafka::KafkaConfig, mock::MockConfig, rabbitmq::RabbitMQConfig, redis::RedisConfig,
};
pub use vantor_events::queue::{
    custom::CustomMetricFeatureQueue, psi::PsiFeatureQueue, spc::SpcFeatureQueue, QueueBus,
    VantorQueue,
};

pub use vantor_observability::Observer;
pub use vantor_profile::{
    compute_feature_correlations, CharStats, DataProfile, Distinct, FeatureProfile, Histogram,
    NumProfiler, NumericStats, Quantiles, StringProfiler, StringStats, WordStats,
};

// exposing errors
pub use error::ClientError;
pub use vantor_drift::error::DriftError;
pub use vantor_events::error::EventError;
pub use vantor_profile::error::DataProfileError;
pub use vantor_types::error::{ContractError, ProfileError, RecordError, TypeError, UtilError};
