# REQ-2026-0005 App Download Detail Page And Operator Scan Links

Status: in-progress  
Owner: sdkwork-appstore  
Date: 2026-12-14  
Specs: REQUIREMENTS_SPEC.md, NAMING_SPEC.md, DATABASE_SPEC.md, DATABASE_FRAMEWORK_SPEC.md, API_SPEC.md, PAGINATION_SPEC.md, FRONTEND_SPEC.md, COMPONENT_SPEC.md, I18N_SPEC.md

## Problem

The storefront already renders an App-Store-style listing detail page (`/app/{appId}`) with
screenshots, ratings, reviews, and the published desktop installer matrix. It cannot yet answer
the question a distribution page exists to answer: **which surface do I take this application
on, and where do I take it?**

Three gaps block that answer:

1. The page has no single, named place that lists every delivery surface of the application —
   the PC desktop build, the H5 web build, the mobile app, and the mini program. A visitor on a
   PC cannot reach the phone-first surfaces without guessing, and the page cannot state the
   canonical link for its own PC or H5 version.
2. The mobile-app and mini-program scan targets are seed data. They live in
   `appstore_application_platform.config_json.qrUrl`, a column owned by the per-platform
   release matrix and rebuilt by `013_app_platform_delivery.sql`. There is no operator-owned
   record, so an operator cannot change the QR target of an application without editing a seed
   file, and the storefront has no stable value to read that survives a re-seed.
3. The operator console (the CloudRouter App Center, which administers appstore listings
   through `@sdkwork/appstore-backend-sdk`) has no download-settings surface at all, so the
   two scan targets are invisible to the people who run the store.

## Goals

1. One standard URL per application download detail page — `{appstoreOrigin}/app/{appId}` —
   addressable by application id and shared by the PC and H5 storefront renderers. The store
   publishes the contract once; every link, QR fallback, and copy action derives from it.
2. The detail page gains a **download panel** that enumerates the application delivery surfaces
   in one place: PC version, H5 version, mobile app (QR), and mini program (QR). Each surface
   shows its link, a copy action, and a scannable code when the surface is scanned rather than
   clicked.
3. Operators set the mobile-app QR target and the mini-program QR target per application from
   the App Center row actions ("下载设置"), with the mini-program platform named explicitly
   (WeChat, Alipay, Douyin, QQ).
4. The operator-owned scan targets are stored in a dedicated, versioned aggregate keyed by
   application id, not in the release-matrix JSON blob, so storefront reads stay one indexed
   lookup and a re-seed never overwrites operator input.

## Non-Goals

- Adding a new storefront route. `/app/{appId}` is already the canonical storefront detail route
  on PC and H5; this requirement gives it a download contract, not a new path.
- Storing or uploading QR images. The operator supplies the **scan target URL**; the browser
  renders the code. A pre-rendered image is out of scope for this iteration.
- Changing the per-platform release matrix (`appstore_application_platform`). The download
  profile augments the storefront presentation; it never gates releases.
- Per-region or per-locale scan targets.
- Editing the other application download surfaces (desktop installers) from the download
  settings drawer; those stay owned by the release/publish flow.

## Personas

| Persona | Primary surface | Core jobs |
| --- | --- | --- |
| Store visitor (PC) | PC storefront `/app/{appId}` | See every surface of the app, copy the PC/H5 link, scan a mobile or mini-program code |
| Store visitor (mobile) | H5 storefront `/app/{appId}` | Install/open on this phone, see the mini-program entry |
| Platform operator | CloudRouter App Center | Point an application's mobile-app and mini-program codes at the right target |

## Standard URL Contract

The download detail page is the application-scoped storefront record:

```
{appstoreOrigin}/app/{appId}
```

- `appId` is the storefront application identity (`appstore_application.id`). For a published
  listing that identity equals the listing id, which is what the `/app/:id` route already
  receives, so an existing link keeps working.
- The path segment is percent-encoded. The shared builder is the only producer of this URL:
  `appDetailPath(appId)` in `@sdkwork/appstore-pc-core` and the H5 equivalent, both derived from
  the single contract module in `@sdkwork/appstore-listing-delivery-core`.
- PC and H5 renderers both mount `/app/:id`. A pair of surface links on the panel therefore
  carries the same path and the origin of the surface the visitor is being sent to; when a
  deployment serves both renderers from one origin the links are identical by design, and a
  split deployment (dedicated H5 host) only changes the origin.
- Relative paths are used inside the storefront; the absolute URL is produced with
  `appDetailUrl(appId, origin)` where `origin` is the renderer's own origin or the configured
  application public URL.

## Delivery Surfaces

The download panel resolves exactly the surfaces the application actually ships:

| Surface | Source of truth | Action |
| --- | --- | --- |
| PC 版 | desktop platform codes + published artifacts (existing distribution resolution) | install / download per OS and CPU |
| H5 版 | `h5` platform code, `platformLinks.h5`, `accessUrl` | open in a new window + QR + copy link |
| 移动端 App | operator download profile `mobileAppQrUrl`; falls back to the first mobile platform link (`android`/`ios`/`harmonyos`) | QR + copy link |
| 微信小程序 | operator download profile `miniprogramQrUrl`; falls back to the first `miniprogram-*` link | QR + copy link |

