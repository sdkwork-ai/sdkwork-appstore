# sdkwork-appstore-backend-sdk

Generated SDKWork v3 dual-token transport SDK.

## Installation

```bash
npm install @sdkwork/appstore-backend-sdk
# or
yarn add @sdkwork/appstore-backend-sdk
# or
pnpm add @sdkwork/appstore-backend-sdk
```

## Quick Start

```typescript
import { SdkworkAppstoreBackendClient } from '@sdkwork/appstore-backend-sdk';

const client = new SdkworkAppstoreBackendClient({
  baseUrl: 'http://127.0.0.1:18091',
  timeout: 30000,
});

// Authentication
client.setAuthToken('your-auth-token');
client.setAccessToken('your-access-token');

// Use the SDK
const result = await client.catalog.appstore.catalog.admin.featured.list();
```

## Authentication

```text
Authorization: Bearer <authToken>
Access-Token: <accessToken>
```


## Configuration (Non-Auth)

```typescript
import { SdkworkAppstoreBackendClient } from '@sdkwork/appstore-backend-sdk';

const client = new SdkworkAppstoreBackendClient({
  baseUrl: 'http://127.0.0.1:18091',
  timeout: 30000, // Request timeout in ms
  headers: {      // Custom headers
    'X-Custom-Header': 'value',
  },
});
```

## API Modules

- `client.moderation` - moderation API
- `client.catalog` - catalog API
- `client.listings` - listings API
- `client.applications` - applications API
- `client.publishers` - publishers API
- `client.metrics` - metrics API
- `client.analytics` - analytics API
- `client.market` - market API
- `client.releases` - releases API
- `client.downloadGrants` - download_grants API

## Usage Examples

### moderation

```typescript
// List moderation queue
const params = {
  review_status: 'review_status',
  cursor: 'cursor',
  page_size: 3,
};
const result = await client.moderation.appstore.moderation.queue.list(params);
```

### catalog

```typescript
// List featured slots for operators (every slot regardless of window)
const result = await client.catalog.appstore.catalog.admin.featured.list();
```

### listings

```typescript
// List listings for operators
const params = {
  q: 'q',
  status_filter: 'status_filter',
  review_status_filter: 'review_status_filter',
  publisher_id: 'publisher_id',
  cursor: 'cursor',
  page_size: 6,
};
const result = await client.listings.appstore.listings.admin.list(params);
```

### applications

```typescript
// Retrieve the operator download profile of an application
const appId = '1';
const result = await client.applications.appstore.applications.downloadProfile.retrieve(appId);
```

### publishers

```typescript
// List publisher profiles for operators (every non-deleted status)
const params = {
  cursor: 'cursor',
  page_size: 2,
};
const result = await client.publishers.appstore.publishers.admin.list(params);
```

### metrics

```typescript
// Retrieve listing metrics
const listingId = '1';
const params = {
  date_from: 'date_from',
  date_to: 'date_to',
};
const result = await client.metrics.appstore.metrics.listings.retrieve(listingId, params);
```

### analytics

```typescript
// Retrieve publisher analytics overview
const params = {
  date_from: 'date_from',
  date_to: 'date_to',
};
const result = await client.analytics.appstore.analytics.publisher.overview.retrieve(params);
```

### market

```typescript
// List external market channels
const params = {
  channel_status: 'channel_status',
  cursor: 'cursor',
  page_size: 3,
};
const result = await client.market.appstore.marketChannels.list(params);
```

### releases

```typescript
// List storefront releases for operators (every management state)
const params = {
  q: 'q',
  status: 'draft',
  platform: 'platform',
  channel_id: 'channel_id',
  listing_id: 'listing_id',
  cursor: 'cursor',
  page_size: 7,
};
const result = await client.releases.appstore.releases.list(params);
```

### download_grants

```typescript
// List operator download grants
const params = {
  status: 'active',
  listing_id: 'listing_id',
  release_id: 'release_id',
  artifact_id: 'artifact_id',
  user_id: 'user_id',
  cursor: 'cursor',
  page_size: 7,
};
const result = await client.downloadGrants.appstore.downloadGrants.admin.list(params);
```

## Error Handling

```typescript
import { SdkworkAppstoreBackendClient, NetworkError, TimeoutError, AuthenticationError } from '@sdkwork/appstore-backend-sdk';

try {
  const result = await client.catalog.appstore.catalog.admin.featured.list();
} catch (error) {
  if (error instanceof AuthenticationError) {
    console.error('Authentication failed:', error.message);
  } else if (error instanceof TimeoutError) {
    console.error('Request timed out:', error.message);
  } else if (error instanceof NetworkError) {
    console.error('Network error:', error.message);
  } else {
    throw error;
  }
}
```

## Publishing

This SDK includes cross-platform publish scripts in `bin/`:
- `bin/publish-core.mjs`
- `bin/publish.sh`
- `bin/publish.ps1`

TypeScript check and publish commands materialize workspace dependency versions in a temporary tarball with pnpm. They reject local-only dependency protocols before npm publication and do not rewrite the source `package.json`.

### Check

```bash
./bin/publish.sh --action check
```

### Publish

```bash
./bin/publish.sh --action publish --channel release
```

```powershell
.\bin\publish.ps1 --action publish --channel test --dry-run
```

> Configure npm registry credentials before release publish.

## License

MIT

## Regeneration Contract

- HTTP/OpenAPI generator-owned files are tracked in `.sdkwork/sdkwork-generator-manifest.json`.
- HTTP/OpenAPI generation also writes `.sdkwork/sdkwork-generator-changes.json` so automation can inspect created, updated, deleted, unchanged, scaffolded, and backed-up files plus the classified impact areas, verification plan, and execution decision for the latest generation.
- HTTP/OpenAPI apply mode also writes `.sdkwork/sdkwork-generator-report.json` with the full execution report, including `schemaVersion`, `generator`, stable artifact paths, and the execution handoff commands that match CLI `--json` output.
- CLI JSON output also includes an execution handoff with concrete next commands, including reviewed apply commands for dry-run flows.
- Put HTTP/OpenAPI hand-written wrappers, adapters, and orchestration in `custom/`.
- Files scaffolded under `custom/` are created once and preserved across HTTP/OpenAPI regenerations.
- If an HTTP/OpenAPI generated-owned file was modified locally, its previous content is copied to `.sdkwork/manual-backups/` before overwrite or removal.
- RPC SDK source workspaces use convention-first evidence by default: RPC SDK family naming, language workspace naming, `rpc/*.manifest.json`, proto source references, generated client source, and native package manifests.
- Use `sdkgen inspect --protocol rpc` to verify RPC convention evidence. Request persisted generator evidence only with `--emit-control-plane` for release, CI, audit, or migration workflows; evidence paths are derived by generator convention.
