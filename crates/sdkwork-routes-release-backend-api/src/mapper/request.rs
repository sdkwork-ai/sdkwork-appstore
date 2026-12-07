use sdkwork_appstore_release_service::domain::commands::{
    AdminRetireReleaseRequest, AdminUpdateRolloutRequest, CreateAdminDownloadGrantRequest,
    ListDownloadGrantsRequest, ListReleaseArtifactsRequest, ListReleasesRequest,
    RetrieveReleaseRequest, RevokeDownloadGrantRequest,
};

pub fn map_list_releases(
    q: Option<String>,
    release_status: Option<String>,
    platform: Option<String>,
    channel_id: Option<String>,
    listing_id: Option<String>,
    cursor: Option<String>,
    page_size: Option<i32>,
) -> ListReleasesRequest {
    let mut req = ListReleasesRequest::new();
    if let Some(v) = q {
        req = req.with_q(v);
    }
    if let Some(v) = release_status {
        req = req.with_release_status(v);
    }
    if let Some(v) = platform {
        req = req.with_platform(v);
    }
    if let Some(v) = channel_id {
        req = req.with_channel_id(v);
    }
    if let Some(v) = listing_id {
        req = req.with_listing_id(v);
    }
    if let Some(v) = cursor {
        req = req.with_cursor(v);
    }
    if let Some(v) = page_size {
        req = req.with_page_size(v);
    }
    req
}

pub fn map_retrieve_release(release_id: String) -> RetrieveReleaseRequest {
    RetrieveReleaseRequest::new(release_id)
}

pub fn map_list_release_artifacts(
    release_id: String,
    cursor: Option<String>,
    page_size: Option<i32>,
) -> ListReleaseArtifactsRequest {
    let mut req = ListReleaseArtifactsRequest::new(release_id);
    if let Some(v) = cursor {
        req = req.with_cursor(v);
    }
    if let Some(v) = page_size {
        req = req.with_page_size(v);
    }
    req
}

pub fn map_create_admin_download_grant(artifact_id: String) -> CreateAdminDownloadGrantRequest {
    CreateAdminDownloadGrantRequest::new(artifact_id)
}

pub fn map_admin_retire_release(
    release_id: String,
    reason_code: Option<String>,
    reason_detail: Option<String>,
) -> AdminRetireReleaseRequest {
    AdminRetireReleaseRequest::new(release_id).with_reason(reason_code, reason_detail)
}

pub fn map_admin_update_rollout(
    release_id: String,
    rollout_strategy: String,
    target_percentage: i32,
    region_filter: Option<Vec<String>>,
    device_filter: Option<serde_json::Value>,
    reason_code: Option<String>,
    reason_detail: Option<String>,
) -> AdminUpdateRolloutRequest {
    let mut request =
        AdminUpdateRolloutRequest::new(release_id, rollout_strategy, target_percentage)
            .with_reason(reason_code, reason_detail);
    if let Some(regions) = region_filter {
        request = request.with_region_filter(regions);
    }
    if let Some(filter) = device_filter {
        request = request.with_device_filter(filter);
    }
    request
}

pub fn map_list_download_grants(
    grant_status: Option<String>,
    listing_id: Option<String>,
    release_id: Option<String>,
    artifact_id: Option<String>,
    user_id: Option<String>,
    cursor: Option<String>,
    page_size: Option<i32>,
) -> ListDownloadGrantsRequest {
    let mut request = ListDownloadGrantsRequest::new();
    if let Some(value) = grant_status {
        request = request.with_grant_status(value);
    }
    if let Some(value) = listing_id {
        request = request.with_listing_id(value);
    }
    if let Some(value) = release_id {
        request = request.with_release_id(value);
    }
    if let Some(value) = artifact_id {
        request = request.with_artifact_id(value);
    }
    if let Some(value) = user_id {
        request = request.with_user_id(value);
    }
    if let Some(value) = cursor {
        request = request.with_cursor(value);
    }
    if let Some(value) = page_size {
        request = request.with_page_size(value);
    }
    request
}

pub fn map_revoke_download_grant(
    grant_id: String,
    reason_code: Option<String>,
    reason_detail: Option<String>,
) -> RevokeDownloadGrantRequest {
    RevokeDownloadGrantRequest::new(grant_id).with_reason(reason_code, reason_detail)
}
