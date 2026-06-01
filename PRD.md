# blockchain-api — Product Requirements Document

> Reflects implemented work as of branch `readiness-check`. Covers HTTP API, async command bus, event bus, and persistence.

---

## Architecture Overview

The service exposes a synchronous HTTP API that immediately enqueues commands to RabbitMQ and returns a `correlation_id`. A separate background consumer processes those commands serially and emits domain events. PostgreSQL (MikroORM) stores the ExternalParty registry.

```
HTTP Request → Action → Command → AMQP Queue → Consumer → Handler → Event
```

---

## Tickets

---

### BCAPI-001 — Express HTTP Server

**Status**: Implemented

**Description**: An Express server bound to port `3000` (overridable via env). Bootstraps MikroORM request context per request and injects a `correlation_id` on every inbound request.

**Routes registered**:
| Method | Path | Action |
|--------|------|--------|
| GET | `/health-check` | HealthCheckAction |
| POST | `/asset` | CreateAssetAction |
| PUT | `/asset` | UpdateAssetAction |
| DELETE | `/asset` | DeleteAssetAction |
| POST | `/asset/split` | SplitAssetAction |
| POST | `/external_party` | CreateExternalPartyAction |
| DELETE | `/external_party` | DeleteExternalPartyAction |
| POST | `/shipment` | CreateShipmentAction |
| POST | `/shipment/deposit` | DepositTokenAction |
| POST | `/shipment/withdraw` | WithdrawTokenAction |
| POST | `/shipment/accept` | AcceptTokenAction |
| POST | `/shipment/reject` | RejectTokenAction |

**Environment variables**:
| Variable | Default | Purpose |
|----------|---------|---------|
| `PORT` | `3000` | HTTP listen port |

**Response contract (all mutating routes)**:
```typescript
{
  correlation_id: string  // UUID, echoed from request or generated
}
```

---

### BCAPI-002 — Request Context

**Status**: Implemented

**Description**: Extended Express request type carrying correlation tracking and ExternalParty identity.

**Type**:
```typescript
interface ClientRequest extends Request {
  correlation_id?: string
  external_party_id?: string
}
```

**Behaviour**: `correlation_id` is injected by middleware from the inbound header or generated fresh. `external_party_id` is read from the `external_party_id` request header and used for ExternalParty lookup in auth middleware.

---

### BCAPI-003 — Auth Middleware: AuthSignedByClient

**Status**: Implemented

**Description**: Validates that the request body was signed by Client's master private key. Used on external_party management endpoints (`POST /external_party`, `DELETE /external_party`).

**Verification flow**:
1. Read `Authorization` header — 401 if absent.
2. Verify the signature against `JSON.stringify(req.body)` using `PRIVATE_KEY`.
3. If signature invalid → 401.
4. Call `next()` on success.

**Error responses**:
```typescript
// 401 — missing header
{ message: "Authorization header is missing" }

// 401 — invalid signature
{ message: "Authorization header is invalid" }
```

---

### BCAPI-004 — Auth Middleware: EncryptedWithExternalParty

**Status**: Implemented

**Description**: Validates that the request body was signed by the calling ExternalParty's registered private key. Used on all asset and shipment/token endpoints.

**Verification flow**:
1. Read `external_party_id` from request header.
2. Fetch `ExternalParty` from `ExternalPartyRegistryRepository` by `external_party_id`.
3. Verify the signature against `JSON.stringify(req.body)` using `ExternalParty.privateKey`.
4. On success: set `res.locals.privateKey = ExternalParty.privateKey` and call `next()`.

**Error responses**:
```typescript
// 401 — ExternalParty not found or signature invalid
{ message: "Authorization header is invalid" }
```

---

### BCAPI-005 — Action Base Class

**Status**: Implemented

**Description**: Abstract base providing shared dispatch and response helpers for all action classes.

**Interface**:
```typescript
abstract class Action implements IAction {
  constructor(
    queueStrategy: QueueNameStrategy,
    channel: Channel           // AMQP channel
  )

  abstract process(req: ClientRequest, res: Response): void

  protected dispatch(command: ICommand): void
  // Serialises command to JSON, sends to queue determined by QueueNameStrategy

  protected respond(req: ClientRequest, res: Response): void
  // HTTP 200 with { correlation_id }

  protected sendCommandError(req: ClientRequest, res: Response): void
  // HTTP 400 with error message
}
```

---

### BCAPI-006 — Health Check Endpoint

