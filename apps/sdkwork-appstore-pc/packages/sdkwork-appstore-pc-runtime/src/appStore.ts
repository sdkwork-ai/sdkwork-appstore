import type { AppStoreClient, CommentsAppClient } from '@sdkwork/appstore-pc-core';
import {
  configureAppStoreServicePort,
  type AppStoreServicePort,
} from '@sdkwork/appstore-pc-core';

import type {
  AppDownloadProfile,
  AppItem,
  EditorialCollection,
  EventItem,
  ListingRemixDownload,
  Review,
  SpecReviewSubmitInput,
} from '../types';

/** Bounded storefront page for catalog grid views (PAGINATION_SPEC §3: max 200,
 * keep interactive surfaces small). */
const storefrontPageSize = 50;
const catalogPageMax = 200;
const reviewPageSize = 20;

/**
 * Comments owner kind of a per-spec evaluation thread. Each spec of a
 * multi-spec AI evaluation app owns one thread keyed by
 * `{listingId}:{specId}`, so ratings and comments never mix across specs.
 */
const specThreadOwnerKind = 'appstore-listing-spec';

function specThreadOwnerId(appId: string, specId: string): string {
  return `${appId}:${specId}`;
}

interface CategoryRef {
  id: string;
  code: string;
  displayName: string;
}

/** Deterministic visual mapping (Lucide icon + Tailwind gradient) per storefront category. */
const categoryVisuals: Record<string, { icon: string; color: string }> = {
  'ai-assistants': { icon: 'Sparkles', color: 'bg-store-brand' },
  'ai-coding': { icon: 'Code', color: 'bg-slate-900' },
  'ai-creative': { icon: 'Palette', color: 'bg-fuchsia-600' },
  'ai-productivity': { icon: 'Briefcase', color: 'bg-store-info' },
  'ai-games': { icon: 'Gamepad2', color: 'bg-store-danger' },
  'ai-model-eval': { icon: 'FlaskConical', color: 'bg-violet-600' },
  'board-games': { icon: 'Dices', color: 'bg-store-warning' },
  'mini-games': { icon: 'Smartphone', color: 'bg-store-info' },
  'mobile-games': { icon: 'Gamepad', color: 'bg-store-brand' },
  office: { icon: 'Briefcase', color: 'bg-sky-700' },
  utilities: { icon: 'Wrench', color: 'bg-store-brand' },
  apps: { icon: 'AppWindow', color: 'bg-gray-800' },
  games: { icon: 'Gamepad2', color: 'bg-store-success' },
  tools: { icon: 'Wrench', color: 'bg-orange-700' },
  productivity: { icon: 'Zap', color: 'bg-violet-600' },
  education: { icon: 'GraduationCap', color: 'bg-store-info' },
  entertainment: { icon: 'Clapperboard', color: 'bg-pink-700' },
};
const fallbackVisual = { icon: 'AppWindow', color: 'bg-slate-600' };

export function configureAppstorePcAppStore(
  client: AppStoreClient,
  comments: CommentsAppClient,
): void {
  configureAppStoreServicePort(createAppStoreServicePort(client, comments));
}

