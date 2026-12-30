# Appstore 技术架构

Status: active（行业对标重构）
Owner: SDKWork maintainers
Updated: 2026-07-05
Specs: ARCHITECTURE_DECISION_SPEC.md, DOCUMENTATION_SPEC.md, DATABASE_SPEC.md, API_SPEC.md, SDK_SPEC.md
Authority: [PRD.md](../../product/prd/PRD.md)、[appstore-architecture.md](../appstore-architecture.md)

## 文档地图

- 本文档：appstore 仓库级技术架构，承载产品 PRD 的工程落地。
- 产品 PRD：[PRD.md](../../product/prd/PRD.md)
- 应用架构：[appstore-architecture.md](../appstore-architecture.md)
- 集成能力：[TECH-appstore-integration-capabilities.md](TECH-appstore-integration-capabilities.md)
- 服务接口映射：[TECH-appstore-service-interface-map.md](TECH-appstore-service-interface-map.md)
- 表目录：[TECH-appstore-table-catalog.md](TECH-appstore-table-catalog.md)
- 操作目录：[TECH-operation-catalog.md](TECH-operation-catalog.md)
- SDK 设计：[TECH-sdk-design.md](TECH-sdk-design.md)
- 需求映射：[TECH-req-2026-appstore-foundation.md](TECH-req-2026-appstore-foundation.md)

---

## 1. 架构总览（Architecture Overview）

### 1.1 设计目标

| 目标 | 落地 |
| --- | --- |
| 行业对标 | 视觉/产品/UI/交互对标 App Store、Google Play、应用宝 |
| 多端一致 | PC、H5、移动原生、桌面、小程序统一契约 |
| 工程可控 | 分层清晰、契约先行、生成优先、零手改生成物 |
| 可演进 | 服务无状态、事件驱动、读写分离、水平扩展 |
| 安全合规 | 双令牌鉴权、RBAC、隐私标签、内容分级、制品签名 |
| 高性能 | 首页 LCP ≤ 2.5s、API P99 ≤ 300ms、搜索 P99 ≤ 500ms |

### 1.2 分层架构

```text
┌──────────────────────────────────────────────────────────────────────┐
│  客户端层（apps/*，独立仓库/进程）                                       │
│  PC（React + Vite + Tailwind） / H5 / 移动原生 / 桌面 / 小程序          │
│  ↓ 通过 @sdkwork/appstore-app-sdk / -backend-sdk 消费，禁止裸 HTTP      │
└──────────────────────────────────────────────────────────────────────┘
                                ↓ HTTPS
┌──────────────────────────────────────────────────────────────────────┐
│  网关层 sdkwork-api-appstore-standalone-gateway                              │
│  · 挂载 sdkwork-routes-*-{app,backend,open}-api 路由 crate              │
│  · 鉴权、限流、信封映射、ProblemDetail、Idempotency-Key                 │
│  · 单 HTTP 入口（single HTTP ingress）                                  │
└──────────────────────────────────────────────────────────────────────┘
                                ↓
┌──────────────────────────────────────────────────────────────────────┐
│  服务层 sdkwork-appstore-service-host                                   │
│  publisher | listing | release | catalog | library                     │
│  moderation | compliance | analytics 投影端口                            │
│  · 领域不变量、编排端口、事件发布                                        │
│  · 跨域调用仅经生成 SDK 或声明的 connector 端口                           │
└──────────────────────────────────────────────────────────────────────┘
              ↓                                  ↓
┌──────────────────────────────┐   ┌───────────────────────────────────┐
│  持久层                       │   │  外部 SDK 端口（connector trait）    │
│  sdkwork-appstore-            │   │  · IAM（appbase）双令牌             │
│  repository-sqlx              │   │  · Platform（app_id 校验）          │
│  · appstore_* 表 SQLx 仓储     │   │  · Drive（媒体/制品引用）            │
│  · 读写分离、keyset 分页       │   │  · Comments（评论/评分/收藏）        │
│  · 列/索引/行映射              │   │  · Commerce（entitlement 同步）     │
└──────────────────────────────┘   │  · Notifications（事件投递）         │
              ↓                    │  · Search（索引同步）                │
┌──────────────────────────────┐   │  · Market channels（外部市场）       │
│  存储 PostgreSQL / SQLite     │   └───────────────────────────────────┘
│  · appstore_* 表              │
│  · 读写分离、冷热分层          │
└──────────────────────────────┘
                                ↓
┌──────────────────────────────────────────────────────────────────────┐
│  异步层 sdkwork-appstore-analytics-worker                                │
│  · 榜单快照、指标聚合、推荐画像、搜索索引同步                              │
└──────────────────────────────────────────────────────────────────────┘
```

### 1.3 分层规则

| 规则 | 说明 |
| --- | --- |
| 路由层只适配 HTTP | 路由 crate 不含业务规则，只做请求/响应映射、信封、ProblemDetail |
| 服务层持有不变量 | 领域不变量、跨域编排、事件发布都在服务层 |
| 仓储层只做持久化 | SQLx 仓储不持有业务规则，只做列/行映射、分页、索引利用 |
| 跨域走 SDK/端口 | 跨域调用必须经生成 SDK 或声明的 connector trait，禁止直连外表 |
| 生成物不可手改 | SDK 生成物、路由 manifest、OpenAPI 生成物禁止手改 |
| 单 HTTP 入口 | 所有 API 经 standalone-gateway 暴露，无独立 API server |