**Status**: Implemented

**Path**: `GET /health-check`

**No auth required.**

**Response**:
```typescript
{
  status: "ok"
}
```

---

### BCAPI-007 — ExternalParty Registry: Register ExternalParty

**Status**: Implemented

**Path**: `POST /external_party`  
**Auth**: `AuthSignedByClient`

**Request body**:
```typescript
{
  external_party_id: string   // Unique ExternalParty identifier
  url:            string   // ExternalParty service URL
  address:        string   // ExternalParty wallet address
  private_key:    string   // ExternalParty's private key
}
```

**Command dispatched**:
```typescript
RegisterExternalPartyCommand {
  CommandName: "RegisterExternalPartyCommand"
  external_party_id: string
  url:            string
  address:        string
  private_key:    string
}
```

**Handler behaviour** (`RegisterExternalPartyHandler`):
1. Persist new `ExternalParty` entity to PostgreSQL.
2. Emit `RegisteredExternalParty` event.

**Event emitted**:
```typescript
RegisteredExternalParty {
  EventName:            "RegisteredExternalParty"
  correlation_id:       string
  external_party_id:       string
  event_name:           string
  event_version:        string
}
```

---

### BCAPI-008 — ExternalParty Registry: Delete ExternalParty

**Status**: Implemented

**Path**: `DELETE /external_party`  
**Auth**: `AuthSignedByClient`

**Request body**:
```typescript
{
  external_party_id: string
}
```

**Command dispatched**:
```typescript
DeleteExternalPartyCommand {
  CommandName:    "DeleteExternalPartyCommand"
  external_party_id: string
}
```

**Handler behaviour** (`DeleteExternalPartyHandler`):
1. Fetch `ExternalParty` from repository by `external_party_id`.
2. Remove `ExternalParty` entity from PostgreSQL.
3. Emit `DeletedExternalParty` event.

**Event emitted**:
```typescript
DeletedExternalParty {
  EventName:            "DeletedExternalParty"
  correlation_id:       string
  external_party_id:       string
  event_name:           string
  event_version:        string
}
```

---

### BCAPI-009 — Asset: Create

**Status**: Implemented

**Path**: `POST /asset`  
**Auth**: `EncryptedWithExternalParty`

**Request body**:
```typescript
{
  asset_id:        string   // Client asset identifier
  asset_parent_id: string   // Parent asset identifier
  version_id:        string   // Version for this entry
  representation:    string   // asset representation data (encoded)
  external_party_id:    string   // Submitting ExternalParty
}
```

**Command dispatched**:
```typescript
AssetCommand {
  CommandName:       "AssetCreateCommand"
  correlation_id:    string
  asset_id:        string
  asset_parent_id: string
  version_id:        string
  representation:    string
  external_party_id:    string
}
```

**Handler behaviour** (`AssetCreateHandler`):
1. Emit `AssetWasCreated` event.

**Event emitted**:
```typescript
AssetWasCreated {
  EventName:            "AssetWasCreated"
  correlation_id:       string
  asset_id:           string
  asset_parent_id:    string
  version_id:           string
  representation:       string
  external_party_id:       string
}
```

---

### BCAPI-010 — Asset: Update

**Status**: Implemented

**Path**: `PUT /asset`  
**Auth**: `EncryptedWithExternalParty`

**Request body**:
```typescript
{
  asset_id:        string
  asset_parent_id: string
  version_id:        string
  representation:    string
  external_party_id:    string
}
```

**Command dispatched**:
```typescript
UpdateAssetCommand {
  CommandName:       "UpdateAssetCreateCommand"
  correlation_id:    string
  asset_id:        string
  asset_parent_id: string
  version_id:        string
  representation:    string
  external_party_id:    string
}
```

**Handler behaviour** (`AssetUpdateHandler`):
1. Emit `AssetWasUpdated` event.

**Event emitted**:
```typescript
AssetWasUpdated {
  EventName:            "AssetWasUpdated"
  correlation_id:       string
  asset_id:           string
  version_id:           string
  representation:       string
}
```

---

### BCAPI-011 — Asset: Delete

**Status**: Implemented

**Path**: `DELETE /asset`  
**Auth**: `EncryptedWithExternalParty`

**Request body**:
```typescript
{
  asset_id:     string   // Referred to as client_id in command
  external_party_id: string
}
```

**Command dispatched**:
```typescript
DeleteAssetCommand {
  CommandName:    "DeleteExternalPartyCommand"   // ⚠ known naming bug — see BCAPI-025
  correlation_id: string
  client_id:       string
  external_party_id: string
}
```