export function createAppStoreServicePort(
  client: AppStoreClient,
  comments: CommentsAppClient,
): AppStoreServicePort {
  let categoryCache: CategoryRef[] | null = null;

  async function getCategories(): Promise<CategoryRef[]> {
    if (categoryCache) {
      return categoryCache;
    }
    const response = await client.catalog.listCategories({ limit: 200, locale: 'zh-CN' });
    const items = readPageItems<Record<string, unknown>>(response);
    categoryCache = items.map((item) => {
      // The catalog wraps each row as `{ category: { … }, localizations: […] }`;
      // the identity fields live on the nested record.
      const record = readCategoryRecord(item);
      return {
        id: readString(record, 'id'),
        code: readString(record, 'categoryCode', 'category_code'),
        displayName: readLocalizedName(item) || readString(record, 'displayName', 'display_name'),
      };
    });
    return categoryCache;
  }

  function categoryName(categoryId: string | undefined): string {
    if (!categoryId) {
      return '';
    }
    const found = categoryCache?.find((category) => category.id === categoryId);
    return found?.displayName ?? '';
  }

  function categoryVisual(categoryId: string | undefined): { icon: string; color: string } {
    const code = categoryCache?.find((category) => category.id === categoryId)?.code;
    return (code && categoryVisuals[code]) || fallbackVisual;
  }

  async function resolveCategoryIdByName(name: string): Promise<string | undefined> {
    if (!name || name === 'All' || name === '全部' || name === 'all') {
      return undefined;
    }
    const categories = await getCategories();
    const filterCodeAliases: Record<string, string[]> = {
      apps: ['apps'],
      games: ['games'],
      productivity: ['productivity', 'ai-productivity'],
      miniGames: ['mini-games'],
      utilities: ['utilities', 'tools'],
      ai: ['ai-assistants', 'ai-coding', 'ai-creative', 'ai-productivity', 'ai-games'],
    };
    const aliasCodes = filterCodeAliases[name];
    if (aliasCodes?.length) {
      const byCode = categories.find((category) => aliasCodes.includes(category.code));
      if (byCode) {
        return byCode.id;
      }
    }
    const exact = categories.find((category) => category.displayName === name);
    if (exact) {
      return exact.id;
    }
    const normalized = name.toLocaleLowerCase();
    return categories.find((category) => category.displayName.toLocaleLowerCase().includes(normalized))?.id;
  }

  function mapListingSummary(item: Record<string, unknown>, index = 0): AppItem {
    const id = readString(item, 'id');
    const categoryId = readString(item, 'primaryCategoryId', 'primary_category_id');
    const visual = categoryVisual(categoryId);
    return {
      id,
      name: readString(item, 'displayName', 'display_name') || id,
      developer: readString(item, 'developerName', 'developer_name') || 'SDKWork',
      category: categoryName(categoryId) || readString(item, 'category', 'categoryName'),
      price: pricingToPrice(readString(item, 'pricingModel', 'pricing_model')),
      pricingModel: readString(item, 'pricingModel', 'pricing_model'),
      commerceProductId:
        readString(item, 'commerceProductId', 'commerce_product_id') || undefined,
      rating: readNumber(item, 'averageRating', 'average_rating') ?? 0,
      reviewsCount: readNumber(item, 'ratingCount', 'rating_count') ?? 0,
      description: readString(item, 'description') || '',
      remixable: readBoolean(item, 'remixable'),
      screenshots: readStringArray(item, 'screenshots', 'mediaScreenshots'),
      platforms: readPlatformCodes(item),
      accessUrl: readString(item, 'accessUrl', 'access_url') || undefined,
      platformLinks: readPlatformLinks(item),
      downloadProfile: readDownloadProfile(item),
      icon: visual.icon,
      iconColor: visual.color,
      version: readString(item, 'currentVersion', 'current_version') || '1.0.0',
      size: formatSize(readString(item, 'fileSizeBytes', 'file_size_bytes')),
      ageRating: '4+',
      chartRank: index + 1,
      seller: readString(item, 'developerName', 'developer_name') || undefined,
      language: '简体中文',
      whatsNew: mapWhatsNew(item),
    };
  }

  function mapWhatsNew(item: Record<string, unknown>): AppItem['whatsNew'] {
    const version = readString(item, 'currentVersion', 'current_version');
    const notes = readString(item, 'whatsNewSummary', 'whats_new_summary');
    if (!version && !notes) {
      return undefined;
    }
    return {
      version: version || '1.0.0',
      date: formatDate(readString(item, 'releasedAt', 'released_at')),
      notes: notes || '',
    };
  }

  /** Idempotently resolve the comments thread of one evaluation spec. */
  async function ensureSpecThread(appId: string, specId: string): Promise<string> {
    const thread = await comments.comments.threads.ensure({
      ownerKind: specThreadOwnerKind,
      ownerId: specThreadOwnerId(appId, specId),
    });
    return readString(thread as unknown as Record<string, unknown>, 'id');
  }

  function mapSpecComment(comment: Record<string, unknown>, appId: string, specId: string): Review {
    const authorId = readString(comment, 'authorId', 'author_id');
    return {
      id: readString(comment, 'id'),
      appId,
      specId,
      user: readString(comment, 'authorName', 'author_name') || authorId || '匿名用户',
      rating: readNumber(comment, 'rating') ?? 0,
      title: '好评推荐',
      comment: readString(comment, 'body', 'content'),
      date: formatDate(readString(comment, 'createdAt', 'created_at')),
      likes: readNumber(comment, 'likeCount', 'like_count') ?? 0,
    };
  }

  return {
    async getCategories(): Promise<{ id: string; name: string; icon: string }[]> {
      const categories = await getCategories();
      return categories.map((category) => ({
        id: category.id,
        name: category.displayName,
        icon: (categoryVisuals[category.code] ?? fallbackVisual).icon,
      }));
    },

    async getCategoryDetail(id: string) {
      if (!id) {
        return undefined;
      }
      const category = await client.catalog.getCategory(id).catch(() => undefined);
      const row = category as unknown as Record<string, unknown> | undefined;
      const record = readCategoryRecord(row ?? {});
      if (!row || !readString(record, 'id')) {
        return undefined;
      }
      const code = readString(record, 'categoryCode', 'category_code');
      return {
        id: readString(record, 'id'),
        name: readLocalizedName(row) || readString(record, 'displayName', 'display_name') || id,
        description: readLocalizedDescription(row) || readString(row, 'description'),
        icon: (categoryVisuals[code] ?? fallbackVisual).icon,
      };
    },

    async getCollections(): Promise<EditorialCollection[]> {
      const response = await client.catalog.listCollections({ limit: 200 });
      const items = readPageItems<Record<string, unknown>>(response);
      return items.map((item, index) => ({
        id: readString(item, 'id'),
        title: readLocalizedName(item) || `合集 ${index + 1}`,
        subtitle: readLocalizedDescription(item),
        apps: readCollectionListingIds(item),
        bannerColor: 'bg-gradient-to-br from-store-brand via-purple-600 to-fuchsia-600',
      }));
    },

    async getCollectionDetail(id: string) {
      if (!id) {
        return undefined;
      }
      const collection = await client.catalog.getCollection(id).catch(() => undefined);
      const row = collection as unknown as Record<string, unknown> | undefined;
      if (!row || !readString(row, 'id')) {
        return undefined;
      }
      return {
        id: readString(row, 'id'),
        title: readLocalizedName(row) || id,
        subtitle: readLocalizedDescription(row),
        apps: readCollectionListingIds(row),
        bannerColor: 'bg-gradient-to-br from-store-brand via-purple-600 to-fuchsia-600',
      };
    },

    async getEvents(): Promise<EventItem[]> {
      const response = await client.catalog.listEvents({ status: 'active', limit: 50 });
      return readPageItems<Record<string, unknown>>(response).map((item) =>
        mapEventItem(item),
      ).filter((event) => event.id);
    },

    async getEventDetail(id: string) {
      if (!id) {
        return undefined;
      }
      const event = await client.catalog.getEvent(id).catch(() => undefined);
      const row = event as unknown as Record<string, unknown> | undefined;
      if (!row || !readString(row, 'id')) {
        return undefined;
      }
      return mapEventItem(row);
    },

    async getDiscoverApps(): Promise<{
      editorial: AppItem[];
      newAndNoteworthy: AppItem[];
      secondaryEditorial: AppItem[];
    }> {
      const [home, firstPage] = await Promise.all([
        client.catalog.getHome(),
        this.listAppsPage({ limit: 8 }),
      ]);
      const homeRow = (home ?? {}) as unknown as Record<string, unknown>;
      const featuredSlots = readArray(homeRow, 'featuredSlots', 'featured_slots');
      const collections = readArray(homeRow, 'collections');
      const featuredListingIds = featuredSlots
        .map((slot) => readString(slot, 'listingId', 'listing_id'))
        .filter(Boolean);
      const collectionListingIds = collections
        .flatMap((collection) => readCollectionListingIds(collection))
        .slice(0, 6);

      // Resolve exactly the editorial ids through the bounded ids query
      // instead of pulling a wide catalog page and filtering client-side.
      const wantedIds = Array.from(
        new Set([...featuredListingIds, ...collectionListingIds]),
      ).slice(0, catalogPageMax);
      const resolved = wantedIds.length ? await this.getAppsByIds(wantedIds) : [];
      const byId = new Map(resolved.map((app) => [app.id, app]));
      const editorial = featuredListingIds
        .map((id) => byId.get(id))
        .filter((app): app is AppItem => Boolean(app))
        .slice(0, 6);
      const secondaryEditorial = collectionListingIds
        .map((id) => byId.get(id))
        .filter((app): app is AppItem => Boolean(app))
        .slice(0, 6);
      const newAndNoteworthy = firstPage.items.slice(0, 8);

      return {
        editorial: editorial.length ? editorial : firstPage.items.slice(0, 6),
        newAndNoteworthy,
        secondaryEditorial: secondaryEditorial.length
          ? secondaryEditorial
          : firstPage.items.slice(2, 8),
      };
    },

    async listRecentlyUpdated(): Promise<AppItem[]> {
      const response = await client.catalog.listRecentlyUpdated({ limit: 12 });
      return readPageItems<Record<string, unknown>>(response).map((item) =>
        mapListingSummary(item),
      );
    },

    async listAppsPage(params?: {
      cursor?: string;
      limit?: number;
      categoryId?: string;
    }): Promise<{ items: AppItem[]; nextCursor: string | null }> {
      const response = await client.catalog.searchListings({
        cursor: params?.cursor || undefined,
        limit: Math.min(Math.max(params?.limit ?? storefrontPageSize, 1), catalogPageMax),
        ...(params?.categoryId ? { categoryId: params.categoryId } : {}),
      });
      return {
        items: readPageItems<Record<string, unknown>>(response).map((item) =>
          mapListingSummary(item),
        ),
        nextCursor: readNextCursor(response),
      };
    },

    async getAppsByIds(ids: string[]): Promise<AppItem[]> {
      const unique = Array.from(new Set(ids)).filter(Boolean).slice(0, catalogPageMax);
      if (unique.length === 0) {
        return [];
      }
      const response = await client.catalog.searchListings({ ids: unique, limit: unique.length });
      return readPageItems<Record<string, unknown>>(response).map((item) =>
        mapListingSummary(item),
      );
    },

    async getTopCharts(type: 'free' | 'paid' | 'all' = 'all'): Promise<AppItem[]> {
      const chartCode = type === 'all' ? 'top' : type;
      const chart = await client.catalog.getChart(chartCode);
      const ranking = readArray(chart as unknown as Record<string, unknown>, 'ranking', 'rankingJson');
      const rankedIds = ranking.map((entry, index) => ({
        id: readString(entry, 'listingId', 'listing_id'),
        rank: index + 1,
      }));
      const ids = rankedIds.map((entry) => entry.id).filter(Boolean);
      if (ids.length === 0) {
        return [];
      }
      const response = await client.catalog.searchListings({ ids, limit: ids.length });
      const byId = new Map(
        readPageItems<Record<string, unknown>>(response).map((item) => [
          readString(item, 'id'),
          mapListingSummary(item),
        ]),
      );
      return rankedIds
        .map((entry) => byId.get(entry.id))
        .filter((app): app is AppItem => Boolean(app))
        .map((app, index) => ({ ...app, chartRank: index + 1 }));
    },

    async searchApps(query: string, filter: string = 'All'): Promise<AppItem[]> {
      const categoryId = await resolveCategoryIdByName(filter);
      const response = await client.catalog.searchListings({
        q: query.trim() || undefined,
        categoryId,
        limit: storefrontPageSize,
      });
      return readPageItems<Record<string, unknown>>(response).map((item) =>
        mapListingSummary(item),
      );
    },

    async getTrendingSearches(): Promise<string[]> {
      const response = await client.catalog.listTrendingSearchTerms({ locale: 'zh-CN', limit: 20 });
      return readPageItems<Record<string, unknown>>(response).map((item) =>
        readString(item, 'term'),
      ).filter(Boolean);
    },

    async getSearchSuggestions(keyword: string): Promise<string[]> {
      if (!keyword.trim()) {
        return [];
      }
      const response = await client.catalog.listSearchSuggestions({
        q: keyword.trim(),
        locale: 'zh-CN',
      });
      return readPageItems<Record<string, unknown>>(response)
        .map((item) => readString(item, 'text', 'term', 'suggestion'))
        .filter(Boolean)
        .slice(0, 5);
    },

    async getSearchHistory(): Promise<string[]> {
      const response = await client.catalog.listSearchHistory({ limit: 20 });
      return readPageItems<Record<string, unknown>>(response)
        .map((item) => readString(item, 'queryText', 'term'))
        .filter(Boolean);
    },

    async saveSearchTerm(term: string): Promise<void> {
      const queryText = term.trim();
      if (!queryText) {
        return;
      }
      await client.catalog.upsertSearchHistory({ queryText });
    },

    async clearSearchHistory(): Promise<void> {
      await client.catalog.clearSearchHistory();
    },

    async getAppById(id: string): Promise<AppItem | undefined> {
      // The category stamp on the summary comes from the category cache, so a
      // deep link straight onto a detail page must load it first (cached after
      // the first call).
      await getCategories().catch(() => []);
      // The catalog projection carries the distribution fields (platforms,
      // accessUrl); the single-listing aggregate does not expose them yet.
      const response = await client.catalog
        .searchListings({ ids: [id], limit: 1 })
        .catch(() => undefined);
      const row = readPageItems<Record<string, unknown>>(response)[0];
      if (!row) {
        return undefined;
      }
      const app = mapListingSummary(row);
      app.description = readString(row, 'description') || app.description;
      const [releases] = await Promise.all([
        client.listings.listReleases(id).catch(() => undefined),
      ]);
      if (releases) {
        const releaseRows = readPageItems<Record<string, unknown>>(releases);
        const latest = releaseRows[0];
        if (latest) {
          const version = readString(latest, 'versionName', 'version_name');
          if (version) {
            app.version = version;
            app.whatsNew = {
              version,
              date: formatDate(readString(latest, 'publishedAt', 'published_at')),
              notes: app.whatsNew?.notes ?? '',
            };
          }
          const artifacts = readArray(latest, 'artifacts');
          if (artifacts.length > 0) {
            app.artifacts = artifacts.map((artifact) => ({
              id: readString(artifact, 'id'),
              platform: readString(artifact, 'platform'),
              architecture: readString(artifact, 'architecture'),
              packageFormat: readString(artifact, 'packageFormat', 'package_format'),
              fileSizeBytes: readString(artifact, 'fileSizeBytes', 'file_size_bytes') || undefined,
              checksumSha256:
                readString(artifact, 'checksumSha256', 'checksum_sha256') || undefined,
            }));
          }
        }
      }
      return app;
    },

    /**
     * Remix download coordinates of one listing.
     *
     * The wire payload is normalized into the package-owned `ListingRemixDownload`
     * shape so a mode without its matching coordinates is rejected here rather
     * than surfacing as an undefined field three layers up.
     */
    async getListingRemix(listingId: string): Promise<ListingRemixDownload> {
      const raw = (await client.listings.getRemix(listingId)) as unknown as Record<
        string,
        unknown
      >;
      return normalizeRemixDownload(raw);
    },

    async getReviewsByAppId(id: string): Promise<Review[]> {
      const listing = await client.listings.get(id).catch(() => undefined);
      const threadId = readString(
        listing as unknown as Record<string, unknown>,
        'commentsThreadId',
        'comments_thread_id',
      );
      const ratingsResponse = await client.listings.listRatings(id, { limit: reviewPageSize }).catch(() => undefined);
      const ratings = ratingsResponse
        ? readPageItems<Record<string, unknown>>(ratingsResponse)
        : [];
      const ratingsByUser = new Map(
        ratings.map((rating) => [
          readString(rating, 'userId', 'user_id'),
          {
            rating: readNumber(rating, 'rating') ?? 0,
            title: readString(rating, 'title'),
          },
        ]),
      );

      if (!threadId) {
        return ratings
          .filter((rating) => readNumber(rating, 'rating'))
          .map((rating) => ({
            id: readString(rating, 'id'),
            appId: id,
            user: readString(rating, 'userId', 'user_id') || '匿名用户',
            rating: readNumber(rating, 'rating') ?? 0,
            title: readString(rating, 'title') || '好评推荐',
            comment: '',
            date: formatDate(readString(rating, 'createdAt', 'created_at')),
            likes: 0,
          }));
      }

      const commentsResponse = await comments.comments.comments.list(threadId, {
        page: 1,
        pageSize: reviewPageSize,
      });
      const commentItems = readPageItems<Record<string, unknown>>(commentsResponse as unknown);
      return commentItems
        .filter((comment) => readString(comment, 'status') !== 'deleted')
        .map((comment) => {
          const authorId = readString(comment, 'authorId', 'author_id');
          const ratingEntry = ratingsByUser.get(authorId);
          return {
            id: readString(comment, 'id'),
            appId: id,
            user: authorId || '匿名用户',
            rating: ratingEntry?.rating ?? 0,
            title: ratingEntry?.title ?? '好评推荐',
            comment: readString(comment, 'body', 'content'),
            date: formatDate(readString(comment, 'createdAt', 'created_at')),
            likes: 0,
          };
        });
    },

    async submitReview(reviewData: {
      appId: string;
      user: string;
      rating: number;
      title: string;
      comment: string;
    }): Promise<Review> {
      const listing = await client.listings
        .get(reviewData.appId)
        .catch(() => undefined);
      const threadId = readString(
        listing as unknown as Record<string, unknown>,
        'commentsThreadId',
        'comments_thread_id',
      );
      // Review text (comments domain) first, then the rating (listing
      // domain): the caller's error path keeps their text on a rating
      // failure instead of silently dropping a written review.
      if (threadId) {
        await comments.comments.comments.create(threadId, {
          body: reviewData.comment,
        });
      }
      const rating = await client.listings.updateRating(reviewData.appId, {
        rating: reviewData.rating,
        title: reviewData.title,
      });
      return {
        id: readString(rating as unknown as Record<string, unknown>, 'id'),
        appId: reviewData.appId,
        user: reviewData.user || '匿名用户',
        rating: reviewData.rating,
        title: reviewData.title || '好评推荐',
        comment: reviewData.comment,
        date: '刚刚',
        likes: 0,
      };
    },

    async likeReview(reviewId: string): Promise<boolean> {
      await comments.engagement.likes.update('comment', reviewId);
      return true;
    },

    async getSpecReviews(appId: string, specId: string): Promise<Review[]> {
      const threadId = await ensureSpecThread(appId, specId);
      const response = await comments.comments.comments.list(threadId, {
        page: 1,
        pageSize: reviewPageSize,
      });
      return readPageItems<Record<string, unknown>>(response as unknown)
        .filter((comment) => readString(comment, 'status') !== 'deleted')
        .map((comment) => mapSpecComment(comment, appId, specId));
    },

    async submitSpecReview(reviewData: SpecReviewSubmitInput): Promise<Review> {
      const threadId = await ensureSpecThread(reviewData.appId, reviewData.specId);
      const response = await comments.comments.comments.create(threadId, {
        body: reviewData.comment,
        rating: reviewData.rating,
        metadata: { appId: reviewData.appId, specId: reviewData.specId },
      });
      // The returned comment carries the created rating; project it back so
      // the UI can prepend the row without a refetch. The unwrap keeps the
      // `CommentResponse` envelope (`{ comment, requestId }`), so read the
      // nested row and fall back to the envelope itself.
      const envelope = (response ?? {}) as unknown as Record<string, unknown>;
      const comment = (
        envelope.comment && typeof envelope.comment === 'object'
          ? envelope.comment
          : envelope
      ) as Record<string, unknown>;
      return {
        id: readString(comment, 'id'),
        appId: reviewData.appId,
        specId: reviewData.specId,
        user: reviewData.user || '匿名用户',
        rating: reviewData.rating,
        title: reviewData.title || '好评推荐',
        comment: reviewData.comment,
        date: '刚刚',
        likes: 0,
      };
    },

    async getMoreByDeveloper(_developer: string, excludeAppId: string): Promise<AppItem[]> {
      const response = await client.listings.listDeveloperOther(excludeAppId, { limit: 6 });
      return readPageItems<Record<string, unknown>>(response).map((item) =>
        mapListingSummary(item),
      );
    },

    async getSimilarApps(appId: string): Promise<AppItem[]> {
      const response = await client.listings.listSimilar(appId, { limit: 6 });
      return readPageItems<Record<string, unknown>>(response).map((item) =>
        mapListingSummary(item),
      );
    },

    async getBoardGameRecommendations(appId: string): Promise<AppItem[]> {
      return this.getSimilarApps(appId);
    },

    async getWishlist(): Promise<AppItem[]> {
      const response = await client.wishlist.listItems();
      const wishlistItems = readPageItems<Record<string, unknown>>(response);
      const ids = wishlistItems
        .map((item) => readString(item, 'listingId', 'listing_id'))
        .filter(Boolean);
      if (ids.length === 0) {
        return [];
      }
      const listings = await client.catalog.searchListings({ ids, limit: ids.length });
      const byId = new Map(
        readPageItems<Record<string, unknown>>(listings).map((item) => [
          readString(item, 'id'),
          mapListingSummary(item),
        ]),
      );
      return ids
        .map((id) => byId.get(id))
        .filter((app): app is AppItem => Boolean(app));
    },

    async addToWishlist(listingId: string): Promise<void> {
      await client.wishlist.addItem(listingId);
    },

    async removeFromWishlist(listingId: string): Promise<void> {
      await client.wishlist.removeItem(listingId);
    },

    async getPendingUpdates(): Promise<AppItem[]> {
      const libraryResponse = await client.library.listItems({ limit: 200 });
      const libraryItems = readPageItems<Record<string, unknown>>(libraryResponse);
      const checkItems = libraryItems
        .map((item) => ({
          appKey: readString(item, 'appKey', 'app_key'),
          platform: readString(item, 'platform') || 'windows',
          installedVersionCode: readString(item, 'installedVersionCode', 'installed_version_code'),
        }))
        .filter((item) => item.appKey);
      if (checkItems.length === 0) {
        return [];
      }
      const updatesResponse = await client.library.checkUpdates({ items: checkItems });
      const updates = readPageItems<Record<string, unknown>>(updatesResponse);
      const results = await Promise.all(
        updates.map(async (update) => {
          const appKey = readString(update, 'appKey', 'app_key');
          const libraryItem = libraryItems.find(
            (item) => readString(item, 'appKey', 'app_key') === appKey,
          );
          const listingId = libraryItem
            ? readString(libraryItem, 'listingId', 'listing_id')
            : undefined;
          if (!listingId) {
            return undefined;
          }
          const listing = await client.listings.get(listingId).catch(() => undefined);
          if (!listing) {
            return undefined;
          }
          const app = mapListingSummary(listing as unknown as Record<string, unknown>);
          app.whatsNew = {
            version: readString(update, 'latestVersionName', 'latest_version_name') || app.version,
            date: formatDate(readString(update, 'releasedAt', 'released_at')),
            notes: readString(update, 'releaseNotes', 'release_notes') || '新版本已就绪',
          };
          return app;
        }),
      );
      return results.filter((app): app is AppItem => Boolean(app));
    },

    async updateApp(id: string, platform?: string): Promise<boolean> {
      await client.library.install({ listingId: id, platform: platform?.trim() || 'windows' });
      return true;
    },

    async updateAllApps(ids: string[]): Promise<boolean> {
      await Promise.all(ids.map((id) => this.updateApp(id)));
      return true;
    },

    async getInstalledApps(): Promise<AppItem[]> {
      const response = await client.library.listItems({ limit: 200 });
      const libraryItems = readPageItems<Record<string, unknown>>(response);
      const ids = libraryItems
        .map((item) => readString(item, 'listingId', 'listing_id'))
        .filter(Boolean);
      if (ids.length === 0) {
        return [];
      }
      const listings = await client.catalog.searchListings({ ids, limit: ids.length });
      const byId = new Map(
        readPageItems<Record<string, unknown>>(listings).map((item) => [
          readString(item, 'id'),
          mapListingSummary(item),
        ]),
      );
      return ids
        .map((id) => byId.get(id))
        .filter((app): app is AppItem => Boolean(app));
    },

    async submitFeedback(feedbackData: {
      appId?: string;
      type: string;
      content: string;
      contact?: string;
    }): Promise<boolean> {
      await client.catalog.submitFeedback({
        type: feedbackData.type,
        content: feedbackData.content,
        contact: feedbackData.contact,
        listingId: feedbackData.appId,
      });
      return true;
    },
  };
}

