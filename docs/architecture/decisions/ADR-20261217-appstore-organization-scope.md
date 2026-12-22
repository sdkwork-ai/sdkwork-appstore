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
  `organization_id` by schema, including `appstore_catalog_collection` (and its
  item/localization tables), `appstore_catalog_featured_slot`,
  `appstore_tag`, and the analytics/search snapshot tables.

  (Amended 2026-12-22: `appstore_category` and `appstore_category_localization`
  are now organization-partitioned by migration `0015`; see the amendment at
  the end of this document.)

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
4. Editorial collections and featured slots remain **tenant-global** under
   DB100: `organization_id` is absent by design, and reads/writes are gated by
   IAM permission scope plus the storefront lifecycle/visibility predicates.
   Catalog categories are the exception (amended 2026-12-22): they carry
   `organization_id` and are read/written in the server-resolved login scope
   (`organization_scope()` sentinel `0` for TENANT, positive organization id for
   ORGANIZATION). There is no category fallback between lanes.
5. `appstore_listing_visibility_policy` and `appstore_listing_visibility_grant`
   key by listing id; their reads must resolve through a listing already
   constrained by the context organization where the surface is an admin read.

## Consequences

- Organization switches or `40304` scope responses still require cache
  invalidation on the client.
- Repository methods shared by public and admin surfaces take an optional
  organization scope; a public unauthenticated caller must not acquire an
  organization by default.
- The tables without `organization_id` listed in the baseline DDL remain
  tenant-global until a future migration adds organization partitioning
  (`appstore_category` / `appstore_category_localization` left this set in
  migration `0015`).

## Open items

- Finalize DB100 table-by-table classification for every table that *does*
  carry `organization_id` (owner-attribution vs visibility partition).
- Add the same organization predicate audit to publisher/moderation/library
  helper queries not reached by the enterprise-admin apps/client-downloads
  pages.
- Run PostgreSQL integration tests once `SDKWORK_DATABASE_TEST_POSTGRES_URL`
  is available; sqlite repository tests cover the shared SQL shapes.

## Amendment 2026-12-22 — category organization partitioning

Catalog categories are configuration data owned by the signed-in organization
or the tenant, not a tenant-global reference dictionary. Migration
`0015_appstore_category_organization_scope` adds `organization_id TEXT NOT NULL
DEFAULT '0'` to `appstore_category` and `appstore_category_localization` and
moves their unique keys to `(tenant_id, organization_id, category_code)` and
`(tenant_id, organization_id, category_id, locale)`.

The catalog repository resolves the lane from the verified request context
(`organization_scope()`), defaulting only public/unauthenticated reads to the
tenant-global `0` lane. An ORGANIZATION login lists, retrieves, updates,
soft-deletes and localizes only its own positive organization's categories; a
TENANT login binds sentinel `0`. Listing enrichment joins categories in the
listing's own organization scope. Existing category rows keep `0`, so committed
tenant-global seeds remain the TENANT/public taxonomy.
