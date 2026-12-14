# KAVACH 360 — Milestone 1 foundation

Rust workspace + Supabase PostgreSQL schema + minimal React dashboard. This is a development foundation, **not a complete EDR/antivirus/SIEM product** and not production-ready. The agent binary is only a connectivity probe; OS telemetry collection, cryptographic enrollment, signed policy delivery, and response actions are future milestones.

## Requirements
- Rust stable toolchain and Cargo
- Node.js 20+ and npm
- Supabase project with PostgreSQL access

## 1. Configure Supabase
1. Create a Supabase project.
2. In SQL Editor, run `migrations/0001_initial.sql`.
3. Copy the PostgreSQL connection string from Project Settings → Database.
4. Copy `.env.example` to `.env` in the repository root and set `DATABASE_URL`.
5. Keep database credentials server-side. Never place service-role keys or database passwords in frontend code or endpoint agents.

The initial migration enables RLS and adds tenant-scoped SELECT policies. It intentionally does not grant browser writes. Before production, add and test role-specific write policies or keep all writes behind the authenticated Rust service. Review the `SECURITY DEFINER` helper and database grants with a Supabase/Postgres security review.

## 2. Run Rust API
From repository root:

```bash
cargo test --workspace
cargo run -p kavach-api
```

Health check: `GET http://127.0.0.1:8080/health`

## 3. Run dashboard
```bash
cd frontend
npm install
npm run dev
```

The current dashboard is a static foundation. Supabase client authentication is intentionally not wired until the authorization and tenant membership flows are implemented.

## 4. Agent connectivity probe
With the API running:
```bash
cargo run -p kavach-agent
```

It checks `/health` only. It does not collect endpoint telemetry or enforce security policies.

## API contracts (current)

### `GET /health`
Response `200`:
```json
{"status":"ok","service":"kavach360-api"}
```

### `POST /v1/events`
Accepts 1–500 event records. This first milestone assumes the caller is trusted on a private development network; **do not expose this route publicly until device authentication, request signatures, replay protection, tenant authorization and rate limits are implemented**.
```json
{"events":[{"event_id":"00000000-0000-4000-8000-000000000001","device_id":"00000000-0000-4000-8000-000000000002","event_type":"authentication_failure","observed_at":"2026-01-01T00:00:00Z","severity":"low","summary":"Failed login","attributes":{"source":"local-test"}}]}
```
Response `202` includes inserted count and deterministic rule matches. Duplicate `event_id` values are idempotently ignored by PostgreSQL.

### `POST /v1/devices/{device_id}/heartbeat`
Updates `last_seen_at` for an existing device. Device authentication is not yet implemented; keep this endpoint private during development.

## Planned agent protocol
- Transport: HTTPS for initial enrollment/control plane; mTLS or per-device asymmetric identity for production agent connections.
- Payload: versioned JSON initially; move high-volume telemetry to Protobuf over gRPC after schema stabilization.
- Identity: per-device keypair generated on device; server stores public key/certificate fingerprint. No shared fleet-wide secret.
- Integrity: signed requests with timestamp, nonce and body digest; reject replayed nonces and stale timestamps.
- Offline: bounded SQLite WAL queue; retry with exponential backoff and jitter; server deduplicates by event UUID.
- Policy: signed, versioned policy bundles; agent verifies signature before applying. High-impact response actions require explicit configured authorization and audit trail.
- Revocation: signed, scoped, expiring revocation records (global/org/device); no hidden backdoor or universal secret kill key.

## Proposed workspace crates
- `kavach-core`: shared event types and deterministic detection primitives.
- `kavach-api`: Axum service and Supabase PostgreSQL access.
- `kavach-agent`: current connectivity probe; later split into platform collectors and local policy runtime.

## Next engineering milestones
1. Authenticated device enrollment, device public-key identity, signed heartbeat and event requests.
2. SQLite WAL offline queue + synchronization and retry semantics.
3. Linux agent: audit/eBPF telemetry, process/file/network metadata, opt-in safe response controls.
4. Windows agent: ETW/native event collection; then macOS and Android-specific collectors.
5. SIEM normalization, alert persistence, incident workflow and tenant-aware dashboard.
6. Network detection, vulnerability inventory, policy engine and signed SOAR playbooks.
7. Local AI inference only after resource profiling; keep deterministic rules on the hot path.

## Performance approach
Target 8–16 GB systems by keeping agents lean, bounding queues, batching events, making collectors configurable, and loading local AI models on demand. The complete platform should not run every heavy module and large model simultaneously on an 8 GB endpoint. Measure RSS, CPU, event throughput, queue growth and dropped-event rates on real hardware.

## Security status
This milestone is suitable for local development and architecture validation only. It lacks production authentication, agent identity, TLS deployment configuration, authorization middleware, request throttling, full RLS write policies, signed policy distribution, and OS-level security collectors. Do not deploy to protect real systems until these controls are implemented and independently tested.