function pricingToPrice(pricingModel: string): number {
  switch (pricingModel.toLocaleUpperCase()) {
    case 'FREE':
      return 0;
    case 'PAID':
      return 1;
    default:
      return 0;
  }
}

/**
 * Raw platform codes for a listing row (appstore_app_platform / catalog
 * projection). Accepts arrays or comma-joined strings under several key
 * spellings. Falls back to the PC storefront context (Windows) when the
 * backend row carries no platform projection yet.
 */
function readPlatformCodes(item: Record<string, unknown>): string[] {
  const raw = readStringArray(
    item,
    'platforms',
    'platformCodes',
    'platform_codes',
    'platformFamilies',
    'platform_families',
  );
  const codes = raw
    .flatMap((entry) => entry.split(','))
    .map((code) => code.trim())
    .filter(Boolean);
  return codes.length > 0 ? Array.from(new Set(codes)) : ['windows'];
}

/** Per-platform scan links from the catalog projection (platform code -> URL). */
function readPlatformLinks(item: Record<string, unknown>): Record<string, string> | undefined {
  const raw = item['platformLinks'] ?? item['platform_links'];
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) {
    return undefined;
  }
  const links: Record<string, string> = {};
  for (const [code, url] of Object.entries(raw as Record<string, unknown>)) {
    if (typeof url === 'string' && url.trim()) {
      links[code] = url.trim();
    }
  }
  return Object.keys(links).length > 0 ? links : undefined;
}

