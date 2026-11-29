import type { DownloadGrantDelivery } from './download-grant-delivery';

export interface AdminDownloadGrant {
  id: string;
  grantNo: string;
  listingId: string;
  releaseId: string;
  artifactId: string;
  grantStatus: string;
  grantReason: string;
  expiresAt: string;
  consumedAt?: string;
  downloadCount: number;
  maxDownloadCount: number;
  delivery: DownloadGrantDelivery;
}
