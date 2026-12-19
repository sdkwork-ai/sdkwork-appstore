use chrono::Utc;
use uuid::Uuid;

use crate::context::AppstoreRequestContext;
use crate::domain::commands::{
    AdminRetireReleaseRequest, AdminUpdateRolloutRequest, AttachArtifactRequest,
    AutomationSubmissionCreateRequest, CheckUpdateRequest, ConsumeDownloadGrantRequest,
    CreateAdminDownloadGrantRequest, CreateDownloadGrantRequest, CreateReleaseRequest,
    ListDownloadGrantsRequest, ListReleaseArtifactsRequest, ListReleasesRequest,
    ResolveDownloadRequest, RetireReleaseRequest, RetrievePublicReleaseRequest,
    RetrieveReleaseRequest, RevokeDownloadGrantRequest, UpdateReleaseRequest, UpdateRolloutRequest,
    UpsertReleaseNotesRequest,
};
use crate::domain::models::{
    ArtifactId, ArtifactStatus, ChannelStatus, DownloadGrant, DownloadGrantId, GrantReason,
    GrantStatus, Release, ReleaseArtifact, ReleaseId, ReleaseNoteLocalization, ReleaseRollout,
    ReleaseStatus, RolloutStatus, RolloutStrategy, SignatureSnapshot,
};
use crate::domain::results::{
    AdminDownloadDelivery, AdminDownloadGrantResult, AttachArtifactResult,
    AutomationSubmissionResult, CheckUpdateResult, ConsumeDownloadGrantResult,
    CreateDownloadGrantResult, CreateReleaseResult, ListDownloadGrantsResult,
    ListReleaseArtifactsResult, ListReleasesResult, ResolveDownloadResult, RetireReleaseResult,
    RetrievePublicReleaseResult, RetrieveReleaseResult, RevokeDownloadGrantResult,
    UpdateReleaseResult, UpdateRolloutResult, UpsertReleaseNotesResult,
};
use crate::error::{AppstoreServiceError, AppstoreServiceResult};
use crate::ports::repository::{DownloadGrantFilter, ReleaseListFilter, ReleaseRepositoryPort};
use sdkwork_appstore_authorization::operator_action::{
    action_code, target_type, OperatorAction, OperatorActionDraft,
};

/// True when an operator-supplied text field carries no content.
fn blank(value: &Option<String>) -> bool {
    value
        .as_deref()
        .map(str::trim)
        .map(str::is_empty)
        .unwrap_or(true)
}

#[async_trait::async_trait]
pub trait ReleaseOperations {
    async fn create_release(
        &self,
        context: &AppstoreRequestContext,
        request: CreateReleaseRequest,
    ) -> AppstoreServiceResult<CreateReleaseResult>;

    async fn retrieve_release(
        &self,
        context: &AppstoreRequestContext,
        request: RetrieveReleaseRequest,
    ) -> AppstoreServiceResult<RetrieveReleaseResult>;

    /// Operator inventory read: every management state of the tenant, gated by
    /// the backend-admin read scope instead of publisher membership.
    async fn list_releases(
        &self,
        context: &AppstoreRequestContext,
        request: ListReleasesRequest,
    ) -> AppstoreServiceResult<ListReleasesResult>;

    /// Operator release detail read (same operator scope as [`Self::list_releases`]).
    async fn retrieve_release_for_admin(
        &self,
        context: &AppstoreRequestContext,
        request: RetrieveReleaseRequest,
    ) -> AppstoreServiceResult<RetrieveReleaseResult>;

    /// Operator artifact inventory of one release.
    async fn list_release_artifacts(
        &self,
        context: &AppstoreRequestContext,
        request: ListReleaseArtifactsRequest,
    ) -> AppstoreServiceResult<ListReleaseArtifactsResult>;

    /// Mints a one-time, short-lived admin download grant and resolves the
    /// server-issued installer URL in the same operation.
    async fn create_admin_download_grant(
        &self,
        context: &AppstoreRequestContext,
        request: CreateAdminDownloadGrantRequest,
    ) -> AppstoreServiceResult<AdminDownloadGrantResult>;

    async fn update_release(
        &self,
        context: &AppstoreRequestContext,
        request: UpdateReleaseRequest,
    ) -> AppstoreServiceResult<UpdateReleaseResult>;

    async fn upsert_release_notes(
        &self,
        context: &AppstoreRequestContext,
        request: UpsertReleaseNotesRequest,
    ) -> AppstoreServiceResult<UpsertReleaseNotesResult>;

    async fn attach_artifact(
        &self,
        context: &AppstoreRequestContext,
        request: AttachArtifactRequest,
    ) -> AppstoreServiceResult<AttachArtifactResult>;

    async fn update_rollout(
        &self,
        context: &AppstoreRequestContext,
        request: UpdateRolloutRequest,
    ) -> AppstoreServiceResult<UpdateRolloutResult>;

    async fn retire_release(
        &self,
        context: &AppstoreRequestContext,
        request: RetireReleaseRequest,
    ) -> AppstoreServiceResult<RetireReleaseResult>;

    /// Operator takedown of one published version.
    ///
    /// Retiring is the version-level half of "下架": the listing stays published
    /// but this version stops being offered by update resolution.
    async fn admin_retire_release(
        &self,
        context: &AppstoreRequestContext,
        request: AdminRetireReleaseRequest,
    ) -> AppstoreServiceResult<RetireReleaseResult>;

    /// Operator rollout control for a published release.
    async fn admin_update_rollout(
        &self,
        context: &AppstoreRequestContext,
        request: AdminUpdateRolloutRequest,
    ) -> AppstoreServiceResult<UpdateRolloutResult>;

    /// Operator download-grant inventory, newest first.
    async fn list_download_grants(
        &self,
        context: &AppstoreRequestContext,
        request: ListDownloadGrantsRequest,
    ) -> AppstoreServiceResult<ListDownloadGrantsResult>;

    /// Operator revocation of one download grant.
    async fn revoke_download_grant(
        &self,
        context: &AppstoreRequestContext,
        request: RevokeDownloadGrantRequest,
    ) -> AppstoreServiceResult<RevokeDownloadGrantResult>;

    async fn check_update(
        &self,
        context: &AppstoreRequestContext,
        request: CheckUpdateRequest,
    ) -> AppstoreServiceResult<CheckUpdateResult>;

    async fn resolve_download(
        &self,
        context: &AppstoreRequestContext,
        request: ResolveDownloadRequest,
    ) -> AppstoreServiceResult<ResolveDownloadResult>;

    async fn retrieve_public_release(
        &self,
        context: &AppstoreRequestContext,
        request: RetrievePublicReleaseRequest,
    ) -> AppstoreServiceResult<RetrievePublicReleaseResult>;

    async fn create_download_grant(
        &self,
        context: &AppstoreRequestContext,
        request: CreateDownloadGrantRequest,
    ) -> AppstoreServiceResult<CreateDownloadGrantResult>;

    async fn consume_download_grant(
        &self,
        context: &AppstoreRequestContext,
        request: ConsumeDownloadGrantRequest,
    ) -> AppstoreServiceResult<ConsumeDownloadGrantResult>;

    async fn create_automation_submission(
        &self,
        context: &AppstoreRequestContext,
        request: AutomationSubmissionCreateRequest,
    ) -> AppstoreServiceResult<AutomationSubmissionResult>;
}

/// Backend-admin reads require the operator read scope; the admin download
/// action requires the operator action scope.
const ADMIN_READ_SCOPE: &str = "appstore.listings.admin.read";
const ADMIN_ACTION_SCOPE: &str = "appstore.listings.admin";

/// One admin download grant and its presigned URL share this window: long
/// enough for a console click-through, short enough that a captured URL is
/// useless afterwards.
const ADMIN_DOWNLOAD_TTL_SECONDS: i64 = 300;

/// Default and ceiling for operator inventory pages.
const DEFAULT_PAGE_SIZE: i32 = 20;
const MAX_PAGE_SIZE: i32 = 200;

#[derive(Clone)]
pub struct ReleaseService<R> {
    repository: R,
    provider: Option<std::sync::Arc<dyn crate::ports::provider::ReleaseProviderPort>>,
}

