use anyhow::Result;
use async_trait::async_trait;

use crate::bus::event_bus::EventBus;
use crate::bus::command_bus::CommandHandler;
use crate::domain::commands::SplitAssetCommand;
use crate::domain::events::AssetWasSplit;

pub struct SplitAssetHandler {
    pub event_bus: EventBus,
}

#[async_trait]
impl CommandHandler for SplitAssetHandler {
    async fn handle(&self, payload: serde_json::Value) -> Result<()> {
        let cmd: SplitAssetCommand = serde_json::from_value(payload)?;
        let event = AssetWasSplit {
            correlation_id: cmd.correlation_id,
            asset_id: cmd.asset_id,
            version_id: cmd.version_id,
            representation: cmd.representation,
        };
        self.event_bus
            .publish("AssetWasSplit", serde_json::to_value(&event)?)
            .await;
        Ok(())
    }
}
