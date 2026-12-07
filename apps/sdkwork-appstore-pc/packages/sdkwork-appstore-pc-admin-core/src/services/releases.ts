import type { SdkworkAppstoreBackendClient } from '@sdkwork/appstore-backend-sdk';
import { uuid } from '@sdkwork/utils/id';

import { executeAdminOperation, requireAdminIdentifier } from './errors';
import {
  type AppstoreAdminPage,
  emptyPage,
  mapPage,
  normalizeToken,
  readNumber,
  readRecord,
  readRecords,
  readSingleRecord,
  readString,
} from './viewModel';

/**
 * Release and download operations owned by this port
 * (`docs/api/operation-catalog.md`; permissions `appstore.listings.admin.read`
 * for reads and `appstore.listings.admin` for lifecycle writes).
 */
export const APPSTORE_ADMIN_RELEASE_OPERATIONS = {
  listReleases: 'appstore.releases.list',
  retrieveRelease: 'appstore.releases.retrieve',
  listArtifacts: 'appstore.releases.artifacts.list',
  retireRelease: 'appstore.releases.admin.retire',
  updateRollout: 'appstore.releases.admin.rollout.update',
  createDownloadGrant: 'appstore.downloadGrants.create',
} as const;

/** Release lifecycle states the operator inventory reports. */
export const APPSTORE_ADMIN_RELEASE_STATUSES = [
  'draft',
  'submitted',
  'approved',
  'published',
  'retired',
] as const;

export type AppstoreAdminReleaseStatus = (typeof APPSTORE_ADMIN_RELEASE_STATUSES)[number];

/** A rendered release status: the closed lifecycle plus an unknown fallback. */
export type AppstoreAdminReleaseStatusView = AppstoreAdminReleaseStatus | 'unknown';

/**
 * Narrow a free-form filter value to a release status the backend accepts.
 * @param value - candidate status from a UI control or query string.
 */
export function toReleaseStatus(value: string | undefined): AppstoreAdminReleaseStatus | undefined {
  return APPSTORE_ADMIN_RELEASE_STATUSES.find((status) => status === value);
}

/** Rollout strategies accepted by the operator rollout command. */
export const APPSTORE_ADMIN_ROLLOUT_STRATEGIES = ['full', 'staged', 'pause'] as const;

export type AppstoreAdminRolloutStrategy =
  (typeof APPSTORE_ADMIN_ROLLOUT_STRATEGIES)[number];

/** One operator release row. */
export interface AppstoreAdminReleaseSummary {
  releaseId: string;
  releaseNo: string;
  listingId: string;
  channelId: string;
  versionName: string;
  versionCode: string;
  buildNumber?: string;
  releaseStatus: AppstoreAdminReleaseStatusView;
  minimumOsVersion?: string;
  publishedAt?: string;
  retiredAt?: string;
  updatedAt?: string;
  /** Operator detail read only: current delivery state of the release. */
  rollout?: AppstoreAdminReleaseRollout;
}

/** One installer artifact of a release. */
export interface AppstoreAdminReleaseArtifact {
  artifactId: string;
  artifactNo: string;
  platform: string;
  architecture: string;
  packageFormat: string;
  artifactStatus: string;
  fileSizeBytes: string;
  contentType: string;
  checksumSha256: string;
  minOsVersion?: string;
}

/** Operator view of one release rollout. */
export interface AppstoreAdminReleaseRollout {
  releaseId: string;
  rolloutStrategy: string;
  rolloutStatus: string;
  targetPercentage: number;
  currentPercentage: number;
  startedAt?: string;
  pausedAt?: string;
  completedAt?: string;
}

/** Server-minted installer delivery for one artifact. */
export interface AppstoreAdminDownloadTicket {
  downloadUrl: string;
  downloadUrlExpiresAt: string;
  platform: string;
  architecture: string;
  packageFormat: string;
  fileSizeBytes: string;
  checksumSha256: string;
}

export interface AppstoreAdminReleaseQuery {
  q?: string;
  releaseStatus?: string;
  platform?: string;
  channelId?: string;
  listingId?: string;
  cursor?: string;
  pageSize?: number;
}

/** Reason carried by a takedown; at least one field is required. */
export interface AppstoreAdminTakedownReason {
  reasonCode?: string;
  reasonDetail?: string;
}

export interface AppstoreAdminRolloutInput extends AppstoreAdminTakedownReason {
  rolloutStrategy: AppstoreAdminRolloutStrategy;
  targetPercentage: number;
  regionFilter?: string[];
}

