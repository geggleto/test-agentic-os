use anyhow::{Context, Result};
use lapin::{options::BasicPublishOptions, BasicProperties, Channel};

#[derive(Clone)]
pub struct AmqpProducer {
    channel: Channel,
    queue_name: String,
}

impl AmqpProducer {
    pub fn new(channel: Channel, queue_name: String) -> Self {
        Self {
            channel,
            queue_name,
        }
    }

    /// Publish `payload` to the default exchange, routed to `self.queue_name`.
    ///
    /// The returned `PublisherConfirm` is awaited so the caller knows the
    /// broker has accepted the message before `publish` returns.
    pub async fn publish(&self, payload: &[u8]) -> Result<()> {
        self.channel
            .basic_publish(
                "",                          // default exchange
                &self.queue_name,            // routing key == queue name
                BasicPublishOptions::default(),
                payload,
                BasicProperties::default(),
            )
            .await
            .context("basic_publish failed")?
            .await
            .context("publisher confirm failed")?;

        Ok(())
    }
}
