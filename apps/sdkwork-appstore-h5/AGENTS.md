# Repository Guidelines

## SDKWORK Soul

Read `../../../sdkwork-specs/SOUL.md` before work in this application root.

## SDKWORK Standards

Use `../../../sdkwork-specs/README.md` and `../../../sdkwork-specs/AGENTS_SPEC.md` as the global authority. Load only the task-specific standards selected by the root matrix.

## Application Identity

- Application id: `sdkwork-appstore-h5`
- Surface: phone-first H5 browser application
- Declaration: `agent.app.config.json`
- Source configuration: `etc/sdkwork.deployment.config.json`
- Application SDK: `@sdkwork/appstore-app-sdk`
- Federated commerce SDK: `@sdkwork/cloudrouter-app-sdk/domains`

## Local Dictionary Structure

- `agent.app.config.json`: application and release identity.
- `etc/`: concrete environment, base URL, runtime, and deployment configuration.
- `specs/`: component contracts.
- `packages/`: H5 application packages.
- `src/`: bootstrap and host composition.
- `docs/`: application Canon documentation.
- `.sdkwork/`: local AI metadata.

## Documentation Canon

- [docs/README.md](docs/README.md)
- [docs/product/prd/PRD.md](docs/product/prd/PRD.md)
- [docs/architecture/tech/TECH_ARCHITECTURE.md](docs/architecture/tech/TECH_ARCHITECTURE.md)

## Spec Resolution Order

Use dynamic progressive loading: read this file, then the app declaration and nearest component specs when relevant, then the task row in `../../../sdkwork-specs/README.md`, then only selected standards, and implementation files last. Language-specific standards are on-demand only.

## Required Specs By Task Type

- TypeScript: `TYPESCRIPT_CODE_SPEC.md`, `CODE_STYLE_SPEC.md`, `NAMING_SPEC.md`.
- Frontend/package boundaries: `FRONTEND_CODE_SPEC.md`, `FRONTEND_SPEC.md`, `UI_ARCHITECTURE_SPEC.md`, `APP_H5_ARCHITECTURE_SPEC.md`, `APP_MOBILE_REACT_UI_SPEC.md`, `COMPOSABLE_ARCHITECTURE_SPEC.md`.
- SDK consumption: `APP_SDK_INTEGRATION_SPEC.md`, `SDK_SPEC.md`, `TEST_SPEC.md`.
- List/search: `PAGINATION_SPEC.md`.
- Source config: `SOURCE_CONFIG_SPEC.md`, `CONFIG_SPEC.md`, `ENVIRONMENT_SPEC.md`, `DEPLOYMENT_SPEC.md`.
- Commands/workflows: `PNPM_SCRIPT_SPEC.md`, `GITHUB_WORKFLOW_SPEC.md`.

## Code Style Rules

Keep bootstrap, services, reusable packages, and UI responsibilities separated. Shared cross-architecture logic belongs under `../sdkwork-appstore-common`; H5 packages remain host independent.

## Build, Test, and Verification

```powershell
pnpm typecheck
pnpm test
pnpm build
node ../../../sdkwork-specs/tools/check-app-sdk-consumer-imports.mjs --workspace ../..
node ../../../sdkwork-specs/tools/check-pagination.mjs --workspace ../..
```

## Agent Execution Rules

Use the global TokenManager and per-surface runtime base URLs from bootstrap. Do not use raw HTTP, generated transport package imports, manual auth headers, local DTO forks, or app-local SDK proxies. Do not change database schemas from this client root.

## Task-Specific Standards

- App SDK consumer work routes to `../../../sdkwork-specs/APP_SDK_INTEGRATION_SPEC.md`; use scoped composed exports and run `check-app-sdk-consumer-imports.mjs`.
- HTTP API and response work routes to `../../../sdkwork-specs/API_SPEC.md`; generated SDKs own envelope unwrapping and typed errors.
- List and search work routes to `../../../sdkwork-specs/PAGINATION_SPEC.md`; request bounded server pages and run `check-pagination.mjs`.

