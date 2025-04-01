from fastapi import FastAPI, Request
from pydantic import BaseModel

from vantor.client import GetProfileRequest
from vantor.integrations.fastapi import VantorRouter
from vantor.queue import DriftTransportConfig, Metric, Metrics, KafkaConfig
from vantor.types import DriftType

DRIFT_TRANSPORT_QUEUE_ID = "custom_id"

class Response(BaseModel):
    message: str

class PredictRequest(BaseModel):
    malic_acid: float
    total_phenols: float
    color_intensity: float

    def to_metrics(self) -> Metrics:
        return Metrics(
            metrics=[
                Metric("custom_metric_name", self.malic_acid),
            ]
        )


# VantorRouter for FastAPI integration
vantor_router = VantorRouter(
    transport=[
        DriftTransportConfig(
            id=DRIFT_TRANSPORT_QUEUE_ID,
            # Kafka as transport mode (RabbitMQ also supported).
            # To use Kafka, ensure both KAFKA_BROKERS and KAFKA_TOPIC environment variables are set
            config=KafkaConfig(),
            # Drift transport configurations are tied to drift profiles
            drift_profile_request=GetProfileRequest(
                name="wine_model",
                repository="wine_model",
                version="0.0.1",
                drift_type=DriftType.Custom
            ),
        )
    ]
)

# Use the Vantor router to handle prediction post requests
@vantor_router.post("/predict", response_model=Response)
async def psi_predict(request: Request, payload: PredictRequest) -> Response:
    # Store transformed features in the request state under 'vantor_data' for the specified queue ID
    request.state.vantor_data = {
        DRIFT_TRANSPORT_QUEUE_ID: payload.to_metrics(),
    }
    return Response(message="success")



app = FastAPI(title="Example Drift App")
# Register the vantor router
app.include_router(vantor_router)