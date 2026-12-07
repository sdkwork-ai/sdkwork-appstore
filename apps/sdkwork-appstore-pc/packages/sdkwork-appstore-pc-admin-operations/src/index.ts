/**
 * `@sdkwork/appstore-pc-admin-operations` — release and download lifecycle
 * capability for the App Store operator console.
 *
 * Owns its pages, components, routes, and locale fragments; backend access goes
 * exclusively through the `backend-admin` service ports published by
 * `@sdkwork/appstore-pc-admin-core`.
 */
export { appstoreAdminOperationsModule } from './module';
export {
  APPSTORE_ADMIN_OPERATIONS_I18N_NAMESPACE,
  adminOperationsEnUS,
  adminOperationsZhCN,
  appstoreAdminOperationsI18nBundle,
} from './i18n';

export { DownloadGrantsPage } from './pages/DownloadGrantsPage';
export { ReleaseDetailPage } from './pages/ReleaseDetailPage';
export { ReleasesPage } from './pages/ReleasesPage';
