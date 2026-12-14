import type { ListingDownloadProfile } from './listing-download-profile';
import type { MediaResource } from './media-resource';

export interface ListingDetail {
  id: string;
  appId?: string;
  appKey: string;
  displayName: string;
  subtitle?: string;
  listingSlug: string;
  pricingModel: 'FREE' | 'PAID' | 'FREEMIUM' | 'SUBSCRIPTION';
  icon?: MediaResource;
  /** Publisher display name of the listing owner. */
  developerName?: string;
  /** Localized short/full description preview. */
  description?: string;
  currentVersion?: string;
  fileSizeBytes?: string;
  whatsNewSummary?: string;
  releasedAt?: string;
  averageRating?: string;
  ratingCount?: number;
  /** Raw platform codes the app ships for (appstore_platform_dictionary). */
  platforms?: string[];
  /** Store application type of the owning appstore_app row. */
  appType?: string;
  /** Direct-open URL for web/H5 distributions; QR scan target. */
  accessUrl?: string;
  /** Per-platform scan/delivery links (appstore_app_platform qrUrl). */
  platformLinks?: Record<string, string>;
  downloadProfile?: ListingDownloadProfile;
  /** Whether this listing currently offers a remix download. True only when the listing is published and visible, a deployment binding maps its application to a deploy application with remix enabled, and that deploy application's source is READY. Unresolvable availability (no binding, deploy unreachable, unset integration) reports false. */
  remixable: boolean;
  listingStatus?: string;
  reviewStatus?: string;
  commentsThreadId?: string;
  /** Commerce catalog product id for paid checkout (cloudrouter/commerce domain). */
  commerceProductId?: string;
  currentReleaseId?: string;
  categories?: string[];
}