/**
 * Operator-owned scan targets from the catalog projection.
 *
 * The catalog carries `downloadProfile` only when at least one target is set,
 * so a missing or fully empty object stays `undefined` and the storefront falls
 * back to the seeded per-platform links.
 */
function readDownloadProfile(item: Record<string, unknown>): AppDownloadProfile | undefined {
  const raw = item['downloadProfile'] ?? item['download_profile'];
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) {
    return undefined;
  }
  const record = raw as Record<string, unknown>;
  const readText = (key: string, snake: string): string | undefined => {
    const value = record[key] ?? record[snake];
    return typeof value === 'string' && value.trim() ? value.trim() : undefined;
  };
  const profile: AppDownloadProfile = {
    ...(readText('mobileAppQrUrl', 'mobile_app_qr_url')
      ? { mobileAppQrUrl: readText('mobileAppQrUrl', 'mobile_app_qr_url') }
      : {}),
    ...(readText('miniprogramQrUrl', 'miniprogram_qr_url')
      ? { miniprogramQrUrl: readText('miniprogramQrUrl', 'miniprogram_qr_url') }
      : {}),
    ...(readText('miniprogramPlatformCode', 'miniprogram_platform_code')
      ? {
          miniprogramPlatformCode: readText(
            'miniprogramPlatformCode',
            'miniprogram_platform_code',
          ),
        }
      : {}),
  };
  return Object.keys(profile).length > 0 ? profile : undefined;
}

