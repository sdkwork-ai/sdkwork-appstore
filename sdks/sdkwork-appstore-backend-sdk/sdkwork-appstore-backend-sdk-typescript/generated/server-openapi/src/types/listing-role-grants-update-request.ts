export interface ListingRoleGrantsUpdateRequest {
  /** Complete replacement grant list. Empty clears all grants and makes the listing open to every role. Values are trimmed, lowercased, sorted and de-duplicated before validation. */
  allowedRoleCodes: string[];
  /** Listing version the caller last read; a mismatch answers 409. */
  expectedVersion: number;
}
