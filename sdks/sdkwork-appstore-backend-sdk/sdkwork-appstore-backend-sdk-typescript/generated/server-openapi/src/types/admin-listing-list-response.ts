import type { AdminListing } from './admin-listing';
import type { PageInfo } from './page-info';

export interface AdminListingListResponse {
  code: 0;
  data: unknown & { items: AdminListing[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