impl<R: std::fmt::Debug> std::fmt::Debug for ReleaseService<R> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReleaseService")
            .field("repository", &self.repository)
            .field("provider", &self.provider.is_some())
            .finish()
    }
}

impl<R> ReleaseService<R> {
    pub fn new(repository: R) -> Self {
        Self {
            repository,
            provider: None,
        }
    }

    pub fn with_provider(
        mut self,
        provider: std::sync::Arc<dyn crate::ports::provider::ReleaseProviderPort>,
    ) -> Self {
        self.provider = Some(provider);
        self
    }

    fn generate_release_no() -> String {
        format!(
            "REL-{}",
            Uuid::new_v4()
                .to_string()
                .split('-')
                .next()
                .unwrap_or_default()
        )
    }

    fn generate_artifact_no() -> String {
        format!(
            "ART-{}",
            Uuid::new_v4()
                .to_string()
                .split('-')
                .next()
                .unwrap_or_default()
        )
    }

    fn generate_grant_no() -> String {
        format!(
            "DLG-{}",
            Uuid::new_v4()
                .to_string()
                .split('-')
                .next()
                .unwrap_or_default()
        )
    }

    fn require_scope(
        context: &AppstoreRequestContext,
        required: &str,
    ) -> AppstoreServiceResult<()> {
        if sdkwork_appstore_authorization::scope_granted(&context.permission_scopes, required) {
            Ok(())
        } else {
            Err(AppstoreServiceError::PermissionDenied(
                sdkwork_appstore_authorization::missing_scope_message(required),
            ))
        }
    }

    fn require_user_id(context: &AppstoreRequestContext) -> AppstoreServiceResult<String> {
        let user_id = context.user_id.as_deref().unwrap_or("").trim();
        if user_id.is_empty() || user_id == "system" {
            return Err(AppstoreServiceError::PermissionDenied(
                "Authenticated user is required".to_string(),
            ));
        }
        Ok(user_id.to_string())
    }
}

impl<R> ReleaseService<R>
where
    R: ReleaseRepositoryPort,
{
    fn ensure_release_organization(
        context: &AppstoreRequestContext,
        release: &Release,
    ) -> AppstoreServiceResult<()> {
        if release.organization_id == context.organization_id.as_deref().unwrap_or("0") {
            Ok(())
        } else {
            Err(AppstoreServiceError::NotFound(format!(
                "Release not found: {}",
                release.id.as_str()
            )))
        }
    }

    /// Numeric sort key for semver-style version codes (e.g. `1.20.5`).
    /// Segments beyond the first four are ignored; non-numeric segments
    /// fall back to zero so ordering stays total and deterministic.
    fn version_sort_key(code: &str) -> u64 {
        let mut key: u64 = 0;
        let mut segments = 0u32;
        for part in code.split('.') {
            let number = part.parse::<u64>().unwrap_or(0).min(999_999);
            key = key * 1_000_000 + number;
            segments += 1;
            if segments >= 4 {
                break;
            }
        }
        key
    }

    /// Whether the release rollout grants an update to this client.
    async fn rollout_grants_update(
        &self,
        context: &AppstoreRequestContext,
        release: &Release,
        request: &CheckUpdateRequest,
    ) -> AppstoreServiceResult<bool> {
        let Some(rollout) = self
            .repository
            .find_rollout_by_release(context, &release.id)
            .await?
        else {
            return Ok(true);
        };

        match rollout.rollout_status {
            RolloutStatus::Paused | RolloutStatus::Cancelled => return Ok(false),
            RolloutStatus::Completed => return Ok(true),
            RolloutStatus::Pending | RolloutStatus::InProgress => {}
        }

        // Region filter first: even a Full/100% rollout must honour the
        // configured region targeting, otherwise the filter silently drops.
        if !rollout.region_filter.is_empty() {
            let region = request.region_code.as_deref().unwrap_or("");
            if !rollout.region_filter.iter().any(|r| r == region) {
                return Ok(false);
            }
        }

        if rollout.rollout_strategy == RolloutStrategy::Full {
            return Ok(true);
        }
        if rollout.target_percentage >= 100 {
            return Ok(true);
        }
        if rollout.target_percentage <= 0 {
            return Ok(false);
        }

        // Deterministic percentage bucketing keyed on the client device.
        // Uses SHA-256, which is stable across process restarts and cluster
        // nodes; the standard DefaultHasher is randomly seeded per process
        // and would reshuffle buckets on every restart and disagree between
        // nodes, flapping a device in and out of the rollout.
        let bucket_input = request
            .device_id
            .as_deref()
            .or(Some(request.architecture.as_deref().unwrap_or("")))
            .unwrap_or_default();
        let mut material = Vec::with_capacity(release.id.as_str().len() + 1 + bucket_input.len());
        material.extend_from_slice(release.id.as_str().as_bytes());
        material.push(0);
        material.extend_from_slice(bucket_input.as_bytes());
        let digest = sdkwork_utils_rust::crypto::sha256_digest(&material);
        let bucket =
            (u64::from_be_bytes(digest[..8].try_into().expect("sha256 digest is 32 bytes")) % 100)
                as i32;
        Ok(bucket < rollout.target_percentage)
    }

    /// Finds the download artifact for a release/platform, preferring the
    /// exact architecture and falling back to a universal artifact.
    async fn resolve_update_artifact(
        &self,
        context: &AppstoreRequestContext,
        release: &Release,
        request: &CheckUpdateRequest,
    ) -> AppstoreServiceResult<String> {
        let architecture = request.architecture.as_deref().unwrap_or("any");
        let exact = self
            .repository
            .find_artifact_by_composite(
                context,
                &release.id,
                &request.platform,
                architecture,
                "any",
            )
            .await?;
        if let Some(artifact) = exact {
            return Ok(artifact.id.as_str().to_string());
        }
        let universal = self
            .repository
            .find_artifact_by_composite(context, &release.id, &request.platform, "any", "any")
            .await?;
        Ok(universal
            .map(|artifact| artifact.id.as_str().to_string())
            .unwrap_or_default())
    }

    /// Trims an optional filter, mapping a blank value to "no filter".
    fn normalize_filter(value: Option<String>) -> Option<String> {
        value.and_then(|raw| {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        })
    }

    fn normalize_page_size(value: Option<i32>) -> i32 {
        value.unwrap_or(DEFAULT_PAGE_SIZE).clamp(1, MAX_PAGE_SIZE)
    }

    /// Requires the caller to own the listing's publisher or hold an admin scope.
    async fn ensure_listing_publisher_access(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &str,
    ) -> AppstoreServiceResult<String> {
        if Self::require_scope(context, "appstore.listings.admin").is_ok() {
            let listing_org = self
                .repository
                .find_listing_organization_id(context, listing_id)
                .await?
                .ok_or_else(|| {
                    AppstoreServiceError::NotFound(format!("Listing not found: {}", listing_id))
                })?;
            let request_org = context.organization_id.as_deref().ok_or_else(|| {
                AppstoreServiceError::PermissionDenied(
                    "An organization-scoped admin is required".to_string(),
                )
            })?;
            if request_org != listing_org {
                return Err(AppstoreServiceError::NotFound(format!(
                    "Listing not found: {}",
                    listing_id
                )));
            }
            return Ok(String::new());
        }
        let user_id = Self::require_user_id(context)?;
        let publisher_id = self
            .repository
            .find_listing_publisher_id(context, listing_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Listing not found: {}", listing_id))
            })?;
        let role = self
            .repository
            .find_publisher_member_role(context, &publisher_id, &user_id)
            .await?;
        if role.is_none() {
            return Err(AppstoreServiceError::PermissionDenied(
                "Publisher membership is required".to_string(),
            ));
        }
        Ok(publisher_id)
    }
}