---

## 2. 技术选型

| 层 | 技术 | 选型理由 |
| --- | --- | --- |
| 后端语言 | Rust | 性能、安全、生态（tokio、sqlx、axum） |
| Web 框架 | sdkwork-web-framework（基于 axum） | 统一信封、ProblemDetail、Idempotency |
| 持久化 | SQLx + PostgreSQL / SQLite | 编译期 SQL 校验、读写分离、keyset 分页 |
| 异步任务 | tokio + cron 调度 | 榜单快照、指标聚合 |
| 事件 | sdkwork async events（领域事件） | 解耦、索引同步、通知触发 |
| 网关 | sdkwork-api-appstore-standalone-gateway | 单入口、路由聚合、鉴权 |
| 前端框架 | React 18 + Vite + TypeScript | 生态成熟、HMR 快、类型安全 |
| UI 样式 | Tailwind CSS + 设计 token | 原子化、主题化、深色模式 |
| 路由 | react-router-dom | 客户端路由、嵌套路由 |
| 状态 | zustand + react-query | 服务端状态 + 客户端状态分离 |
| 图标 | lucide-react | 一致线性图标 |
| 动效 | framer-motion | 共享元素、布局动画 |
| SDK 生成 | sdkwork SDK 生成器（TypeScript） | 信封解包、类型安全、消费者包 |
| 包管理 | pnpm workspace | monorepo、依赖联邦 |
| 构建 | Vite + cargo | 前端 Vite，后端 cargo |
| 校验 | zod + json-schema | 运行时类型校验 |
| 测试 | vitest + cargo test + playwright | 单测 + 集成 + E2E |
| 可观测 | tracing + metrics + OpenTelemetry | 结构化日志、指标、链路 |

---

## 3. 系统边界与模块

### 3.1 能力模块（crate）

| 模块 | 服务 crate | 路由 crate | 职责 |
| --- | --- | --- | --- |
| Publisher | `sdkwork-appstore-publisher-service` | `sdkwork-routes-publisher-app-api` | 开发者入驻、成员、实名认证 |
| Listing | `sdkwork-appstore-listing-service` | `sdkwork-routes-listing-{app,backend,open}-api` | 上架信息、本地化、媒体、提交 |
| Release | `sdkwork-appstore-release-service` | `sdkwork-routes-appstore-catalog-app-api`（部分） | 版本、制品、渠道、灰度、退役 |
| Catalog | `sdkwork-appstore-catalog-service` | `sdkwork-routes-catalog-{app,backend,open}-api` | 首页、分类、合集、榜单、搜索、推荐 |
| Library | `sdkwork-appstore-library-service` | `sdkwork-routes-library-app-api` | 用户库、收藏、安装、下载凭证 |
| Moderation | `sdkwork-appstore-moderation-service` | `sdkwork-routes-moderation-backend-api` | 审核队列、决议、申诉 |
| Compliance | `sdkwork-appstore-compliance-service` | `sdkwork-routes-compliance-app-api` | 隐私标签、权限披露、内容分级 |
| Analytics | `sdkwork-appstore-analytics-worker` | `sdkwork-routes-metrics-backend-api` | 指标快照、榜单生成、推荐画像 |
| Market | `sdkwork-appstore-market-service` | `sdkwork-routes-market-backend-api` | 外部市场渠道分发 |
| 通用 | `sdkwork-appstore-routes-common`、`sdkwork-appstore-authorization` | — | 信封、ProblemDetail、鉴权 |
| 主机 | `sdkwork-appstore-service-host`、`sdkwork-api-appstore-standalone-gateway`、`sdkwork-appstore-database-host` | — | 服务装配、HTTP 入口、DB 主机 |

### 3.2 跨域边界

| 跨域调用 | 方式 | 边界规则 |
| --- | --- | --- |
| IAM 鉴权 | appbase SDK + 双令牌 | 不持有用户/组织主数据 |
| 应用注册校验 | platform SDK | listing 创建时校验 app_id 合法性 |
| 媒体/制品存储 | drive SDK + 客户端直传 | appstore 只引用 drive 资源 ID |
| 评论/评分/收藏 | comments SDK | listing 关联 comments_thread_id，汇总写入读模型 |
| 权益同步 | commerce connector trait | entitlement 同步，不持有结算 |
| 通知投递 | notifications connector trait | 事件订阅触发 |
| 搜索索引 | search connector trait | catalog 事件驱动同步 |
| 外部市场 | market connector trait | market_release 同步 |

---

## 4. 完整数据库设计

### 4.1 权威来源

当前数据库以 `database/` 生命周期资产为唯一权威来源，本文只保留架构摘要：

- 契约与表注册：`database/contract/schema.yaml`、`database/contract/table-registry.json`
- 初始化基线：`database/ddl/baseline/postgres/0001_appstore_baseline.sql`
- 有序迁移：`database/migrations/postgres/0001_organization_id_not_null.up.sql` 至 `0016_appstore_public_market_organization_scope.up.sql`
- 结构化 schema registry：`docs/schema-registry/tables/001-appstore.yaml`
- 完整表目录：`docs/architecture/tech/TECH-appstore-table-catalog.md`

