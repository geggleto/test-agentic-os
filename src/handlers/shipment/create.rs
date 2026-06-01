use anyhow::Result;
use async_trait::async_trait;

use crate::{
    bus::{command_bus::CommandHandler, EventBus},
    domain::{commands::CreateShipmentCommand, events::CreatedShipment},
};

pub struct CreateShipmentHandler {
    pub event_bus: EventBus,
}

#[async_trait]
impl CommandHandler for CreateShipmentHandler {
    async fn handle(&self, payload: serde_json::Value) -> Result<()> {
        let cmd: CreateShipmentCommand = serde_json::from_value(payload)?;

        let event = CreatedShipment {
            correlation_id: cmd.correlation_id,
            external_party_id: cmd.external_party_id,
            shipment_id: cmd.shipment_id,
            event_name: "CreatedShipment".into(),
            event_version: "1".into(),
        };

        self.event_bus
            .publish("CreatedShipment", serde_json::to_value(&event)?)
            .await;

        Ok(())
    }
}
