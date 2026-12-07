# App Store 运营后台生产化回归（2026-12）

## 背景与目标

运营后台（backend-admin）需要支撑日常商业化运营：应用上架 / 下架、审核处理、下载、更新（灰度与版本下架）、运营分析，并保证每一次状态变更可追溯。本次回归以「上架 → 审核 → 发布 / 灰度 → 商店可见性 → 下载授权 → 更新检查 → 下架 / 恢复」为主线，逐段核对能力，并补齐缺口。

## 回归前差距（按主线）

| 环节 | 回归前状态 | 结论 |
| --- | --- | --- |
| 上架 / 下架 | 只有 `listings.admin.visibility.update`（visible/hidden），`listing_status` 的 `suspended` / `delisted` 无任何入口 | 无法合规下架 |
| 审批 | moderation queue / review / decision / appeal 齐全，决策会投影到 listing 并发布 release | 可用 |
| 发布 | 发布由审核通过触发；运营侧无独立发布写操作 | 设计上保留（发布应经审核） |
| 版本下架 | `appstore.releases.retire` 仅 app-api（发布者 scope），运营持有 `appstore.listings.admin` 无法调用 | 运营无法下架单个版本 |
| 更新 / 灰度 | `appstore.releases.rollout.update` 同样仅发布者 scope；运营无法调整灰度或紧急停量 | 运营无法控制分发 |
| 下载 | 可签发管理员一次性下载授权（`downloadGrants.create`），但无授权台账、无吊销 | 泄露链接无法止血，无法审计 |
| 审计 | 状态列（`listing_status`、`retired_at`、`delisted_at`、`grant_status`）记录结果，但不记录操作人与原因；`moderation_decision` 只覆盖审核决策 | 不满足可追溯要求 |
| 契约 / 实现一致性 | `listings visibility` 契约声明 `reason`，HTTP 层丢弃（无落库位置） | 契约与实现不一致 |

## 本次补齐

### 后端契约（`sdkwork-appstore-backend-api`）

| 操作 | 方法 / 路径 | 权限 | 说明 |
| --- | --- | --- | --- |
| `appstore.listings.admin.status.update` | PATCH `/backend/v3/api/listings/{listingId}/status` | `appstore.listings.admin` | 恢复上架 / 暂停 / 下架；草稿不可由运营直接发布（发布仍归审核） |
| `appstore.releases.admin.retire` | POST `/backend/v3/api/releases/{releaseId}/retire` | `appstore.listings.admin` | 下架单个已发布版本，不影响 listing 其他版本 |
| `appstore.releases.admin.rollout.update` | PUT `/backend/v3/api/releases/{releaseId}/rollout` | `appstore.listings.admin` | 灰度比例、暂停、恢复、全量；与发布者操作共用同一状态机 |
| `appstore.downloadGrants.admin.list` | GET `/backend/v3/api/download_grants` | `appstore.listings.admin.read` | 下载授权台账（不返回下载 URL） |
| `appstore.downloadGrants.admin.revoke` | POST `/backend/v3/api/download_grants/{grantId}/revoke` | `appstore.listings.admin` | 吊销授权，立即止血泄露链接 |

`appstore.releases.retrieve` 的运营读现在附带 `rollout`，运营台可看到当前灰度状态后再调整。

### 审计台账（新表，additive）

`appstore_operator_action`（migration `0012_operator_action_audit`）：`action_code`、`target_type` / `target_id`、`actor_id`、`reason_code` / `reason_detail`、`payload_snapshot_json`、`trace_id` / `request_id`、`occurred_at`。只追加，不更新不删除；不声明外键，避免目标删除导致审计行消失。

三条写路径（listing 状态、release 退役、grant 吊销）与台账行在**同一事务**内提交；重复操作是幂等成功并且**不追加**第二行。暂停灰度同样要求原因。

### 运营台（`@sdkwork/appstore-pc-admin-operations`）

| 路由 | 内容 |
| --- | --- |
| `/admin/releases` | 发布清单：状态 / 关键词筛选、游标分页 |
| `/admin/releases/:releaseId` | 版本详情：安装包清单 + 代下载（服务端签发 5 分钟链接）、下架版本、调整灰度 |
| `/admin/downloads` | 下载授权台账：状态 / listing / release 筛选、吊销 |

同时在 `admin-listings` 详情页新增「下架 / 暂停 / 恢复」入口，复用同一后端操作并要求填写原因。

### cloudrouter 应用中心

- `agent.app.config.json` 的 `backend.accessTokenPermissionScope` 补齐 `appstore.*` 运营 scope；此前应用中心的 7 个 appstore 面板即使可见也必然 403。
- `etc/topology/*.env` 与 `etc/client-env.materialization.json` 增加 `VITE_SDKWORK_APPSTORE_BACKEND_API_BASE_URL`；此前 appstore backend 调用会回落到 cloudrouter 自己的 backend 网关。
- 新增两个 App Center 面板并接入菜单、路由与中英双语（cloudrouter 侧）：
  - 发布与版本 `/admin/applications/releases`：全部管理态版本、安装包与运营代下载、版本下架、灰度调整/暂停/恢复；
  - 下载授权 `/admin/applications/download-grants`：授权台账（状态/上架项筛选）与吊销。

## 验证证据

```powershell
cargo test -p sdkwork-appstore-repository-sqlx --test backend_admin_operator_lifecycle   # 7 passed
cargo test -p sdkwork-api-appstore-standalone-gateway --test gateway_manifest_parity      # 1 passed
pnpm typecheck                                                                            # PC + H5 green
pnpm --filter sdkwork-appstore-pc test                                                    # 226+ passed
node ../sdkwork-specs/tools/check-api-operation-patterns.mjs --workspace .                 # passed
node ../sdkwork-specs/tools/check-api-response-envelope.mjs --workspace .                  # passed
node ../sdkwork-specs/tools/check-pagination.mjs --workspace .                             # passed
node ../sdkwork-specs/tools/check-app-sdk-consumer-imports.mjs --workspace .                # passed
node ../sdkwork-specs/tools/check-application-layering.mjs --root .                        # passed
node tools/verify-appstore-design.mjs                                                     # passed
```

## 未完成 / 需后续决策

| 项 | 状态 | 说明 |
| --- | --- | --- |
| 上架 `visibility.update` 的 `reason` | 契约保留、未落库 | 改由 `status.update` 承载原因并落审计台账；`visibility` 的 reason 建议后续从契约移除或复用台账 |
| 批量操作（批量下架 / 批量通过） | 未实现 | 需要后端批量端点，避免前端 N 次调用 |
| 审核 SLA / 优先级展示与「分配给我」筛选 | 未实现 | 数据模型已有 `priority` / `sla_due_at`，后端 queue 未暴露筛选 |
| 审计台账查询 API 与页面 | 未实现 | 台账已写入；查询端点与 `governance` 分组页面是下一步 |
| `pnpm-workspace.yaml` 与 workspace 注册表漂移 | 无法在本仓修复 | 注册表要求声明 `../sdkwork-account/.../sdkwork-account-pc-admin-*`，但这些包依赖本仓 workspace 未声明的兄弟包，声明后 `pnpm install` 直接失败；需上游注册表修正 |
| 仓库既有 `cargo fmt --check` 失败 | 已识别 | `standalone-gateway`、`catalog-service`、`service-host` 存在与本次改动无关的既有格式差异 |
