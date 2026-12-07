import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { RefreshCw } from 'lucide-react';
import {
  APPSTORE_ADMIN_DOWNLOAD_GRANT_OPERATIONS,
  APPSTORE_ADMIN_DOWNLOAD_GRANT_STATUSES,
  APPSTORE_ADMIN_PERMISSIONS,
  formatAdminDateTime,
  useAppstoreAdminQuery,
  useAppstoreAdminServices,
  type AppstoreAdminDownloadGrant,
} from '@sdkwork/appstore-pc-admin-core';
import {
  ADMIN_INPUT_CLASS,
  AdminActionButton,
  AdminDataTable,
  AdminFormField,
  AdminPageHeader,
  AdminPaginationBar,
  AdminStatePlaceholder,
  AdminStatusBadge,
  AdminToolbar,
  useAppstoreAdminPermission,
  type AdminStatusTone,
  type AdminTableColumn,
} from '@sdkwork/appstore-pc-admin-shell';

import { DownloadGrantRevokeDialog } from '../components/DownloadGrantRevokeDialog';

const GRANTS_PAGE_SIZE = 50;

const GRANT_STATUS_TONES: Record<string, AdminStatusTone> = {
  active: 'positive',
  consumed: 'neutral',
  expired: 'neutral',
  revoked: 'critical',
  unknown: 'neutral',
};

/**
 * `appstore.downloadGrants.admin.list` — the download authorisation inventory.
 *
 * Every paid or entitled installer download is backed by one grant, so this page
 * is the operator's answer to "who was allowed to download this build, and is
 * that authorisation still valid".
 */
