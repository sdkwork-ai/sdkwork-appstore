import { describe, expect, it, vi } from 'vitest';
import type { SdkworkAppstoreBackendClient } from '@sdkwork/appstore-backend-sdk';

import { createAppstoreAdminDownloadGrantsPort } from './downloads';
import { createAppstoreAdminListingsPort } from './listings';
import { createAppstoreAdminReleasesPort, formatArtifactSize } from './releases';

/** Minimal nested fake of the generated backend client. */
function fakeClient() {
  const retire = vi.fn(async () => ({}));
  const rolloutUpdate = vi.fn(async () => ({}));
  const createGrant = vi.fn(async () => ({
    item: {
      delivery: {
        downloadUrl: 'https://drive.example/installer',
        downloadUrlExpiresAt: '2026-01-01T00:05:00Z',
        platform: 'windows',
        architecture: 'x64',
        packageFormat: 'msi',
        fileSizeBytes: '1024',
        checksumSha256: 'abc',
      },
    },
  }));
  const grantList = vi.fn(async () => ({
    items: [
      {
        id: 'grant-1',
        grantNo: 'DG-1',
        listingId: 'listing-1',
        releaseId: 'release-1',
        artifactId: 'artifact-1',
        userId: 'buyer-1',
        grantStatus: 'ACTIVE',
        grantReason: 'PURCHASE',
        downloadCount: 0,
        maxDownloadCount: 1,
      },
    ],
    pageInfo: { mode: 'cursor' as const, hasMore: false },
  }));
  const grantRevoke = vi.fn(async () => ({}));
  const listingStatusUpdate = vi.fn(async () => ({}));
  const releaseList = vi.fn(async () => ({
    items: [
      {
        id: 'release-1',
        releaseNo: 'RL-1',
        listingId: 'listing-1',
        channelId: 'stable',
        versionName: '1.2.0',
        versionCode: '120',
        releaseStatus: 'published',
        rollout: {
          releaseId: 'release-1',
          rolloutStrategy: 'staged',
          rolloutStatus: 'in_progress',
          targetPercentage: 30,
          currentPercentage: 30,
        },
      },
    ],
    pageInfo: { mode: 'cursor' as const, hasMore: false },
  }));
  const releaseRetrieve = vi.fn(async () => ({
    item: {
      id: 'release-1',
      releaseNo: 'RL-1',
      listingId: 'listing-1',
      channelId: 'stable',
      versionName: '1.2.0',
      versionCode: '120',
      releaseStatus: 'retired',
      retiredAt: '2026-01-01T00:00:00Z',
    },
  }));
  const artifactList = vi.fn(async () => ({
    items: [
      {
        id: 'artifact-1',
        artifactNo: 'AR-1',
        platform: 'windows',
        architecture: 'x64',
        packageFormat: 'msi',
        artifactStatus: 'verified',
        fileSizeBytes: '2048',
        contentType: 'application/octet-stream',
        checksumSha256: 'deadbeef',
      },
    ],
  }));

  const client = {
    releases: {
      appstore: {
        releases: {
          list: releaseList,
          retrieve: releaseRetrieve,
          artifacts: { list: artifactList },
          admin: { retire, rollout: { update: rolloutUpdate } },
        },
      },
    },
    downloadGrants: {
      appstore: {
        downloadGrants: {
          create: createGrant,
          admin: { list: grantList, revoke: grantRevoke },
        },
      },
    },
    listings: {
      appstore: {
        listings: {
          admin: { status: { update: listingStatusUpdate } },
        },
      },
    },
  };

  return {
    client: client as unknown as SdkworkAppstoreBackendClient,
    spies: {
      artifactList,
      createGrant,
      grantList,
      grantRevoke,
      listingStatusUpdate,
      releaseList,
      releaseRetrieve,
      retire,
      rolloutUpdate,
    },
  };
}