function formatSize(fileSizeBytes: string | undefined): string {
  const bytes = Number.parseInt(fileSizeBytes ?? '', 10);
  if (!Number.isFinite(bytes) || bytes <= 0) {
    return '—';
  }
  const mb = bytes / (1024 * 1024);
  if (mb >= 1024) {
    return `${(mb / 1024).toFixed(1)} GB`;
  }
  return `${mb.toFixed(1)} MB`;
}

function formatDate(value: string | undefined): string {
  if (!value) {
    return '';
  }
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) {
    return value;
  }
  return date.toISOString().slice(0, 10);
}

/** Unwrap the catalog's `{ category, localizations }` category row. */
function readCategoryRecord(item: Record<string, unknown>): Record<string, unknown> {
  const nested = item.category;
  return nested !== null && typeof nested === 'object' && !Array.isArray(nested)
    ? (nested as Record<string, unknown>)
    : item;
}

function readLocalizedName(item: Record<string, unknown>): string {
  const localizations = readArray(item, 'localizations');
  const zh = localizations.find((entry) => {
    const locale = readString(entry, 'locale');
    return locale === 'zh-CN' || locale === 'zh_CN';
  });
  return readString(zh ?? {}, 'displayName', 'display_name');
}

function readLocalizedDescription(item: Record<string, unknown>): string {
  const localizations = readArray(item, 'localizations');
  const zh = localizations.find((entry) => {
    const locale = readString(entry, 'locale');
    return locale === 'zh-CN' || locale === 'zh_CN';
  });
  return readString(zh ?? {}, 'description', 'subtitle');
}