当前共 **77** 张 `appstore_` 表，所有表均为租户隔离模型；读写查询必须绑定服务器解析的 `tenant_id` 与 `organization_id`。

### 4.2 建模原则

| 主题 | 规则 |
| --- | --- |
| 主键与外部标识 | `id` 为应用生成的 TEXT 主键，`uuid` 为对外的稳定公开标识；HTTP/SDK 边界的 int64 一律使用十进制字符串 |
| 应用身份 | `appstore_application` 是商品主体，版本身份在 `appstore_application_version`，SKU 与部署绑定分别由 `appstore_application_sku`、`appstore_application_deployment_binding` 持有 |
| 商店与发布 | listing 与 release 均以 application 为前缀命名，避免把商品主体与商店上下文混用 |
| 结构演进 | 通过 forward migration 演进；历史基线保持不可变，已退役对象只在最终 contract/registry 中消失 |
| 跨模块边界 | 不跨模块建物理外键；应用脚手架由 `sdkwork-deployments` 持有，专家目录由 `appstore_expert_catalog` 持有 |

### 4.3 当前表分组（77 张）

- **应用主体与版本**：`appstore_application`、`appstore_application_dependency`、`appstore_application_version`、`appstore_application_platform`、`appstore_application_platform_release`、`appstore_application_download_profile`、`appstore_application_sku`、`appstore_application_sku_attribute`、`appstore_application_sku_model`、`appstore_application_sku_contributor`、`appstore_application_deployment_binding`
- **商店列表与评价**：`appstore_application_listing`、`appstore_application_listing_localization`、`appstore_application_listing_media`、`appstore_application_listing_category_binding`、`appstore_application_listing_tag_binding`、`appstore_application_listing_submission`、`appstore_application_listing_metric_snapshot`、`appstore_application_listing_iap_item`、`appstore_application_listing_rating`、`appstore_application_listing_price`、`appstore_application_listing_review`、`appstore_application_listing_review_vote`、`appstore_application_listing_review_report`、`appstore_listing_visibility_policy`、`appstore_listing_visibility_grant`
- **发布与分发**：`appstore_application_release`、`appstore_application_release_artifact`、`appstore_application_release_channel`、`appstore_application_release_note_localization`、`appstore_application_release_rollout`、`appstore_application_release_beta_invite`、`appstore_application_release_tester_group`、`appstore_application_release_tester_group_member`、`appstore_market_channel`、`appstore_market_release`、`appstore_platform_dictionary`、`appstore_signing_credential`、`appstore_regional_availability`、`appstore_compliance_profile`、`appstore_compliance_permission_disclosure`
- **目录、搜索与推荐**：`appstore_category`、`appstore_category_localization`、`appstore_tag`、`appstore_tag_localization`、`appstore_catalog_collection`、`appstore_catalog_collection_localization`、`appstore_catalog_collection_item`、`appstore_catalog_featured_slot`、`appstore_catalog_chart_snapshot`、`appstore_catalog_search_history`、`appstore_catalog_trending_term`、`appstore_catalog_search_doc`、`appstore_user_category`、`appstore_user_category_item`
- **发布者、审核与运营**：`appstore_publisher`、`appstore_publisher_member`、`appstore_publisher_verification`、`appstore_moderation_review`、`appstore_moderation_decision`、`appstore_moderation_appeal`、`appstore_operator_action`、`appstore_feedback`、`appstore_rating_distribution_snapshot`、`appstore_analytics_metric_daily`、`appstore_promo_code_batch`、`appstore_promo_code`
- **用户库、权益与通用控制**：`appstore_user_library_item`、`appstore_user_wishlist_item`、`appstore_entitlement`、`appstore_download_grant`、`appstore_install_event`、`appstore_user_store_share`、`appstore_idempotency_key`、`appstore_web_rate_limit_bucket`、`appstore_web_idempotency_entry`、`appstore_expert_catalog`

### 4.4 已完成的退役与重命名

- 迁移 `0007_application_identity_renames` 将应用、listing 与 release 相关表统一为 `appstore_application*` 命名。
- 迁移 `0008_application_version_identity_slice` 增加 `appstore_application_version`，将 IAM 模板承担的版本身份迁入 appstore。
- 迁移 `0011_retire_app_template_family` 退役旧的应用模板三表；应用模板由 `sdkwork-deployments` 的 scaffold 负责。
- 迁移 `0009_expert_catalog` / `0010_expert_catalog_backfill` 将专家目录独立为 `appstore_expert_catalog`。

### 4.5 关键关系与索引策略

- application → listing → release → artifact 为商品到制品的主链；
- SKU、部署绑定、区域可用性、合规档案与平台发布轨道均以 application 为归属；
- 列表查询采用 keyset 分页并依赖 tenant/org 前导索引；所有 `soft delete + active unique` 约束以局部唯一索引表达。

## 5. API、SDK 与数据归属

### 5.1 API 表面与前缀

