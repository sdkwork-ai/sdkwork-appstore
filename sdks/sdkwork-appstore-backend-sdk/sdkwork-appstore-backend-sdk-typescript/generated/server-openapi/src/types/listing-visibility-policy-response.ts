import type { ListingVisibilityPolicy } from './listing-visibility-policy';

export interface ListingVisibilityPolicyResponse {
  code: 0;
  data: unknown & { item: ListingVisibilityPolicy; };
  /** Server-owned request correlation id. */
  traceId: string;
}
