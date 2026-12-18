import type { AdminListingSummary } from './admin-listing-summary';

export interface AdminListingSummaryResponse {
  code: 0;
  data: unknown & AdminListingSummary;
  /** Server-owned request correlation id. */
  traceId: string;
}