#[async_trait::async_trait]
impl<R> ReleaseOperations for ReleaseService<R>
where
    R: ReleaseRepositoryPort,
{
    async fn create_release(
        &self,
        context: &AppstoreRequestContext,
        request: CreateReleaseRequest,
    ) -> AppstoreServiceResult<CreateReleaseResult> {
        Self::require_scope(context, "appstore.listings.write")?;
        self.ensure_listing_publisher_access(context, &request.listing_id)
            .await?;
        if request.version_name.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "Version name is required".to_string(),
            ));
        }
        if request.version_code.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "Version code is required".to_string(),
            ));
        }

        let channel = self
            .repository
            .find_channel_by_code(context, &request.channel_code)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!(
                    "Release channel not found: {}",
                    request.channel_code
                ))
            })?;

        if channel.channel_status != ChannelStatus::Active {
            return Err(AppstoreServiceError::InvalidState(
                "Release channel is not active".to_string(),
            ));
        }

        let listing_id = &request.listing_id;

        let existing = self
            .repository
            .find_latest_release_by_channel_code(context, listing_id, &request.channel_code)
            .await?;

        if let Some(ref release) = existing {
            if release.version_code == request.version_code {
                return Err(AppstoreServiceError::AlreadyExists(
                    "Release with this version code already exists for this channel".to_string(),
                ));
            }
        }

        let now = Utc::now();
        let release_id = ReleaseId::new(Uuid::new_v4().to_string());
        let release_no = Self::generate_release_no();

        let organization_id = context.organization_id.clone().unwrap_or_default();

        let release = Release {
            id: release_id,
            tenant_id: context.tenant_id.clone(),
            organization_id,
            listing_id: listing_id.clone(),
            release_no,
            channel_id: channel.id.clone(),
            version_name: request.version_name,
            version_code: request.version_code,
            build_number: request.build_number,
            release_status: ReleaseStatus::Draft,
            minimum_os_version: request.minimum_os_version,
            release_notes_default_locale: None,
            manifest_snapshot: serde_json::Value::Object(serde_json::Map::new()),
            submitted_at: None,
            approved_at: None,
            published_at: None,
            retired_at: None,
            version: 1,
            created_at: now,
            updated_at: now,
        };

        self.repository.insert_release(context, &release).await?;

        Ok(CreateReleaseResult::created(
            "appstore.releases.create",
            release,
        ))
    }

    async fn retrieve_release(
        &self,
        context: &AppstoreRequestContext,
        request: RetrieveReleaseRequest,
    ) -> AppstoreServiceResult<RetrieveReleaseResult> {
        let release_id = ReleaseId::new(&request.release_id);

        let release = self
            .repository
            .find_release_by_id(context, &release_id)
            .await?;

        match release {
            Some(release) => {
                // Same read policy as the release-list route: the owning
                // publisher (or an admin) sees every management state, any
                // other tenant caller sees published releases only. A hidden
                // release answers not-found rather than forbidden so its
                // existence does not leak.
                //
                // Published releases are public, so the (two-query) publisher
                // membership probe only runs for management states.
                let visible = release.release_status.is_visible_to_caller(false)
                    || match self
                        .ensure_listing_publisher_access(context, &release.listing_id)
                        .await
                    {
                        Ok(_) => true,
                        Err(AppstoreServiceError::PermissionDenied(_))
                        | Err(AppstoreServiceError::NotFound(_)) => false,
                        Err(error) => return Err(error),
                    };
                if !visible {
                    return Ok(RetrieveReleaseResult::not_found(
                        "appstore.releases.retrieve",
                    ));
                }
                Ok(RetrieveReleaseResult::found(
                    "appstore.releases.retrieve",
                    release,
                ))
            }
            None => Ok(RetrieveReleaseResult::not_found(
                "appstore.releases.retrieve",
            )),
        }
    }

    async fn list_releases(
        &self,
        context: &AppstoreRequestContext,
        request: ListReleasesRequest,
    ) -> AppstoreServiceResult<ListReleasesResult> {
        Self::require_scope(context, ADMIN_READ_SCOPE)?;

        let release_status = Self::normalize_filter(request.release_status);
        if let Some(ref status) = release_status {
            if ReleaseStatus::from_str(status).is_none() {
                return Err(AppstoreServiceError::ValidationFailed(format!(
                    "Invalid release status: {status}"
                )));
            }
        }

        let filter = ReleaseListFilter {
            q: Self::normalize_filter(request.q),
            release_status,
            platform: Self::normalize_filter(request.platform),
            channel_id: Self::normalize_filter(request.channel_id),
            listing_id: Self::normalize_filter(request.listing_id),
        };
        let cursor = Self::normalize_filter(request.cursor);
        let limit = Self::normalize_page_size(request.page_size);

        let mut releases = self
            .repository
            .find_releases_filtered(context, &filter, cursor.as_deref(), limit + 1)
            .await?;

        let has_more = releases.len() > limit as usize;
        releases.truncate(limit as usize);
        let next_cursor = if has_more {
            releases
                .last()
                .map(|release| release.id.as_str().to_string())
        } else {
            None
        };

        Ok(ListReleasesResult::new(
            "appstore.releases.list",
            releases,
            next_cursor,
            has_more,
        ))
    }

    async fn retrieve_release_for_admin(
        &self,
        context: &AppstoreRequestContext,
        request: RetrieveReleaseRequest,
    ) -> AppstoreServiceResult<RetrieveReleaseResult> {
        Self::require_scope(context, ADMIN_READ_SCOPE)?;

        let release = self
            .repository
            .find_release_by_id(context, &ReleaseId::new(&request.release_id))
            .await?;

        Ok(match release {
            Some(release) => {
                if release.organization_id != context.organization_id.as_deref().unwrap_or("0") {
                    return Ok(RetrieveReleaseResult::not_found(
                        "appstore.releases.retrieve",
                    ));
                }
                // Delivery controls belong to the operator surface, so the
                // rollout travels with the operator detail read only.
                let rollout = self
                    .repository
                    .find_rollout_by_release(context, &release.id)
                    .await?;
                RetrieveReleaseResult::found_with_rollout(
                    "appstore.releases.retrieve",
                    release,
                    rollout,
                )
            }
            None => RetrieveReleaseResult::not_found("appstore.releases.retrieve"),
        })
    }

    async fn list_release_artifacts(
        &self,
        context: &AppstoreRequestContext,
        request: ListReleaseArtifactsRequest,
    ) -> AppstoreServiceResult<ListReleaseArtifactsResult> {
        Self::require_scope(context, ADMIN_READ_SCOPE)?;

        let release_id = ReleaseId::new(request.release_id.trim());
        if release_id.as_str().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "release_id is required".to_string(),
            ));
        }

        // A missing release answers not-found rather than an empty artifact
        // list, so an unknown identifier cannot look like a packaging state.
        let release = self
            .repository
            .find_release_by_id(context, &release_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!(
                    "Release not found: {}",
                    release_id.as_str()
                ))
            })?;
        if release.organization_id != context.organization_id.as_deref().unwrap_or("0") {
            return Err(AppstoreServiceError::NotFound(format!(
                "Release not found: {}",
                release_id.as_str()
            )));
        }

        let cursor = Self::normalize_filter(request.cursor);
        let limit = Self::normalize_page_size(request.page_size);

        let mut artifacts = self
            .repository
            .find_artifacts_by_release_page(context, &release_id, cursor.as_deref(), limit + 1)
            .await?;

        let has_more = artifacts.len() > limit as usize;
        artifacts.truncate(limit as usize);
        let next_cursor = if has_more {
            artifacts
                .last()
                .map(|artifact| artifact.id.as_str().to_string())
        } else {
            None
        };

        Ok(ListReleaseArtifactsResult::new(
            "appstore.releases.artifacts.list",
            artifacts,
            next_cursor,
            has_more,
        ))
    }

    async fn create_admin_download_grant(
        &self,
        context: &AppstoreRequestContext,
        request: CreateAdminDownloadGrantRequest,
    ) -> AppstoreServiceResult<AdminDownloadGrantResult> {
        Self::require_scope(context, ADMIN_ACTION_SCOPE)?;
        let user_id = Self::require_user_id(context)?;

        let artifact_id = ArtifactId::new(request.artifact_id.trim());
        if artifact_id.as_str().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "artifact_id is required".to_string(),
            ));
        }

        let artifact = self
            .repository
            .find_artifact_by_id(context, &artifact_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!(
                    "Artifact not found: {}",
                    artifact_id.as_str()
                ))
            })?;

        let release = self
            .repository
            .find_release_by_id(context, &artifact.release_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!(
                    "Release not found: {}",
                    artifact.release_id.as_str()
                ))
            })?;

        Self::ensure_release_organization(context, &release)?;

        if artifact.artifact_status != ArtifactStatus::Verified {
            return Err(AppstoreServiceError::InvalidState(
                "Artifact is not verified".to_string(),
            ));
        }

        // Same rule as the app-api grant path: only a published release can be
        // downloaded. An operator inventory read sees draft packaging, but a
        // download URL is issued for shippable releases only.
        if !release.is_published() {
            return Err(AppstoreServiceError::InvalidState(
                "Can only download published releases".to_string(),
            ));
        }

        // Resolve the signed URL before writing the grant: a deployment without
        // a storage adapter must fail without leaving an unusable grant row.
        let provider = self.provider.as_ref().ok_or_else(|| {
            AppstoreServiceError::Internal(
                "Artifact storage provider is not configured".to_string(),
            )
        })?;
        let download_url = provider
            .generate_download_url(
                &context.tenant_id,
                &artifact.drive_node_id,
                ADMIN_DOWNLOAD_TTL_SECONDS,
            )
            .await
            .map_err(AppstoreServiceError::Internal)?;
        let now = Utc::now();
        let expires_at = now + chrono::Duration::seconds(ADMIN_DOWNLOAD_TTL_SECONDS);

        let grant = DownloadGrant {
            id: DownloadGrantId::new(Uuid::new_v4().to_string()),
            tenant_id: context.tenant_id.clone(),
            organization_id: context.organization_id.clone().unwrap_or_default(),
            grant_no: Self::generate_grant_no(),
            listing_id: release.listing_id.clone(),
            release_id: release.id.clone(),
            artifact_id: artifact.id.clone(),
            user_id: Some(user_id.clone()),
            grant_status: GrantStatus::Active,
            grant_reason: GrantReason::Admin,
            expires_at,
            consumed_at: None,
            download_count: 0,
            max_download_count: 1,
            created_at: now,
            updated_at: now,
        };

        self.repository.insert_grant(context, &grant).await?;

        // The URL is issued by consuming the single-use grant in the same
        // operation, so the audit row and the download cannot drift apart.
        let consumed = self
            .repository
            .consume_grant_atomically(context, &grant.id, &user_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::Internal(
                    "Admin download grant could not be consumed".to_string(),
                )
            })?;

        // Audit trail: identifiers only — never the signed URL or its query.
        tracing::info!(
            tenant_id = %context.tenant_id,
            organization_id = %consumed.organization_id,
            user_id = %user_id,
            grant_id = consumed.id.as_str(),
            release_id = consumed.release_id.as_str(),
            artifact_id = consumed.artifact_id.as_str(),
            expires_at = %expires_at.to_rfc3339(),
            "backend-admin client download grant issued"
        );

        let delivery = AdminDownloadDelivery {
            download_url,
            download_url_expires_at: expires_at.to_rfc3339(),
            platform: artifact.platform.clone(),
            architecture: artifact.architecture.clone(),
            package_format: artifact.package_format.clone(),
            file_size_bytes: artifact.file_size_bytes.clone(),
            checksum_sha256: artifact.checksum_sha256.clone(),
        };

        Ok(AdminDownloadGrantResult::issued(
            "appstore.downloadGrants.create",
            consumed,
            delivery,
        ))
    }

    async fn update_release(
        &self,
        context: &AppstoreRequestContext,
        request: UpdateReleaseRequest,
    ) -> AppstoreServiceResult<UpdateReleaseResult> {
        Self::require_scope(context, "appstore.listings.write")?;
        let release_id = ReleaseId::new(&request.release_id);

        let mut release = self
            .repository
            .find_release_by_id(context, &release_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Release not found: {}", request.release_id))
            })?;
        self.ensure_listing_publisher_access(context, &release.listing_id)
            .await?;

        if release.is_retired() {
            return Err(AppstoreServiceError::InvalidState(
                "Cannot update a retired release".to_string(),
            ));
        }

        let mut updated_fields = Vec::new();

        if let Some(minimum_os_version) = request.minimum_os_version {
            release.minimum_os_version = Some(minimum_os_version);
            updated_fields.push("minimum_os_version".to_string());
        }

        if let Some(status_str) = request.release_status {
            let target_status = ReleaseStatus::from_str(&status_str).ok_or_else(|| {
                AppstoreServiceError::ValidationFailed(format!(
                    "Invalid release status: {}",
                    status_str
                ))
            })?;

            if !release.can_transition_to(&target_status) {
                return Err(AppstoreServiceError::InvalidState(format!(
                    "Cannot transition from {} to {}",
                    release.release_status.as_str(),
                    target_status.as_str()
                )));
            }

            let now = Utc::now();
            match target_status {
                ReleaseStatus::Submitted => {
                    release.submitted_at = Some(now);
                }
                ReleaseStatus::Approved => {
                    release.approved_at = Some(now);
                }
                ReleaseStatus::Published => {
                    // Publish requires at least one verified artifact.
                    let has_verified_artifact = self
                        .repository
                        .find_artifacts_by_release(context, &release.id)
                        .await?
                        .iter()
                        .any(|artifact| artifact.artifact_status == ArtifactStatus::Verified);
                    if !has_verified_artifact {
                        return Err(AppstoreServiceError::InvalidState(
                            "Release requires at least one verified artifact before publishing"
                                .to_string(),
                        ));
                    }
                    release.published_at = Some(now);
                }
                ReleaseStatus::Retired => {
                    release.retired_at = Some(now);
                }
                _ => {}
            }

            release.release_status = target_status;
            updated_fields.push("release_status".to_string());
        }

        if updated_fields.is_empty() {
            return Ok(UpdateReleaseResult::updated(
                "appstore.releases.update",
                release,
            ));
        }

        release.version += 1;
        release.updated_at = Utc::now();

        self.repository.update_release(context, &release).await?;

        Ok(UpdateReleaseResult::updated(
            "appstore.releases.update",
            release,
        ))
    }

    async fn upsert_release_notes(
        &self,
        context: &AppstoreRequestContext,
        request: UpsertReleaseNotesRequest,
    ) -> AppstoreServiceResult<UpsertReleaseNotesResult> {
        let release_id = ReleaseId::new(&request.release_id);

        let release = self
            .repository
            .find_release_by_id(context, &release_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Release not found: {}", request.release_id))
            })?;
        self.ensure_listing_publisher_access(context, &release.listing_id)
            .await?;

        if release.is_retired() {
            return Err(AppstoreServiceError::InvalidState(
                "Cannot update notes on a retired release".to_string(),
            ));
        }

        if request.release_notes.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "Release notes cannot be empty".to_string(),
            ));
        }

        let now = Utc::now();
        let organization_id = context.organization_id.clone().unwrap_or_default();

        let existing = self
            .repository
            .find_release_notes(context, &release_id, &request.locale)
            .await?;

        let is_update = existing.is_some();
        let existing_id = existing.as_ref().map(|n| n.id.clone());
        let existing_created_at = existing.as_ref().map(|n| n.created_at);

        let notes = ReleaseNoteLocalization {
            id: existing_id.unwrap_or_else(|| Uuid::new_v4().to_string()),
            tenant_id: context.tenant_id.clone(),
            organization_id,
            release_id: release_id.clone(),
            locale: request.locale,
            release_notes: request.release_notes,
            created_at: existing_created_at.unwrap_or(now),
            updated_at: now,
        };

        if is_update {
            self.repository
                .update_release_notes(context, &notes)
                .await?;
        } else {
            self.repository
                .insert_release_notes(context, &notes)
                .await?;
        }

        Ok(UpsertReleaseNotesResult::upserted(
            "appstore.releases.notes.update",
            notes,
        ))
    }

    async fn attach_artifact(
        &self,
        context: &AppstoreRequestContext,
        request: AttachArtifactRequest,
    ) -> AppstoreServiceResult<AttachArtifactResult> {
        Self::require_scope(context, "appstore.listings.write")?;
        let release_id = ReleaseId::new(&request.release_id);

        let release = self
            .repository
            .find_release_by_id(context, &release_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Release not found: {}", request.release_id))
            })?;
        self.ensure_listing_publisher_access(context, &release.listing_id)
            .await?;

        if release.is_retired() {
            return Err(AppstoreServiceError::InvalidState(
                "Cannot attach artifact to a retired release".to_string(),
            ));
        }

        let existing = self
            .repository
            .find_artifact_by_composite(
                context,
                &release_id,
                &request.platform,
                &request.architecture,
                &request.package_format,
            )
            .await?;

        if existing.is_some() {
            return Err(AppstoreServiceError::AlreadyExists(
                "Artifact already exists for this platform/architecture/format combination"
                    .to_string(),
            ));
        }

        if request.drive_node_id.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "drive_node_id is required".to_string(),
            ));
        }

        if let Some(provider) = &self.provider {
            provider
                .validate_drive_node(&context.tenant_id, request.drive_node_id.trim())
                .await
                .map_err(AppstoreServiceError::ValidationFailed)?;
        }

        let now = Utc::now();
        let artifact_id = ArtifactId::new(Uuid::new_v4().to_string());
        let artifact_no = Self::generate_artifact_no();
        let organization_id = context.organization_id.clone().unwrap_or_default();

        let content_type = request
            .content_type
            .unwrap_or_else(|| "application/octet-stream".to_string());

        let artifact = ReleaseArtifact {
            id: artifact_id,
            tenant_id: context.tenant_id.clone(),
            organization_id,
            release_id,
            artifact_no,
            platform: request.platform,
            architecture: request.architecture,
            package_format: request.package_format,
            // An artifact is considered verified once the publisher attaches a
            // drive node reference with a SHA-256 checksum; integrity checks
            // (signature verification) can be layered onto the provider port.
            artifact_status: if request.drive_node_id.trim().is_empty()
                || request.checksum_sha256.trim().is_empty()
            {
                ArtifactStatus::Pending
            } else {
                ArtifactStatus::Verified
            },
            drive_node_id: request.drive_node_id,
            media_resource_id: request.media_resource_id,
            file_size_bytes: request.file_size_bytes,
            content_type,
            checksum_sha256: request.checksum_sha256,
            signature_snapshot: SignatureSnapshot {
                algorithm: None,
                public_key_ref: None,
                signature_value: None,
            },
            sbom_ref: None,
            provenance_ref: None,
            min_os_version: request.min_os_version,
            created_at: now,
            updated_at: now,
        };

        self.repository.insert_artifact(context, &artifact).await?;

        Ok(AttachArtifactResult::attached(
            "appstore.releases.artifacts.create",
            artifact,
        ))
    }

    async fn update_rollout(
        &self,
        context: &AppstoreRequestContext,
        request: UpdateRolloutRequest,
    ) -> AppstoreServiceResult<UpdateRolloutResult> {
        Self::require_scope(context, "appstore.listings.write")?;
        let release_id = ReleaseId::new(&request.release_id);

        let release = self
            .repository
            .find_release_by_id(context, &release_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Release not found: {}", request.release_id))
            })?;
        self.ensure_listing_publisher_access(context, &release.listing_id)
            .await?;

        let rollout = apply_rollout(
            &self.repository,
            context,
            &release,
            &request.rollout_strategy,
            request.target_percentage,
            request.region_filter,
            request.device_filter,
            None,
        )
        .await?;

        Ok(UpdateRolloutResult::updated(
            "appstore.releases.rollout.update",
            rollout,
        ))
    }

    async fn admin_update_rollout(
        &self,
        context: &AppstoreRequestContext,
        request: AdminUpdateRolloutRequest,
    ) -> AppstoreServiceResult<UpdateRolloutResult> {
        Self::require_scope(context, ADMIN_ACTION_SCOPE)?;
        let release_id = ReleaseId::new(&request.release_id);

        let release = self
            .repository
            .find_release_by_id(context, &release_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Release not found: {}", request.release_id))
            })?;
        Self::ensure_release_organization(context, &release)?;

        // Pausing a rollout is the operator's emergency brake, so it carries a
        // reason. Widening or resuming a rollout is a routine action.
        let pausing = request.rollout_strategy.eq_ignore_ascii_case("pause");
        if pausing && blank(&request.reason_code) && blank(&request.reason_detail) {
            return Err(AppstoreServiceError::ValidationFailed(
                "A reason is required to pause a rollout".to_string(),
            ));
        }

        let now = Utc::now();
        let action = OperatorActionDraft::new(
            action_code::RELEASE_ROLLOUT_UPDATE,
            target_type::RELEASE,
            release.id.as_str(),
            context
                .user_id
                .clone()
                .unwrap_or_else(|| "system".to_string()),
        )
        .with_reason(request.reason_code.clone(), request.reason_detail.clone())
        .with_correlation(None, Some(context.request_id.clone()))
        .with_payload(
            serde_json::json!({
                "rolloutStrategy": request.rollout_strategy,
                "targetPercentage": request.target_percentage,
            })
            .to_string(),
        )
        .into_action(now);

        let rollout = apply_rollout(
            &self.repository,
            context,
            &release,
            &request.rollout_strategy,
            request.target_percentage,
            request.region_filter,
            request.device_filter,
            Some(&action),
        )
        .await?;

        Ok(UpdateRolloutResult::updated(
            "appstore.releases.rollout.update",
            rollout,
        ))
    }

    async fn retire_release(
        &self,
        context: &AppstoreRequestContext,
        request: RetireReleaseRequest,
    ) -> AppstoreServiceResult<RetireReleaseResult> {
        Self::require_scope(context, "appstore.listings.write")?;
        let release_id = ReleaseId::new(&request.release_id);

        let mut release = self
            .repository
            .find_release_by_id(context, &release_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Release not found: {}", request.release_id))
            })?;
        self.ensure_listing_publisher_access(context, &release.listing_id)
            .await?;

        if release.is_retired() {
            return Err(AppstoreServiceError::InvalidState(
                "Release is already retired".to_string(),
            ));
        }

        if !release.is_published() {
            return Err(AppstoreServiceError::InvalidState(
                "Can only retire published releases".to_string(),
            ));
        }

        let now = Utc::now();
        release.release_status = ReleaseStatus::Retired;
        release.retired_at = Some(now);
        release.version += 1;
        release.updated_at = now;

        self.repository.update_release(context, &release).await?;

        Ok(RetireReleaseResult::retired(
            "appstore.releases.retire",
            release,
        ))
    }

    async fn admin_retire_release(
        &self,
        context: &AppstoreRequestContext,
        request: AdminRetireReleaseRequest,
    ) -> AppstoreServiceResult<RetireReleaseResult> {
        Self::require_scope(context, ADMIN_ACTION_SCOPE)?;
        let release_id = ReleaseId::new(&request.release_id);

        let mut release = self
            .repository
            .find_release_by_id(context, &release_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Release not found: {}", request.release_id))
            })?;
        Self::ensure_release_organization(context, &release)?;

        // A retried console action must not append a second ledger row.
        if release.is_retired() {
            return Ok(RetireReleaseResult::retired(
                "appstore.releases.retire",
                release,
            ));
        }

        if blank(&request.reason_code) && blank(&request.reason_detail) {
            return Err(AppstoreServiceError::ValidationFailed(
                "A reason is required to retire a release".to_string(),
            ));
        }

        if !release.is_published() {
            return Err(AppstoreServiceError::InvalidState(
                "Can only retire published releases".to_string(),
            ));
        }

        let now = Utc::now();
        let listing_id = release.listing_id.clone();
        let version_name = release.version_name.clone();
        release.release_status = ReleaseStatus::Retired;
        release.retired_at = Some(now);
        release.version += 1;
        release.updated_at = now;

        let action = OperatorActionDraft::new(
            action_code::RELEASE_RETIRE,
            target_type::RELEASE,
            release.id.as_str(),
            context
                .user_id
                .clone()
                .unwrap_or_else(|| "system".to_string()),
        )
        .with_reason(request.reason_code.clone(), request.reason_detail.clone())
        .with_correlation(None, Some(context.request_id.clone()))
        .with_payload(
            serde_json::json!({
                "listingId": listing_id,
                "versionName": version_name,
                "fromStatus": "published",
                "toStatus": "retired",
            })
            .to_string(),
        )
        .into_action(now);

        self.repository
            .update_release_with_operator_action(context, &release, &action)
            .await?;

        Ok(RetireReleaseResult::retired(
            "appstore.releases.retire",
            release,
        ))
    }

    async fn list_download_grants(
        &self,
        context: &AppstoreRequestContext,
        request: ListDownloadGrantsRequest,
    ) -> AppstoreServiceResult<ListDownloadGrantsResult> {
        Self::require_scope(context, ADMIN_READ_SCOPE)?;

        let grant_status = Self::normalize_filter(request.grant_status);
        if let Some(ref status) = grant_status {
            if GrantStatus::from_str(status).is_none() {
                return Err(AppstoreServiceError::ValidationFailed(format!(
                    "Invalid grant status: {status}"
                )));
            }
        }

        let filter = DownloadGrantFilter {
            grant_status,
            listing_id: Self::normalize_filter(request.listing_id),
            release_id: Self::normalize_filter(request.release_id),
            artifact_id: Self::normalize_filter(request.artifact_id),
            user_id: Self::normalize_filter(request.user_id),
        };
        let cursor = Self::normalize_filter(request.cursor);
        let limit = Self::normalize_page_size(request.page_size);

        let mut grants = self
            .repository
            .find_download_grants_filtered(context, &filter, cursor.as_deref(), limit + 1)
            .await?;

        let has_more = grants.len() > limit as usize;
        grants.truncate(limit as usize);
        let next_cursor = if has_more {
            grants.last().map(|grant| grant.id.as_str().to_string())
        } else {
            None
        };

        Ok(ListDownloadGrantsResult::new(
            "appstore.downloadGrants.list",
            grants,
            next_cursor,
            has_more,
        ))
    }

    async fn revoke_download_grant(
        &self,
        context: &AppstoreRequestContext,
        request: RevokeDownloadGrantRequest,
    ) -> AppstoreServiceResult<RevokeDownloadGrantResult> {
        Self::require_scope(context, ADMIN_ACTION_SCOPE)?;
        let grant_id = DownloadGrantId::new(request.grant_id.trim());
        if grant_id.as_str().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "grant_id is required".to_string(),
            ));
        }
        let grant_ref = grant_id.as_str().to_string();

        let mut grant = self
            .repository
            .find_grant_by_id(context, &grant_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Download grant not found: {grant_ref}"))
            })?;
        if grant.organization_id != context.organization_id.as_deref().unwrap_or("0") {
            return Err(AppstoreServiceError::NotFound(format!(
                "Download grant not found: {grant_ref}"
            )));
        }

        // Revoking twice is an idempotent success, and a consumed or expired grant
        // is already unusable, so neither is an error.
        if grant.grant_status != GrantStatus::Active {
            return Ok(RevokeDownloadGrantResult::revoked(
                "appstore.downloadGrants.revoke",
                grant,
            ));
        }
        if blank(&request.reason_code) && blank(&request.reason_detail) {
            return Err(AppstoreServiceError::ValidationFailed(
                "A reason is required to revoke a download grant".to_string(),
            ));
        }

        let now = Utc::now();
        let listing_id = grant.listing_id.clone();
        let release_id = grant.release_id.as_str().to_string();
        let artifact_id = grant.artifact_id.as_str().to_string();
        grant.grant_status = GrantStatus::Revoked;
        grant.updated_at = now;

        let action = OperatorActionDraft::new(
            action_code::DOWNLOAD_GRANT_REVOKE,
            target_type::DOWNLOAD_GRANT,
            grant.id.as_str(),
            context
                .user_id
                .clone()
                .unwrap_or_else(|| "system".to_string()),
        )
        .with_reason(request.reason_code.clone(), request.reason_detail.clone())
        .with_correlation(None, Some(context.request_id.clone()))
        .with_payload(
            serde_json::json!({
                "listingId": listing_id,
                "releaseId": release_id,
                "artifactId": artifact_id,
                "fromStatus": "active",
                "toStatus": "revoked",
            })
            .to_string(),
        )
        .into_action(now);

        self.repository
            .update_grant_with_operator_action(context, &grant, &action)
            .await?;

        Ok(RevokeDownloadGrantResult::revoked(
            "appstore.downloadGrants.revoke",
            grant,
        ))
    }

    async fn check_update(
        &self,
        context: &AppstoreRequestContext,
        request: CheckUpdateRequest,
    ) -> AppstoreServiceResult<CheckUpdateResult> {
        let listing_id = self
            .repository
            .find_listing_by_app_key(context, &request.app_key)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!(
                    "Listing not found for app key: {}",
                    request.app_key
                ))
            })?;

        let mut releases = self
            .repository
            .find_releases_by_channel_code(context, &listing_id, &request.channel_code)
            .await?;

        // Newest release first, ordered by semantic version (not row version).
        releases.sort_by(|a, b| {
            Self::version_sort_key(&b.version_code)
                .cmp(&Self::version_sort_key(&a.version_code))
                .then_with(|| b.id.as_str().cmp(a.id.as_str()))
        });

        let installed_key = Self::version_sort_key(&request.installed_version_code);

        for release in releases {
            if !release.is_published() {
                continue;
            }
            if Self::version_sort_key(&release.version_code) <= installed_key {
                continue;
            }
            if !self
                .rollout_grants_update(context, &release, &request)
                .await?
            {
                continue;
            }

            let artifact_id = self
                .resolve_update_artifact(context, &release, &request)
                .await?;

            // Web/H5/miniprogram platform codes have no installer by design;
            // an update without a resolvable artifact is not actionable, so
            // keep scanning instead of nudging clients into a 404.
            if artifact_id.is_empty() {
                continue;
            }

            return Ok(CheckUpdateResult::update_available(
                "appstore.releases.checkUpdate",
                release.id.as_str(),
                &release.version_name,
                &release.version_code,
                &artifact_id,
            ));
        }

        Ok(CheckUpdateResult::no_update(
            "appstore.releases.checkUpdate",
        ))
    }

    async fn resolve_download(
        &self,
        context: &AppstoreRequestContext,
        request: ResolveDownloadRequest,
    ) -> AppstoreServiceResult<ResolveDownloadResult> {
        let artifact_id = ArtifactId::new(&request.artifact_id);

        let artifact = self
            .repository
            .find_artifact_by_id(context, &artifact_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!(
                    "Artifact not found: {}",
                    request.artifact_id
                ))
            })?;

        if artifact.artifact_status != ArtifactStatus::Verified {
            return Err(AppstoreServiceError::InvalidState(
                "Artifact is not verified".to_string(),
            ));
        }

        let release = self
            .repository
            .find_release_by_id(context, &artifact.release_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!(
                    "Release not found: {}",
                    artifact.release_id.as_str()
                ))
            })?;

        let pricing_model = self
            .repository
            .find_listing_pricing_model(context, &release.listing_id)
            .await?
            .unwrap_or_default();
        let is_free = pricing_is_free(&pricing_model);

        match &request.grant_id {
            Some(grant_id_str) => {
                let grant_id = DownloadGrantId::new(grant_id_str);
                let grant = self
                    .repository
                    .find_grant_by_id(context, &grant_id)
                    .await?
                    .ok_or_else(|| {
                        AppstoreServiceError::NotFound(format!(
                            "Download grant not found: {}",
                            grant_id_str
                        ))
                    })?;

                if grant.artifact_id != artifact.id {
                    return Err(AppstoreServiceError::InvalidState(
                        "Download grant does not cover this artifact".to_string(),
                    ));
                }
                if !grant.is_consumable() {
                    return Err(AppstoreServiceError::InvalidState(
                        "Download grant is not consumable".to_string(),
                    ));
                }

                // Grants are user-scoped: the consuming caller must present the
                // owning user. An API-key caller without a user context can
                // only spend anonymous grants — the `? = '' OR` escape inside
                // the atomic consume must never become an ownership bypass.
                let caller_user_id = context.user_id.as_deref().unwrap_or("").trim();
                if grant.user_id.as_deref().unwrap_or("") != caller_user_id {
                    return Err(AppstoreServiceError::PermissionDenied(
                        "Download grant does not belong to the calling user".to_string(),
                    ));
                }

                // Atomically consume the grant so a shared grant cannot be
                // replayed after its single download allowance is spent.
                self.repository
                    .consume_grant_atomically(context, &grant_id, caller_user_id)
                    .await?
                    .ok_or_else(|| {
                        AppstoreServiceError::InvalidState(
                            "Download grant could not be consumed".to_string(),
                        )
                    })?;
            }
            None => {
                if !is_free {
                    return Err(AppstoreServiceError::InvalidState(
                        "Download grant is required for paid content".to_string(),
                    ));
                }
            }
        }

        let download_url = if !artifact.drive_node_id.is_empty() {
            if let Some(provider) = &self.provider {
                provider
                    .generate_download_url(&context.tenant_id, &artifact.drive_node_id, 300)
                    .await
                    .map_err(AppstoreServiceError::Internal)?
            } else {
                format!("drive://{}", artifact.drive_node_id)
            }
        } else {
            return Err(AppstoreServiceError::InvalidState(
                "Artifact has no drive node reference".to_string(),
            ));
        };

        Ok(ResolveDownloadResult::resolved(
            "appstore.artifacts.resolveDownload",
            download_url,
            // The presigned URL lives 300s; report the same window so clients
            // do not treat a fresh link as already expired.
            (Utc::now() + chrono::Duration::seconds(300)).to_rfc3339(),
            &artifact.checksum_sha256,
            &artifact.file_size_bytes,
        ))
    }

    async fn retrieve_public_release(
        &self,
        context: &AppstoreRequestContext,
        request: RetrievePublicReleaseRequest,
    ) -> AppstoreServiceResult<RetrievePublicReleaseResult> {
        let release_id = ReleaseId::new(&request.release_id);

        let release = self
            .repository
            .find_release_by_id(context, &release_id)
            .await?;

        match release {
            Some(ref r) if r.is_published() => Ok(RetrievePublicReleaseResult::found(
                "appstore.releases.public.retrieve",
                r.clone(),
            )),
            _ => Ok(RetrievePublicReleaseResult::not_found(
                "appstore.releases.public.retrieve",
            )),
        }
    }

    async fn create_download_grant(
        &self,
        context: &AppstoreRequestContext,
        request: CreateDownloadGrantRequest,
    ) -> AppstoreServiceResult<CreateDownloadGrantResult> {
        let user_id = Self::require_user_id(context)?;
        let release_id = ReleaseId::new(&request.release_id);
        let artifact_id = ArtifactId::new(&request.artifact_id);

        let release = self
            .repository
            .find_release_by_id(context, &release_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Release not found: {}", request.release_id))
            })?;

        if !release.is_published() {
            return Err(AppstoreServiceError::InvalidState(
                "Can only create grants for published releases".to_string(),
            ));
        }

        let artifact = self
            .repository
            .find_artifact_by_id(context, &artifact_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!(
                    "Artifact not found: {}",
                    request.artifact_id
                ))
            })?;

        if artifact.artifact_status != ArtifactStatus::Verified {
            return Err(AppstoreServiceError::InvalidState(
                "Artifact is not verified".to_string(),
            ));
        }
        if artifact.release_id != release_id {
            return Err(AppstoreServiceError::ValidationFailed(
                "Artifact does not belong to this release".to_string(),
            ));
        }

        // Paid-content gate: the store never settles payment, so a download
        // grant for paid listings requires an active commerce entitlement
        // synced from the Order/Payment domain. Without this guard the grant
        // reason string would be the only "protection".
        let pricing_model = self
            .repository
            .find_listing_pricing_model(context, &release.listing_id)
            .await?
            .unwrap_or_else(|| "free".to_string());
        let is_free = pricing_is_free(&pricing_model);
        if !is_free {
            let entitled = self
                .repository
                .has_active_entitlement(context, release.listing_id.as_str(), &user_id)
                .await?;
            if !entitled {
                return Err(AppstoreServiceError::InvalidState(
                    "An active entitlement is required to download paid content".to_string(),
                ));
            }
        }

        let now = Utc::now();
        let grant_id = DownloadGrantId::new(Uuid::new_v4().to_string());
        let grant_no = Self::generate_grant_no();
        let organization_id = context.organization_id.clone().unwrap_or_default();

        let grant_reason = request
            .grant_reason
            .and_then(|r| GrantReason::from_str(&r))
            .unwrap_or(GrantReason::Entitlement);

        let grant = DownloadGrant {
            id: grant_id,
            tenant_id: context.tenant_id.clone(),
            organization_id,
            grant_no,
            listing_id: release.listing_id.clone(),
            release_id,
            artifact_id,
            user_id: Some(user_id),
            grant_status: GrantStatus::Active,
            grant_reason,
            expires_at: now + chrono::Duration::hours(24),
            consumed_at: None,
            download_count: 0,
            max_download_count: 1,
            created_at: now,
            updated_at: now,
        };

        self.repository.insert_grant(context, &grant).await?;

        Ok(CreateDownloadGrantResult::created(
            "appstore.downloadGrants.create",
            grant,
        ))
    }

    async fn consume_download_grant(
        &self,
        context: &AppstoreRequestContext,
        request: ConsumeDownloadGrantRequest,
    ) -> AppstoreServiceResult<ConsumeDownloadGrantResult> {
        let user_id = Self::require_user_id(context)?;
        let grant_id = DownloadGrantId::new(&request.grant_id);

        let grant = self
            .repository
            .consume_grant_atomically(context, &grant_id, &user_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!(
                    "Download grant not found: {}",
                    request.grant_id
                ))
            })?;

        Ok(ConsumeDownloadGrantResult::consumed(
            "appstore.downloadGrants.consume",
            grant,
        ))
    }

    async fn create_automation_submission(
        &self,
        context: &AppstoreRequestContext,
        request: AutomationSubmissionCreateRequest,
    ) -> AppstoreServiceResult<AutomationSubmissionResult> {
        if request.version_name.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "Version name is required".to_string(),
            ));
        }
        if request.version_code.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "Version code is required".to_string(),
            ));
        }
        if request.artifacts.is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "At least one artifact is required".to_string(),
            ));
        }

        let listing_id = self
            .repository
            .find_listing_by_app_key(context, &request.app_key)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!(
                    "Listing not found for app key: {}",
                    request.app_key
                ))
            })?;

        let channel = self
            .repository
            .find_channel_by_code(context, &request.channel_code)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!(
                    "Release channel not found: {}",
                    request.channel_code
                ))
            })?;

        let now = Utc::now();
        let release_id = ReleaseId::new(Uuid::new_v4().to_string());
        let release_no = Self::generate_release_no();
        let organization_id = context.organization_id.clone().unwrap_or_default();

        let release = Release {
            id: release_id.clone(),
            tenant_id: context.tenant_id.clone(),
            organization_id: organization_id.clone(),
            listing_id,
            release_no,
            channel_id: channel.id.clone(),
            version_name: request.version_name,
            version_code: request.version_code,
            build_number: None,
            release_status: ReleaseStatus::Submitted,
            minimum_os_version: None,
            release_notes_default_locale: None,
            manifest_snapshot: serde_json::Value::Object(serde_json::Map::new()),
            submitted_at: Some(now),
            approved_at: None,
            published_at: None,
            retired_at: None,
            version: 1,
            created_at: now,
            updated_at: now,
        };

        // Validate every artifact's Drive node once, before any row is created:
        // a batch release usually repeats one node across platforms, and each
        // check is a tenant-scoped node lookup plus a Drive ACL resolution
        // (MODULE_SPEC.md §4.2.7: no per-item round trip on a batch path).
        if let Some(provider) = &self.provider {
            for drive_node_id in pending_drive_node_validations(
                request
                    .artifacts
                    .iter()
                    .map(|spec| spec.drive_node_id.as_str()),
            ) {
                provider
                    .validate_drive_node(&context.tenant_id, drive_node_id)
                    .await
                    .map_err(AppstoreServiceError::ValidationFailed)?;
            }
        }

        let mut artifacts = Vec::with_capacity(request.artifacts.len());
        for spec in &request.artifacts {
            if spec.drive_node_id.trim().is_empty() {
                return Err(AppstoreServiceError::ValidationFailed(
                    "Each automation artifact requires a drive_node_id".to_string(),
                ));
            }

            let artifact_id = ArtifactId::new(Uuid::new_v4().to_string());
            let artifact_no = Self::generate_artifact_no();

            let artifact = ReleaseArtifact {
                id: artifact_id,
                tenant_id: context.tenant_id.clone(),
                organization_id: organization_id.clone(),
                release_id: release_id.clone(),
                artifact_no,
                platform: spec.platform.clone(),
                architecture: spec.architecture.clone(),
                package_format: spec.package_format.clone(),
                artifact_status: if spec.checksum_sha256.trim().is_empty() {
                    ArtifactStatus::Pending
                } else {
                    ArtifactStatus::Verified
                },
                drive_node_id: spec.drive_node_id.clone(),
                media_resource_id: None,
                file_size_bytes: spec
                    .file_size_bytes
                    .clone()
                    .unwrap_or_else(|| "0".to_string()),
                content_type: "application/octet-stream".to_string(),
                checksum_sha256: spec.checksum_sha256.clone(),
                signature_snapshot: SignatureSnapshot {
                    algorithm: None,
                    public_key_ref: None,
                    signature_value: None,
                },
                sbom_ref: None,
                provenance_ref: None,
                min_os_version: None,
                created_at: now,
                updated_at: now,
            };

            artifacts.push(artifact);
        }

        self.repository
            .insert_release_with_artifacts(context, &release, &artifacts)
            .await?;

        Ok(AutomationSubmissionResult::accepted(
            "appstore.publish.automation.submissions.create",
            release_id.as_str(),
        ))
    }
}

