use sdkwork_routes_release_backend_api::{backend_route_manifest, route_definitions};
use sdkwork_web_core::RouteAuth;

#[test]
fn backend_route_manifest_matches_route_definitions() {
    let manifest = backend_route_manifest();
    for entry in route_definitions() {
        let matched = manifest
            .match_route(entry.method, entry.path)
            .unwrap_or_else(|| {
                panic!(
                    "missing http route manifest for {} {}",
                    entry.method, entry.path
                )
            });
        assert_eq!(matched.auth, RouteAuth::DualToken);
        assert_eq!(matched.operation_id, entry.operation_id);
    }
}

#[test]
fn route_definitions_cover_the_operator_release_surface() {
    let operation_ids: Vec<&str> = route_definitions()
        .iter()
        .map(|entry| entry.operation_id)
        .collect();
    assert_eq!(
        operation_ids,
        vec![
            "appstore.releases.list",
            "appstore.releases.retrieve",
            "appstore.releases.artifacts.list",
            "appstore.releases.admin.retire",
            "appstore.releases.admin.rollout.update",
            "appstore.downloadGrants.create",
            "appstore.downloadGrants.admin.list",
            "appstore.downloadGrants.admin.revoke",
        ]
    );
}