HTTP API input, output, envelope, error, and operation work routes to `../../../sdkwork-specs/API_SPEC.md` (section 4.5 and sections 14-16); verify with `check-api-operation-patterns.mjs` and `check-api-response-envelope.mjs` from `../../../sdkwork-specs/tools/`.

## Human Review Rules

Request review for breaking public SDK behavior, security/auth changes, runtime credential changes, release policy changes, or generated SDK ownership changes.

<!-- SDKWORK-TENANT-IDENTITY-STANDARD: v1 -->
## Tenant Identity Is Server-Resolved (API_SPEC §10, FRONTEND_SPEC §6)

The caller's tenant and organization are resolved by the server from the verified credential.
A client does not choose them.

- A client MUST NOT supply `tenantId`, `organizationId`, `tenant_id`, `organization_id`,
  `X-Tenant-Id`, or an equivalent value to identify **the caller's own** tenant or organization.
  Ordinary business traffic is authenticated by `Authorization` and `Access-Token` alone; the
  server resolves ambient scope from those credentials. Passing the caller's own tenant id is a
  defect even when the server would verify it, because it creates a second tenant authority that
  disagrees across surfaces — a desktop WebView and a browser tab hold separate token stores — and
  then fails closed for reasons unrelated to the request.
- A client MUST NOT decode a JWT to obtain `tenant_id`, `organization_id`, `user_id`, or any
  authorization-bearing claim and send it as request context. A tenant value the server
  *projected* into a session response MAY be read for display, but it is not a credential.
- The only permitted client-supplied tenant and organization ids are **target** ids of an
  administration operation: tenant or organization CRUD, cross-tenant membership, installation or
  application provisioning, or an organization-scoped business resource the caller is explicitly
  authorized to act in. Those operations are `backend-admin` or platform scoped, declare a
  platform/cross-tenant permission, and are verified server-side; a caller lacking the permission
  is rejected with `40301`/`40303`, never silently defaulted to a scope.
- When a client cannot resolve a tenant projection, it MUST still send the request with its
  credential and let the server resolve scope or reject it. A client-side throw before dispatch is
  a defect: it makes routing, account-group selection, and mock accounts unreachable and surfaces
  as "the request was never sent".

Authority: `../../../sdkwork-specs/API_SPEC.md` section 10, `../../../sdkwork-specs/FRONTEND_SPEC.md` section 6.

Verification (from the repository root):

```bash
node ../../../sdkwork-specs/tools/check-api-operation-patterns.mjs --workspace .
node ../../../sdkwork-specs/tools/sync-agent-tenant-identity-standard.mjs --root . --check
```

The first fails when a protected contract declares a current-tenant selector; the second fails
when this block is out of date.
<!-- /SDKWORK-TENANT-IDENTITY-STANDARD: v1 -->

<!-- SDKWORK-OEM-DEPLOYMENT-STANDARD: v1 -->
## OEM Deployment And Release (Progressive Loading)

An OEM/white-label build selects exactly one binding from `etc/oem/oem.catalog.json` and
`etc/oem/<key>/oem.json`. Load the following authority sections only when the current task
touches OEM binding, domain selection, release/packaging, access-token generation, operator
credentials, or deployment. Do not eagerly load them for unrelated work.

1. `../../../sdkwork-specs/OEM_DEPLOYMENT_SPEC.md` §2-§9 — catalog/binding, selection, lifecycle origins,
   surface anchors and set validation.
2. `../../../sdkwork-specs/OEM_SURFACE_CONFIG_SPEC.md` §2-§7 — explicit `--oem-domain`, domain-named
   surface-config sets, build context and artifact readback.
3. `../../../sdkwork-specs/APP_ACCESS_TOKEN_SPEC.md` §2.1, §8 — OEM token matrix and runtime API refresh.
4. `../../../sdkwork-specs/IAM_APPLICATION_BOOTSTRAP_SPEC.md` §5.2 — domain-isolated local operator profile.
5. `../../../sdkwork-specs/PACKAGING_SPEC.md` §4.0, `../../../sdkwork-specs/RELEASE_SPEC.md` §4, and
   `../../../sdkwork-specs/GITHUB_WORKFLOW_SPEC.md` §4 — access-token env hook, artifact identity, and
   release preflight.
