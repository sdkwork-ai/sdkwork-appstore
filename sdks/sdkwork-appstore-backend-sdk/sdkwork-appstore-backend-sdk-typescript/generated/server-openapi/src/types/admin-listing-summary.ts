export interface AdminListingSummary {
  /** Every listing matching the caller scope and filters. */
  total: string;
  /** Matching listings whose listing_status is active. */
  published: string;
  /** Matching listings whose review_status is in_review. */
  inReview: string;
  /** Matching listings whose storefront_visibility is featured. */
  featured: string;
}
