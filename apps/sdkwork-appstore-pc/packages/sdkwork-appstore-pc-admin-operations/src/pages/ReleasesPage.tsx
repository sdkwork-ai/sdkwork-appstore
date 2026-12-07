import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { useNavigate } from 'react-router-dom';
import { RefreshCw } from 'lucide-react';
import {
  APPSTORE_ADMIN_PERMISSIONS,
  APPSTORE_ADMIN_RELEASE_OPERATIONS,
  APPSTORE_ADMIN_RELEASE_STATUSES,
  APPSTORE_ADMIN_ROUTE_PREFIX,
  formatAdminDateTime,
  useAppstoreAdminQuery,
  useAppstoreAdminServices,
  type AppstoreAdminReleaseSummary,
} from '@sdkwork/appstore-pc-admin-core';
import {
  ADMIN_INPUT_CLASS,
  AdminActionButton,
  AdminDataTable,
  AdminFormField,
  AdminPageHeader,
  AdminPaginationBar,
  AdminStatePlaceholder,
  AdminToolbar,
  type AdminTableColumn,
} from '@sdkwork/appstore-pc-admin-shell';

import { ReleaseStatusBadge } from '../components/ReleaseStatusBadge';

const RELEASES_PAGE_SIZE = 50;

/**
 * `appstore.releases.list` — the operator release inventory.
 *
 * Every management state is visible (the publisher app-api only shows published
 * versions to non-publishers), newest first, cursor paginated.
 */
export function ReleasesPage() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const services = useAppstoreAdminServices();

  const [releaseStatus, setReleaseStatus] = useState('');
  const [q, setQ] = useState('');
  const [cursor, setCursor] = useState('');

  const query = useAppstoreAdminQuery(
    APPSTORE_ADMIN_RELEASE_OPERATIONS.listReleases,
    () =>
      services.releases.listReleases({
        ...(q.trim() ? { q: q.trim() } : {}),
        ...(releaseStatus ? { releaseStatus } : {}),
        ...(cursor ? { cursor } : {}),
        pageSize: RELEASES_PAGE_SIZE,
      }),
    [services, q, releaseStatus, cursor],
  );

  const items = query.data?.items ?? [];
  const pageInfo = query.data?.pageInfo ?? { mode: 'cursor' as const };

  const columns: readonly AdminTableColumn<AppstoreAdminReleaseSummary>[] = [
    {
      key: 'version',
      header: t('adminOperations.releases.columns.version'),
      render: (item) => (
        <div className="space-y-0.5">
          <div className="font-medium text-store-ink">{item.versionName || item.releaseNo}</div>
          <div className="text-xs text-store-ink-faint">{item.releaseNo}</div>
        </div>
      ),
    },
    {
      key: 'versionCode',
      header: t('adminOperations.releases.columns.versionCode'),
      render: (item) => <span className="font-mono text-xs">{item.versionCode}</span>,
    },
    {
      key: 'channel',
      header: t('adminOperations.releases.columns.channel'),
      render: (item) => item.channelId || t('adminShell.common.notAvailable'),
      hideBelowLarge: true,
    },
    {
      key: 'status',
      header: t('adminOperations.releases.columns.status'),
      render: (item) => <ReleaseStatusBadge status={item.releaseStatus} />,
    },
    {
      key: 'listing',
      header: t('adminOperations.releases.columns.listing'),
      render: (item) => <span className="font-mono text-xs">{item.listingId}</span>,
      hideBelowLarge: true,
    },
    {
      key: 'publishedAt',
      header: t('adminOperations.releases.columns.publishedAt'),
      render: (item) => formatAdminDateTime(item.publishedAt),
      hideBelowLarge: true,
    },
    {
      key: 'updatedAt',
      header: t('adminOperations.releases.columns.updatedAt'),
      render: (item) => formatAdminDateTime(item.updatedAt),
    },
    {
      key: 'actions',
      header: t('adminOperations.releases.columns.actions'),
      align: 'right',
      render: (item) => (
        <AdminActionButton
          onClick={() =>
            navigate(`${APPSTORE_ADMIN_ROUTE_PREFIX}/releases/${item.releaseId}`)
          }
          size="sm"
        >
          {t('adminOperations.releases.openDetail')}
        </AdminActionButton>
      ),
    },
  ];

  return (
    <div className="space-y-4">
      <AdminPageHeader
        description={t('adminOperations.releases.description')}
        title={t('adminOperations.releases.title')}
        actions={
          <AdminActionButton onClick={query.reload} disabled={query.loading}>
            <RefreshCw className={`h-3.5 w-3.5 ${query.loading ? 'animate-spin' : ''}`} />
            {t('adminShell.common.refresh')}
          </AdminActionButton>
        }
      />

      <AdminToolbar>
        <AdminFormField
          htmlFor="releases-status"
          label={t('adminOperations.releases.filterStatus')}
          layout="inline"
        >
          <select
            id="releases-status"
            className={ADMIN_INPUT_CLASS}
            value={releaseStatus}
            onChange={(event) => {
              setCursor('');
              setReleaseStatus(event.target.value);
            }}
          >
            <option value="">{t('adminOperations.releases.filterStatusAll')}</option>
            {APPSTORE_ADMIN_RELEASE_STATUSES.map((option) => (
              <option key={option} value={option}>
                {t(`adminOperations.releases.status.${option}`)}
              </option>
            ))}
          </select>
        </AdminFormField>
        <AdminFormField
          htmlFor="releases-search"
          label={t('adminOperations.releases.search')}
          layout="inline"
        >
          <input
            id="releases-search"
            className={ADMIN_INPUT_CLASS}
            placeholder={t('adminOperations.releases.searchPlaceholder')}
            value={q}
            onChange={(event) => {
              setCursor('');
              setQ(event.target.value);
            }}
          />
        </AdminFormField>
      </AdminToolbar>

      {query.error && items.length === 0 ? (
        <AdminStatePlaceholder
          description={t('adminOperations.releases.loadFailed')}
          kind="error"
          onRetry={query.reload}
        />
      ) : (
        <>
          <AdminDataTable
            caption={t('adminOperations.releases.title')}
            columns={columns}
            emptyContent={t('adminOperations.releases.empty')}
            loading={query.loading && items.length === 0}
            loadingContent={t('adminShell.common.loading')}
            rowKey={(item) => item.releaseId}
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
    </div>
  );
}