| 表面 | 前缀 | 鉴权 | 用途 |
| --- | --- | --- | --- |
| app-api | `/app/v3/api` | 双令牌（AuthToken + AccessToken） | 终端用户 + 开发者 |
| backend-api | `/backend/v3/api` | 双令牌 + 后台权限 | 运营者 + 平台管理员 |
| open-api | `/store/v3/api` | API key / 客户端凭证 | CI/更新客户端 |

### 5.2 信封规范

- 成功：`{ "code": 0, "data": <payload>, "traceId": "<uuid>" }`
- 列表：`data.items` + `data.pageInfo`（`mode: offset|cursor`）
- 单资源：`data.item`
- 命令：`data.accepted` + 可选 `resourceId`/`status`
- 异步：`data.operationId` + `data.status` + 可选 `pollUrl`
- 错误：HTTP 4xx/5xx `application/problem+json`（`ProblemDetail`，含 `code`、`traceId`）
- HTTP 2xx JSON body 只用 `code: 0`
- 平台错误码：`40001`/`40101`/`40401`/`40901` 等

### 5.3 分页规范

- 输入：`SdkWorkListQuery` 或 `page`/`page_size`（offset）/`cursor`/`page_size`（cursor）
- 默认 `page_size: 20`，最大 `200`
- 仓储层 keyset 分页，禁止内存 collect + skip
- SDK 与前端一次只请求一页，禁止默认 `listAll*`

### 5.4 操作目录（73 → 90+）

完整操作目录见 [operation-catalog.md](../../api/operation-catalog.md)。Phase 1 补齐：

| 新增操作域 | 操作 |
| --- | --- |
| Catalog 推荐 | `appstore.catalog.recommendations.list`、`appstore.catalog.recentlyUpdated.list` |
| Catalog 福利 | `appstore.catalog.events.list`、`appstore.catalog.events.retrieve` |
| Listing 版本历史 | `appstore.listings.releases.history.list` |
| Listing 相似 | `appstore.listings.similar.list` |
| Listing 开发者其他 | `appstore.listings.developerOther.list` |
| Listing 编辑点评 | `appstore.listings.editorial.retrieve` |
| Search 建议 | `appstore.catalog.search.suggestions.list` |
| Search 热词 | `appstore.catalog.search.trending.list` |
| Search 历史 | `appstore.catalog.search.history.*` |
| Analytics 开发者 | `appstore.analytics.publisher.*` |
| Analytics 运营 | `appstore.analytics.operator.*` |
| Moderation 申诉 | `appstore.moderation.appeals.*` |
| Compliance IAP | `appstore.compliance.iapItems.list` |

### 5.5 SDK 家族

| SDK | 包名 | 用途 |
| --- | --- | --- |
| 公开 SDK | `@sdkwork/appstore-sdk` | open-api 消费 |
| App SDK | `@sdkwork/appstore-app-sdk` | app-api 消费（PC/H5/移动） |
| Backend SDK | `@sdkwork/appstore-backend-sdk` | backend-api 消费（运营后台） |

- 消费者禁止直接 import 生成器传输包，必须走组合 facade（`@sdkwork/appstore-app-sdk`）。
- 生成物在 `sdks/**/generated/**`，禁止手改。

---

## 6. 安全、隐私与合规

### 6.1 鉴权与授权

| 表面 | 鉴权 | RBAC 范围 |
| --- | --- | --- |
| app-api | 双令牌（AuthToken + AccessToken） | `appstore.catalog.read`、`appstore.listings.write`、`appstore.library.write` 等 |
| backend-api | 双令牌 + 后台权限 | `appstore.moderation.*`、`appstore.catalog.admin.*`、`appstore.publishers.admin` |
| open-api | API key / 客户端凭证 | 按 key 绑定 scope |

### 6.2 关键安全控制

| 控制 | 落地 |
| --- | --- |
| IDOR 防护 | listing/publisher 操作校验 ownership；library/wishlist 校验 subject_id |
| 制品完整性 | release_artifact 校验 SHA256 + 签名 |
| 下载凭证 | download_grant 短时效（默认 15min）+ 一次性消费 |
| 幂等 | 写操作支持 `Idempotency-Key`（scope 化） |
| 限流 | 网关层按 subject + IP 限流 |
| SQL 注入 | SQLx 编译期校验 + 参数化 |
| XSS | 前端 React 默认转义 + CSP |
| CSRF | 双令牌 + SameSite Cookie |
| 敏感数据 | publisher_verification.submitted_data 加密；credentials_drive_id 引用 |
| 审计 | moderation_decision 不可变；关键操作记审计日志 |

### 6.3 隐私与合规

| 维度 | 落地 |
| --- | --- |
| 隐私标签 | compliance_profile 全量覆盖（对标 App Store 隐私标签 + Play Data safety） |
| 权限披露 | compliance_permission_disclosure 全量 |
| 内容分级 | IARC 分级问卷 + age_rating_code |
| 数据最小化 | install_event 不存 PII；只存必要设备指纹 |
| 用户数据导出 | library/wishlist/install_event 可导出 |
| 用户数据删除 | 软删除 + 30 天后硬删除（GDPR/PIPL） |
| Cookie/追踪 | data_used_for_tracking 显式标记 |

---

## 7. 可观测性

