import type { SdkworkAppstoreBackendClient } from '@sdkwork/appstore-backend-sdk';
import { uuid } from '@sdkwork/utils/id';

import { executeAdminOperation, requireAdminIdentifier } from './errors';
import {
  type AppstoreAdminPage,
  emptyPage,
  mapPage,
  normalizeToken,
  readNumber,
  readString,
} from './viewModel';
import type { AppstoreAdminTakedownReason } from './releases';

/**
 * Download-grant governance operations owned by this port
 * (`docs/api/operation-catalog.md`; read needs `appstore.listings.admin.read`,
 * revocation needs `appstore.listings.admin`).
 */
export const APPSTORE_ADMIN_DOWNLOAD_GRANT_OPERATIONS = {
  listGrants: 'appstore.downloadGrants.admin.list',
  revokeGrant: 'appstore.downloadGrants.admin.revoke',
} as const;

/** Grant lifecycle states the inventory filters on. */
export const APPSTORE_ADMIN_DOWNLOAD_GRANT_STATUSES = [
  'active',
  'consumed',
  'expired',
  'revoked',
] as const;

export type AppstoreAdminDownloadGrantStatus =
  (typeof APPSTORE_ADMIN_DOWNLOAD_GRANT_STATUSES)[number];

/** A rendered grant status: the closed lifecycle plus an unknown fallback. */
export type AppstoreAdminDownloadGrantStatusView = AppstoreAdminDownloadGrantStatus | 'unknown';

/**
 * Narrow a free-form filter value to a grant status the backend accepts.
 * @param value - candidate status from a UI control or query string.
 */
export function toDownloadGrantStatus(
  value: string | undefined,
): AppstoreAdminDownloadGrantStatus | undefined {
  return APPSTORE_ADMIN_DOWNLOAD_GRANT_STATUSES.find((status) => status === value);
}

/** One minted download authorisation. */
export interface AppstoreAdminDownloadGrant {
  grantId: string;
  grantNo: string;
  listingId: string;
  releaseId: string;
  artifactId: string;
  userId?: string;
  grantStatus: AppstoreAdminDownloadGrantStatusView;
  grantReason: string;
  expiresAt?: string;
  consumedAt?: string;
  downloadCount: number;
  maxDownloadCount: number;
  createdAt?: string;
}

export interface AppstoreAdminDownloadGrantQuery {
  grantStatus?: string;
  listingId?: string;
  releaseId?: string;
  artifactId?: string;
  userId?: string;
  cursor?: string;
  pageSize?: number;
}

/** Backend-admin download-grant inventory port. */
export interface AppstoreAdminDownloadGrantsPort {
  listGrants(
    query?: AppstoreAdminDownloadGrantQuery,
  ): Promise<AppstoreAdminPage<AppstoreAdminDownloadGrant>>;
  /** Revoke one grant; the reason is recorded in the audit ledger. */
  revokeGrant(grantId: string, reason: AppstoreAdminTakedownReason): Promise<void>;
}

/**
 * Build the download-grant port over the generated backend client.
 * @param client - backend-admin client produced by the application bootstrap.
 */
export function createAppstoreAdminDownloadGrantsPort(
  client: SdkworkAppstoreBackendClient,
): AppstoreAdminDownloadGrantsPort {
  const operations = APPSTORE_ADMIN_DOWNLOAD_GRANT_OPERATIONS;

  return {
    async listGrants(query) {
      const payload = await executeAdminOperation(operations.listGrants, () =>
        client.downloadGrants.appstore.downloadGrants.admin.list({
          ...(toDownloadGrantStatus(query?.grantStatus)
            ? { status: toDownloadGrantStatus(query?.grantStatus) }
            : {}),
          ...(query?.listingId ? { listingId: query.listingId } : {}),
          ...(query?.releaseId ? { releaseId: query.releaseId } : {}),
          ...(query?.artifactId ? { artifactId: query.artifactId } : {}),
          ...(query?.userId ? { userId: query.userId } : {}),
          ...(query?.cursor ? { cursor: query.cursor } : {}),
          ...(query?.pageSize === undefined ? {} : { pageSize: query.pageSize }),
        }),
      );
      if (!payload) {
        return emptyPage<AppstoreAdminDownloadGrant>();
      }
      return mapPage(payload, (record) => projectGrant(record));
    },

    async revokeGrant(grantId, reason) {
      const id = requireAdminIdentifier(grantId, 'grantId');
      if (!reason.reasonCode?.trim() && !reason.reasonDetail?.trim()) {
        throw new Error('a revocation reason is required');
      }
      await executeAdminOperation(operations.revokeGrant, () =>
        client.downloadGrants.appstore.downloadGrants.admin.revoke(
          id,
          {
            ...(reason.reasonCode?.trim() ? { reasonCode: reason.reasonCode.trim() } : {}),
            ...(reason.reasonDetail?.trim() ? { reasonDetail: reason.reasonDetail.trim() } : {}),
          },
          { idempotencyKey: uuid() },
        ),
      );
    },
  };
}

function projectGrant(
  record: Record<string, unknown>,
): AppstoreAdminDownloadGrant | undefined {
  const grantId = readString(record, 'grantId', 'grant_id', 'id');
  if (!grantId) {
    return undefined;
  }
  const userId = readString(record, 'userId', 'user_id');
  const expiresAt = readString(record, 'expiresAt', 'expires_at');
  const consumedAt = readString(record, 'consumedAt', 'consumed_at');
  const createdAt = readString(record, 'createdAt', 'created_at');
  return {
    grantId,
    grantNo: readString(record, 'grantNo', 'grant_no'),
    listingId: readString(record, 'listingId', 'listing_id'),
    releaseId: readString(record, 'releaseId', 'release_id'),
    artifactId: readString(record, 'artifactId', 'artifact_id'),
    ...(userId ? { userId } : {}),
    grantStatus:
      toDownloadGrantStatus(
        normalizeToken(readString(record, 'grantStatus', 'grant_status', 'status')).toLowerCase(),
      ) ?? 'unknown',
    grantReason: normalizeToken(readString(record, 'grantReason', 'grant_reason'), 'UNKNOWN').toLowerCase(),
    ...(expiresAt ? { expiresAt } : {}),
    ...(consumedAt ? { consumedAt } : {}),
    downloadCount: readNumber(record, 'downloadCount', 'download_count') ?? 0,
    maxDownloadCount: readNumber(record, 'maxDownloadCount', 'max_download_count') ?? 0,
    ...(createdAt ? { createdAt } : {}),
  };
}
