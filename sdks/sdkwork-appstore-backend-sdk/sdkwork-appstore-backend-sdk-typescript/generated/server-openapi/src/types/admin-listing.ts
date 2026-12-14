/** One operator inventory row: the flattened listing fields plus the display projection (displayName, iconMediaResourceId, categories) and the IAM role grant projection. */
export interface AdminListing {
  id: string;
  tenantId?: string;
  organizationId?: string;
  publisherId?: string;
  listingNo?: string;
  appId?: string;
  appKey?: string;
  listingSlug?: string;
  listingType?: string;
  pricingModel?: string;
  /** Listing optimistic-concurrency version bumped by every update. */
  version?: number;
  listingStatus?: string;
  storefrontVisibility?: string;
  reviewStatus?: string;
  primaryCategoryId?: string;
  defaultLocale?: string;
  ageRatingCode?: string;
  contentRatingJson?: Record<string, unknown>;
  officialWebsiteUrl?: string;
  supportUrl?: string;
  privacyPolicyUrl?: string;
  commentsThreadId?: string;
  commerceProductId?: string;
  currentReleaseId?: string;
  featuredScore?: number;
  averageRating?: string;
  ratingCount?: number;
  submittedAt?: string;
  publishedAt?: string;
  delistedAt?: string;
  deletedAt?: string;
  createdAt?: string;
  updatedAt?: string;
  platforms?: string[];
  accessUrl?: string;
  remixable?: boolean;
  displayName?: string;
  iconMediaResourceId?: string;
  categories?: { categoryId?: string; categoryCode?: string; displayName?: string; isPrimary?: boolean; }[];
  /** Canonical IAM role codes granted to this listing; an empty array means open to every role. Operators always see every listing, regardless of the tenant role-visibility policy. */
  allowedRoleCodes: string[];
}
