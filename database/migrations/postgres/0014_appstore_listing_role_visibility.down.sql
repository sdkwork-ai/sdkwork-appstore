-- sdkwork:migration
-- id: 0014_appstore_listing_role_visibility.down
-- engine: postgres
-- module: sdkwork-appstore
-- purpose: Reverse 0014_appstore_listing_role_visibility.
--
--   Drops the role grant and policy tables and the denormalized role flag.
--   Role assignments are not reconstructible from any other table, so the
--   caller MUST take a backup before applying this migration.
-- reversible: false
-- rollback: forward-fix (a dropped grant table loses role assignments; the
--   repair is to restore the backup and re-apply the up migration)
-- transactional: true
-- lock: exclusive on the grant/policy tables and appstore_application_listing
-- lock_timeout: 2s
-- statement_timeout: 60s

BEGIN;

DROP TABLE IF EXISTS appstore_listing_visibility_grant;
DROP TABLE IF EXISTS appstore_listing_visibility_policy;
ALTER TABLE appstore_application_listing DROP COLUMN IF EXISTS role_restricted;

COMMIT;
