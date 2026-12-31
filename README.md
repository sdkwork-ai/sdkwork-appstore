# SDKWork App Store
repository-kind: application

Professional application marketplace for the SDKWork ecosystem, aligned with industry-grade
store patterns (Apple App Store, Google Play) while following SDKWork standards.

## Scope

This repository owns the **appstore** bounded context:

- Publisher onboarding and verification
- Store listings, localization, and media
- Release/version lifecycle, artifacts, rollout, and update checks
- Catalog discovery (categories, collections, charts, featured, search)
- User library, wishlist, and download grants
- Moderation and compliance (privacy labels, content ratings, permissions)
- Store analytics snapshots

It does **not** own:

- IAM login/session (`sdkwork-appbase`)
- registered app registration projection (`platform` / app manifest pipeline)
- Comment threads, star ratings, favorites (`sdkwork-comments`)
- Catalog SKU ownership, checkout, payment, and settlement (`sdkwork-catalog`, `sdkwork-order`, and `sdkwork-payment`; integrated through Cloudrouter)
- Binary bytes (`sdkwork-drive`)

## Standard Layout

```text
sdkwork-appstore/
  apis/                 # Authored HTTP/event contracts
  crates/               # Rust services, repositories, route crates (implementation phase)
  docs/                 # Architecture, ADRs, requirements, API/SDK design notes
  sdks/                 # SDK families and generation inputs
  specs/                # Domain, database registry, component spec
  tools/                # Generation and verification scripts (implementation phase)
```

Frontend application roots live under `apps/` and are developed in a separate process.

## Canonical Names

| Concept | Value |
| --- | --- |
| Product repository | `sdkwork-appstore` |
| Local domain | `appstore` extends standard `ecosystem` |
| Database prefix | `appstore_` |
| Open API prefix | `/store/v3/api` |
| App API prefix | `/app/v3/api` |
| Backend API prefix | `/backend/v3/api` |
| Open API authority | `sdkwork-appstore-open-api` |
| App API authority | `sdkwork-appstore-app-api` |
| Backend API authority | `sdkwork-appstore-backend-api` |
| Public SDK family | `sdkwork-appstore-sdk` |
| App SDK family | `sdkwork-appstore-app-sdk` |
| Backend SDK family | `sdkwork-appstore-backend-sdk` |

## Design Entry Points

- Architecture: `docs/architecture/appstore-architecture.md`
- ADR: `docs/architecture/decisions/ADR-20260612-appstore-foundation.md`
- Requirements: `docs/requirements/REQ-2026-appstore-foundation.md`
- Database registry: `specs/database/schema-registry.yaml`
- Database migration: `specs/database/migrations/0001_appstore_foundation.sql`
- API operation catalog: `docs/api/operation-catalog.md`
- SDK design: `docs/sdk/sdk-design.md`
- Integration capabilities: `docs/integration/appstore-integration-capabilities.md`
- Rust crate map: `crates/README.md`
- Implementation handoff TODO: `crates/IMPLEMENTATION_TODO.md`

## Implementation Status

The backend implementation is complete with all 8 service crates, 8 SQLx repositories, 16 route crates, API server, service host, and analytics worker fully implemented. All business logic, domain models, repository persistence, and route handlers are in place.

Integration capabilities are represented by explicit provider ports, dependency SDKs, and API-server preflight validation. Required integrations (`appbase`, `platform`, `drive`, `comments`) have provider ports and adapter configs. Paid acquisition uses the typed `@sdkwork/cloudrouter-app-sdk/domains` Catalog and Order surfaces; notifications, search, and market-channel connectors remain independently owned integrations.

## Standards

Follow `../sdkwork-specs/README.md`. Key specs for this repository:

- `DOMAIN_SPEC.md`, `DATABASE_SPEC.md`, `API_SPEC.md`, `SDK_SPEC.md`
- `SDK_WORKSPACE_GENERATION_SPEC.md`, `SDKWORK_WORKSPACE_SPEC.md`
- `APP_MANIFEST_SPEC.md`, `DRIVE_SPEC.md`, `MEDIA_RESOURCE_SPEC.md`
- `IAM_LOGIN_INTEGRATION_SPEC.md`, `EVENT_SPEC.md`, `SECURITY_SPEC.md`

## Documentation Canon

- [docs/README.md](docs/README.md)
- [docs/product/prd/PRD.md](docs/product/prd/PRD.md)
- [docs/architecture/tech/TECH_ARCHITECTURE.md](docs/architecture/tech/TECH_ARCHITECTURE.md)

## Application Roots

- [apps directory index](apps/README.md)

## Local Development

```bash
pnpm install
pnpm dev:browser          # PC web (default)
pnpm dev:browser:postgres:standalone:local   # H5 mobile web
pnpm build
pnpm check
pnpm verify
```

Backend gateway (Rust):

```bash
cargo run -p sdkwork-api-appstore-standalone-gateway
```

<!-- sdkwork:open-source:start -->
## License

This repository is licensed under `AGPL-3.0-or-later`; see [LICENSE](LICENSE). When a `COMMERCIAL-LICENSE.md` file is present, it governs commercial licensing terms.

SDK integration documentation starts at [sdks/README.md](sdks/README.md). Family-level agent guides live at `sdks/<family>/AGENTS.md` with machine-readable capability indexes at `sdks/<family>/sdk-capabilities.json`.
<!-- sdkwork:open-source:end -->
