use sdkwork_appstore_release_service::domain::commands::{
    CreateAdminDownloadGrantRequest, ListReleaseArtifactsRequest, ListReleasesRequest,
    RetrieveReleaseRequest,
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
