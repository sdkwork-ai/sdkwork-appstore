#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppstoreRequestContext {
    pub tenant_id: String,
    pub organization_id: String,
    pub user_id: String,
    pub request_id: String,
    pub trace_id: Option<String>,
    pub permission_scopes: Vec<String>,
    pub role_codes: Vec<String>,
}

impl AppstoreRequestContext {
    /// Clone of this context bound to another organization scope lane (`0` is
    /// the tenant-global bucket).
    pub fn with_organization_id(&self, organization_id: &str) -> Self {
        let mut next = self.clone();
        next.organization_id = organization_id.to_string();
        next
    }

    /// Positive organization login scope required by organization-bound import
    /// operations; a TENANT login (scope `0`) is rejected.
    pub fn require_organization_scope(&self) -> Result<String, crate::error::AppstoreServiceError> {
        let scope = self.organization_id.trim();
        if scope.is_empty() || scope == "0" {
            return Err(
                crate::error::AppstoreServiceError::OrganizationScopeRequired(
                    "this operation requires an ORGANIZATION login".to_string(),
                ),
            );
        }
        Ok(scope.to_string())
    }
}