**Handler behaviour** (`DeleteAssetHandler`):
1. Emit `AssetWasDeleted` event.

**Event emitted**:
```typescript
AssetWasDeleted {
  EventName:            "AssetWasDeleted"
  client_id:             string
  correlation_id:       string
  external_party_id:       string
  event_name:           string
  event_version:        string
}
```

---

### BCAPI-012 — Asset: Split

**Status**: Implemented

**Path**: `POST /asset/split`  
**Auth**: `EncryptedWithExternalParty`

**Request body**:
```typescript
{
  asset_id:     string
  version_id:     string
  representation: string
  external_party_id: string
}
```

**Command dispatched**:
```typescript
SplitAssetCommand {
  CommandName:    "SplitAssetCommand"
  correlation_id: string
  asset_id:     string
  version_id:     string
  representation: string
  external_party_id: string
}
```

**Handler behaviour** (`SplitAssetHandler`):
1. Emit `AssetWasSplit` event.

**Event emitted**:
```typescript
AssetWasSplit {
  EventName:            "AssetWasSplit"
  correlation_id:       string
  asset_id:           string
  version_id:           string
  representation:       string
}
```

---

### BCAPI-013 — Shipment: Create

**Status**: Implemented

**Path**: `POST /shipment`  
**Auth**: `EncryptedWithExternalParty`

**Request body**:
```typescript
{
  shipment_id:    string   // Unique shipment identifier
  recipient:      string   // Recipient ExternalParty or address
  external_party_id: string
}
```

**Command dispatched**:
```typescript
CreateShipmentCommand {
  CommandName:    "CreateShipmentCommand"
  correlation_id: string
  external_party_id: string
  shipment_id:    string
  recipient:      string
}
```

**Handler behaviour** (`CreateShipmentHandler`):
1. Emit `CreatedShipment` event.

**Event emitted**:
```typescript
CreatedShipment {
  EventName:            "CreatedShipment"
  correlation_id:       string
  external_party_id:       string
  shipment_id:          string
  event_name:           string
  event_version:        string
}
```

---

### BCAPI-014 — Token: Deposit

**Status**: Implemented

**Path**: `POST /shipment/deposit`  
**Auth**: `EncryptedWithExternalParty`

**Request body**:
```typescript
{
  shipment_id:    string
  token_id:       string
  external_party_id: string
}
```

**Command dispatched**:
```typescript
DepositTokenCommand {
  CommandName:    "CreateShipmentCommand"   // ⚠ known naming bug — see BCAPI-025
  correlation_id: string
  external_party_id: string
  shipment_id:    string
  token_id:       string
}
```

**Handler behaviour** (`DepositTokenHandler`):
1. Emit `DepositedToken` event.

**Event emitted**:
```typescript
DepositedToken {
  EventName:            "DepositedToken"
  correlation_id:       string
  external_party_id:       string
  shipment_id:          string
  token_id:             string
  event_name:           string
  event_version:        string
}
```

---

### BCAPI-015 — Token: Withdraw

**Status**: Implemented

**Path**: `POST /shipment/withdraw`  
**Auth**: `EncryptedWithExternalParty`

**Request body**:
```typescript
{
  shipment_id:    string
  token_id:       string
  external_party_id: string
}
```

**Command dispatched**:
```typescript
WithdrawTokenCommand {
  CommandName:    "WithdrawTokenCommand"
  correlation_id: string
  external_party_id: string
  shipment_id:    string
  token_id:       string
}
```

**Handler behaviour** (`WithdrawTokenHandler`):
1. Emit `TokenWasWithdrawn` event.

**Event emitted**:
```typescript
TokenWasWithdrawn {
  EventName:            "TokenWasWithdrawn"
  correlation_id:       string
  external_party_id:       string
  shipment_id:          string
  token_id:             string
  event_name:           string
  event_version:        string
}
```

---

### BCAPI-016 — Token: Accept

**Status**: Implemented

**Path**: `POST /shipment/accept`  
**Auth**: `EncryptedWithExternalParty`

**Request body**:
```typescript
{
  shipment_id:    string
  token_id:       string
  external_party_id: string
}
```

**Command dispatched**:
```typescript
AcceptTokenCommand {
  CommandName:    "AcceptTokenCommand"
  correlation_id: string
  external_party_id: string
  shipment_id:    string
  token_id:       string
}
```

