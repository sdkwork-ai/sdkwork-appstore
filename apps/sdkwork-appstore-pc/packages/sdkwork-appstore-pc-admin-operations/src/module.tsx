import {
  APPSTORE_ADMIN_PERMISSIONS,
  type AppstoreAdminCapabilityModule,
  type AppstoreAdminRouteDescriptor,
} from '@sdkwork/appstore-pc-admin-core';

import { APPSTORE_ADMIN_OPERATIONS_I18N_NAMESPACE } from './i18n';
import { DownloadGrantsPage } from './pages/DownloadGrantsPage';
import { ReleaseDetailPage } from './pages/ReleaseDetailPage';
import { ReleasesPage } from './pages/ReleasesPage';

const readPermissions = [APPSTORE_ADMIN_PERMISSIONS.listingsRead] as const;

const routes: readonly AppstoreAdminRouteDescriptor[] = [
  {
    id: 'releases',
    path: 'releases',
    requiredPermissions: readPermissions,
    render: () => <ReleasesPage />,
    nav: {
      labelKey: 'adminOperations.releases.title',
      icon: 'layers',
      group: 'application',
      order: 80,
    },
  },
  {
    id: 'release-detail',
    path: 'releases/:releaseId',
    requiredPermissions: readPermissions,
    render: () => <ReleaseDetailPage />,
  },
  {
    id: 'download-grants',
    path: 'downloads',
    requiredPermissions: readPermissions,
    render: () => <DownloadGrantsPage />,
    nav: {
      labelKey: 'adminOperations.downloads.title',
      icon: 'download',
      group: 'distribution',
      order: 10,
    },
  },
];

/**
 * Release and download operations capability module.
 *
 * Reads require `appstore.listings.admin.read`; the retire, rollout, and revoke
 * commands additionally evaluate `appstore.listings.admin` inside the pages. The
 * backend remains the authorization authority (`BACKEND_UI_SPEC.md` §7).
 */
export const appstoreAdminOperationsModule: AppstoreAdminCapabilityModule = {
  id: 'operations',
  titleKey: 'adminOperations.title',
  i18nNamespaces: [APPSTORE_ADMIN_OPERATIONS_I18N_NAMESPACE],
  routes,
};