/** Backend-admin release and download port. */
export interface AppstoreAdminReleasesPort {
  listReleases(
    query?: AppstoreAdminReleaseQuery,
  ): Promise<AppstoreAdminPage<AppstoreAdminReleaseSummary>>;
  getRelease(releaseId: string): Promise<AppstoreAdminReleaseSummary | undefined>;
  listArtifacts(releaseId: string): Promise<AppstoreAdminReleaseArtifact[]>;
  /** Retire one published version; the reason is recorded in the audit ledger. */
  retireRelease(releaseId: string, reason: AppstoreAdminTakedownReason): Promise<void>;
  /** Stage, resume, complete, or pause a rollout of a published release. */
  updateRollout(releaseId: string, input: AppstoreAdminRolloutInput): Promise<void>;
  /** Mint a short-lived download URL for one artifact. */
  createDownloadTicket(artifactId: string): Promise<AppstoreAdminDownloadTicket | undefined>;
}

/**
 * Build the release/download port over the generated backend client.
 * @param client - backend-admin client produced by the application bootstrap.
 */
export function createAppstoreAdminReleasesPort(
  client: SdkworkAppstoreBackendClient,
): AppstoreAdminReleasesPort {
  const operations = APPSTORE_ADMIN_RELEASE_OPERATIONS;

  return {
    async listReleases(query) {
      const payload = await executeAdminOperation(operations.listReleases, () =>
        client.releases.appstore.releases.list({
          ...(query?.q ? { q: query.q } : {}),
          ...(toReleaseStatus(query?.releaseStatus)
            ? { status: toReleaseStatus(query?.releaseStatus) }
            : {}),
          ...(query?.platform ? { platform: query.platform } : {}),
          ...(query?.channelId ? { channelId: query.channelId } : {}),
          ...(query?.listingId ? { listingId: query.listingId } : {}),
          ...(query?.cursor ? { cursor: query.cursor } : {}),
          ...(query?.pageSize === undefined ? {} : { pageSize: query.pageSize }),
        }),
      );
      if (!payload) {
        return emptyPage<AppstoreAdminReleaseSummary>();
      }
      return mapPage(payload, (record) => projectRelease(record));
    },

    async getRelease(releaseId) {
      const id = requireAdminIdentifier(releaseId, 'releaseId');
      const payload = await executeAdminOperation(operations.retrieveRelease, () =>
        client.releases.appstore.releases.retrieve(id),
      );
      const record = readSingleRecord(payload);
      return record ? projectRelease(record, id) : undefined;
    },

    async listArtifacts(releaseId) {
      const id = requireAdminIdentifier(releaseId, 'releaseId');
      const payload = await executeAdminOperation(operations.listArtifacts, () =>
        client.releases.appstore.releases.artifacts.list(id, { pageSize: 200 }),
      );
      return readRecords(payload).map((record) => projectArtifact(record));
    },

    async retireRelease(releaseId, reason) {
      const id = requireAdminIdentifier(releaseId, 'releaseId');
      requireTakedownReason(reason);
      await executeAdminOperation(operations.retireRelease, () =>
        client.releases.appstore.releases.admin.retire(
          id,
          {
            ...(reason.reasonCode?.trim() ? { reasonCode: reason.reasonCode.trim() } : {}),
            ...(reason.reasonDetail?.trim() ? { reasonDetail: reason.reasonDetail.trim() } : {}),
          },
          { idempotencyKey: uuid() },
        ),
      );
    },

    async updateRollout(releaseId, input) {
      const id = requireAdminIdentifier(releaseId, 'releaseId');
      if (input.rolloutStrategy === 'pause') {
        requireTakedownReason(input);
      }
      if (!Number.isInteger(input.targetPercentage) || input.targetPercentage < 0 || input.targetPercentage > 100) {
        throw new Error('targetPercentage must be an integer between 0 and 100');
      }
      await executeAdminOperation(operations.updateRollout, () =>
        client.releases.appstore.releases.admin.rollout.update(id, {
          rolloutStrategy: input.rolloutStrategy,
          targetPercentage: input.targetPercentage,
          ...(input.regionFilter && input.regionFilter.length > 0
            ? { regionFilter: input.regionFilter }
            : {}),
          ...(input.reasonCode?.trim() ? { reasonCode: input.reasonCode.trim() } : {}),
          ...(input.reasonDetail?.trim() ? { reasonDetail: input.reasonDetail.trim() } : {}),
        }),
      );
    },

    async createDownloadTicket(artifactId) {
      const id = requireAdminIdentifier(artifactId, 'artifactId');
      const payload = await executeAdminOperation(operations.createDownloadGrant, () =>
        client.downloadGrants.appstore.downloadGrants.create(
          { artifactId: id },
          { idempotencyKey: uuid() },
        ),
      );
      const record = readSingleRecord(payload);
      if (!record) {
        return undefined;
      }
      const delivery = readRecord(record, 'delivery') ?? record;
      return {
        downloadUrl: readString(delivery, 'downloadUrl', 'download_url'),
        downloadUrlExpiresAt: readString(delivery, 'downloadUrlExpiresAt', 'download_url_expires_at'),
        platform: readString(delivery, 'platform'),
        architecture: readString(delivery, 'architecture'),
        packageFormat: readString(delivery, 'packageFormat', 'package_format'),
        fileSizeBytes: readString(delivery, 'fileSizeBytes', 'file_size_bytes'),
        checksumSha256: readString(delivery, 'checksumSha256', 'checksum_sha256'),
      };
    },
  };
}