/// FREE and FREEMIUM listings adopt their base experience without purchase;
/// only explicit PAID pricing requires an entitlement. Case-insensitive so
/// mixed-case seed and import data cannot flip a listing into paid gating.
fn pricing_is_free(pricing_model: &str) -> bool {
    let model = pricing_model.trim();
    model.eq_ignore_ascii_case("free") || model.eq_ignore_ascii_case("freemium")
}

/// Drive node ids that still need a validation call for one batch.
///
/// A release usually repeats one node across platforms/architectures, and every
/// `validate_drive_node` call is a tenant-scoped node lookup plus a Drive ACL
/// resolution. Validating each distinct node once keeps the batch path linear in
/// *distinct nodes* instead of artifacts (MODULE_SPEC.md §4.2.7).
fn pending_drive_node_validations<'a>(
    drive_node_ids: impl IntoIterator<Item = &'a str>,
) -> Vec<&'a str> {
    let mut seen = std::collections::HashSet::new();
    drive_node_ids
        .into_iter()
        .map(str::trim)
        .filter(|node_id| !node_id.is_empty())
        .filter(|node_id| seen.insert(*node_id))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{pending_drive_node_validations, pricing_is_free};

    #[test]
    fn a_repeated_drive_node_is_validated_once_per_batch() {
        let nodes = ["node-a", "node-b", "node-a", " node-b ", "node-c", ""];
        assert_eq!(
            pending_drive_node_validations(nodes),
            vec!["node-a", "node-b", "node-c"],
            "each distinct drive node must be validated exactly once"
        );
    }

    #[test]
    fn an_empty_batch_asks_for_no_validation() {
        assert!(pending_drive_node_validations(std::iter::empty()).is_empty());
        assert!(pending_drive_node_validations(["", "   "]).is_empty());
    }

    #[test]
    fn only_free_pricing_models_skip_the_entitlement_gate() {
        assert!(pricing_is_free("free"));
        assert!(pricing_is_free(" FREEMIUM "));
        assert!(!pricing_is_free("paid"));
        assert!(!pricing_is_free(""));
    }
}

