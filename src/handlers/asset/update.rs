use anyhow::Result;
use async_trait::async_trait;

use crate::bus::event_bus::EventBus;
use crate::bus::command_bus::CommandHandler;
use crate::domain::commands::UpdateAssetCommand;
use crate::domain::events::AssetWasUpdated;

pub struct AssetUpdateHandler {
    pub event_bus: EventBus,
}

#[async_trait]
impl CommandHandler for AssetUpdateHandler {
    async fn handle(&self, payload: serde_json::Value) -> Result<()> {
        let cmd: UpdateAssetCommand = serde_json::from_value(payload)?;
        let event = AssetWasUpdated {
            correlation_id: cmd.correlation_id,
            asset_id: cmd.asset_id,
            version_id: cmd.version_id,
            representation: cmd.representation,
        };
        self.event_bus
            .publish("AssetWasUpdated", serde_json::to_value(&event)?)
            .await;
        Ok(())
    }
}
