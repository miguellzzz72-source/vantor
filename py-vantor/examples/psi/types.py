from pydantic import BaseModel
from vantor import Feature, Features
from vantor.decorator import vantor_features


# Simple response model for our post request.
class Response(BaseModel):
    message: str


@vantor_features
class PredictRequest(BaseModel):
    feature_1: float
    feature_2: float
    feature_2: float

    # This helper function is necessary to convert Vantor Python types into the appropriate Rust types.
    # This is what the decorator does for us.
    # In practice you can just use the decorator
    def to_features_example(self) -> Features:
        return Features(
            features=[
                Feature.float("feature_1", self.feature_1),
                Feature.float("feature_2", self.feature_2),
                Feature.float("feature_3", self.feature_3),
            ]
        )
