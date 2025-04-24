use crate::producer::kafka::KafkaConfig;
use crate::producer::rabbitmq::RabbitMQConfig;
use vantor_settings::HTTPConfig;

pub enum TransportConfig {
    RabbitMQ(RabbitMQConfig),
    Kafka(KafkaConfig),
    Http(HTTPConfig),
}
