from typing import Union

from vantor.integrations.base import BaseProducer
from vantor.integrations.http import HTTPConfig, HTTPProducer
from vantor.integrations.kafka import KafkaConfig, KafkaProducer
from vantor.integrations.rabbitmq import RabbitMQConfig, RabbitMQProducer
from vantor.utils.logger import VantorLogger
from vantor.utils.types import ProducerTypes

logger = VantorLogger.get_logger()


class DriftRecordProducer:
    """Helper class to get the producer based on the producer type"""

    @staticmethod
    def get_producer(
        config: Union[HTTPConfig, KafkaConfig, RabbitMQConfig],
    ) -> BaseProducer:
        """Gets the producer based on the producer type

        Args:
            config:
                Configuration for the producer

        Returns:
            BaseProducer: Producer instance
        """
        if not isinstance(config, (HTTPConfig, KafkaConfig, RabbitMQConfig)):
            raise ValueError(
                f"""config must be an instance of either HTTPConfig, KafkaConfig or RabbitMQConfig. 
                Received {type(config)}"""
            )

        if config.type == ProducerTypes.Http:
            assert isinstance(config, HTTPConfig)
            return HTTPProducer(config)

        if config.type == ProducerTypes.RabbitMQ:
            assert isinstance(config, RabbitMQConfig)
            return RabbitMQProducer(config)

        assert isinstance(config, KafkaConfig)
        return KafkaProducer(config)
