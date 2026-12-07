import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { useNavigate, useParams } from 'react-router-dom';
import { ArrowLeft, Download, RefreshCw } from 'lucide-react';
import {
  APPSTORE_ADMIN_PERMISSIONS,
  APPSTORE_ADMIN_RELEASE_OPERATIONS,
  APPSTORE_ADMIN_ROUTE_PREFIX,
  formatAdminDateTime,
  formatArtifactSize,
  useAppstoreAdminQuery,
  useAppstoreAdminServices,
  type AppstoreAdminDownloadTicket,
  type AppstoreAdminReleaseArtifact,
  type AppstoreAdminRolloutInput,
} from '@sdkwork/appstore-pc-admin-core';
import {
  AdminActionButton,
  AdminCommandError,
  AdminDataTable,
  AdminDetailList,
  AdminPageHeader,
  AdminSection,
  AdminStatePlaceholder,
  useAdminCommand,
  useAppstoreAdminPermission,
  type AdminTableColumn,
} from '@sdkwork/appstore-pc-admin-shell';

import { ReleaseRolloutDialog } from '../components/ReleaseRolloutDialog';
import { ReleaseStatusBadge } from '../components/ReleaseStatusBadge';
import { ReleaseTakedownDialog } from '../components/ReleaseTakedownDialog';

/**
 * `appstore.releases.retrieve` + `appstore.releases.artifacts.list` — one
 * release, its installers, and its delivery controls.
 *
 * This is the operator's own copy/download escape hatch: when a publisher cannot
 * reproduce a packaging defect, the operator mints a short-lived grant and
 * downloads exactly the artifact under review without leaving the console.
 */
