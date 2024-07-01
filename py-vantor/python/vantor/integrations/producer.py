from typing import Union

from vantor.integrations.base import BaseProducer
from vantor.integrations.http import HTTPConfig, HTTPProducer
from vantor.integrations.kafka import KafkaConfig, KafkaProducer
from vantor.utils.logger import VantorLogger
from vantor.utils.types import ProducerTypes

logger = VantorLogger.get_logger()


class DriftRecordProducer:
    """Helper class to get the producer based on the producer type"""

    @staticmethod
    def get_producer(config: Union[HTTPConfig, KafkaConfig]) -> BaseProducer:
        """Gets the producer based on the producer type

        Args:
            producer_type:
                Type of producer to get

            config:
                Configuration for the producer

        Returns:
            BaseProducer: Producer instance
        """
        if not isinstance(config, (HTTPConfig, KafkaConfig)):
            raise ValueError(
                f"config must be an instance of either HTTPConfig or KafkaConfig, got {type(config)}"
            )

        if config.type == ProducerTypes.Http:
            assert isinstance(config, HTTPConfig)
            return HTTPProducer(config)

        elif config.type == ProducerTypes.Kafka:
            assert isinstance(config, KafkaConfig)
            return KafkaProducer(config)
        else:
            raise ValueError(f"Producer type {config.type} not supported")
