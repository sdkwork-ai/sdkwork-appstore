export interface DownloadGrantSummary {
  id: string;
  grantNo: string;
  listingId: string;
  releaseId: string;
  artifactId: string;
  userId?: string;
  grantStatus: string;
  grantReason: string;
  expiresAt: string;
  consumedAt?: string;
  downloadCount: number;
  maxDownloadCount: number;
  createdAt: string;
  updatedAt: string;
}
