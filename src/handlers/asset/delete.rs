use anyhow::Result;
use async_trait::async_trait;

use crate::bus::event_bus::EventBus;
use crate::bus::command_bus::CommandHandler;
use crate::domain::commands::DeleteAssetCommand;
use crate::domain::events::AssetWasDeleted;

pub struct DeleteAssetHandler {
    pub event_bus: EventBus,
}

#[async_trait]
impl CommandHandler for DeleteAssetHandler {
    async fn handle(&self, payload: serde_json::Value) -> Result<()> {
        let cmd: DeleteAssetCommand = serde_json::from_value(payload)?;
        let event = AssetWasDeleted {
            correlation_id: cmd.correlation_id,
            client_id: cmd.client_id,
            external_party_id: cmd.external_party_id,
            event_name: "AssetWasDeleted".into(),
            event_version: "1".into(),
        };
        self.event_bus
            .publish("AssetWasDeleted", serde_json::to_value(&event)?)
            .await;
        Ok(())
    }
}