function readCollectionListingIds(item: Record<string, unknown>): string[] {
  const items = readArray(item, 'items', 'listingItems', 'listing_items');
  if (items.length > 0) {
    return items
      .map((entry) => readString(entry, 'listingId', 'listing_id'))
      .filter(Boolean);
  }
  return readString(item, 'listingIds', 'listing_ids')
    .split(',')
    .map((id) => id.trim())
    .filter(Boolean);
}

function mapEventItem(item: Record<string, unknown>): EventItem {
  return {
    id: readString(item, 'id'),
    title: readLocalizedName(item) || readString(item, 'title'),
    subtitle: readLocalizedDescription(item) || readString(item, 'subtitle'),
    bannerColor: 'bg-gradient-to-r from-violet-600 via-fuchsia-600 to-store-danger',
    startsAt: formatDate(readString(item, 'startsAt', 'starts_at')),
    endsAt: formatDate(readString(item, 'endsAt', 'ends_at')),
    status: readString(item, 'status'),
    apps: readCollectionListingIds(item),
    ctaText: readString(item, 'ctaText', 'cta_text'),
    ctaLink: readString(item, 'ctaLink', 'cta_link'),
  };
}

function readPageItems<T>(value: unknown): T[] {
  if (!value || typeof value !== 'object' || !Array.isArray((value as Record<string, unknown>).items)) {
    return [];
  }
  return (value as Record<string, unknown>).items as T[];
}