| 维度 | 落地 |
| --- | --- |
| 日志 | `tracing` 结构化日志；每请求带 `traceId` |
| 指标 | Prometheus 指标：QPS、延迟分位、错误率、队列深度 |
| 链路 | OpenTelemetry traces；跨服务传播 `traceId` |
| 大盘 | Grafana 大盘：API、审核、目录、安装 |
| 告警 | 错误率 > 1%、P99 > 500ms、队列深度 > 阈值 |
| 健康检查 | `/health`、`/readiness` |
| 业务事件 | 领域事件落库 + 异步投递（评论/通知/索引） |

---

## 8. 部署与运行时拓扑

### 8.1 部署模式

| 模式 | 后端 | 数据库 | 用途 |
| --- | --- | --- | --- |
| SaaS | Java Spring（目标） | PostgreSQL | 多租户共享 |
| 本地/私有 | Rust + standalone-gateway | SQLite/PostgreSQL | 单租户 |
| 桌面内嵌 | Rust service-host in Tauri | SQLite | 桌面客户端 |

### 8.2 运行时拓扑（参考 etc/topology/）

| 拓扑 | 说明 |
| --- | --- |
| `standalone.development` / `standalone.production` | 单机：gateway 进程承载应用面 |
| `cloud.development` / `cloud.production` | 云上：平台 API gateway + 应用 ingress |

### 8.3 配置

- 配置文件：`etc/topology/*.env`、`configs/sdkwork-api-cloud-gateway.appstore.*.toml`
- 环境变量：`.env.example`
- 数据库：PostgreSQL（生产）/ SQLite（开发）
- 对象存储：sdkwork-drive
- 缓存：Redis（可选，Phase 2）

---

## 9. 前端架构与 UI 系统

### 9.1 应用根

| 应用 | 路径 | 端 |
| --- | --- | --- |
| sdkwork-appstore-pc | `apps/sdkwork-appstore-pc` | PC Web（≥1280） |
| sdkwork-appstore-h5 | `apps/sdkwork-appstore-h5` | H5/移动（<768） |

### 9.2 前端技术栈

| 维度 | 选型 |
| --- | --- |
| 框架 | React 18 + TypeScript |
| 构建 | Vite |
| 路由 | react-router-dom v6 |
| 状态 | zustand（客户端） + react-query（服务端） |
| 样式 | Tailwind CSS + 设计 token |
| 图标 | lucide-react |
| 动效 | framer-motion |
| SDK | `@sdkwork/appstore-app-sdk`（app）/ `@sdkwork/appstore-backend-sdk`（backend） |
| 校验 | zod |
| 国际化 | i18next（zh-CN/en-US/ja-JP/ko-KR） |
| 主题 | next-themes（深色模式） |

### 9.3 目录结构（PC）

```text
apps/sdkwork-appstore-pc/src/
  bootstrap/        # 环境、IAM、路由、host 适配
  components/
    common/         # Button、LoadingSpinner、EmptyState、Skeleton
    cards/          # AppCard、AppCardLarge、StoryCard、CollectionCard
    listing/        # ScreenshotGallery、RatingStars、ReviewCard、InstallButton
    layout/         # AppShell、Header、Sidebar、Footer
    search/         # SearchBar、SearchSuggestions、SearchFilters
  hooks/            # useApi、useDebounce、useTheme、usePagination
  pages/
    HomePage.tsx              # 首页编辑流
    SearchPage.tsx            # 搜索结果
    CategoryPage.tsx          # 分类页
    CollectionPage.tsx        # 合集页
    ChartPage.tsx             # 榜单页
    ListingDetailPage.tsx     # 应用详情（13 区块）
    LibraryPage.tsx           # 我的库
    UpdatesPage.tsx           # 更新中心
    WishlistPage.tsx          # 收藏夹
    LoginPage.tsx             # 登录
    settings/                 # 设置
    publisher/                # 开发者 Console
      PublisherConsolePage.tsx
      PublisherNewAppPage.tsx
      PublisherRoutes.tsx
      AppManagementPage.tsx
      ReleaseManagementPage.tsx
      AnalyticsPage.tsx
      CompliancePage.tsx
  providers/        # 主题、鉴权、Toast、Modal
  routes/           # 路由守卫
  services/         # storeClient、driveClient、driveUpload
  state/            # appStore（zustand）
  App.tsx
  main.tsx
  index.css         # Tailwind + 设计 token
```

### 9.4 路由结构（PC）

| 路由 | 页面 | 鉴权 |
| --- | --- | --- |
| `/` | HomePage | 公开 |
| `/search` | SearchPage | 公开 |
| `/category/:categoryId` | CategoryPage | 公开 |
| `/collection/:collectionId` | CollectionPage | 公开 |
| `/charts/:chartCode` | ChartPage | 公开 |
| `/app/:listingSlug` | ListingDetailPage | 公开 |
| `/library` | LibraryPage | 登录 |
| `/updates` | UpdatesPage | 登录 |
| `/wishlist` | WishlistPage | 登录 |
| `/publisher` | PublisherConsolePage | 开发者 |
| `/publisher/apps/new` | PublisherNewAppPage | 开发者 |
| `/publisher/apps/:listingId` | AppManagementPage | 开发者 |
| `/publisher/apps/:listingId/releases` | ReleaseManagementPage | 开发者 |
| `/publisher/apps/:listingId/analytics` | AnalyticsPage | 开发者 |
| `/publisher/apps/:listingId/compliance` | CompliancePage | 开发者 |
| `/settings` | SettingsPage | 登录 |
| `/login` | LoginPage | 公开 |

