use anyhow::Result;
use async_trait::async_trait;

use crate::bus::event_bus::EventBus;
use crate::bus::command_bus::CommandHandler;
use crate::domain::commands::AssetCreateCommand;
use crate::domain::events::AssetWasCreated;

pub struct AssetCreateHandler {
    pub event_bus: EventBus,
}

#[async_trait]
impl CommandHandler for AssetCreateHandler {
    async fn handle(&self, payload: serde_json::Value) -> Result<()> {
        let cmd: AssetCreateCommand = serde_json::from_value(payload)?;
        let event = AssetWasCreated {
            correlation_id: cmd.correlation_id,
            asset_id: cmd.asset_id,
            asset_parent_id: cmd.asset_parent_id,
            version_id: cmd.version_id,
            representation: cmd.representation,
            external_party_id: cmd.external_party_id,
        };
        self.event_bus
            .publish("AssetWasCreated", serde_json::to_value(&event)?)
            .await;
        Ok(())
    }
}
