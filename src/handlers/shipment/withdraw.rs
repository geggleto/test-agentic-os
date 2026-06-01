use anyhow::Result;
use async_trait::async_trait;

use crate::{
    bus::{command_bus::CommandHandler, EventBus},
    domain::{commands::WithdrawTokenCommand, events::TokenWasWithdrawn},
};

pub struct WithdrawTokenHandler {
    pub event_bus: EventBus,
}

#[async_trait]
impl CommandHandler for WithdrawTokenHandler {
    async fn handle(&self, payload: serde_json::Value) -> Result<()> {
        let cmd: WithdrawTokenCommand = serde_json::from_value(payload)?;

        let event = TokenWasWithdrawn {
            correlation_id: cmd.correlation_id,
            external_party_id: cmd.external_party_id,
            shipment_id: cmd.shipment_id,
            token_id: cmd.token_id,
            event_name: "TokenWasWithdrawn".into(),
            event_version: "1".into(),
        };

        self.event_bus
            .publish("TokenWasWithdrawn", serde_json::to_value(&event)?)
            .await;

        Ok(())
    }
}
