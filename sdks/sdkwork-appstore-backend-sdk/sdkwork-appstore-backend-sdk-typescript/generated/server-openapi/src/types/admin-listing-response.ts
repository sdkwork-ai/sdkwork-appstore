import type { AdminListing } from './admin-listing';

export interface AdminListingResponse {
  code: 0;
  data: unknown & { item: AdminListing; };
  /** Server-owned request correlation id. */
  traceId: string;
}
