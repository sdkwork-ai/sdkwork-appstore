//! SQL helpers for App Store listing role visibility.
//!
//! The grant table is read with the server-resolved viewer role list passed as
//! one JSON array parameter. This keeps one predicate shape for SQLite test
//! fixtures and PostgreSQL, while avoiding an `OR cardinality(roles) = 0`
//! escape hatch: an empty viewer role array naturally matches no grant.

use crate::db::dialect::AppstoreSqlDialect;
use crate::pool::AppstoreSqlxDb;

/// Canonical JSON array of viewer role codes (trim/lowercase/sort/dedupe).
pub(crate) fn viewer_roles_json(role_codes: &[String]) -> String {
    let normalized =
        sdkwork_utils_rust::data_visibility::normalize_role_codes(role_codes.iter().cloned());
    serde_json::to_string(&normalized).unwrap_or_else(|_| "[]".to_string())
}

fn role_array_select(db: &AppstoreSqlxDb) -> &'static str {
    match db.dialect {
        AppstoreSqlDialect::Postgres => "SELECT jsonb_array_elements_text(?::jsonb)",
        AppstoreSqlDialect::Sqlite => "SELECT value FROM json_each(?)",
    }
}

/// SQL predicate appended to a listing query only when the tenant policy is on.
///
/// `alias` is a compile-time constant chosen by repository code (never input).
/// The predicate consumes one `?` bind: the viewer role JSON array.
pub(crate) fn listing_role_predicate(db: &AppstoreSqlxDb, alias: &str) -> String {
    let roles = role_array_select(db);
    format!(
        "({alias}.role_restricted = FALSE OR EXISTS (
            SELECT 1 FROM appstore_listing_visibility_grant visibility_grant
            WHERE visibility_grant.tenant_id = {alias}.tenant_id
              AND visibility_grant.listing_id = {alias}.id
              AND visibility_grant.role_code IN ({roles})
        ))"
    )
}

/// Reads the tenant listing policy switch. Missing row = disabled.
pub(crate) async fn listing_role_restriction_enabled(
    db: &AppstoreSqlxDb,
    tenant_id: &str,
) -> Result<bool, String> {
    let sql = db.adapt_sql(
        "SELECT CAST(CASE WHEN role_restriction_enabled THEN 1 ELSE 0 END AS BIGINT) \
         FROM appstore_listing_visibility_policy WHERE tenant_id = ?",
    );
    let row: Option<(i64,)> = db
        .query_as::<(i64,)>(&sql)
        .bind(tenant_id)
        .fetch_optional(db)
        .await
        .map_err(|error| error.to_string())?;
    Ok(row.map(|(enabled,)| enabled != 0).unwrap_or(false))
}

/// One row of the tenant policy table.
#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct ListingVisibilityPolicyRow {
    pub role_restriction_enabled: bool,
    pub version: i64,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub updated_by: String,
}
