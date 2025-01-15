use crate::FeatureMap;
use vantor_error::VantorError;

pub trait Config {

    fn update_feature_map(&mut self, feature_map: FeatureMap)-> Result<(), VantorError>;
}

pub trait Profile {
    fn get_feature_map(&self) -> Option<FeatureMap>;
}