/// Validates and persists one rollout transition.
///
/// Shared by the publisher action and the operator action so both enforce the
/// same state machine; only the authorization gate and the ledger row differ.
async fn apply_rollout<R: ReleaseRepositoryPort>(
    repository: &R,
    context: &AppstoreRequestContext,
    release: &Release,
    rollout_strategy: &str,
    target_percentage: i32,
    region_filter: Option<Vec<String>>,
    device_filter: Option<serde_json::Value>,
    action: Option<&OperatorAction>,
) -> AppstoreServiceResult<ReleaseRollout> {
    if !release.is_published() {
        return Err(AppstoreServiceError::InvalidState(
            "Can only update rollout for published releases".to_string(),
        ));
    }

    if !(0..=100).contains(&target_percentage) {
        return Err(AppstoreServiceError::ValidationFailed(
            "Target percentage must be between 0 and 100".to_string(),
        ));
    }

    let strategy = RolloutStrategy::from_str(rollout_strategy).ok_or_else(|| {
        AppstoreServiceError::ValidationFailed(format!(
            "Invalid rollout strategy: {rollout_strategy}"
        ))
    })?;

    let release_id = release.id.clone();
    let now = Utc::now();
    let organization_id = context.organization_id.clone().unwrap_or_default();

    let existing = repository
        .find_rollout_by_release(context, &release_id)
        .await?;

    let is_update = existing.is_some();
    let existing_id = existing.as_ref().map(|r| r.id.clone());
    let existing_created_at = existing.as_ref().map(|r| r.created_at);

    let (rollout_status, started_at, paused_at, completed_at) = match &strategy {
        RolloutStrategy::Pause => {
            if let Some(ref existing_rollout) = existing {
                if existing_rollout.rollout_status == RolloutStatus::InProgress {
                    (
                        RolloutStatus::Paused,
                        existing_rollout.started_at,
                        Some(now),
                        None,
                    )
                } else {
                    return Err(AppstoreServiceError::InvalidState(
                        "Can only pause an in-progress rollout".to_string(),
                    ));
                }
            } else {
                return Err(AppstoreServiceError::NotFound(
                    "No rollout found to pause".to_string(),
                ));
            }
        }
        RolloutStrategy::Full => (
            RolloutStatus::InProgress,
            existing.as_ref().and_then(|r| r.started_at).or(Some(now)),
            None,
            if target_percentage == 100 {
                Some(now)
            } else {
                None
            },
        ),
        RolloutStrategy::Staged => (
            RolloutStatus::InProgress,
            existing.as_ref().and_then(|r| r.started_at).or(Some(now)),
            None,
            None,
        ),
    };

    let is_full_and_in_progress =
        target_percentage == 100 && rollout_status == RolloutStatus::InProgress;

    let rollout = ReleaseRollout {
        id: existing_id.unwrap_or_else(|| Uuid::new_v4().to_string()),
        tenant_id: context.tenant_id.clone(),
        organization_id,
        release_id,
        rollout_strategy: strategy,
        rollout_status,
        target_percentage,
        current_percentage: if is_full_and_in_progress {
            100
        } else {
            existing.as_ref().map(|r| r.current_percentage).unwrap_or(0)
        },
        region_filter: region_filter.unwrap_or_default(),
        device_filter: device_filter.unwrap_or(serde_json::Value::Object(serde_json::Map::new())),
        started_at,
        completed_at,
        paused_at,
        created_at: existing_created_at.unwrap_or(now),
        updated_at: now,
    };

    match (is_update, action) {
        (_, Some(action)) => {
            repository
                .upsert_rollout_with_operator_action(context, &rollout, is_update, action)
                .await?;
        }
        (true, None) => repository.update_rollout(context, &rollout).await?,
        (false, None) => repository.insert_rollout(context, &rollout).await?,
    }

    Ok(rollout)
}