**Handler behaviour** (`AcceptTokenHandler`):
1. Emit `TokenWasAccepted` event.

**Event emitted**:
```typescript
TokenWasAccepted {
  EventName:            "TokenWasAccepted"
  token_id:             string
  correlation_id:       string
  external_party_id:       string
  shipment_id:          string
  event_name:           string
  event_version:        string
}
```

---

### BCAPI-017 — Token: Reject

**Status**: Implemented

**Path**: `POST /shipment/reject`  
**Auth**: `EncryptedWithExternalParty`

**Request body**:
```typescript
{
  shipment_id:    string
  token_id:       string
  external_party_id: string
}
```

**Command dispatched**:
```typescript
RejectTokenCommand {
  CommandName:    "RejectTokenCommand"
  correlation_id: string
  external_party_id: string
  shipment_id:    string
  token_id:       string
}
```

**Handler behaviour** (`RejectTokenHandler`):
1. Emit `TokenRejected` event.

**Event emitted**:
```typescript
TokenRejected {
  EventName:            "TokenRejected"
  correlation_id:       string
  external_party_id:       string
  shipment_id:          string
  token_id:             string
  event_name:           string
  event_version:        string
}
```

---

### BCAPI-018 — Command Bus

**Status**: Implemented

**Description**: In-process registry that routes serialised commands to one or more handlers.

**Interfaces**:
```typescript
interface ICommand {
  readonly CommandName: string
  command: string | null | undefined
  toObject(): Object
}

interface IHandler<T extends ICommand> {
  setAmqpConnection(connection: Connection): void
  setEventBus(eventBus: EventBus): void
  process(command: T): Promise<void>
}

type CommandRegistry = Map<
  string,
  {
    handlers:    IHandler<any>[]
    commandType: { fromObject(obj: any): ICommand }
  }
>

class CommandBus {
  async process(command: ICommand): Promise<void>
  registerHandler(commandName: string, handler: IHandler<any>): void
  getRegistry(): CommandRegistry
}
```

**Registered command names**:
- `RegisterExternalPartyCommand`
- `DeleteExternalPartyCommand`
- `AssetCreateCommand`
- `UpdateAssetCreateCommand`
- `DeleteAssetCommand` *(see BCAPI-011 for naming discrepancy)*
- `SplitAssetCommand`
- `CreateShipmentCommand`
- `DepositTokenCommand` *(see BCAPI-014 for naming discrepancy)*
- `WithdrawTokenCommand`
- `AcceptTokenCommand`
- `RejectTokenCommand`

---

### BCAPI-019 — AMQP Consumer

**Status**: Implemented

**Description**: Background process that consumes from the work queue serially and delegates to CommandBus.

**Behaviour**:
- Connects to RabbitMQ via `RABBIT_DSN`.
- Consumes from queue named by `WORK_QUEUE` env var (default: `work_queue`) with `prefetch = 1`.
- Dead-letter queue configured via `x-dead-letter-exchange` binding.
- On each message:
  1. Deserialise JSON → look up `CommandName` in registry.
  2. Reconstruct command via `commandType.fromObject(parsed)`.
  3. Await `commandBus.process(command)`.
  4. Ack on success; nack (no requeue) → dead-letter queue on any error.

**Queue name strategies**:
```typescript
interface QueueNameStrategy {
  getQueueName(command: ICommand): string
}

// Routes each command to a queue named by CommandName
class CommandDrivenQueueStrategy implements QueueNameStrategy { ... }

// Routes all commands to a single fixed queue name
class SingleQueueStrategy implements QueueNameStrategy {
  constructor(queueName: string)
}
```

**Environment variables**:
| Variable | Default | Purpose |
|----------|---------|---------|
| `RABBIT_DSN` | — | AMQP connection string |
| `WORK_QUEUE` | `work_queue` | Queue name for SingleQueueStrategy |

---

### BCAPI-020 — Event Bus

**Status**: Implemented

**Description**: In-process pub/sub for domain events emitted after command processing.

**Interfaces**:
```typescript
interface IEvent {
  readonly EventName: string
  toObject(): Object
}

interface IEventHandler {
  process(event: IEvent): void
}

type Middleware = (event: IEvent, next: () => void) => void

type EventRegistry = Map<string, IEventHandler[]>

class EventBus {
  process(event: IEvent): void
  registerHandler(eventName: string, handler: IEventHandler): void
  use(middleware: Middleware): void
  eventRegistry: EventRegistry
}
```

