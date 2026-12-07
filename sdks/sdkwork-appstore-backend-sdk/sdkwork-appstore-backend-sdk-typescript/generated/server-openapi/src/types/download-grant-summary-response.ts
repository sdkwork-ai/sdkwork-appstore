import type { DownloadGrantSummary } from './download-grant-summary';

export interface DownloadGrantSummaryResponse {
  code: 0;
  data: unknown & { item: DownloadGrantSummary; };
  /** Server-owned request correlation id. */
  traceId: string;
}
