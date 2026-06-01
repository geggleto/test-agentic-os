use anyhow::Result;
use async_trait::async_trait;

use crate::{
    bus::{command_bus::CommandHandler, EventBus},
    domain::{commands::RejectTokenCommand, events::TokenRejected},
};

pub struct RejectTokenHandler {
    pub event_bus: EventBus,
}

#[async_trait]
impl CommandHandler for RejectTokenHandler {
    async fn handle(&self, payload: serde_json::Value) -> Result<()> {
        let cmd: RejectTokenCommand = serde_json::from_value(payload)?;

        let event = TokenRejected {
            correlation_id: cmd.correlation_id,
            external_party_id: cmd.external_party_id,
            shipment_id: cmd.shipment_id,
            token_id: cmd.token_id,
            event_name: "TokenRejected".into(),
            event_version: "1".into(),
        };

        self.event_bus
            .publish("TokenRejected", serde_json::to_value(&event)?)
            .await;

        Ok(())
    }
}
