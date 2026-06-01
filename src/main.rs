use std::sync::Arc;

use blockchain_api::{
    amqp::{AmqpConsumer, AmqpProducer},
    bus::{CommandBus, EventBus},
    config::Config,
    handlers::{
        asset::{
            create::AssetCreateHandler, delete::DeleteAssetHandler, split::SplitAssetHandler,
            update::AssetUpdateHandler,
        },
        external_party::{
            delete::DeleteExternalPartyHandler, register::RegisterExternalPartyHandler,
        },
        shipment::{
            accept::AcceptTokenHandler, create::CreateShipmentHandler,
            deposit::DepositTokenHandler, reject::RejectTokenHandler,
            withdraw::WithdrawTokenHandler,
        },
    },
    persistence::ExternalPartyRepository,
    routes::create_router,
    state::AppState,
};
use lapin::{Connection, ConnectionProperties};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();

    let config = Config::from_env();

    // PostgreSQL connection pool.
    let db_pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(5)
        .connect(&config.database_url)
        .await?;

    // Run pending migrations at startup.
    sqlx::migrate!("./migrations").run(&db_pool).await?;

    // RabbitMQ — a dedicated channel for the producer.
    let amqp_conn =
        Connection::connect(&config.rabbit_dsn, ConnectionProperties::default()).await?;
    let amqp_channel = amqp_conn.create_channel().await?;
    let amqp_producer = AmqpProducer::new(amqp_channel, config.work_queue.clone());

    // Repositories.
    let ext_party_repo = ExternalPartyRepository::new(db_pool.clone());

    // Buses.
    let command_bus = CommandBus::new();
    let event_bus = EventBus::new();

    // Register all command handlers.
    command_bus
        .register(
            "RegisterExternalPartyCommand",
            Arc::new(RegisterExternalPartyHandler {
                event_bus: event_bus.clone(),
                repo: ext_party_repo.clone(),
            }),
        )
        .await;

    command_bus
        .register(
            "DeleteExternalPartyCommand",
            Arc::new(DeleteExternalPartyHandler {
                event_bus: event_bus.clone(),
                repo: ext_party_repo.clone(),
            }),
        )
        .await;

    command_bus
        .register(
            "AssetCreateCommand",
            Arc::new(AssetCreateHandler {
                event_bus: event_bus.clone(),
            }),
        )
        .await;

    command_bus
        .register(
            "UpdateAssetCreateCommand",
            Arc::new(AssetUpdateHandler {
                event_bus: event_bus.clone(),
            }),
        )
        .await;

    command_bus
        .register(
            "DeleteAssetCommand",
            Arc::new(DeleteAssetHandler {
                event_bus: event_bus.clone(),
            }),
        )
        .await;

    command_bus
        .register(
            "SplitAssetCommand",
            Arc::new(SplitAssetHandler {
                event_bus: event_bus.clone(),
            }),
        )
        .await;

    command_bus
        .register(
            "CreateShipmentCommand",
            Arc::new(CreateShipmentHandler {
                event_bus: event_bus.clone(),
            }),
        )
        .await;

    command_bus
        .register(
            "DepositTokenCommand",
            Arc::new(DepositTokenHandler {
                event_bus: event_bus.clone(),
            }),
        )
        .await;

    command_bus
        .register(
            "WithdrawTokenCommand",
            Arc::new(WithdrawTokenHandler {
                event_bus: event_bus.clone(),
            }),
        )
        .await;

    command_bus
        .register(
            "AcceptTokenCommand",
            Arc::new(AcceptTokenHandler {
                event_bus: event_bus.clone(),
            }),
        )
        .await;

    command_bus
        .register(
            "RejectTokenCommand",
            Arc::new(RejectTokenHandler {
                event_bus: event_bus.clone(),
            }),
        )
        .await;

    // Separate AMQP connection for the consumer (lapin channels are not Clone
    // across producer/consumer boundaries; using distinct connections avoids
    // head-of-line blocking on a shared TCP connection).
    let consumer_conn =
        Connection::connect(&config.rabbit_dsn, ConnectionProperties::default()).await?;
    let consumer = AmqpConsumer::new(consumer_conn, config.work_queue.clone(), command_bus.clone());

    // Assemble application state.
    let state = AppState {
        config: config.clone(),
        db_pool,
        command_bus,
        event_bus,
        amqp_producer,
        ext_party_repo,
    };

    // Spawn the AMQP consumer as a supervised background task.
    tokio::spawn(async move {
        if let Err(e) = consumer.run().await {
            tracing::error!(error = %e, "AMQP consumer exited with error");
        }
    });

    // Build the Axum router and start serving.
    let app = create_router(state);
    let addr = format!("0.0.0.0:{}", config.port);
    let listener = TcpListener::bind(&addr).await?;
    tracing::info!(address = %addr, "server listening");
    axum::serve(listener, app).await?;

    Ok(())
}
