-- sdkwork:migration
-- id: 0013_application_download_profile.down
-- engine: postgres
-- module: sdkwork-appstore
-- purpose: Reverse 0013_application_download_profile.
--
--   Drops the operator-owned download profile table. The rows are operator
--   input and are not reconstructible from any other table, so the caller MUST
--   take a backup before applying this migration.
-- reversible: false
-- rollback: forward-fix (a dropped profile table loses operator input; the
--   repair is to restore the backup and re-apply the up migration)
-- transactional: true
-- lock: exclusive on appstore_application_download_profile
-- lock_timeout: 2s
-- statement_timeout: 60s

BEGIN;

DROP TABLE IF EXISTS appstore_application_download_profile;

COMMIT;
