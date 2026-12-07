export interface AdminListingStatusUpdateRequest {
  /** Target operator-owned lifecycle state. */
  listingStatus: 'active' | 'suspended' | 'delisted';
  /** Stable machine-readable reason; required for suspend/delist. */
  reasonCode?: string;
  /** Operator note; required when reasonCode is absent. */
  reasonDetail?: string;
}