describe('release and download operator ports', () => {
  it('projects the release inventory including rollout state', async () => {
    const { client } = fakeClient();
    const port = createAppstoreAdminReleasesPort(client);

    const page = await port.listReleases({ releaseStatus: 'published' });

    expect(page.items).toHaveLength(1);
    expect(page.items[0]?.versionName).toBe('1.2.0');
    expect(page.items[0]?.releaseStatus).toBe('published');
    expect(page.items[0]?.rollout?.targetPercentage).toBe(30);
  });

  it('retires a release with the operator reason and an idempotency key', async () => {
    const { client, spies } = fakeClient();
    const port = createAppstoreAdminReleasesPort(client);

    await port.retireRelease('release-1', { reasonCode: 'security' });

    expect(spies.retire).toHaveBeenCalledTimes(1);
    const [releaseId, body, params] = spies.retire.mock.calls[0] as unknown as [
      string,
      Record<string, unknown>,
      { idempotencyKey: string },
    ];
    expect(releaseId).toBe('release-1');
    expect(body).toEqual({ reasonCode: 'security' });
    expect(params.idempotencyKey).toBeTruthy();
  });

  it('refuses a takedown without a reason before dispatching', async () => {
    const { client, spies } = fakeClient();
    const port = createAppstoreAdminReleasesPort(client);

    await expect(port.retireRelease('release-1', { reasonCode: '  ' })).rejects.toThrow(
      /reason is required/u,
    );
    expect(spies.retire).not.toHaveBeenCalled();
  });

  it('refuses a pause without a reason and an out-of-range percentage', async () => {
    const { client, spies } = fakeClient();
    const port = createAppstoreAdminReleasesPort(client);

    await expect(
      port.updateRollout('release-1', { rolloutStrategy: 'pause', targetPercentage: 30 }),
    ).rejects.toThrow(/reason is required/u);
    await expect(
      port.updateRollout('release-1', { rolloutStrategy: 'staged', targetPercentage: 140 }),
    ).rejects.toThrow(/between 0 and 100/u);
    expect(spies.rolloutUpdate).not.toHaveBeenCalled();
  });

  it('issues an admin download ticket from the server-signed delivery', async () => {
    const { client, spies } = fakeClient();
    const port = createAppstoreAdminReleasesPort(client);

    const ticket = await port.createDownloadTicket('artifact-1');

    expect(ticket?.downloadUrl).toBe('https://drive.example/installer');
    const [, params] = spies.createGrant.mock.calls[0] as unknown as [
      Record<string, unknown>,
      { idempotencyKey: string },
    ];
    expect(params.idempotencyKey).toBeTruthy();
  });

  it('lists download grants and revokes with a reason', async () => {
    const { client, spies } = fakeClient();
    const port = createAppstoreAdminDownloadGrantsPort(client);

    const page = await port.listGrants({ grantStatus: 'active' });
    expect(page.items[0]?.grantStatus).toBe('active');

    await port.revokeGrant('grant-1', { reasonDetail: 'leaked link' });
    const [grantId, body] = spies.grantRevoke.mock.calls[0] as unknown as [
      string,
      Record<string, unknown>,
    ];
    expect(grantId).toBe('grant-1');
    expect(body).toEqual({ reasonDetail: 'leaked link' });
  });

  it('requires a reason before suspending a listing', async () => {
    const { client, spies } = fakeClient();
    const port = createAppstoreAdminListingsPort(client);

    await expect(port.updateStatus('listing-1', { listingStatus: 'suspended' })).rejects.toThrow(
      /reason is required/u,
    );
    await port.updateStatus('listing-1', {
      listingStatus: 'suspended',
      reasonCode: 'policy_violation',
    });
    expect(spies.listingStatusUpdate).toHaveBeenCalledTimes(1);
  });

  it('formats installer sizes for the operator table', () => {
    expect(formatArtifactSize('2048')).toBe('2.0 KB');
    expect(formatArtifactSize('not-a-number')).toBe('not-a-number');
  });
});