6. `../../../sdkwork-specs/SDKWORK_DEPLOY_SPEC.md` §16 — OEM deployment and remote access.
7. `../../../sdkwork-specs/OEM_BRANDING_SPEC.md` — only when installed/desktop brand identity is touched.

Rules (the linked specs remain authoritative):

- Release, package, and public-token generation MUST pass `--oem-domain <domain>` or
  `SDKWORK_OEM_DOMAIN`; the catalog default is never a release input.
- Before building, packaging, creating an image/installer, or deploying, materialize/verify the
  selected domain's build context:
  `node ../../../sdkwork-specs/tools/oem-build-context.mjs --root . --oem-domain <domain>`
  (add `--check` in a read-only gate). This writes the canonical carriers and the
  domain-named OEM env set `etc/oem/<key>/config/<domain>/<domain>.<surfaceId>.<profileId>.<env|json>`.
- The OEM env file is the build input. It carries the selected binding's API base URL, application
  entry base URL, and public application token. Build, package, and deploy MUST use the file for
  the same domain; never build from the canonical default-brand env and rewrite its base URL or
  token after compilation. That pairs another brand's token with the customer IAM and fails with
  `40103 invalid or expired IAM access token`.
- Build and package wrappers MUST accept/forward `--oem-domain <domain>` (or export
  `SDKWORK_OEM_DOMAIN` to every child tool), including `sdkwork-app build`, browser/app builds,
  `bin/apps-build.sh`, `bin/apps-package.sh`, `bin/apps-pkg-installer.sh`, and
  `bin/docker-image.sh build`. A missing domain for an OEM-hosting module fails before output and
  names the OEM env path to use.
- The GitHub packaging entrypoint MUST pass the `oem_domain` input to the reusable
  `sdkwork-package.yml` workflow (falling back to the repository variable
  `SDKWORK_OEM_DOMAIN`). A reusable workflow run for a module with `etc/oem/oem.catalog.json`
  and no domain fails at the release-token preflight.
- Public application tokens are generated locally but require the OEM domain. A signed runtime
  token refresh MUST call the selected binding's `environments.<environment>.iamBaseUrl` at
  `appAccessTokens.create`; a missing local operator fails closed.
- Local operator profiles live only at `~/.sdkwork/iam-bootstrap/<domain>/<profile>.json`;
  issued credential bundles live only at
  `~/.sdkwork/oem/<domain>/<application-code>/credentials/<profile-id>.json`. Never read the
  flat/legacy profile or a sibling domain's credential.
- Packaging of every application architecture/OS runs `../../../sdkwork-specs/tools/release-access-token-hook.mjs`
  (or the reusable workflow's release-token preflight) before build, with anchor enforcement;
  a missing, stale, foreign or placeholder token env file blocks the run.
- Remote deployment for a selected OEM domain uses key-based non-interactive
  `ssh ubuntu@api.<brand.primaryDomain>` (production API role host; tier hosts use
  `api-<tier>.<brand.primaryDomain>`). Never deploy to another OEM's host, prompt for a password,
  or fall back when the key/operator is missing.
- Deployment entrypoints (`bin/apps-deploy.sh`, `bin/docker-deploy.sh`, and the bundle
  `deploy.sh`) MUST require `--oem-domain <domain>` for an OEM-hosting module, verify the built
  artifact/runtime document records that OEM key, binding digest, API origin, and application
  origin (and, for browser artifacts, that the dist embeds the selected OEM env token), and print
  the OEM env configuration paths they verified. A deployment without a domain or with an
  artifact from a sibling/default OEM fails before SSH or mutation.
- The server's default invite-free login (`login_required=false`) never substitutes for the
  domain-local operator credential.

Do not hand-edit this block; edit the owning sync tool or authority spec and rerun:
`node ../../../sdkwork-specs/tools/sync-agent-oem-standard.mjs --root . --apply`.
<!-- /SDKWORK-OEM-DEPLOYMENT-STANDARD: v1 -->