### 9.5 设计 Token 系统

```css
:root {
  /* 色板 - 浅色 */
  --bg-canvas: #F5F5F7;
  --bg-surface: #FFFFFF;
  --bg-elevated: #FFFFFF;
  --text-primary: #1D1D1F;
  --text-secondary: #6E6E73;
  --text-tertiary: #8E8E93;
  --accent: #0071E3;
  --accent-hover: #0077ED;
  --success: #34C759;
  --warning: #FF9500;
  --danger: #FF3B30;
  --star: #FFCE00;
  --border: rgba(0,0,0,0.08);
  --shadow-sm: 0 1px 2px rgba(0,0,0,0.04);
  --shadow-md: 0 4px 12px rgba(0,0,0,0.08);
  --shadow-lg: 0 12px 32px rgba(0,0,0,0.12);

  /* 圆角 */
  --radius-sm: 8px;
  --radius-md: 12px;
  --radius-lg: 16px;
  --radius-xl: 20px;
  --radius-2xl: 24px;
  --radius-full: 9999px;
  --radius-icon: 22.37%; /* 连续圆角矩形 */

  /* 间距 */
  --space-1: 4px; --space-2: 8px; --space-3: 12px;
  --space-4: 16px; --space-5: 20px; --space-6: 24px;
  --space-8: 32px; --space-10: 40px; --space-12: 48px;
  --space-16: 64px;

  /* 字号 */
  --text-xs: 12px; --text-sm: 13px; --text-base: 14px;
  --text-md: 16px; --text-lg: 18px; --text-xl: 20px;
  --text-2xl: 24px; --text-3xl: 28px; --text-4xl: 32px;
  --text-5xl: 40px; --text-6xl: 48px;

  /* 断点 */
  --bp-mobile: 640px; --bp-tablet: 768px; --bp-desktop: 1024px;
  --bp-wide: 1280px; --bp-xwide: 1536px;
}

[data-theme="dark"] {
  --bg-canvas: #000000;
  --bg-surface: #1C1C1E;
  --bg-elevated: #2C2C2E;
  --text-primary: #F5F5F7;
  --text-secondary: #AEAEB2;
  --text-tertiary: #636366;
  --accent: #0A84FF;
  --accent-hover: #409CFF;
  --success: #30D158;
  --warning: #FF9F0A;
  --danger: #FF453A;
  --star: #FFD60A;
  --border: rgba(255,255,255,0.08);
}
```

### 9.6 视觉设计系统

#### 色彩

参见 PRD §6.2 色彩系统。设计 token 与 PRD 一致，深色模式全覆盖。

#### 字体

```css
font-family: -apple-system, BlinkMacSystemFont, "Segoe UI",
  "PingFang SC", "Microsoft YaHei", Roboto, sans-serif;
```

字号梯度参见 PRD §6.3。

#### 圆角与间距

参见 PRD §6.4。卡片 16/20、按钮 9999（胶囊）/12、图标 22.37%（连续圆角矩形，iOS 风）。

#### 阴影

- 卡片：`--shadow-sm`（默认）/ `--shadow-md`（hover）
- 弹层：`--shadow-lg`
- 编辑卡：大图 + 微阴影，强调内容

#### 图标

- 应用图标：连续圆角矩形（22.37%），96/60/48px 三档
- 分类入口：圆形，56px
- UI 图标：lucide-react，1.5px stroke

### 9.7 关键组件规格

#### AppCard（应用卡 - 核心组件）

```text
┌─────────────────────────────┐
│  ┌──────┐                   │
│  │ icon │  应用名            │
│  │ 60px │  副标题            │
│  └──────┘  ★ 4.8  · 免费    │
└─────────────────────────────┘
```

- 尺寸：固定宽度（PC 200px / 移动 160px）
- 图标：60×60 连续圆角
- 名称：14px/600，单行截断
- 副标题：13px/400 灰，单行截断
- 评分：12px + 星图标
- hover：阴影 + 轻微上浮

#### AppCardLarge（大图卡 - 编辑推荐）

```text
┌───────────────────────────────────┐
│                                   │
│        大图封面（16:9）             │
│                                   │
├───────────────────────────────────┤
│  ┌──────┐  应用名                  │
│  │ icon │  副标题                  │
│  │ 48px │  编辑点评                │
│  └──────┘  ★ 4.8  · 免费          │
└───────────────────────────────────┘
```

#### FeaturedBanner（Hero Banner）

```text
┌───────────────────────────────────────────────────┐
│                                                   │
│   主标题（48px/700）                                │
│   副标题（18px/400）                                │
│   [ CTA 按钮 ]                                     │
│                                                   │
│            背景大图（视差）                          │
│                                                   │
└───────────────────────────────────────────────────┘
```

- 高度：PC 360px / 移动 240px
- 背景：大图 + 渐变遮罩
- 文字：左下角对齐
- CTA：胶囊按钮

#### StoryCard（编辑故事卡）