function requireTakedownReason(reason: AppstoreAdminTakedownReason): void {
  if (!reason.reasonCode?.trim() && !reason.reasonDetail?.trim()) {
    throw new Error('a takedown reason is required');
  }
}

function projectRelease(
  record: Record<string, unknown>,
  fallbackReleaseId?: string,
): AppstoreAdminReleaseSummary | undefined {
  const releaseId =
    readString(record, 'releaseId', 'release_id', 'id') || fallbackReleaseId || '';
  if (!releaseId) {
    return undefined;
  }
  const buildNumber = readString(record, 'buildNumber', 'build_number');
  const minimumOsVersion = readString(record, 'minimumOsVersion', 'minimum_os_version');
  const publishedAt = readString(record, 'publishedAt', 'published_at');
  const retiredAt = readString(record, 'retiredAt', 'retired_at');
  const updatedAt = readString(record, 'updatedAt', 'updated_at');
  const rolloutRecord = readRecord(record, 'rollout');
  return {
    releaseId,
    releaseNo: readString(record, 'releaseNo', 'release_no'),
    listingId: readString(record, 'listingId', 'listing_id'),
    channelId: readString(record, 'channelId', 'channel_id'),
    versionName: readString(record, 'versionName', 'version_name'),
    versionCode: readString(record, 'versionCode', 'version_code'),
    ...(buildNumber ? { buildNumber } : {}),
    releaseStatus:
      toReleaseStatus(
        normalizeToken(readString(record, 'releaseStatus', 'release_status', 'status')).toLowerCase(),
      ) ?? 'unknown',
    ...(minimumOsVersion ? { minimumOsVersion } : {}),
    ...(publishedAt ? { publishedAt } : {}),
    ...(retiredAt ? { retiredAt } : {}),
    ...(updatedAt ? { updatedAt } : {}),
    ...(rolloutRecord ? { rollout: projectRollout(rolloutRecord) } : {}),
  };
}

function projectArtifact(record: Record<string, unknown>): AppstoreAdminReleaseArtifact {
  const minOsVersion = readString(record, 'minOsVersion', 'min_os_version');
  return {
    artifactId: readString(record, 'artifactId', 'artifact_id', 'id'),
    artifactNo: readString(record, 'artifactNo', 'artifact_no'),
    platform: readString(record, 'platform'),
    architecture: readString(record, 'architecture'),
    packageFormat: readString(record, 'packageFormat', 'package_format'),
    artifactStatus: normalizeToken(
      readString(record, 'artifactStatus', 'artifact_status', 'status'),
      'UNKNOWN',
    ).toLowerCase(),
    fileSizeBytes: readString(record, 'fileSizeBytes', 'file_size_bytes'),
    contentType: readString(record, 'contentType', 'content_type'),
    checksumSha256: readString(record, 'checksumSha256', 'checksum_sha256'),
    ...(minOsVersion ? { minOsVersion } : {}),
  };
}

/** Human-readable installer size; falls back to the raw byte string. */
export function formatArtifactSize(fileSizeBytes: string): string {
  const bytes = Number(fileSizeBytes);
  if (!Number.isFinite(bytes) || bytes <= 0) {
    return fileSizeBytes;
  }
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  let value = bytes;
  let unitIndex = 0;
  while (value >= 1024 && unitIndex < units.length - 1) {
    value /= 1024;
    unitIndex += 1;
  }
  return `${value.toFixed(unitIndex === 0 ? 0 : 1)} ${units[unitIndex]}`;
}

/** Rollout percentage projection for a release detail header. */
export function projectRollout(record: Record<string, unknown>): AppstoreAdminReleaseRollout {
  return {
    releaseId: readString(record, 'releaseId', 'release_id'),
    rolloutStrategy: normalizeToken(
      readString(record, 'rolloutStrategy', 'rollout_strategy'),
      'UNKNOWN',
    ).toLowerCase(),
    rolloutStatus: normalizeToken(
      readString(record, 'rolloutStatus', 'rollout_status'),
      'UNKNOWN',
    ).toLowerCase(),
    targetPercentage: readNumber(record, 'targetPercentage', 'target_percentage') ?? 0,
    currentPercentage: readNumber(record, 'currentPercentage', 'current_percentage') ?? 0,
    ...(readString(record, 'startedAt', 'started_at')
      ? { startedAt: readString(record, 'startedAt', 'started_at') }
      : {}),
    ...(readString(record, 'pausedAt', 'paused_at')
      ? { pausedAt: readString(record, 'pausedAt', 'paused_at') }
      : {}),
    ...(readString(record, 'completedAt', 'completed_at')
      ? { completedAt: readString(record, 'completedAt', 'completed_at') }
      : {}),
  };
}
