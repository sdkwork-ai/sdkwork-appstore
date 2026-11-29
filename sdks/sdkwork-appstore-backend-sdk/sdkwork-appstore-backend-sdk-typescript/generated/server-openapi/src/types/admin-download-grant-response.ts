import type { AdminDownloadGrant } from './admin-download-grant';

export interface AdminDownloadGrantResponse {
  code: 0;
  data: unknown & { item: AdminDownloadGrant; };
  /** Server-owned request correlation id. */
  traceId: string;
}
