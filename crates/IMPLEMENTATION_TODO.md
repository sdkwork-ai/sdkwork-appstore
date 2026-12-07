# SDKWork App Store Implementation Status

Active alignment tracker for `sdkwork-appstore` against `sdkwork-specs`.

Last updated: 2026-10-25

## Framework Integration

| Framework | Status | Notes |
| --- | --- | --- |
| `sdkwork-web-framework` | Integrated | Standalone gateway wraps Axum router; production security policy + rate limit + idempotency + request timeout wired; IAM + route manifest validation; `SdkWorkApiResponse` / `ProblemDetail` via `routes-common` |
| `sdkwork-database` | Integrated | PostgreSQL authoritative (`sdkwork-appstore-database-host`); SQLite test/development adapter with dialect translation in `sdkwork-appstore-repository-sqlx` |
| `sdkwork-utils` | Integrated | Rust envelope helpers; TypeScript record helpers in PC/H5 commons via `@sdkwork/utils` |
| `sdkwork-discovery` | Deferred | HTTP-only unified-process gateway; adopt when RPC split-services land |
| `sdkwork-drive` | Integrated (in-process) | PC/H5 `@sdkwork/drive-app-sdk` upload helpers; Rust `integrations::drive_inprocess` over `sdkwork-drive-workspace-service` (default). HTTP split deployment is opt-in via `APPSTORE_INTEGRATION_MODE=http` |
| `sdkwork-comments` | Integrated | PC/H5 `@sdkwork/comments-app-sdk` listing reviews via `comments_thread_id` |
| `sdkwork-cloudrouter` (notifications) | Integrated | PC/H5 inbox via `@sdkwork/cloudrouter-app-sdk` + `appstore-notification-core` |
| `sdkwork-cloudrouter` (commerce checkout) | Integrated | PC/H5 paid listing acquire via `@sdkwork/cloudrouter-app-sdk/domains` + `appstore-listing-acquire-core` |
| `sdkwork-search` | Integrated (optional, in-process) | `integrations::search_inprocess` over `sdkwork-search-provider-postgresql` + SQL fallback; enable with `APPSTORE_SEARCH_ENABLED=1` |
| `sdkwork-appbase` | Integrated |
| `sdkwork-market_channels` | Integrated (fail-closed) | Market channel relay connectors require a configured provider; without `APPSTORE_MARKET_PROVIDER_ENABLED` every sync mode returns `InvalidState` — client-reported status is never accepted |
| `sdkwork-platform` | Integrated | Platform context resolver wired in standalone gateway preflight; IAM dual-token context propagation |

## API Operations (95+)

All catalog, listing, library, publisher, moderation, compliance, analytics, and market operations implemented end-to-end (gateway + SQLx repositories + composed SDK + PC/H5 surfaces).

| Component | Status | Notes |
| --- | --- | --- |
| Analytics worker | Implemented | Scheduled listing metrics, chart snapshots, trending term projections; startup + interval cycles with bounded exponential-backoff retries; sargable date-range aggregation; trending upserts (no delete+insert) |
| App SDK composed client | Implemented | Catalog/listing extension methods in `composed/client.ts` |
| Publisher console core | Implemented | `@sdkwork/appstore-publisher-console-core` shared service/hooks |
| PC publisher UI | Implemented | `@sdkwork/appstore-pc-console-publisher` (zh-CN) |
| H5 publisher UI | Implemented | `@sdkwork/appstore-h5-console-publisher` (zh-CN mobile) |
| Listing acquire (paid checkout UX) | Implemented | `@sdkwork/appstore-listing-acquire-core`; PC/H5 listing detail ownership + checkout branch |
| Search UX core | Implemented | `@sdkwork/appstore-search-core`; PC/H5 zh-CN search mappers |
| Library updates UX core | Implemented | `@sdkwork/appstore-library-core`; PC/H5 updates page shared mapper |
| Listing support UX core | Implemented | `@sdkwork/appstore-listing-support-core`; PC/H5 listing report via support/mailto channel |
| Library actions core | Implemented | `@sdkwork/appstore-library-core`; PC/H5 uninstall + wishlist remove wired to app-api |
| Search index projection | Implemented (in-process) | `integrations::search_inprocess` on moderation approve; remove on storefront hide; enable with `APPSTORE_SEARCH_PROJECTION_ENABLED=1` |
| Market channel HTTP connectors | Implemented (fail-closed) | Apple/Google/Enterprise relay requires `APPSTORE_MARKET_*_SUBMIT_URL` + `APPSTORE_MARKET_PROVIDER_ENABLED` |

## Security & Authorization (2026-08-08 完成)

