use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseOperationRequest {
    pub operation_id: &'static str,
    pub idempotency_key: Option<String>,
}

impl ReleaseOperationRequest {
    pub fn new(operation_id: &'static str) -> Self {
        Self {
            operation_id,
            idempotency_key: None,
        }
    }

    pub fn with_idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateReleaseRequest {
    pub listing_id: String,
    pub channel_code: String,
    pub version_name: String,
    pub version_code: String,
    pub build_number: Option<String>,
    pub minimum_os_version: Option<String>,
    pub idempotency_key: Option<String>,
}

impl CreateReleaseRequest {
    pub fn new(
        listing_id: impl Into<String>,
        channel_code: impl Into<String>,
        version_name: impl Into<String>,
        version_code: impl Into<String>,
    ) -> Self {
        Self {
            listing_id: listing_id.into(),
            channel_code: channel_code.into(),
            version_name: version_name.into(),
            version_code: version_code.into(),
            build_number: None,
            minimum_os_version: None,
            idempotency_key: None,
        }
    }

    pub fn with_build_number(mut self, build_number: impl Into<String>) -> Self {
        self.build_number = Some(build_number.into());
        self
    }

    pub fn with_minimum_os_version(mut self, version: impl Into<String>) -> Self {
        self.minimum_os_version = Some(version.into());
        self
    }

