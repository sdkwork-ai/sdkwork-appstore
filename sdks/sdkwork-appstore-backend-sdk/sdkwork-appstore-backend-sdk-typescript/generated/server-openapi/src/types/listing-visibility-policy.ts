export interface ListingVisibilityPolicy {
  /** When false the per-listing grants are ignored. When true a listing with grants is visible only to a viewer holding one of the granted IAM roles; a listing without grants stays open to every role. */
  roleRestrictionEnabled: boolean;
  version: string;
  /** RFC 3339 timestamp; empty string before the first update. */
  updatedAt: string;
  /** Admin subject id; "0" before the first update. */
  updatedBy: string;
}
