-- 020_app_download_profiles.sql — operator-owned download profile per application
-- (locale-neutral).
--
-- One row per application that ships a scannable lane. The row owns the two
-- scan targets the storefront download detail page (`/app/{appId}`) renders:
--
--   * mobile_app_qr_url  — the mobile-app code target
--   * miniprogram_qr_url — the mini-program code target, with the platform named
--
-- Both used to be read straight out of
-- `appstore_application_platform.config_json.qrUrl`, which
-- 013_app_platform_delivery.sql rebuilds on every apply. That file still owns
-- the per-lane scan targets (the platform matrix); this table owns the
-- application-level profile an operator edits. The backfill below derives the
-- initial profile from the matrix so a fresh database keeps its current QR
-- behaviour, and it never overwrites a row an operator has written
-- (`version > 0`).
--
-- Derivation:
--   * mobile target: the mobile store lanes in this order — android, ios,
--     ipados, harmonyos — first non-empty `qrUrl`.
--   * mini program: the first `miniprogram-*` lane in platform-code order;
--     `miniprogram_platform_code` drops the `miniprogram-` prefix.
--
-- Rows are rebuilt on every apply for the seeded tenant only, so a lane the
-- application stopped shipping does not keep a stale scan target. An operator
-- write (version bumped by the backend update operation) is preserved.
BEGIN;

DELETE FROM appstore_application_download_profile
WHERE tenant_id = '100001'
  AND version = 0;

INSERT INTO appstore_application_download_profile (
    id, tenant_id, organization_id, app_id,
    mobile_app_qr_url, miniprogram_qr_url, miniprogram_platform_code,
    updated_by, version, created_at, updated_at
)
SELECT
    'appdl-' || a.id,
    a.tenant_id,
    a.organization_id,
    a.id,
    mobile.qr_url,
    mini.qr_url,
    CASE
        WHEN mini.platform_code IS NULL THEN NULL
        ELSE SUBSTRING(mini.platform_code FROM LENGTH('miniprogram-') + 1)
    END,
    'seed',
    0,
    CURRENT_TIMESTAMP,
    CURRENT_TIMESTAMP
FROM appstore_application a
LEFT JOIN LATERAL (
    SELECT p.config_json->>'qrUrl' AS qr_url
    FROM appstore_application_platform p
    WHERE p.tenant_id = a.tenant_id
      AND p.app_id = a.id
      AND p.platform_status = 'active'
      AND p.platform_code IN ('android', 'ios', 'ipados', 'harmonyos')
      AND NULLIF(TRIM(p.config_json->>'qrUrl'), '') IS NOT NULL
    ORDER BY
        CASE p.platform_code
            WHEN 'android' THEN 0
            WHEN 'ios' THEN 1
            WHEN 'ipados' THEN 2
            ELSE 3
        END
    LIMIT 1
) mobile ON TRUE
LEFT JOIN LATERAL (
    SELECT
        p.platform_code,
        p.config_json->>'qrUrl' AS qr_url
    FROM appstore_application_platform p
    WHERE p.tenant_id = a.tenant_id
      AND p.app_id = a.id
      AND p.platform_status = 'active'
      AND p.platform_code LIKE 'miniprogram-%'
      AND NULLIF(TRIM(p.config_json->>'qrUrl'), '') IS NOT NULL
    ORDER BY p.platform_code
    LIMIT 1
) mini ON TRUE
WHERE a.tenant_id = '100001'
  AND (mobile.qr_url IS NOT NULL OR mini.qr_url IS NOT NULL)
ON CONFLICT (tenant_id, app_id) DO UPDATE SET
    mobile_app_qr_url = EXCLUDED.mobile_app_qr_url,
    miniprogram_qr_url = EXCLUDED.miniprogram_qr_url,
    miniprogram_platform_code = EXCLUDED.miniprogram_platform_code,
    updated_by = EXCLUDED.updated_by,
    updated_at = EXCLUDED.updated_at
WHERE appstore_application_download_profile.version = 0;

COMMIT;