**Registered event names**:
- `RegisteredExternalParty`
- `DeletedExternalParty`
- `AssetWasCreated`
- `AssetWasUpdated`
- `AssetWasDeleted`
- `AssetWasSplit`
- `CreatedShipment`
- `DepositedToken`
- `TokenWasWithdrawn`
- `TokenWasAccepted`
- `TokenRejected`

---

### BCAPI-021 — ExternalParty Registry Persistence

**Status**: Implemented

**Description**: PostgreSQL storage for ExternalParty records using MikroORM with a forked EntityManager per request.

**Entity**:
```typescript
@Entity()
class ExternalParty extends BaseEntity {
  uuid:           string   // PrimaryKey, UUID v4
  external_party_id: string
  url:            string
  address:        string
  privateKey:     string
}
```

**Repository interface**:
```typescript
interface IExternalPartyRegistryRepository {
  findByExternalPartyId(external_party_id: string): Promise<ExternalParty>
  removeExternalParty(ExternalParty: ExternalParty): Promise<void>
  save(ExternalParty: ExternalParty): Promise<void>
}
```

**Database table** (`ExternalParty`):
```sql
CREATE TABLE ExternalParty (
  uuid           UUID         PRIMARY KEY,
  external_party_id VARCHAR(255) NOT NULL,
  url            VARCHAR(255) NOT NULL,
  address        VARCHAR(255) NOT NULL,
  private_key    VARCHAR(255) NOT NULL
)
```

**ORM config**:
- Driver: `@mikro-orm/postgresql`
- Entities discovered from `./src/persistence/models/`
- Migrations emitted as TypeScript under `./src/migrations/`
- Transactions: `allOrNothing`, `disableForeignKeys`

**Environment variables**:
| Variable | Default | Purpose |
|----------|---------|---------|
| `POSTGRES_HOST` | — | DB host |
| `POSTGRES_PORT` | `5432` | DB port |
| `POSTGRES_DB` | — | Database name |
| `POSTGRES_USER` | — | DB username |
| `POSTGRES_PASSWORD` | — | DB password |

---

### BCAPI-022 — Dependency Injection Container

**Status**: Implemented

**Description**: InversifyJS container wires all services at startup. All services are resolved via symbol keys.

**Symbol registry** (`Types.ts`):
```typescript
{
  Repositories: { ExternalPartyRegistryRepository }
  Buses:        { CommandBus, EventBus }
  Actions:      { HealthCheck, CreateAsset, UpdateAsset, DeleteAsset, SplitAsset,
                  CreateExternalParty, DeleteExternalParty, CreateShipment, DepositToken, WithdrawTokenAction,
                  AcceptToken, RejectToken }
  Handlers:     { AssetCreate, AssetUpdate, DeleteAsset, SplitAsset,
                  RegisterExternalParty, DeleteExternalParty, CreateShipment,
                  DepositToken, WithdrawToken, AcceptToken, RejectToken }
  Middleware:   { AuthSignedByClient, EncryptedWithExternalParty }
}
```

---

### BCAPI-023 — Known Defects (to resolve)

**Status**: Open

**Description**: Naming inconsistencies in `CommandName` constants that will cause routing failures if `CommandDrivenQueueStrategy` is enabled.

| Location | Current `CommandName` | Expected |
|----------|-----------------------|----------|
| `DeleteAssetCommand` | `"DeleteExternalPartyCommand"` | `"DeleteAssetCommand"` |
| `DepositTokenCommand` | `"CreateShipmentCommand"` | `"DepositTokenCommand"` |

**Impact**: With `SingleQueueStrategy` (current default) both commands still route correctly. Switching to `CommandDrivenQueueStrategy` will misroute delete-asset and deposit-token commands to the wrong handler or to no handler.

---

### BCAPI-024 — CI / Build

**Status**: Implemented

**Description**: GitLab CI pipeline with test stage running unit and integration tests inside Docker Compose against a live database.

**Test tooling**:
- Runtime: `mocha` + `ts-node`
- Coverage: `nyc` (text reporter)
- Linting: `typescript-eslint`
- Formatting: `prettier`

**Test utilities available**:
- `utils.js` — shared test helpers

**Dockerfile** targets:
- `dev` — runs `ts-node` directly, binds source
- `prod` — compiled output, minimal image

---

*Generated from source inspection of `readiness-check` branch. All object shapes are drawn directly from TypeScript source — not inferred.*