| Item | Status |
| --- | --- |
| listing / release / compliance 服务全量鉴权 | Implemented — 写操作要求 `appstore.listings.write` scope + publisher owner/member 校验；admin 操作要求 `appstore.listings.admin`；读操作按可见性门控（public 公开，否则属主/admin） |
| listing backend 管理端点 admin scope | Implemented — `admin_list/retrieve/visibility` 在服务层强制 `appstore.listings.admin` |
| 申诉人归属校验 | Implemented — 仅被审 listing 的 publisher owner/member 可申诉 |
| 审核决议投影鉴权 | Implemented — `apply_moderation_decision` 要求 moderation scope 或 system 调用者 |
| 移除恒 true 端口 | Implemented — 删除 `validate_publisher_access` / `verify_artifact_signature` 空实现（trait 与实现同步移除） |
| 网关生产安全配置 | Implemented — `SecurityPolicy::production()`（限流 120 req/min + pre-auth + tenant limit）、幂等 store、请求超时 30s、HSTS、JSON content-type 强制 |

## Download / Release Pipeline (2026-08-08 完成)

| Item | Status |
| --- | --- |
| 制品验证流程 | Implemented — attach/automation 时 drive_node + SHA-256 齐备即 `Verified`；发布（Published）前置校验至少一个 Verified 制品 |
| 制品状态统一 | Implemented — 所有查询过滤统一为 `artifact_status = 'verified'`（原 'active' 漂移修复） |
| 下载授权强制 | Implemented — 付费/订阅 listing 的 `resolve_download` 必须携带 grant；grant 校验 artifact 匹配 + consumable + 原子消费（防双花）；免费应用保持公开下载 |
| 下载凭证原子消费 | Implemented — `consume_grant_atomically` 条件 UPDATE（状态/次数/过期/归属），并发不会超发 |
| check_update 版本排序 | Implemented — semver 数值排序键（非行 version），游标稳定 |
| 灰度发布生效 | Implemented — `check_update` 读取 rollout：paused/cancelled 不发、completed/full 全量、百分比哈希分桶、region 过滤 |

## Pagination & Performance (2026-08-08 完成)

| Item | Status |
| --- | --- |
| page_size 边界 | Implemented — 全仓 `clamp(1, 200)`，负值/超大值不再穿透数据库 |
| ids 过滤上限 | Implemented — `listings_search` 拒绝超过 100 个 id 的请求 |
| keyset 游标一致性 | Implemented — 模板/评分/搜索/相似/开发者其他列表的游标与 ORDER BY 对齐（评分用 (created_at, id) 元组游标；搜索/相似/开发者降级为稳定键排序） |
| LIKE 通配符 | Implemented — `%`/`_`/`\` 转义 + `ESCAPE '\'` 子句（PG/SQLite 双兼容） |
| 租户覆盖 | Implemented — `upsert_rating`/`insert_feedback` 使用 context 租户而非领域对象 |
| 唯一约束 | Implemented — `appstore_app_template_usage` 增加 `UNIQUE (tenant_id, user_id, template_id, usage_type)` + ON CONFLICT upsert（防重复 star） |
| 集合项事务 | Implemented — `replace_collection_items` 事务化（delete+insert 原子） |
| 输入严格性 | Implemented — 路由层全部请求结构体 `deny_unknown_fields`（375 处） |
| 查询性能 | Implemented — analytics-worker 改用 sargable 日期范围 + trending upsert；失败指数退避重试 |

## SQLite / PostgreSQL 双引擎 (2026-08-08 完成)

| Item | Status |
| --- | --- |
| 方言适配 | Implemented — SQLite 方言翻译 `::text`→CAST、`->>'key'`→json_extract、`::numeric` 剥离（含括号配对回溯，9 个单测） |
| SQLite fixture 基线 | Implemented — 补齐 7 张缺失表（49 表对齐 PG 基线，含 rating/feedback/search_history/trending/iap/appeal/beta_invite） |
| 权威 schema 单一来源 | Implemented — 废弃 `specs/database/migrations/*.sql`（已删除），测试/工具全部指向 `database/ddl/baseline/postgres/0001_appstore_baseline.sql` 与 SQLite fixture |

## 已知限制（有意保留，非技术债务）

- 状态机行更新（审核/申诉/灰度配置等管理端低频操作）未加 version 乐观锁：并发 last-write-wins 风险低、影响面小；如上线后需要可加列迁移。
- 网关限流/幂等 store 为进程内存实现：单副本部署有效；多副本部署需替换为共享 Redis store（框架预留 store trait）。
- 驱动上传器为全量内存缓冲：大文件（>1GB）建议改流式分片（当前端口未被调用，属潜伏能力）。
- 市场渠道同步为 fail-closed：外部端点就绪后配置 env 即可启用。
- 个性化推荐仍为规则兜底（Phase 2 接入 search/recommendation 域）。

## Client Surfaces

| Surface | Dev command | Status |
| --- | --- | --- |
| PC browser | `pnpm dev` (pc app root) | zh-CN shell; IAM profile; publisher console package |
| H5 mobile web | `pnpm dev` (h5 app root) | 5-tab nav; zh-CN library/report/settings |

