/**
 * Canonical storefront URL of an application download detail page.
 *
 * The download detail page is the application-scoped storefront record
 * (`appstore_application.id`). Both the PC and the H5 storefront mount it at
 * the same path, so this module is the only producer of that URL: a link, a
 * copied address, and a QR fallback must never disagree about the path.
 *
 * ## Contract
 *
 * ```
 * {appstoreOrigin}/app/{appId}
 * ```
 *
 * - `appId` is percent-encoded, so an identity with reserved characters still
 *   addresses one page.
 * - The path is stable across deployments and locales. A split deployment only
 *   changes the origin; a dedicated H5 host produces the same path on the H5
 *   origin. `appDetailUrl` takes the origin explicitly for that reason.
 * - Inside the storefront use `appDetailPath` (relative); use `appDetailUrl`
 *   when the absolute address is copied or encoded into a QR code.
 */

/** First path segment of every application download detail page. */
export const APP_DETAIL_PATH_PREFIX = '/app';

/** Route pattern the PC and H5 routers must both mount. */
export const APP_DETAIL_ROUTE_PATH = '/app/:id';

/**
 * Relative path of one application download detail page.
 * @param appId - storefront application identity; blank input yields the store root.
 * @returns the percent-encoded detail path, or `/` when `appId` is blank.
 */
export function appDetailPath(appId: string): string {
  const identity = appId.trim();
  if (!identity) {
    return '/';
  }
  return `${APP_DETAIL_PATH_PREFIX}/${encodeURIComponent(identity)}`;
}

/**
 * Absolute URL of one application download detail page.
 * @param appId - storefront application identity.
 * @param origin - storefront origin (for example `https://appstore.sdkwork.com`);
 *   trailing slashes are trimmed. Omit it to render the relative path.
 * @returns the absolute URL when an origin is supplied, the relative path otherwise.
 */
export function appDetailUrl(appId: string, origin?: string): string {
  const path = appDetailPath(appId);
  const base = origin?.trim().replace(/\/+$/, '') ?? '';
  return base ? `${base}${path}` : path;
}