/** Reads the keyset continuation cursor from a paged response envelope. */
function readNextCursor(value: unknown): string | null {
  if (!value || typeof value !== 'object') {
    return null;
  }
  const row = value as Record<string, unknown>;
  const pageInfo = (row.pageInfo ?? row.page) as Record<string, unknown> | undefined;
  const cursor = readString(pageInfo, 'nextCursor', 'next_cursor');
  return cursor || null;
}

function readArray(record: Record<string, unknown>, ...keys: string[]): Record<string, unknown>[] {
  for (const key of keys) {
    const value = record[key];
    if (Array.isArray(value)) {
      return value as Record<string, unknown>[];
    }
  }
  return [];
}

/**
 * Normalize the generated remix payload into the storefront-owned shape.
 *
 * @param raw - wire payload of `listings.remix.retrieve`.
 * @returns coordinates of the selected transport.
 * @throws when the declared mode and its coordinates disagree, so the caller
 *   reports a broken download instead of rendering an empty one.
 */
function normalizeRemixDownload(raw: Record<string, unknown>): ListingRemixDownload {
  const mode = readString(raw, 'mode').toUpperCase();
  if (mode === 'GIT') {
    const git = readRecord(raw, 'git');
    const repoUrl = readString(git, 'repoUrl', 'repo_url');
    if (git === undefined || !repoUrl) {
      throw new Error('The remix download declares GIT without repository coordinates.');
    }
    const subPath = readString(git, 'subPath', 'sub_path');
    return {
      mode: 'GIT',
      git: {
        repoUrl,
        repoRef: readString(git, 'repoRef', 'repo_ref'),
        ...(subPath ? { subPath } : {}),
      },
    };
  }
  if (mode === 'ARCHIVE') {
    const archive = readRecord(raw, 'archive');
    const driveNodeId = readString(archive, 'driveNodeId', 'drive_node_id');
    if (archive === undefined || !driveNodeId) {
      throw new Error('The remix download declares ARCHIVE without a Drive node identity.');
    }
    const contentLength = readString(archive, 'contentLength', 'content_length');
    const checksum = readString(archive, 'checksumSha256', 'checksum_sha256');
    return {
      mode: 'ARCHIVE',
      archive: {
        artifactId: readString(archive, 'artifactId', 'artifact_id'),
        driveNodeId,
        fileName: readString(archive, 'fileName', 'file_name') || 'source.zip',
        ...(contentLength ? { contentLength } : {}),
        ...(checksum ? { checksumSha256: checksum } : {}),
      },
    };
  }
  throw new Error(`The remix download declares an unsupported mode: ${mode || '(missing)'}.`);
}

