use sqlx::PgPool;

use crate::{
    amqp::AmqpProducer,
    bus::{CommandBus, EventBus},
    config::Config,
    persistence::ExternalPartyRepository,
};

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub db_pool: PgPool,
    pub command_bus: CommandBus,
    pub event_bus: EventBus,
    pub amqp_producer: AmqpProducer,
    pub ext_party_repo: ExternalPartyRepository,
}
