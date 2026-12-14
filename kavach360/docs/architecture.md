# Architecture notes

## Data ownership
Supabase PostgreSQL is the primary cloud system of record for organizations, memberships, devices, events, alerts, incidents, policies and audit records. SQLite on each endpoint is the local spool/cache for offline operation; it is not a competing cloud database.

## Trust boundaries
- Browser: public Supabase anon key only; RLS required for every exposed table.
- Rust API: server-side database credentials, strict validation and authorization.
- Agent: unique device identity and least-privilege OS permissions.
- Cloud database: tenant isolation by organization membership.

## Crate dependency direction
`kavach-api` → `kavach-core`; `kavach-agent` → `kavach-core`. Core must not depend on Axum, SQLx, Supabase SDKs, or platform-specific APIs.