## Vertical Evaluation Modules (2026-10-25 PC storefront 阶段一)

「AI模型测评」下方的三个独立行业模块（[REQ-2026-0002](../docs/product/requirements/REQ-2026-0002-education-experiment-apps.md) / [REQ-2026-0003](../docs/product/requirements/REQ-2026-0003-culture-tourism-apps.md) / [REQ-2026-0004](../docs/product/requirements/REQ-2026-0004-healthcare-apps.md)，产品权威 [PRD-vertical-evaluation-modules.md](../docs/product/prd/PRD-vertical-evaluation-modules.md)）：

| Component | Status | Notes |
| --- | --- | --- |
| Module packages | Implemented | `@sdkwork/appstore-pc-edu-experiment` / `@sdkwork/appstore-pc-tourism` / `@sdkwork/appstore-pc-healthcare`（页面 + 卡片 + 路由常量） |
| Sidebar + routes | Implemented | `DesktopSidebar` 主分组 AI模型测评 下方三项；embed 注册 `/edu-experiment`、`/tourism`、`/healthcare` |
| Vertical taxonomy data | Implemented | `sdkwork-appstore-pc-commons` `verticalEvaluation.ts` + `eduExperiment.ts` / `tourism.ts` / `healthcare.ts`（storefront 侧策展，i18n 维度键） |
| Detail vertical panels | Implemented | `AppVerticalEvaluation` 分发器：覆盖矩阵 / 景点覆盖（含数据更新时间）/ 场景覆盖（安全性单列）+ 医疗非诊断免责声明；ai-eval 面板回退保持不变 |
| Catalog seeds | Implemented | `database/seeds/common/015_vertical_evaluation.sql`（3 分类 zh/en + 9 apps/listings + 媒体）+ zh/en 本地化与 releases/notes；`db:audit-seeds` 全绿（84 listings、93 releases 全对齐），并回填 6 个 AI测评 listing 缺失的 en 本地化与 en 发布说明 |
| i18n | Implemented | storefront `eduExperiment` / `tourism` / `healthcare` 命名空间（zh + en）+ nav 键 |
| H5 / mobile surfaces | Pending | 阶段二 |
| Healthcare review-report reason | Deferred | 依赖评论级举报入口（见 REQ-2026-0004 Capability Requirements） |

## Operator Admin Lifecycle & Audit Ledger (2026-12-07)

回归报告：[docs/engineering/reviews/REVIEW-20261207-appstore-admin-productionization.md](../docs/engineering/reviews/REVIEW-20261207-appstore-admin-productionization.md)。

| 能力 | 状态 | 入口 |
| --- | --- | --- |
| 应用下架 / 暂停 / 恢复 | Implemented | `PATCH /backend/v3/api/listings/{listingId}/status`（`appstore.listings.admin`）；运营台 `/admin/listings/:listingId` |
| 版本下架（运营） | Implemented | `POST /backend/v3/api/releases/{releaseId}/retire`；运营台 `/admin/releases/:releaseId` |
| 灰度调整 / 紧急停量（运营） | Implemented | `PUT /backend/v3/api/releases/{releaseId}/rollout`；运营台同页 |
| 版本清单与安装包 | Implemented | `GET /backend/v3/api/releases`、`/releases/{id}/artifacts`；`appstore.releases.retrieve` 附带 `rollout` |
| 运营代下载 | Implemented | `POST /backend/v3/api/download_grants`（5 分钟一次性链接） |
| 下载授权台账 / 吊销 | Implemented | `GET /backend/v3/api/download_grants`、`POST /download_grants/{grantId}/revoke`；运营台 `/admin/downloads` |
| 运营操作审计台账 | Implemented | `appstore_operator_action`（additive migration `0012_operator_action_audit`）；状态变更与台账行同事务提交 |
| 运营台能力包 | Implemented | `@sdkwork/appstore-pc-admin-operations`（发布 / 版本 / 下载） |
| cloudrouter 应用中心接线 | Implemented | 补齐 `appstore.*` 权限 scope 与 `VITE_SDKWORK_APPSTORE_BACKEND_API_BASE_URL`；新增 `/admin/applications/releases`（发布/版本/灰度）与 `/admin/applications/download-grants`（下载授权/吊销）两个 App Center 面板 |

## Verification

```bash
pnpm install
pnpm check
pnpm verify
cargo test --workspace
node ../sdkwork-specs/tools/check-pagination.mjs --workspace .
node ../sdkwork-specs/tools/check-api-response-envelope.mjs --workspace .
node ../sdkwork-specs/tools/check-api-operation-patterns.mjs --workspace .
node ../sdkwork-specs/tools/check-app-sdk-consumer-imports.mjs --workspace .
```

Last verified: 2026-10-25 — `pnpm check` / `pnpm verify` / `pnpm typecheck` green; PC vitest 153 tests green; `db:audit-seeds` green（84 listings，93 releases 与 zh/en notes 全对齐）。
