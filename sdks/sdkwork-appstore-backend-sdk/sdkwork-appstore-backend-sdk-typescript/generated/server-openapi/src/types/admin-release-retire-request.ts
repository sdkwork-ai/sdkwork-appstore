export interface AdminReleaseRetireRequest {
  /** Stable machine-readable reason. */
  reasonCode?: string;
  /** Operator note; at least one reason field is required. */
  reasonDetail?: string;
}
