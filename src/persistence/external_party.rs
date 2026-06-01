use anyhow::{Context, Result};
use sqlx::PgPool;

use crate::domain::models::ExternalParty;

#[derive(Clone)]
pub struct ExternalPartyRepository {
    pool: PgPool,
}

impl ExternalPartyRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn find_by_external_party_id(&self, id: &str) -> Result<ExternalParty> {
        sqlx::query_as::<_, ExternalParty>(
            "SELECT uuid, external_party_id, url, address, private_key \
             FROM external_party \
             WHERE external_party_id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .context("failed to query external_party table")?
        .with_context(|| format!("external party not found: {id}"))
    }

    pub async fn save(&self, ep: &ExternalParty) -> Result<()> {
        sqlx::query(
            "INSERT INTO external_party (uuid, external_party_id, url, address, private_key) \
             VALUES ($1, $2, $3, $4, $5) \
             ON CONFLICT DO NOTHING",
        )
        .bind(ep.uuid)
        .bind(&ep.external_party_id)
        .bind(&ep.url)
        .bind(&ep.address)
        .bind(&ep.private_key)
        .execute(&self.pool)
        .await
        .context("failed to insert external_party")?;

        Ok(())
    }

    pub async fn remove(&self, ep: &ExternalParty) -> Result<()> {
        sqlx::query("DELETE FROM external_party WHERE uuid = $1")
            .bind(ep.uuid)
            .execute(&self.pool)
            .await
            .context("failed to delete external_party")?;

        Ok(())
    }
}
