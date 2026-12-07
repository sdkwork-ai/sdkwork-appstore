import type { DownloadGrantSummary } from './download-grant-summary';
import type { PageInfo } from './page-info';

export interface DownloadGrantPageResponse {
  code: 0;
  data: unknown & { items: DownloadGrantSummary[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