export function ReleaseDetailPage() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { releaseId = '' } = useParams();
  const services = useAppstoreAdminServices();
  const canManage = useAppstoreAdminPermission(APPSTORE_ADMIN_PERMISSIONS.listingsManage);

  const [downloadingArtifactId, setDownloadingArtifactId] = useState('');
  const [ticket, setTicket] = useState<AppstoreAdminDownloadTicket | undefined>(undefined);
  const [retiring, setRetiring] = useState(false);
  const [adjustingRollout, setAdjustingRollout] = useState(false);
  const downloadCommand = useAdminCommand(APPSTORE_ADMIN_RELEASE_OPERATIONS.createDownloadGrant);

  const releaseQuery = useAppstoreAdminQuery(
    APPSTORE_ADMIN_RELEASE_OPERATIONS.retrieveRelease,
    () => services.releases.getRelease(releaseId),
    [services, releaseId],
  );
  const artifactsQuery = useAppstoreAdminQuery(
    APPSTORE_ADMIN_RELEASE_OPERATIONS.listArtifacts,
    () => services.releases.listArtifacts(releaseId),
    [services, releaseId],
  );

  const release = releaseQuery.data;
  const artifacts = artifactsQuery.data ?? [];
  const loading = releaseQuery.loading && !release;

  const issueDownload = async (artifact: AppstoreAdminReleaseArtifact) => {
    setTicket(undefined);
    setDownloadingArtifactId(artifact.artifactId);
    const succeeded = await downloadCommand.run(async () => {
      const issued = await services.releases.createDownloadTicket(artifact.artifactId);
      setTicket(issued);
    });
    setDownloadingArtifactId('');
    if (!succeeded) {
      return;
    }
  };

  const retire = (reason: { reasonCode?: string; reasonDetail?: string }) =>
    services.releases.retireRelease(releaseId, reason);

  const adjustRollout = (input: AppstoreAdminRolloutInput) =>
    services.releases.updateRollout(releaseId, input);

  const artifactColumns: readonly AdminTableColumn<AppstoreAdminReleaseArtifact>[] = [
    {
      key: 'platform',
      header: t('adminOperations.detail.artifactColumns.platform'),
      render: (item) =>
        `${item.platform || t('adminShell.common.notAvailable')} / ${item.architecture || t('adminShell.common.notAvailable')}`,
    },
    {
      key: 'format',
      header: t('adminOperations.detail.artifactColumns.format'),
      render: (item) => item.packageFormat || t('adminShell.common.notAvailable'),
    },
    {
      key: 'size',
      header: t('adminOperations.detail.artifactColumns.size'),
      render: (item) => formatArtifactSize(item.fileSizeBytes),
    },
    {
      key: 'status',
      header: t('adminOperations.detail.artifactColumns.status'),
      render: (item) => item.artifactStatus,
    },
    {
      key: 'checksum',
      header: t('adminOperations.detail.artifactColumns.checksum'),
      hideBelowLarge: true,
      render: (item) => (
        <span className="font-mono text-xs text-store-ink-faint">
          {item.checksumSha256 ? `${item.checksumSha256.slice(0, 16)}…` : t('adminShell.common.notAvailable')}
        </span>
      ),
    },
    {
      key: 'actions',
      header: t('adminOperations.detail.artifactColumns.actions'),
      align: 'right',
      render: (item) => (
        <AdminActionButton
          disabled={!canManage || downloadingArtifactId === item.artifactId}
          onClick={() => void issueDownload(item)}
          size="sm"
        >
          <Download className="h-3.5 w-3.5" />
          {downloadingArtifactId === item.artifactId
            ? t('adminOperations.detail.downloading')
            : t('adminOperations.detail.download')}
        </AdminActionButton>
      ),
    },
  ];

  if (releaseQuery.error && !release) {
    return (
      <AdminStatePlaceholder
        description={t('adminOperations.detail.loadFailed')}
        kind="error"
        onRetry={releaseQuery.reload}
      />
    );
  }

  if (!loading && !release) {
    return (
      <AdminStatePlaceholder
        description={t('adminOperations.detail.notFound')}
        kind="notFound"
        onRetry={releaseQuery.reload}
      />
    );
  }

  const retired = release?.releaseStatus === 'retired';

  return (
    <div className="space-y-4">
      <AdminPageHeader
        description={release ? `${release.releaseNo} · ${release.versionName}` : undefined}
        title={t('adminOperations.detail.title')}
        actions={
          <>
            <AdminActionButton
              onClick={() => navigate(`${APPSTORE_ADMIN_ROUTE_PREFIX}/releases`)}
            >
              <ArrowLeft className="h-3.5 w-3.5" />
              {t('adminOperations.detail.back')}
            </AdminActionButton>
            <AdminActionButton onClick={releaseQuery.reload} disabled={releaseQuery.loading}>
              <RefreshCw className={`h-3.5 w-3.5 ${releaseQuery.loading ? 'animate-spin' : ''}`} />
              {t('adminShell.common.refresh')}
            </AdminActionButton>
          </>
        }
      />

      {release ? (
        <>
          <AdminSection title={t('adminOperations.detail.basic')}>
            <AdminDetailList
              entries={[
                {
                  label: t('adminOperations.detail.fields.status'),
                  value: <ReleaseStatusBadge status={release.releaseStatus} />,
                },
                {
                  label: t('adminOperations.detail.fields.version'),
                  value: release.versionName || release.releaseNo,
                },
                {
                  label: t('adminOperations.detail.fields.versionCode'),
                  value: release.versionCode,
                },
                {
                  label: t('adminOperations.detail.fields.channelId'),
                  value: release.channelId,
                },
                {
                  label: t('adminOperations.detail.fields.listingId'),
                  value: release.listingId,
                },
                {
                  label: t('adminOperations.detail.fields.publishedAt'),
                  value: formatAdminDateTime(release.publishedAt),
                },
                {
                  label: t('adminOperations.detail.fields.retiredAt'),
                  value: formatAdminDateTime(release.retiredAt),
                },
                {
                  label: t('adminOperations.detail.fields.minimumOsVersion'),
                  value: release.minimumOsVersion,
                },
              ]}
            />
            {retired ? (
              <p className="mt-3 text-sm text-store-ink-soft">{t('adminOperations.detail.retiredNotice')}</p>
            ) : null}
            {canManage && !retired ? (
              <div className="mt-3 flex flex-wrap gap-2">
                <AdminActionButton onClick={() => setRetiring(true)} variant="danger" size="sm">
                  {t('adminOperations.detail.retire')}
                </AdminActionButton>
                <AdminActionButton onClick={() => setAdjustingRollout(true)} size="sm">
                  {t('adminOperations.detail.rolloutManage')}
                </AdminActionButton>
              </div>
            ) : null}
          </AdminSection>

          <AdminSection title={t('adminOperations.detail.artifacts')}>
            <AdminDataTable
              caption={t('adminOperations.detail.artifacts')}
              columns={artifactColumns}
              emptyContent={t('adminOperations.detail.artifactsEmpty')}
              loading={artifactsQuery.loading && artifacts.length === 0}
              loadingContent={t('adminShell.common.loading')}
              rowKey={(item) => item.artifactId}
              rows={artifacts}
            />
            {ticket ? (
              <p className="mt-2 text-sm text-store-success">
                {t('adminOperations.detail.downloadIssued')}{' '}
                <a className="underline" href={ticket.downloadUrl} rel="noreferrer" target="_blank">
                  {ticket.downloadUrl}
                </a>
              </p>
            ) : null}
            <AdminCommandError error={downloadCommand.error} />
          </AdminSection>
        </>
      ) : (
        <AdminStatePlaceholder kind="loading" />
      )}

      {retiring ? (
        <ReleaseTakedownDialog
          description={t('adminOperations.retireDialog.description')}
          open
          operationId={APPSTORE_ADMIN_RELEASE_OPERATIONS.retireRelease}
          submitLabel={t('adminOperations.retireDialog.submit')}
          title={t('adminOperations.retireDialog.title')}
          onClose={() => {
            setRetiring(false);
            releaseQuery.reload();
          }}
          onSubmit={retire}
        />
      ) : null}

      {adjustingRollout ? (
        <ReleaseRolloutDialog
          currentPercentage={release?.rollout?.currentPercentage ?? 100}
          open
          releaseId={releaseId}
          onClose={() => {
            setAdjustingRollout(false);
            releaseQuery.reload();
          }}
          onSubmit={adjustRollout}
        />
      ) : null}
    </div>
  );
}
