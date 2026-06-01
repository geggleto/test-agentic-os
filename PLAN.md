# blockchain-api Rust Implementation Plan

## Summary
Port the `blockchain-api` TypeScript service to Rust using axum, lapin (RabbitMQ), sqlx (PostgreSQL), and k256 (secp256k1 signatures).

## Tech Stack
- **HTTP**: axum 0.7 + tokio 1
- **AMQP**: lapin 2
- **DB**: sqlx 0.7 + PostgreSQL
- **Crypto**: k256 (secp256k1 ECDSA signature verification)
- **Serialization**: serde + serde_json
- **State**: Arc<AppState> via axum State extractor

## Execution DAG

```
T-scaffold
  → T-domain || T-buses || T-persistence || T-amqp
    → T-handlers-ext-party || T-handlers-asset || T-handlers-shipment || T-middleware
      → T-actions-ext-party || T-actions-asset || T-actions-shipment || T-http-server
        → T-main
```

---

## Tasks

### T-scaffold
```yaml
id: T-scaffold
depends_on: []
parallel_safe: false
conflicts_with: []
files_write:
  - Cargo.toml
  - .env.example
  - src/lib.rs
  - src/config.rs
  - src/error.rs
  - src/domain/mod.rs
  - src/bus/mod.rs
  - src/persistence/mod.rs
  - src/amqp/mod.rs
  - src/middleware/mod.rs
  - src/handlers/mod.rs
  - src/handlers/external_party/mod.rs
  - src/handlers/asset/mod.rs
  - src/handlers/shipment/mod.rs
  - src/routes/mod.rs
  - migrations/001_create_external_party.sql
scope: M
```

Create entire project skeleton: Cargo.toml (all deps), directory tree, module stubs with `todo!()`, shared trait definitions. All type signatures must be declared so downstream agents can write implementations without fighting imports.

**Acceptance**: `cargo check` passes on empty stubs.

---

### T-domain
```yaml
id: T-domain
depends_on: [T-scaffold]
parallel_safe: true
conflicts_with: []
files_write:
  - src/domain/commands.rs
  - src/domain/events.rs
  - src/domain/models.rs
scope: M
```

Implement all 11 command structs, 11 event structs, and ExternalParty model. All with serde derives, CommandName/EventName string constants.

---

### T-buses
```yaml
id: T-buses
depends_on: [T-scaffold]
parallel_safe: true
conflicts_with: []
files_write:
  - src/bus/command_bus.rs
  - src/bus/event_bus.rs
scope: M
```

Implement CommandBus (HashMap registry, async dispatch) and EventBus (HashMap registry, sync fan-out with middleware support).

---

### T-persistence
```yaml
id: T-persistence
depends_on: [T-scaffold]
parallel_safe: true
conflicts_with: []
files_write:
  - src/persistence/external_party.rs
  - migrations/001_create_external_party.sql
scope: S
```

Implement ExternalPartyRepository with sqlx: find_by_id, save, remove.

---

### T-amqp
```yaml
id: T-amqp
depends_on: [T-scaffold]
parallel_safe: true
conflicts_with: []
files_write:
  - src/amqp/producer.rs
  - src/amqp/consumer.rs
  - src/amqp/strategies.rs
scope: M
```

Implement AMQP producer (publish to queue), consumer (prefetch=1, ack/nack, dead-letter), SingleQueueStrategy + CommandDrivenQueueStrategy.

---

### T-handlers-ext-party
```yaml
id: T-handlers-ext-party
depends_on: [T-domain, T-buses, T-persistence]
parallel_safe: true
conflicts_with: []
files_write:
  - src/handlers/external_party/register.rs
  - src/handlers/external_party/delete.rs
scope: S
```

RegisterExternalPartyHandler (persist + emit event) and DeleteExternalPartyHandler (fetch, remove, emit event).

---

### T-handlers-asset
```yaml
id: T-handlers-asset
depends_on: [T-domain, T-buses]
parallel_safe: true
conflicts_with: []
files_write:
  - src/handlers/asset/create.rs
  - src/handlers/asset/update.rs
  - src/handlers/asset/delete.rs
  - src/handlers/asset/split.rs
scope: S
```

Asset handlers: each emits its respective event via EventBus.

---

### T-handlers-shipment
```yaml
id: T-handlers-shipment
depends_on: [T-domain, T-buses]
parallel_safe: true
conflicts_with: []
files_write:
  - src/handlers/shipment/create.rs
  - src/handlers/shipment/deposit.rs
  - src/handlers/shipment/withdraw.rs
  - src/handlers/shipment/accept.rs
  - src/handlers/shipment/reject.rs
scope: S
```

Shipment/token handlers: each emits its respective event via EventBus.

---

### T-middleware
```yaml
id: T-middleware
depends_on: [T-domain, T-persistence]
parallel_safe: true
conflicts_with: []
files_write:
  - src/middleware/auth_signed_by_client.rs
  - src/middleware/encrypted_with_external_party.rs
scope: M
```

Auth middlewares using k256 ECDSA signature verification over JSON body.

---

### T-actions-ext-party
```yaml
id: T-actions-ext-party
depends_on: [T-handlers-ext-party, T-middleware]
parallel_safe: true
conflicts_with: []
files_write:
  - src/routes/external_party.rs
scope: S
```

POST /external_party and DELETE /external_party axum handlers.

---

### T-actions-asset
```yaml
id: T-actions-asset
depends_on: [T-handlers-asset, T-middleware]
parallel_safe: true
conflicts_with: []
files_write:
  - src/routes/asset.rs
scope: S
```

POST/PUT/DELETE /asset and POST /asset/split axum handlers.

---

### T-actions-shipment
```yaml
id: T-actions-shipment
depends_on: [T-handlers-shipment, T-middleware]
parallel_safe: true
conflicts_with: []
files_write:
  - src/routes/shipment.rs
scope: S
```

POST /shipment and all /shipment/* token operation axum handlers.

---

### T-http-server
```yaml
id: T-http-server
depends_on: [T-middleware]
parallel_safe: true
conflicts_with: []
files_write:
  - src/routes/health.rs
scope: XS
```

GET /health-check handler returning `{"status":"ok"}`.

---

### T-main
```yaml
id: T-main
depends_on: [T-actions-ext-party, T-actions-asset, T-actions-shipment, T-http-server, T-amqp, T-buses, T-persistence]
parallel_safe: false
conflicts_with: []
files_write:
  - src/main.rs
scope: M
```

Wire AppState, build axum Router with all routes + middleware layers, spawn AMQP consumer, bind TCP listener.
