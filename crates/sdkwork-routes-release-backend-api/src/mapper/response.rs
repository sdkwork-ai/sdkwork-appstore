use sdkwork_appstore_release_service::domain::models::{
    DownloadGrant, Release, ReleaseArtifact, ReleaseRollout,
};
use sdkwork_appstore_release_service::domain::results::{
    AdminDownloadDelivery, AdminDownloadGrantResult,
};

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReleaseResponse {
    id: String,
    release_no: String,
    listing_id: String,
    channel_id: String,
    version_name: String,
    version_code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    build_number: Option<String>,
    release_status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    minimum_os_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    submitted_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    approved_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    published_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    retired_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rollout: Option<RolloutResponse>,
    created_at: String,
    updated_at: String,
}

/// Operator artifact projection: storage internals (`driveNodeId`,
/// `mediaResourceId`) stay inside the module; only distribution facts the
/// console renders are published.
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReleaseArtifactResponse {
    id: String,
    artifact_no: String,
    release_id: String,
    platform: String,
    architecture: String,
    package_format: String,
    artifact_status: String,
    file_size_bytes: String,
    content_type: String,
    checksum_sha256: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    min_os_version: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DownloadGrantResponse {
    id: String,
    grant_no: String,
    listing_id: String,
    release_id: String,
    artifact_id: String,
    grant_status: String,
    grant_reason: String,
    expires_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    consumed_at: Option<String>,
    download_count: i32,
    max_download_count: i32,
    delivery: DeliveryResponse,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DeliveryResponse {
    download_url: String,
    download_url_expires_at: String,
    platform: String,
    architecture: String,
    package_format: String,
    file_size_bytes: String,
    checksum_sha256: String,
}

pub(crate) fn map_release(release: Release) -> ReleaseResponse {
    map_release_with_rollout(release, None)
}

pub(crate) fn map_release_with_rollout(
    release: Release,
    rollout: Option<ReleaseRollout>,
) -> ReleaseResponse {
    ReleaseResponse {
        id: release.id.0,
        release_no: release.release_no,
        listing_id: release.listing_id,
        channel_id: release.channel_id.0,
        version_name: release.version_name,
        version_code: release.version_code,
        build_number: release.build_number,
        release_status: release.release_status.as_str().to_string(),
        minimum_os_version: release.minimum_os_version,
        submitted_at: release.submitted_at.map(|value| value.to_rfc3339()),
        approved_at: release.approved_at.map(|value| value.to_rfc3339()),
        published_at: release.published_at.map(|value| value.to_rfc3339()),
        retired_at: release.retired_at.map(|value| value.to_rfc3339()),
        created_at: release.created_at.to_rfc3339(),
        updated_at: release.updated_at.to_rfc3339(),
        rollout: rollout.map(map_rollout),
    }
}

pub(crate) fn map_release_artifact(artifact: ReleaseArtifact) -> ReleaseArtifactResponse {
    ReleaseArtifactResponse {
        id: artifact.id.0,
        artifact_no: artifact.artifact_no,
        release_id: artifact.release_id.0,
        platform: artifact.platform,
        architecture: artifact.architecture,
        package_format: artifact.package_format,
        artifact_status: artifact.artifact_status.as_str().to_string(),
        file_size_bytes: artifact.file_size_bytes,
        content_type: artifact.content_type,
        checksum_sha256: artifact.checksum_sha256,
        min_os_version: artifact.min_os_version,
        created_at: artifact.created_at.to_rfc3339(),
        updated_at: artifact.updated_at.to_rfc3339(),
    }
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RolloutResponse {
    release_id: String,
    rollout_strategy: String,
    rollout_status: String,
    target_percentage: i32,
    current_percentage: i32,
    region_filter: Vec<String>,
    device_filter: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    started_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    completed_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    paused_at: Option<String>,
    created_at: String,
    updated_at: String,
}

pub(crate) fn map_rollout(rollout: ReleaseRollout) -> RolloutResponse {
    RolloutResponse {
        release_id: rollout.release_id.0,
        rollout_strategy: rollout.rollout_strategy.as_str().to_string(),
        rollout_status: rollout.rollout_status.as_str().to_string(),
        target_percentage: rollout.target_percentage,
        current_percentage: rollout.current_percentage,
        region_filter: rollout.region_filter,
        device_filter: rollout.device_filter,
        started_at: rollout.started_at.map(|value| value.to_rfc3339()),
        completed_at: rollout.completed_at.map(|value| value.to_rfc3339()),
        paused_at: rollout.paused_at.map(|value| value.to_rfc3339()),
        created_at: rollout.created_at.to_rfc3339(),
        updated_at: rollout.updated_at.to_rfc3339(),
    }
}

/// Grant inventory projection: the inventory answers "who was authorised to
/// download which artifact", so it never carries a download URL. A URL is only
/// minted by the explicit admin download operation.
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DownloadGrantSummaryResponse {
    id: String,
    grant_no: String,
    listing_id: String,
    release_id: String,
    artifact_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    user_id: Option<String>,
    grant_status: String,
    grant_reason: String,
    expires_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    consumed_at: Option<String>,
    download_count: i32,
    max_download_count: i32,
    created_at: String,
    updated_at: String,
}

pub(crate) fn map_download_grant_summary(grant: DownloadGrant) -> DownloadGrantSummaryResponse {
    DownloadGrantSummaryResponse {
        id: grant.id.0,
        grant_no: grant.grant_no,
        listing_id: grant.listing_id,
        release_id: grant.release_id.0,
        artifact_id: grant.artifact_id.0,
        user_id: grant.user_id,
        grant_status: grant.grant_status.as_str().to_string(),
        grant_reason: grant.grant_reason.as_str().to_string(),
        expires_at: grant.expires_at.to_rfc3339(),
        consumed_at: grant.consumed_at.map(|value| value.to_rfc3339()),
        download_count: grant.download_count,
        max_download_count: grant.max_download_count,
        created_at: grant.created_at.to_rfc3339(),
        updated_at: grant.updated_at.to_rfc3339(),
    }
}

pub(crate) fn map_admin_download_grant(result: AdminDownloadGrantResult) -> DownloadGrantResponse {
    let AdminDownloadGrantResult {
        grant, delivery, ..
    } = result;
    let AdminDownloadDelivery {
        download_url,
        download_url_expires_at,
        platform,
        architecture,
        package_format,
        file_size_bytes,
        checksum_sha256,
    } = delivery;
    let DownloadGrant {
        id,
        grant_no,
        listing_id,
        release_id,
        artifact_id,
        grant_status,
        grant_reason,
        expires_at,
        consumed_at,
        download_count,
        max_download_count,
        ..
    } = grant;
    DownloadGrantResponse {
        id: id.0,
        grant_no,
        listing_id,
        release_id: release_id.0,
        artifact_id: artifact_id.0,
        grant_status: grant_status.as_str().to_string(),
        grant_reason: grant_reason.as_str().to_string(),
        expires_at: expires_at.to_rfc3339(),
        consumed_at: consumed_at.map(|value| value.to_rfc3339()),
        download_count,
        max_download_count,
        delivery: DeliveryResponse {
            download_url,
            download_url_expires_at,
            platform,
            architecture,
            package_format,
            file_size_bytes,
            checksum_sha256,
        },
    }
}
