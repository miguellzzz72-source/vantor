from fastapi import FastAPI, Request
from pydantic import BaseModel
from vantor.client import GetProfileRequest
from vantor.integrations.fastapi import VantorRouter
from vantor.queue import DriftTransportConfig, Feature, Features, KafkaConfig
from vantor.types import DriftType

# Each Vantor queue requires a unique user-defined ID.
# This ensures proper tracking of multiple drift profile types,
# allowing the FastAPI integration to associate each queue with the correct profile type.
DRIFT_TRANSPORT_QUEUE_ID = "psi_id"


# Simple response model for our post request.
class Response(BaseModel):
    message: str


# Simple reqeust model for our post request.
class PredictRequest(BaseModel):
    malic_acid: float
    total_phenols: float
    color_intensity: float

    # This helper function is necessary to convert Vantor Python types into the appropriate Rust types.
    def to_features(self) -> Features:
        return Features(
            features=[
                Feature.float("malic_acid", self.malic_acid),
                Feature.float("total_phenols", self.total_phenols),
                Feature.float("color_intensity", self.color_intensity),
            ]
        )


# We use VantorRouter, a custom extension of FastAPI's APIRouter,
# to integrate seamlessly with FastAPI's background task system.
# This enables Vantor to manage queue updates efficiently, ensuring that all queue processes
# are handled as FastAPI background tasks.
vantor_router = VantorRouter(
    # We pass a single drift transport configuration here. If working with multiple drift profile types,
    # we can easily extend this list with additional configurations.
    transport=[
        DriftTransportConfig(
            id=DRIFT_TRANSPORT_QUEUE_ID,
            # Kafka is chosen as the transport mode, but RabbitMQ is also supported.
            # To use Kafka, ensure both KAFKA_BROKERS and KAFKA_TOPIC environment variables are set.
            config=KafkaConfig(),
            # Drift transport configurations are tied to drift profiles. The drift_profile_request specifies
            # which profile the Vantor client should fetch from the server.
            drift_profile_request=GetProfileRequest(
                name="wine_model", repository="wine_model", version="0.0.1", drift_type=DriftType.Psi
            ),
        )
    ]
)


# Use the Vantor router to handle prediction post requests
@vantor_router.post("/predict", response_model=Response)
async def psi_predict(request: Request, payload: PredictRequest) -> Response:
    # The FastAPI Vantor integration expects queue data to be stored in the request state, under 'vantor_data'.
    # Here, we construct a dictionary where the queue ID is the key and the payload's transformed features are the value.
    request.state.vantor_data = {
        DRIFT_TRANSPORT_QUEUE_ID: payload.to_features(),
    }
    return Response(message="success")


app = FastAPI(title="Example Drift App")
# Register the vantor router
app.include_router(vantor_router)