A surface with no resolvable target is not rendered, and the panel disappears when no surface
resolves at all.

## Capability Requirements

### Storefront

- The PC detail page renders the download panel after the reviews section and before the
  information table, in the App Store product-page order.
- The panel is the desktop surface: it lists PC builds, the H5 entry, the mobile-app code, and
  the mini-program code. Scanning a code from a phone while reading it on a desktop is the
  surface it exists for; the H5 renderer is the **target** of the H5 entry
  (`/app/{appId}` on the H5 build), not a second copy of the panel. A phone cannot scan a code
  shown on its own screen.
- Every surface entry exposes the surface name, its resolved target, and an action: install,
  open, copy link, or show a scannable code.
- Copy actions announce success and failure through an aria-live region; each action carries an
  accessible name that includes the surface label.
- The panel is localized (zh-CN and en-US) and has no project-unique copy outside the i18n
  resources.

### Operator

- The App Center row actions menu on an App Store row gains "下载设置".
- The drawer edits `mobileAppQrUrl`, `miniprogramQrUrl`, and `miniprogramPlatformCode`, shows
  the two canonical detail-page links, and validates both targets as absolute `http(s)` URLs
  (or empty to clear).
- Saving writes through the appstore backend API; the drawer never talks to the database and
  never fabricates a local profile.
- A failed save keeps the dialog open with the specific failure and leaves stored values
  unchanged.

### API

- `GET /backend/v3/api/applications/{appId}/download_profile` returns the stored profile, or an
  empty profile (no stored values) for an application with none.
- `PUT /backend/v3/api/applications/{appId}/download_profile` replaces the two targets and the
  mini-program platform atomically, bumps `version`, and returns the stored profile.
- Both operations require the existing `appstore.listings.admin` operator scope and are
  tenant-scoped by the verified credential. No caller-supplied tenant or organization id is
  accepted.
- Every success response is the standard `SdkWorkApiResponse` envelope; failures are numeric
  `ProblemDetail` errors.

## Database Design

New table `appstore_application_download_profile`:

| Column | Type | Notes |
| --- | --- | --- |
| `id` | TEXT PK | allocated by the service; stable row identity |
| `tenant_id` | TEXT NOT NULL | tenant scope, from the verified credential |
| `organization_id` | TEXT NOT NULL DEFAULT '0' | organization scope |
| `app_id` | TEXT NOT NULL | `appstore_application.id`; the only coupling to the catalog |
| `mobile_app_qr_url` | TEXT | operator target of the mobile-app code |
| `miniprogram_qr_url` | TEXT | operator target of the mini-program code |
| `miniprogram_platform_code` | TEXT | `wechat`/`alipay`/`douyin`/`qq` when the mini program is named |
| `updated_by` | TEXT | operator subject of the last write |
| `version` | INTEGER NOT NULL DEFAULT 0 | optimistic concurrency token |
| `created_at`/`updated_at` | TIMESTAMPTZ NOT NULL | audit timestamps |

`UNIQUE (tenant_id, app_id)` is the aggregate boundary: one operator-owned download profile per
application. Why a dedicated table rather than columns on `appstore_application_platform`:

- **Cohesion.** The profile is one record about one application's public delivery entry. The
  platform table is the per-platform release matrix (one row per platform, rebuilt by seeds);
  writing storefront presentation into it would mix two lifecycles in one row.
- **Coupling.** The only reference is `app_id`. No release, artifact, or listing row depends on
  the profile, so the profile can be added, replaced, or dropped without touching publishing.
- **Read cost.** The storefront reads one row by `(tenant_id, app_id)` for a whole app detail
  page instead of scanning platform rows and merging JSON.
- **Auditability.** The profile keeps `version` and `updated_by` on the operator write path.

The seed backfills one profile per seeded application from the existing scan lanes so a fresh
database keeps its current QR behaviour; a re-seed only refreshes rows no operator has written
(`version = 0`).

## Acceptance

1. `node ../sdkwork-specs/tools/check-api-operation-patterns.mjs --workspace .` and
   `check-api-response-envelope.mjs` pass for the new operations.
2. `cargo test --workspace` passes, including new service and repository tests for the download
   profile (retrieve empty, upsert, scope denial, invalid URL).
3. `pnpm typecheck` passes for the appstore PC and H5 apps and for the CloudRouter admin package.
4. A seeded application detail page renders the download panel with PC, H5, mobile-app, and
   mini-program surfaces; a profile update made through the backend API changes the mobile-app
   and mini-program targets on the next page load.
5. The App Center row actions menu shows "下载设置" for App Store rows only and the drawer round
   trips the stored profile.

## Open Questions

- Whether a later iteration should also store a per-surface destination URL for the PC and H5
  entries (today they resolve from the platform matrix). Deferred: the matrix already owns
  those targets, and duplicating them here would create a second authority.
- Whether operators should upload a pre-rendered QR image. Deferred with the scan-target-only
  decision above.
- Whether the H5 detail page should expose a tappable mini-program entry (opening the operator
  landing page directly instead of showing a code). Deferred: the H5 surface is already the
  H5 entry's target, and the mini-program landing page is WeChat-first, so a browser tap needs
  a platform-specific deep-link decision of its own.
