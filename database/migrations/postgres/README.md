# PostgreSQL migrations

Add versioned SQL files using `{version}_{name}.up.sql` and optional `{version}_{name}.down.sql`.
- `0016_appstore_public_market_organization_scope` partitions editorial collections, featured slots, applications, listings, releases and release artifacts by organization so an organization can own an imported public-market clone without colliding with the tenant-global (`organization_id = 0`) row.