    pub fn with_idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RetrieveReleaseRequest {
    pub release_id: String,
}

impl RetrieveReleaseRequest {
    pub fn new(release_id: impl Into<String>) -> Self {
        Self {
            release_id: release_id.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateReleaseRequest {
    pub release_id: String,
    pub minimum_os_version: Option<String>,
    pub release_status: Option<String>,
    pub idempotency_key: Option<String>,
}

impl UpdateReleaseRequest {
    pub fn new(release_id: impl Into<String>) -> Self {
        Self {
            release_id: release_id.into(),
            minimum_os_version: None,
            release_status: None,
            idempotency_key: None,
        }
    }

    pub fn with_minimum_os_version(mut self, version: impl Into<String>) -> Self {
        self.minimum_os_version = Some(version.into());
        self
    }

    pub fn with_release_status(mut self, status: impl Into<String>) -> Self {
        self.release_status = Some(status.into());
        self
    }

    pub fn with_idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpsertReleaseNotesRequest {
    pub release_id: String,
    pub locale: String,
    pub release_notes: String,
    pub idempotency_key: Option<String>,
}

impl UpsertReleaseNotesRequest {
    pub fn new(
        release_id: impl Into<String>,
        locale: impl Into<String>,
        release_notes: impl Into<String>,
    ) -> Self {
        Self {
            release_id: release_id.into(),
            locale: locale.into(),
            release_notes: release_notes.into(),
            idempotency_key: None,
        }
    }

    pub fn with_idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttachArtifactRequest {
    pub release_id: String,
    pub platform: String,
    pub architecture: String,
    pub package_format: String,
    pub drive_node_id: String,
    pub checksum_sha256: String,
    pub file_size_bytes: String,
    pub content_type: Option<String>,
    pub media_resource_id: Option<String>,
    pub min_os_version: Option<String>,
    pub idempotency_key: Option<String>,
}

impl AttachArtifactRequest {
    pub fn new(
        release_id: impl Into<String>,
        platform: impl Into<String>,
        architecture: impl Into<String>,
        package_format: impl Into<String>,
        drive_node_id: impl Into<String>,
        checksum_sha256: impl Into<String>,
        file_size_bytes: impl Into<String>,
    ) -> Self {
        Self {
            release_id: release_id.into(),
            platform: platform.into(),
            architecture: architecture.into(),
            package_format: package_format.into(),
            drive_node_id: drive_node_id.into(),
            checksum_sha256: checksum_sha256.into(),
            file_size_bytes: file_size_bytes.into(),
            content_type: None,
            media_resource_id: None,
            min_os_version: None,
            idempotency_key: None,
        }
    }

    pub fn with_content_type(mut self, content_type: impl Into<String>) -> Self {
        self.content_type = Some(content_type.into());
        self
    }

    pub fn with_media_resource_id(mut self, id: impl Into<String>) -> Self {
        self.media_resource_id = Some(id.into());
        self
    }

    pub fn with_min_os_version(mut self, version: impl Into<String>) -> Self {
        self.min_os_version = Some(version.into());
        self
    }

    pub fn with_idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateRolloutRequest {
    pub release_id: String,
    pub rollout_strategy: String,
    pub target_percentage: i32,
    pub region_filter: Option<Vec<String>>,
    pub device_filter: Option<serde_json::Value>,
    pub idempotency_key: Option<String>,
}

impl UpdateRolloutRequest {
    pub fn new(
        release_id: impl Into<String>,
        rollout_strategy: impl Into<String>,
        target_percentage: i32,
    ) -> Self {
        Self {
            release_id: release_id.into(),
            rollout_strategy: rollout_strategy.into(),
            target_percentage,
            region_filter: None,
            device_filter: None,
            idempotency_key: None,
        }
    }

    pub fn with_region_filter(mut self, regions: Vec<String>) -> Self {
        self.region_filter = Some(regions);
        self
    }

    pub fn with_device_filter(mut self, filter: serde_json::Value) -> Self {
        self.device_filter = Some(filter);
        self
    }

    pub fn with_idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RetireReleaseRequest {
    pub release_id: String,
    pub idempotency_key: Option<String>,
}

impl RetireReleaseRequest {
    pub fn new(release_id: impl Into<String>) -> Self {
        Self {
            release_id: release_id.into(),
            idempotency_key: None,
        }
    }

    pub fn with_idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}

/// Operator takedown of one published release version.
///
/// Retiring a version removes it from update resolution while keeping the
/// listing and its other versions intact. The reason is mandatory at the
/// service boundary because a takedown without a recorded reason is not
/// auditable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdminRetireReleaseRequest {
    pub release_id: String,
    pub reason_code: Option<String>,
    pub reason_detail: Option<String>,
    pub idempotency_key: Option<String>,
}

impl AdminRetireReleaseRequest {
    pub fn new(release_id: impl Into<String>) -> Self {
        Self {
            release_id: release_id.into(),
            reason_code: None,
            reason_detail: None,
            idempotency_key: None,
        }
    }

    pub fn with_reason(
        mut self,
        reason_code: Option<String>,
        reason_detail: Option<String>,
    ) -> Self {
        self.reason_code = reason_code;
        self.reason_detail = reason_detail;
        self
    }

    pub fn with_idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}

/// Operator control of a published release's rollout (staged percentage, pause,
/// resume, or full). The operator owns delivery speed, not the release content,
/// so this never changes the packaged artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdminUpdateRolloutRequest {
    pub release_id: String,
    pub rollout_strategy: String,
    pub target_percentage: i32,
    pub region_filter: Option<Vec<String>>,
    pub device_filter: Option<serde_json::Value>,
    pub reason_code: Option<String>,
    pub reason_detail: Option<String>,
    pub idempotency_key: Option<String>,
}

impl AdminUpdateRolloutRequest {
    pub fn new(
        release_id: impl Into<String>,
        rollout_strategy: impl Into<String>,
        target_percentage: i32,
    ) -> Self {
        Self {
            release_id: release_id.into(),
            rollout_strategy: rollout_strategy.into(),
            target_percentage,
            region_filter: None,
            device_filter: None,
            reason_code: None,
            reason_detail: None,
            idempotency_key: None,
        }
    }

    pub fn with_region_filter(mut self, regions: Vec<String>) -> Self {
        self.region_filter = Some(regions);
        self
    }

    pub fn with_device_filter(mut self, filter: serde_json::Value) -> Self {
        self.device_filter = Some(filter);
        self
    }

    pub fn with_reason(
        mut self,
        reason_code: Option<String>,
        reason_detail: Option<String>,
    ) -> Self {
        self.reason_code = reason_code;
        self.reason_detail = reason_detail;
        self
    }

    pub fn with_idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}

/// Operator download-grant inventory query.
///
/// Download grants are the per-download authorisation the storefront mints for
/// paid or entitled installers, so the inventory is the operator's record of who
/// was allowed to download which artifact and when.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListDownloadGrantsRequest {
    pub grant_status: Option<String>,
    pub listing_id: Option<String>,
    pub release_id: Option<String>,
    pub artifact_id: Option<String>,
    pub user_id: Option<String>,
    pub cursor: Option<String>,
    pub page_size: Option<i32>,
    pub idempotency_key: Option<String>,
}

impl Default for ListDownloadGrantsRequest {
    fn default() -> Self {
        Self {
            grant_status: None,
            listing_id: None,
            release_id: None,
            artifact_id: None,
            user_id: None,
            cursor: None,
            page_size: None,
            idempotency_key: None,
        }
    }
}

impl ListDownloadGrantsRequest {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_grant_status(mut self, status: impl Into<String>) -> Self {
        self.grant_status = Some(status.into());
        self
    }

    pub fn with_listing_id(mut self, listing_id: impl Into<String>) -> Self {
        self.listing_id = Some(listing_id.into());
        self
    }

    pub fn with_release_id(mut self, release_id: impl Into<String>) -> Self {
        self.release_id = Some(release_id.into());
        self
    }

    pub fn with_artifact_id(mut self, artifact_id: impl Into<String>) -> Self {
        self.artifact_id = Some(artifact_id.into());
        self
    }

    pub fn with_user_id(mut self, user_id: impl Into<String>) -> Self {
        self.user_id = Some(user_id.into());
        self
    }

    pub fn with_cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    pub fn with_page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    pub fn with_idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}

/// Operator revocation of one download grant.
///
/// Revocation is the response to a leaked installer URL: the grant stops being
/// consumable immediately and the reason is recorded in the operator ledger.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevokeDownloadGrantRequest {
    pub grant_id: String,
    pub reason_code: Option<String>,
    pub reason_detail: Option<String>,
    pub idempotency_key: Option<String>,
}

impl RevokeDownloadGrantRequest {
    pub fn new(grant_id: impl Into<String>) -> Self {
        Self {
            grant_id: grant_id.into(),
            reason_code: None,
            reason_detail: None,
            idempotency_key: None,
        }
    }

    pub fn with_reason(
        mut self,
        reason_code: Option<String>,
        reason_detail: Option<String>,
    ) -> Self {
        self.reason_code = reason_code;
        self.reason_detail = reason_detail;
        self
    }

    pub fn with_idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckUpdateRequest {
    pub app_key: String,
    pub platform: String,
    pub installed_version_code: String,
    pub channel_code: String,
    pub architecture: Option<String>,
    pub device_id: Option<String>,
    pub region_code: Option<String>,
}

impl CheckUpdateRequest {
    pub fn new(
        app_key: impl Into<String>,
        platform: impl Into<String>,
        installed_version_code: impl Into<String>,
        channel_code: impl Into<String>,
    ) -> Self {
        Self {
            app_key: app_key.into(),
            platform: platform.into(),
            installed_version_code: installed_version_code.into(),
            channel_code: channel_code.into(),
            architecture: None,
            device_id: None,
            region_code: None,
        }
    }

    pub fn with_architecture(mut self, architecture: impl Into<String>) -> Self {
        self.architecture = Some(architecture.into());
        self
    }

    pub fn with_device_id(mut self, device_id: impl Into<String>) -> Self {
        self.device_id = Some(device_id.into());
        self
    }

    pub fn with_region_code(mut self, region_code: impl Into<String>) -> Self {
        self.region_code = Some(region_code.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResolveDownloadRequest {
    pub artifact_id: String,
    pub grant_id: Option<String>,
    pub app_key: Option<String>,
}

impl ResolveDownloadRequest {
    pub fn new(artifact_id: impl Into<String>) -> Self {
        Self {
            artifact_id: artifact_id.into(),
            grant_id: None,
            app_key: None,
        }
    }

    pub fn with_grant_id(mut self, grant_id: impl Into<String>) -> Self {
        self.grant_id = Some(grant_id.into());
        self
    }

    pub fn with_app_key(mut self, key: impl Into<String>) -> Self {
        self.app_key = Some(key.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RetrievePublicReleaseRequest {
    pub release_id: String,
}

impl RetrievePublicReleaseRequest {
    pub fn new(release_id: impl Into<String>) -> Self {
        Self {
            release_id: release_id.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateDownloadGrantRequest {
    pub listing_id: String,
    pub release_id: String,
    pub artifact_id: String,
    pub grant_reason: Option<String>,
    pub idempotency_key: Option<String>,
}

impl CreateDownloadGrantRequest {
    pub fn new(
        listing_id: impl Into<String>,
        release_id: impl Into<String>,
        artifact_id: impl Into<String>,
    ) -> Self {
        Self {
            listing_id: listing_id.into(),
            release_id: release_id.into(),
            artifact_id: artifact_id.into(),
            grant_reason: None,
            idempotency_key: None,
        }
    }

    pub fn with_grant_reason(mut self, reason: impl Into<String>) -> Self {
        self.grant_reason = Some(reason.into());
        self
    }

    pub fn with_idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConsumeDownloadGrantRequest {
    pub grant_id: String,
}

impl ConsumeDownloadGrantRequest {
    pub fn new(grant_id: impl Into<String>) -> Self {
        Self {
            grant_id: grant_id.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AutomationSubmissionCreateRequest {
    pub app_key: String,
    pub submission_type: String,
    pub channel_code: String,
    pub version_name: String,
    pub version_code: String,
    pub artifacts: Vec<AutomationArtifactSpec>,
    pub idempotency_key: Option<String>,
}

impl AutomationSubmissionCreateRequest {
    pub fn new(
        app_key: impl Into<String>,
        submission_type: impl Into<String>,
        channel_code: impl Into<String>,
        version_name: impl Into<String>,
        version_code: impl Into<String>,
    ) -> Self {
        Self {
            app_key: app_key.into(),
            submission_type: submission_type.into(),
            channel_code: channel_code.into(),
            version_name: version_name.into(),
            version_code: version_code.into(),
            artifacts: Vec::new(),
            idempotency_key: None,
        }
    }

    pub fn with_artifacts(mut self, artifacts: Vec<AutomationArtifactSpec>) -> Self {
        self.artifacts = artifacts;
        self
    }

    pub fn with_idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}

/// Operator-scoped release inventory query.
///
/// Every filter is optional; blank values are normalized to "no filter" by the
/// service so an empty query string cannot become a `LIKE '%%'` full scan by
/// accident. `platform` filters by the platforms of the release's artifacts
/// (a release itself is platform-agnostic), which mirrors the client
/// distribution view the enterprise admin needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ListReleasesRequest {
    pub q: Option<String>,
    pub release_status: Option<String>,
    pub platform: Option<String>,
    pub channel_id: Option<String>,
    pub listing_id: Option<String>,
    pub cursor: Option<String>,
    pub page_size: Option<i32>,
}

impl ListReleasesRequest {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_q(mut self, q: impl Into<String>) -> Self {
        self.q = Some(q.into());
        self
    }

    pub fn with_release_status(mut self, status: impl Into<String>) -> Self {
        self.release_status = Some(status.into());
        self
    }

    pub fn with_platform(mut self, platform: impl Into<String>) -> Self {
        self.platform = Some(platform.into());
        self
    }

    pub fn with_channel_id(mut self, channel_id: impl Into<String>) -> Self {
        self.channel_id = Some(channel_id.into());
        self
    }

    pub fn with_listing_id(mut self, listing_id: impl Into<String>) -> Self {
        self.listing_id = Some(listing_id.into());
        self
    }

    pub fn with_cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    pub fn with_page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListReleaseArtifactsRequest {
    pub release_id: String,
    pub cursor: Option<String>,
    pub page_size: Option<i32>,
}

impl ListReleaseArtifactsRequest {
    pub fn new(release_id: impl Into<String>) -> Self {
        Self {
            release_id: release_id.into(),
            cursor: None,
            page_size: None,
        }
    }

    pub fn with_cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    pub fn with_page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }
}

/// Backend-admin download: mints a short-lived, single-use grant for the calling
/// operator and resolves the server-issued installer URL in one operation.
///
/// The console never builds a storage URL itself; the URL always comes from the
/// owning module's signing adapter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateAdminDownloadGrantRequest {
    pub artifact_id: String,
    pub idempotency_key: Option<String>,
}

impl CreateAdminDownloadGrantRequest {
    pub fn new(artifact_id: impl Into<String>) -> Self {
        Self {
            artifact_id: artifact_id.into(),
            idempotency_key: None,
        }
    }

    pub fn with_idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AutomationArtifactSpec {
    pub platform: String,
    pub architecture: String,
    pub package_format: String,
    pub drive_node_id: String,
    pub checksum_sha256: String,
    pub file_size_bytes: Option<String>,
}