```text
┌────────────────────────┐
│                        │
│   封面图（4:3）          │
│                        │
├────────────────────────┤
│   标题（18px/600）       │
│   副标题（13px/400）     │
└────────────────────────┘
```

#### CollectionCard（合集卡）

```text
┌────────────────────────────────┐
│  合集封面（16:9）                │
├────────────────────────────────┤
│  合集标题                        │
│  [icon] [icon] [icon]  +N       │
└────────────────────────────────┘
```

#### InstallButton（安装按钮 - 状态机）

| 状态 | 文案 | 样式 |
| --- | --- | --- |
| 未安装（免费） | 获取 | 蓝色胶囊 |
| 未安装（付费） | ¥价格 | 蓝色胶囊 |
| 安装中 | （进度环） | 蓝色胶囊 + 进度 |
| 已安装 | 打开 | 灰色胶囊 |
| 已拥有 | 打开 | 灰色胶囊 |

#### RatingStars（评分星）

- 5 星图标，支持半星
- 配合数字 + 评分人数

#### ScreenshotGallery（截图画廊）

- 横向滚动 + 设备框包裹
- 视频预览自动播放（静音）
- 点击放大 Lightbox

#### ReviewCard（评论卡）

```text
┌─────────────────────────────────────┐
│  [头像] 用户名  ★★★★★  2天前          │
│                                     │
│  评论正文                            │
│                                     │
│  👍 有用 (24)   👎   🚩 举报        │
└─────────────────────────────────────┘
```

### 9.8 详情页 13 区块（落地）

参见 PRD §4.3.1。技术实现：

| 区块 | 组件 | 数据源 |
| --- | --- | --- |
| ① 应用头部 | AppHeader | listing + localization |
| ② 评分速览 | RatingSummary | listing 缓存字段 |
| ③ 截图/视频 | ScreenshotGallery | listing_media |
| ④ 描述 | DescriptionBlock | listing_localization.full_description |
| ⑤ 更新日志 | WhatsNewBlock | release_note_localization |
| ⑥ 评分评论 | RatingsReviews | comments SDK + listing 缓存 |
| ⑦ 隐私合规 | PrivacyBlock | compliance_profile |
| ⑧ 信息表 | InfoTable | listing + release |
| ⑨ IAP 预览 | IapPreview | entitlement（commerce 同步） |
| ⑩ 相似应用 | SimilarApps | catalog 推荐接口 |
| ⑪ 开发者其他 | DeveloperApps | listing by publisher |
| ⑫ 编辑点评 | EditorialNote | listing.editorial_highlight |
| ⑬ 支持 | SupportBlock | listing URLs |

### 9.9 性能优化

| 维度 | 落地 |
| --- | --- |
| 首屏 LCP | SSR/SSG 首页骨架 + 流式加载 + CDN |
| 图片 | 懒加载 + 响应式 srcset + WebP + drive CDN |
| 代码分割 | 路由级 lazy import |
| 缓存 | react-query stale-while-revalidate |
| 骨架屏 | 所有异步加载 100% 骨架屏 |
| 虚拟列表 | 长列表虚拟滚动（react-window） |
| 预加载 | 鼠标 hover 预加载详情页 |
| Service Worker | 资源缓存 + 离线兜底（Phase 2） |

### 9.10 多端适配

| 端 | 断点 | 布局 | 导航 |
| --- | --- | --- | --- |
| PC | ≥1280 | 多栏网格 | 侧边栏 + 顶部搜索 |
| 平板 | 768–1280 | 双栏 | 顶部导航 |
| 移动 | <768 | 单栏 | 底部 Tab（发现/应用/游戏/搜索/库） |
| 桌面原生 | 同 PC | 同 PC | Tauri/Capacitor 包壳 |
| 小程序 | 同移动 | 同移动 | 受限原生能力 |

### 9.11 无障碍

| 维度 | 落地 |
| --- | --- |
| 对比度 | WCAG 2.1 AA（深色/浅色均满足） |
| 键盘 | 全量键盘导航 + 焦点环 |
| ARIA | 语义化 + ARIA label |
| 屏幕阅读器 | alt 文本 + aria-label |
| 动效 | 尊重 `prefers-reduced-motion` |

---

## 10. 智能推荐与搜索

### 10.1 推荐（Phase 2）

| 推荐场景 | 数据 | 算法 |
| --- | --- | --- |
| 首页「为你推荐」 | install_event + listing_metric | 协同过滤 + 内容相似 |
| 详情页「相似应用」 | 同分类 + 同标签 + 行为相似 | 内容相似 |
| 详情页「开发者其他」 | 同 publisher | 简单查询 |
| 搜索「猜你想找」 | 搜索历史 + 热词 | 热度 + 个性化 |
| 合集「个性化合集」 | 行为画像 | 运行时生成 |

推荐引擎 Phase 2 接入 search/recommendation 域，Phase 1 用规则兜底（热门 + 分类 + 标签）。

### 10.2 搜索

| 阶段 | 实现 |
| --- | --- |
| Phase 1 | DB `tsvector` 全文索引 + LIKE 兜底 |
| Phase 2 | 接入 sdkwork-search 域，事件驱动同步索引 |

