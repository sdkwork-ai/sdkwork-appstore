# sdkwork-routes-release-backend-api

Rust HTTP route adapter for the Appstore backend-admin release read and
download-grant operations.

## Boundary

- Owns only this crate's SDKWork responsibility.
- Must preserve authored OpenAPI, database registry, and SDK family boundaries.
- Must not call raw HTTP, parse credential headers manually, or bypass generated/dependency SDKs.

## Implementation Status

Releases are read through the release service with the backend-admin operator
scope (`appstore.listings.admin.read`); the admin download operation mints a
short-lived, single-use grant and returns the server-issued presigned URL from
the owning module's storage adapter (`appstore.listings.admin`). No route
constructs a download URL.
