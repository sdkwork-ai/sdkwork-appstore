# ADR-20261217-appstore-organization-scope

Status: proposed
Owner: sdkwork-appstore
Date: 2026-12-17
Specs: DATABASE_SPEC.md (DB100-DB102), API_SPEC.md §10.4, IAM_SPEC.md §5.1

## Context

The enterprise-admin appstore pages support both `TENANT` and `ORGANIZATION`
login scopes. The verified `auth_token` resolves the organization scope at
the server: `0` for a tenant-level login and the positive organization id for
an organization-level login. The request context must not read an ambient
organization from a query or body.

Appstore has two families of data:

- rows partitioned by organization (`appstore_application_listing`,
  `appstore_application_release`, `appstore_application_release_artifact`,
  `appstore_download_grant`, `appstore_publisher`, market channels/releases,
  and related listing-owned tables);
- tenant-global storefront assets and telemetry that carry no
  `organization_id` by schema, including `appstore_category`,
  `appstore_category_localization`, `appstore_catalog_collection` (and its
  item/localization tables), `appstore_catalog_featured_slot`,
  `appstore_tag`, and the analytics/search snapshot tables.

## Decision

1. Authenticated backend-admin reads of organization-partitioned appstore
   tables apply the context organization: `organization_id = :org` for a
   positive scope and the `0` sentinel for a tenant-level login. Release,
   artifact, download-grant, market-channel and market-release admin reads use
   `(:org IS NULL OR organization_id = :org)` where the same repository method
   also serves an unauthenticated public surface; the public context leaves
   `:org` NULL and remains tenant-global.
2. Admin listing retrieve and visibility/status updates reject a listing whose
   `organization_id` differs from the context organization.
3. Organization-bound publisher routes reject the `0` sentinel. Consumer
   surfaces normalize a missing organization to the `0` sentinel.
4. Catalog taxonomy, editorial collections and featured slots are
   **tenant-global** under DB100: `organization_id` is absent by design, and
   reads/writes are gated by IAM permission scope plus the storefront
   lifecycle/visibility predicates. They are not organization-private data.
   Admin mutation of tenant-global catalog assets remains a tenant-level
   storefront operation. Changing this classification requires a follow-up
   schema ADR and migration, not an implicit client-side filter.
5. `appstore_listing_visibility_policy` and `appstore_listing_visibility_grant`
   key by listing id; their reads must resolve through a listing already
   constrained by the context organization where the surface is an admin read.

## Consequences

- Organization switches or `40304` scope responses still require cache
  invalidation on the client.
- Repository methods shared by public and admin surfaces take an optional
  organization scope; a public unauthenticated caller must not acquire an
  organization by default.
- The 29 tables without `organization_id` listed in the baseline DDL remain
  tenant-global until a future migration adds organization partitioning.

## Open items

- Finalize DB100 table-by-table classification for every table that *does*
  carry `organization_id` (owner-attribution vs visibility partition).
- Add the same organization predicate audit to publisher/moderation/library
  helper queries not reached by the enterprise-admin apps/client-downloads
  pages.
- Run PostgreSQL integration tests once `SDKWORK_DATABASE_TEST_POSTGRES_URL`
  is available; sqlite repository tests cover the shared SQL shapes.
