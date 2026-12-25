//! Typed request context accepted by the catalog service.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppstoreRequestContext {
    pub tenant_id: String,
    pub organization_id: Option<String>,
    pub user_id: Option<String>,
    pub request_id: String,
    pub permission_scopes: Vec<String>,
    pub role_codes: Vec<String>,
}

impl AppstoreRequestContext {
    pub fn tenant_scoped(tenant_id: impl Into<String>, request_id: impl Into<String>) -> Self {
        Self {
            tenant_id: tenant_id.into(),
            organization_id: None,
            user_id: None,
            request_id: request_id.into(),
            permission_scopes: Vec::new(),
            role_codes: Vec::new(),
        }
    }

    /// The resolved organization scope (`0` is the tenant-global bucket).
    pub fn organization_scope(&self) -> &str {
        self.organization_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or("0")
    }

    /// Clone of this context bound to another organization scope lane.
    pub fn with_organization_scope(&self, scope: &str) -> Self {
        let mut next = self.clone();
        next.organization_id = Some(scope.to_string());
        next
    }

    /// Positive organization login scope required by organization-bound
    /// import operations; a TENANT login (scope `0`) is rejected.
    pub fn require_organization_scope(&self) -> Result<String, crate::error::AppstoreServiceError> {
        let scope = self.organization_scope();
        if scope == "0" {
            return Err(
                crate::error::AppstoreServiceError::OrganizationScopeRequired(
                    "this operation requires an ORGANIZATION login".to_string(),
                ),
            );
        }
        Ok(scope.to_string())
    }
}