export function DownloadGrantsPage() {
  const { t } = useTranslation();
  const services = useAppstoreAdminServices();
  const canManage = useAppstoreAdminPermission(APPSTORE_ADMIN_PERMISSIONS.listingsManage);

  const [grantStatus, setGrantStatus] = useState('');
  const [listingId, setListingId] = useState('');
  const [releaseId, setReleaseId] = useState('');
  const [cursor, setCursor] = useState('');
  const [revoking, setRevoking] = useState<AppstoreAdminDownloadGrant | undefined>(undefined);

  const query = useAppstoreAdminQuery(
    APPSTORE_ADMIN_DOWNLOAD_GRANT_OPERATIONS.listGrants,
    () =>
      services.downloadGrants.listGrants({
        ...(grantStatus ? { grantStatus } : {}),
        ...(listingId.trim() ? { listingId: listingId.trim() } : {}),
        ...(releaseId.trim() ? { releaseId: releaseId.trim() } : {}),
        ...(cursor ? { cursor } : {}),
        pageSize: GRANTS_PAGE_SIZE,
      }),
    [services, grantStatus, listingId, releaseId, cursor],
  );

  const items = query.data?.items ?? [];
  const pageInfo = query.data?.pageInfo ?? { mode: 'cursor' as const };

  const columns: readonly AdminTableColumn<AppstoreAdminDownloadGrant>[] = [
    {
      key: 'grantNo',
      header: t('adminOperations.downloads.columns.grantNo'),
      render: (item) => (
        <span className="font-mono text-xs">{item.grantNo || item.grantId}</span>
      ),
    },
    {
      key: 'listing',
      header: t('adminOperations.downloads.columns.listing'),
      render: (item) => <span className="font-mono text-xs">{item.listingId}</span>,
      hideBelowLarge: true,
    },
    {
      key: 'release',
      header: t('adminOperations.downloads.columns.release'),
      render: (item) => <span className="font-mono text-xs">{item.releaseId}</span>,
      hideBelowLarge: true,
    },
    {
      key: 'user',
      header: t('adminOperations.downloads.columns.user'),
      render: (item) => item.userId || t('adminShell.common.notAvailable'),
      hideBelowLarge: true,
    },
    {
      key: 'status',
      header: t('adminOperations.downloads.columns.status'),
      render: (item) => {
        const status = item.grantStatus.toLowerCase();
        const label = t(`adminOperations.downloads.status.${status}`, {
          defaultValue: t('adminOperations.downloads.status.unknown'),
        });
        return (
          <AdminStatusBadge label={label} tone={GRANT_STATUS_TONES[status] ?? 'neutral'} />
        );
      },
    },
    {
      key: 'usage',
      header: t('adminOperations.downloads.columns.usage'),
      render: (item) => `${item.downloadCount} / ${item.maxDownloadCount}`,
      hideBelowLarge: true,
    },
    {
      key: 'expiresAt',
      header: t('adminOperations.downloads.columns.expiresAt'),
      render: (item) => formatAdminDateTime(item.expiresAt),
    },
    {
      key: 'actions',
      header: t('adminOperations.downloads.columns.actions'),
      align: 'right',
      render: (item) =>
        canManage && item.grantStatus.toLowerCase() === 'active' ? (
          <AdminActionButton onClick={() => setRevoking(item)} size="sm" variant="danger">
            {t('adminOperations.downloads.revoke')}
          </AdminActionButton>
        ) : (
          <span className="text-xs text-store-ink-faint">{t('adminShell.common.notAvailable')}</span>
        ),
    },
  ];

  return (
    <div className="space-y-4">
      <AdminPageHeader
        description={t('adminOperations.downloads.description')}
        title={t('adminOperations.downloads.title')}
        actions={
          <AdminActionButton onClick={query.reload} disabled={query.loading}>
            <RefreshCw className={`h-3.5 w-3.5 ${query.loading ? 'animate-spin' : ''}`} />
            {t('adminShell.common.refresh')}
          </AdminActionButton>
        }
      />

      <AdminToolbar>
        <AdminFormField
          htmlFor="grants-status"
          label={t('adminOperations.downloads.filterStatus')}
          layout="inline"
        >
          <select
            id="grants-status"
            className={ADMIN_INPUT_CLASS}
            value={grantStatus}
            onChange={(event) => {
              setCursor('');
              setGrantStatus(event.target.value);
            }}
          >
            <option value="">{t('adminOperations.downloads.filterStatusAll')}</option>
            {APPSTORE_ADMIN_DOWNLOAD_GRANT_STATUSES.map((option) => (
              <option key={option} value={option}>
                {t(`adminOperations.downloads.status.${option}`)}
              </option>
            ))}
          </select>
        </AdminFormField>
        <AdminFormField
          htmlFor="grants-listing"
          label={t('adminOperations.downloads.filterListing')}
          layout="inline"
        >
          <input
            id="grants-listing"
            className={ADMIN_INPUT_CLASS}
            value={listingId}
            onChange={(event) => {
              setCursor('');
              setListingId(event.target.value);
            }}
          />
        </AdminFormField>
        <AdminFormField
          htmlFor="grants-release"
          label={t('adminOperations.downloads.filterRelease')}
          layout="inline"
        >
          <input
            id="grants-release"
            className={ADMIN_INPUT_CLASS}
            value={releaseId}
            onChange={(event) => {
              setCursor('');
              setReleaseId(event.target.value);
            }}
          />
        </AdminFormField>
      </AdminToolbar>

      {query.error && items.length === 0 ? (
        <AdminStatePlaceholder
          description={t('adminOperations.downloads.loadFailed')}
          kind="error"
          onRetry={query.reload}
        />
      ) : (
        <>
          <AdminDataTable
            caption={t('adminOperations.downloads.title')}
            columns={columns}
            emptyContent={t('adminOperations.downloads.empty')}
            loading={query.loading && items.length === 0}
            loadingContent={t('adminShell.common.loading')}
            rowKey={(item) => item.grantId}
            rows={items}
          />
          <AdminPaginationBar
            cursorApplied={Boolean(cursor)}
            loadedCount={items.length}
            loading={query.loading}
            onNext={setCursor}
            onReset={() => setCursor('')}
            pageInfo={pageInfo}
          />
        </>
      )}

      {revoking ? (
        <DownloadGrantRevokeDialog
          grant={revoking}
          open
          onClose={() => {
            setRevoking(undefined);
            query.reload();
          }}
        />
      ) : null}
    </div>
  );
}
