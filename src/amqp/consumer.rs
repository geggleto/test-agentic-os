use anyhow::{Context, Result};
use futures_lite::StreamExt;
use lapin::{
    options::{BasicAckOptions, BasicNackOptions, BasicQosOptions, QueueDeclareOptions},
    types::{AMQPValue, FieldTable},
    Connection,
};
use serde::Deserialize;

use crate::bus::CommandBus;

/// Thin wrapper that names the `CommandName` field in each AMQP message body.
#[derive(Deserialize)]
struct CommandEnvelope {
    #[serde(rename = "CommandName")]
    command_name: String,
}

pub struct AmqpConsumer {
    connection: Connection,
    queue_name: String,
    command_bus: CommandBus,
}

impl AmqpConsumer {
    pub fn new(connection: Connection, queue_name: String, command_bus: CommandBus) -> Self {
        Self {
            connection,
            queue_name,
            command_bus,
        }
    }

    /// Start the consumer loop.
    ///
    /// Each message is deserialized, dispatched to the `CommandBus`, then
    /// ack-ed on success or nack-ed (no requeue) on any error so it lands on
    /// the dead-letter exchange.
    pub async fn run(self) -> Result<()> {
        let channel = self
            .connection
            .create_channel()
            .await
            .context("failed to create AMQP channel")?;

        // Allow only one unacknowledged message in-flight on this channel so
        // the consumer cannot be overwhelmed before the previous message is
        // processed.
        channel
            .basic_qos(1, BasicQosOptions::default())
            .await
            .context("failed to set QoS prefetch_count=1")?;

        // Build the queue arguments: bind a dead-letter exchange so nack-ed
        // messages are forwarded rather than silently dropped.
        let mut args = FieldTable::default();
        args.insert(
            "x-dead-letter-exchange".into(),
            AMQPValue::LongString("dead_letter".into()),
        );

        channel
            .queue_declare(
                &self.queue_name,
                QueueDeclareOptions {
                    durable: true,
                    ..Default::default()
                },
                args,
            )
            .await
            .context("failed to declare queue")?;

        let mut consumer = channel
            .basic_consume(
                &self.queue_name,
                "blockchain-api-consumer",
                lapin::options::BasicConsumeOptions::default(),
                FieldTable::default(),
            )
            .await
            .context("failed to start consumer")?;

        while let Some(delivery) = consumer.next().await {
            let delivery = match delivery {
                Ok(d) => d,
                Err(err) => {
                    tracing::error!(%err, "AMQP delivery error; skipping");
                    continue;
                }
            };

            // Parse the raw bytes as JSON so we can both extract `CommandName`
            // and pass the full value to the command bus.
            let json_value: serde_json::Value =
                match serde_json::from_slice(&delivery.data) {
                    Ok(v) => v,
                    Err(err) => {
                        tracing::error!(%err, "failed to parse message as JSON; nacking");
                        // Malformed payload — cannot be retried; send to DLX.
                        let _ = delivery
                            .nack(BasicNackOptions {
                                requeue: false,
                                ..Default::default()
                            })
                            .await;
                        continue;
                    }
                };

            let envelope: CommandEnvelope =
                match serde_json::from_value(json_value.clone()) {
                    Ok(e) => e,
                    Err(err) => {
                        tracing::error!(%err, "message missing CommandName field; nacking");
                        let _ = delivery
                            .nack(BasicNackOptions {
                                requeue: false,
                                ..Default::default()
                            })
                            .await;
                        continue;
                    }
                };

            match self
                .command_bus
                .dispatch(&envelope.command_name, json_value)
                .await
            {
                Ok(()) => {
                    if let Err(err) = delivery.ack(BasicAckOptions::default()).await {
                        tracing::error!(%err, "failed to ack delivery");
                    }
                }
                Err(err) => {
                    tracing::error!(
                        command_name = %envelope.command_name,
                        %err,
                        "command dispatch failed; nacking"
                    );
                    let _ = delivery
                        .nack(BasicNackOptions {
                            requeue: false,
                            ..Default::default()
                        })
                        .await;
                }
            }
        }

        Ok(())
    }
}