/** Reads a nested object value, ignoring arrays and scalars. */
function readRecord(
  record: Record<string, unknown> | undefined,
  key: string,
): Record<string, unknown> | undefined {
  const value = record?.[key];
  if (value === null || typeof value !== 'object' || Array.isArray(value)) {
    return undefined;
  }
  return value as Record<string, unknown>;
}

/** Reads the first boolean-valued key; anything else is false. */
function readBoolean(record: Record<string, unknown> | undefined, ...keys: string[]): boolean {
  if (!record) {
    return false;
  }
  for (const key of keys) {
    if (record[key] === true) {
      return true;
    }
  }
  return false;
}

function readString(record: Record<string, unknown> | undefined, ...keys: string[]): string {
  if (!record) {
    return '';
  }
  for (const key of keys) {
    const value = record[key];
    if (typeof value === 'string' && value.trim()) {
      return value.trim();
    }
    if (typeof value === 'number' && Number.isFinite(value)) {
      return String(value);
    }
  }
  return '';
}

function readStringArray(
  record: Record<string, unknown> | undefined,
  ...keys: string[]
): string[] {
  if (!record) {
    return [];
  }
  for (const key of keys) {
    const value = record[key];
    if (Array.isArray(value)) {
      const items = value.filter((entry): entry is string => typeof entry === 'string');
      if (items.length > 0) {
        return items;
      }
      const nested = value
        .map((entry) =>
          entry && typeof entry === 'object'
            ? (entry as Record<string, unknown>)['url'] ??
              (entry as Record<string, unknown>)['cdnUrl']
            : undefined,
        )
        .filter((entry): entry is string => typeof entry === 'string' && entry.trim().length > 0);
      if (nested.length > 0) {
        return nested;
      }
    }
    if (typeof value === 'string' && value.trim()) {
      return [value.trim()];
    }
  }
  return [];
}

function readNumber(record: Record<string, unknown> | undefined, ...keys: string[]): number | undefined {
  if (!record) {
    return undefined;
  }
  for (const key of keys) {
    const value = record[key];
    if (typeof value === 'number' && Number.isFinite(value)) {
      return value;
    }
    if (typeof value === 'string' && value.trim()) {
      const parsed = Number.parseFloat(value);
      if (Number.isFinite(parsed)) {
        return parsed;
      }
    }
  }
  return undefined;
}