| 能力 | 数据 |
| --- | --- |
| 关键词检索 | listing_localization + keywords |
| 搜索建议 | 热词 + 应用名前缀匹配 |
| 热搜词 | search_events 聚合 |
| 搜索历史 | 客户端 localStorage + 服务端同步 |
| 筛选 | category + pricing_model + age_rating + rating |
| 排序 | 相关度 / 热度 / 评分 / 最新 |
| 空结果 | 推荐热门 + 相似词 |

---

## 11. 验证与质量门禁

### 11.1 验证命令

| 命令 | 用途 |
| --- | --- |
| `pnpm run verify` | 前端 lint + 类型 + 单测 |
| `pnpm run sdk:check` | SDK 消费合规 |
| `cargo fmt --all --check` | Rust 格式 |
| `cargo test --workspace` | Rust 测试 |
| `node <sdkwork-specs>/tools/check-api-response-envelope.mjs --workspace .` | API 信封合规 |
| `node <sdkwork-specs>/tools/check-pagination.mjs --workspace .` | 分页合规 |
| `node <sdkwork-specs>/tools/check-app-sdk-consumer-imports.mjs --workspace .` | SDK 消费合规 |

### 11.2 质量门禁

| 维度 | 要求 |
| --- | --- |
| API 信封 | 100% `SdkWorkApiResponse` + `ProblemDetail` |
| 分页 | 100% keyset + `data.pageInfo` |
| SDK 消费 | 100% 走组合 facade |
| 命名 | operationId `appstore.<capability>.<action>`；表 `appstore_*` |
| 安全 | 0 严重漏洞；IDOR 全覆盖 |
| 测试 | 关键路径 E2E ≥ 80% |
| 文档 | PRD + TECH + 操作目录 + 表目录一致 |

---

## 12. 架构决策索引

| ADR | 主题 |
| --- | --- |
| ADR-20260612-appstore-foundation | appstore 基础架构 |
| ADR-20260628-api-response-envelope | API 响应信封 |
| ADR-20260629-native-composition-architecture | 原生组合架构 |

新增（待补）：

| 待补 ADR | 主题 |
| --- | --- |
| ADR-appstore-editorial-curation | 编辑式发现与运营编排 |
| ADR-appstore-personalization | 个性化推荐引擎接入 |
| ADR-appstore-search-federation | 搜索联邦到 search 域 |
| ADR-appstore-rollout-strategy | 灰度发布策略 |
| ADR-appstore-dark-launch | 深色模式与设计 token |

---

## 13. 风险与缓解

| 风险 | 影响 | 缓解 |
| --- | --- | --- |
| comments 域未就绪 | 评分评论缺失 | Phase 1 占位 + 缓存字段；Phase 2 集成 |
| search 域未就绪 | 搜索降级 | Phase 1 DB 全文索引兜底 |
| 商品包含多个 SKU | 用户无法确定购买规格 | 未提供规格选择前 fail closed；不得任取 SKU |
| drive 配额 | 媒体/制品受限 | 配额协商 + 冷热分层 |
| 多端壳差异 | 体验不一致 | 统一设计系统 + Phase 3 原生壳 |
| 个性化算法 | 推荐质量 | Phase 1 规则兜底 + Phase 2 接入推荐域 |

---

## 14. 实现状态与下一步

| 工作项 | 当前状态 | 下一步 |
| --- | --- | --- |
| 数据库 schema | 折叠权威基线 `database/ddl/baseline/postgres/0001_appstore_baseline.sql`（66 表，已折叠 0002/0005）；增量迁移 0003（+3）/0004（+5）；运行时合计 74 表，drift-check 对账通过 | 上线后按 `database/migrations/{engine}/` 追加增量迁移 |
| 服务鉴权 | listing/release/compliance 写操作 scope + publisher 成员/属主三重校验；admin 端点强制 `appstore.listings.admin`；申诉仅限被审 publisher | 无 |
| 下载/发布链路 | 制品 Verified 流程 + 发布前置校验 + 付费下载强制 grant + 原子消费（防双花）；check_update 按 semver 排序且灰度真实生效（百分比分桶/region/paused） | 无 |
| 网关安全 | `SecurityPolicy::production()` + 限流 + 幂等 store + 请求超时 30s + HSTS | 多副本部署时换共享 Redis store |
| 分页 | 全仓 `page_size` clamp(1,200)、ids 上限 100、keyset 游标与 ORDER BY 对齐、LIKE 转义 + ESCAPE | 无 |
| 后端 95+ 路由 | 服务层已实现，网关已接线 | OpenAPI/SDK 再生成校验 |
| PC/H5 详情页 | 13 区块骨架 + 部分真实数据 | 全量区块 + 视觉对齐 |
| PC/H5 首页 | Hero + 分类 + 榜单 | 编辑流 + 个性化数据 |
| 发布者 Console | 骨架 | 包归属收敛 + 完整向导 |
| 审核中心 | 后端就绪（含申诉回滚） | Backend Admin UI |
| 视觉系统 | 设计 token 草案 | 组件库 + 深色模式落地 |
| 搜索联邦 | DB 兜底已实现 | Phase 2 接入 search 域 |
| 推荐 | 规则引擎已实现 | Phase 2 深度学习推荐 |

详见 [crates/IMPLEMENTATION_TODO.md](../../../crates/IMPLEMENTATION_TODO.md)。
