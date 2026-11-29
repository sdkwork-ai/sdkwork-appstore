export interface DownloadGrantDelivery {
  /** Server-signed, short-lived installer URL. */
  downloadUrl: string;
  downloadUrlExpiresAt: string;
  platform: string;
  architecture: string;
  packageFormat: string;
  fileSizeBytes: string;
  checksumSha256: string;
}
