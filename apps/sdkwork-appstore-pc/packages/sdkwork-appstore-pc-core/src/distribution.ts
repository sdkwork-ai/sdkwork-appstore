/**
 * Distribution action resolution for the storefront (storefront side).
 *
 * Maps the platform display groups (see platforms.ts) onto the action each
 * distribution type carries on the PC storefront:
 *
 *   pcWeb / h5Web      -> `open`: direct open in a new independent window
 *   h5Web              -> also `qr`: scan to preview the phone-first surface
 *   pcDesktop          -> `install`: download + install for the detected OS
 *   android/ios/harmonyos, miniprogram, browserExtension
 *                      -> `qr`: scan a QR code to continue on that device
 */

import type { AppItem } from './types';
import { appDetailPath } from './detailUrl';
import {
  platformGroupsForCodes,
  resolveAppPlatformGroup,
  type AppPlatformGroupKey,
} from './platforms';

/** Host desktop operating system detected from the user agent. */
export type DesktopOs = 'windows' | 'macos' | 'linux';

/** What a distribution action does when triggered. */
export type DistributionActionKind = 'open' | 'install' | 'qr';

/** One actionable distribution of a listing on this storefront. */
export interface DistributionAction {
  /** Display group the action belongs to. */
  group: AppPlatformGroupKey;
  /** What the action does when triggered. */
  kind: DistributionActionKind;
  /** Raw platform codes the action covers (windows/macos/linux for installs). */
  platformCodes: DesktopOs[];
  /** URL to open for `open` actions; the scan target for `qr` actions. */
  url?: string;
}

/** Desktop codes in canonical display order (windows first: dominant storefront OS). */
const DESKTOP_CODES: readonly DesktopOs[] = ['windows', 'macos', 'linux'];

/**
 * Detect the host desktop OS from a user agent string.
 * @param userAgent - navigator.userAgent; defaults to the runtime value.
 * @returns the detected desktop OS, or null when the agent is not a desktop browser.
 */
export function detectDesktopOs(userAgent?: string): DesktopOs | null {
  const agent = userAgent ?? (typeof navigator === 'undefined' ? '' : navigator.userAgent);
  if (/Windows Phone|Android|iPhone|iPad|iPod/i.test(agent)) {
    return null;
  }
  if (/Windows/i.test(agent)) return 'windows';
  if (/Macintosh|Mac OS X/i.test(agent)) return 'macos';
  if (/Linux|X11/i.test(agent)) return 'linux';
  return null;
}

/**
 * Desktop installer codes a listing ships, ordered for the detected OS first
 * so the primary download button matches this machine.
 * @param platforms - raw platform codes of the listing.
 * @param detectedOs - host desktop OS; null when detection failed.
 * @returns desktop codes, detected-OS-first; [] when the listing is desktop-less.
 */
export function desktopInstallCodes(
  platforms: readonly string[] | undefined | null,
  detectedOs: DesktopOs | null,
): DesktopOs[] {
  const shipped = DESKTOP_CODES.filter((code) =>
    (platforms ?? []).some((raw) => raw.trim().toLowerCase() === code),
  );
  if (detectedOs === null || !shipped.includes(detectedOs)) {
    return shipped;
  }
  return [detectedOs, ...shipped.filter((code) => code !== detectedOs)];
}

/**
 * The first raw platform code the listing ships within one display group —
 * the key the per-platform link map (appstore_app_platform) is keyed by.
 */
function firstCodeForGroup(
  platforms: readonly string[],
  group: AppPlatformGroupKey,
): string | undefined {
  for (const raw of platforms) {
    if (resolveAppPlatformGroup(raw) === group) {
      return raw.trim().toLowerCase();
    }
  }
  return undefined;
}

/**
 * QR fallback target: this storefront's own listing route on the current
 * origin. The standalone app uses BrowserRouter, so the listing path is part
 * of the URL path — a hash anchor would decode to whatever page the scanner
 * was on, not the listing.
 */
function listingFallbackUrl(appId: string): string {
  if (typeof window === 'undefined' || !window.location) {
    return appDetailPath(appId);
  }
  return `${window.location.origin}${appDetailPath(appId)}`;
}

/**
 * Operator-configured scan target of a display group.
 *
 * The CloudRouter App Center owns one mobile-app and one mini-program target per
 * application. Both outrank the seeded per-platform link, so an operator change
 * takes effect on the next storefront read without a re-seed.
 * @param app - listing item carrying the operator download profile.
 * @param group - display group whose QR target is requested.
 * @returns the operator target, or undefined when the group has none.
 */
export function profileQrTarget(
  app: Pick<AppItem, 'downloadProfile'>,
  group: AppPlatformGroupKey,
): string | undefined {
  const profile = app.downloadProfile;
  if (!profile) {
    return undefined;
  }
  const candidate =
    group === 'miniprogram'
      ? profile.miniprogramQrUrl
      : group === 'android' || group === 'ios' || group === 'harmonyos'
        ? profile.mobileAppQrUrl
        : undefined;
  const target = candidate?.trim();
  return target ? target : undefined;
}

/**
 * Resolve every actionable distribution of a listing, in display-group order
 * (the canonical APP_PLATFORM_GROUPS order: android, ios, harmonyos,
 * pcDesktop, pcWeb, h5Web, miniprogram, browserExtension).
 *
 * Browser groups without an access URL still resolve as `open` actions with
 * an undefined url — callers keep the button but surface the missing link.
 * The H5 group resolves to two actions: the desktop open link, and the mobile
 * preview reached by scanning a code. H5 is a phone-first surface, so a PC
 * visitor needs the scan path even when the page also opens in a new window;
 * the scan target is the per-platform `h5` link when the app publishes one and
 * the access URL otherwise.
 * @param app - listing item (platform codes + access URL).
 * @param detectedOs - host desktop OS for install ordering; detected on demand.
 * @returns every action of every supported distribution group.
 */
export function resolveDistributionActions(
  app: Pick<AppItem, 'platforms' | 'accessUrl' | 'platformLinks' | 'downloadProfile' | 'id'>,
  detectedOs?: DesktopOs | null,
): DistributionAction[] {
  const groups = platformGroupsForCodes(app.platforms);
  if (groups.length === 0) {
    return [];
  }
  const os = detectedOs === undefined ? detectDesktopOs() : detectedOs;
  const desktopCodes = desktopInstallCodes(app.platforms, os);
  const actions: DistributionAction[] = [];
  for (const group of groups) {
    if (group === 'pcWeb') {
      actions.push({ group, kind: 'open', platformCodes: [], url: app.accessUrl });
      continue;
    }
    if (group === 'h5Web') {
      actions.push({ group, kind: 'open', platformCodes: [], url: app.accessUrl });
      const code = firstCodeForGroup(app.platforms ?? [], group);
      const qrUrl = (code && app.platformLinks?.[code]) || app.accessUrl;
      actions.push({
        group,
        kind: 'qr',
        platformCodes: [],
        url: qrUrl ?? listingFallbackUrl(app.id),
      });
      continue;
    }
    if (group === 'pcDesktop') {
      actions.push({ group, kind: 'install', platformCodes: desktopCodes });
      continue;
    }
    const code = firstCodeForGroup(app.platforms ?? [], group);
    const qrUrl =
      profileQrTarget(app, group) ??
      ((code && app.platformLinks?.[code]) || app.accessUrl);
    actions.push({
      group,
      kind: 'qr',
      platformCodes: [],
      url: qrUrl ?? listingFallbackUrl(app.id),
    });
  }
  return actions;
}

/** Primary-action priority on the PC storefront: instant open, then install, then QR. */
const PRIMARY_PRIORITY: readonly DistributionActionKind[] = ['open', 'install', 'qr'];

/** One entry of the download detail panel. */
export type DownloadSurfaceKind = 'pc' | 'h5' | 'mobileApp' | 'miniprogram';

/** One delivery surface of an application, resolved for the download panel. */
export interface DownloadSurface {
  kind: DownloadSurfaceKind;
  /**
   * Target the surface opens (open-in-window surfaces) or encodes into a code
   * (scan surfaces). Absent only for the PC installer surface, which is served
   * by the published build matrix instead of one URL.
   */
  url?: string;
  /** Desktop platform codes the PC surface installs (empty when URL-only). */
  platformCodes: DesktopOs[];
  /** Whether the surface is reached by scanning rather than clicking. */
  scan: boolean;
  /** Named mini-program platform of the mini-program surface. */
  platformCode?: string;
}

/** First raw mobile platform code the listing ships, in canonical order. */
function firstMobileCode(platforms: readonly string[]): string | undefined {
  const order = ['android', 'ios', 'ipados', 'harmonyos'];
  for (const code of order) {
    if (platforms.some((raw) => raw.trim().toLowerCase() === code)) {
      return code;
    }
  }
  return undefined;
}

/** First raw mini-program platform code the listing ships, in sorted order. */
function firstMiniprogramCode(platforms: readonly string[]): string | undefined {
  return platforms
    .map((raw) => raw.trim().toLowerCase())
    .filter((code) => code.startsWith('miniprogram-'))
    .sort()[0];
}

/**
 * Resolve the delivery surfaces the download detail panel renders.
 *
 * Order is the product-page order: PC, H5, mobile app, mini program. Only
 * surfaces the listing actually ships are returned, and a scan surface with no
 * resolvable target is dropped because a code that encodes nothing is worse
 * than no entry. The mobile-app and mini-program targets prefer the operator
 * download profile over the seeded per-platform links.
 * @param app - listing item (platform codes, URLs, operator profile).
 * @param detectedOs - host desktop OS for PC installer ordering; detected on demand.
 * @returns every resolvable delivery surface in display order.
 */
export function resolveDownloadSurfaces(
  app: Pick<AppItem, 'platforms' | 'accessUrl' | 'platformLinks' | 'downloadProfile' | 'id'>,
  detectedOs?: DesktopOs | null,
): DownloadSurface[] {
  const platforms = app.platforms ?? [];
  const groups = platformGroupsForCodes(platforms);
  if (groups.length === 0) {
    return [];
  }
  const os = detectedOs === undefined ? detectDesktopOs() : detectedOs;
  const surfaces: DownloadSurface[] = [];

  if (groups.includes('pcDesktop') || groups.includes('pcWeb')) {
    surfaces.push({
      kind: 'pc',
      platformCodes: desktopInstallCodes(platforms, os),
      scan: false,
      ...(groups.includes('pcWeb') && app.accessUrl ? { url: app.accessUrl } : {}),
    });
  }

  if (groups.includes('h5Web')) {
    const code = firstCodeForGroup(platforms, 'h5Web');
    const url = (code && app.platformLinks?.[code]) || app.accessUrl;
    if (url) {
      surfaces.push({ kind: 'h5', platformCodes: [], scan: false, url });
    }
  }

  const mobileGroups: AppPlatformGroupKey[] = ['android', 'ios', 'harmonyos'];
  const shippedMobile = mobileGroups.filter((group) => groups.includes(group));
  if (shippedMobile.length > 0) {
    const code = firstMobileCode(platforms);
    const url =
      profileQrTarget(app, shippedMobile[0]) ??
      ((code && app.platformLinks?.[code]) || app.accessUrl);
    if (url) {
      surfaces.push({ kind: 'mobileApp', platformCodes: [], scan: true, url });
    }
  }

  if (groups.includes('miniprogram')) {
    const code = firstMiniprogramCode(platforms);
    const url =
      profileQrTarget(app, 'miniprogram') ??
      ((code && app.platformLinks?.[code]) || app.accessUrl);
    if (url) {
      const platformCode = app.downloadProfile?.miniprogramPlatformCode?.trim();
      surfaces.push({
        kind: 'miniprogram',
        platformCodes: [],
        scan: true,
        url,
        ...(platformCode ? { platformCode } : {}),
      });
    }
  }

  return surfaces;
}

/**
 * Pick the action the primary card/detail button carries.
 * @param app - listing item (platform codes + access URL).
 * @returns the highest-priority action, or undefined for platform-less listings.
 */
export function primaryDistributionAction(
  app: Pick<AppItem, 'platforms' | 'accessUrl' | 'platformLinks' | 'downloadProfile' | 'id'>,
): DistributionAction | undefined {
  const actions = resolveDistributionActions(app);
  if (actions.length === 0) {
    return undefined;
  }
  for (const kind of PRIMARY_PRIORITY) {
    const action = actions.find((entry) => entry.kind === kind);
    if (action) {
      return action;
    }
  }
  return actions[0];
}

/**
 * Open a URL in a new independent window without disturbing the host page:
 * `noopener` detaches the opener so the storefront window keeps its state,
 * which also keeps the embedded host (BirdCoder desktop) responsive.
 * @param url - the target URL; no-op when empty.
 * @returns true when a new window was opened.
 */
export function openDistributionUrl(url: string | undefined): boolean {
  const target = url?.trim();
  if (!target) {
    return false;
  }
  const opened = window.open(target, '_blank', 'noopener,noreferrer');
  return opened !== null && opened !== undefined;
}

/**
 * Start an installer download without leaving the storefront.
 *
 * A presigned download URL is only known after an asynchronous grant request,
 * so the browser click that started it is no longer a live gesture; opening a
 * window at that point is routinely popup-blocked. A detached anchor with the
 * `download` attribute is not, and a file response never replaces this page.
 * @param url - presigned installer URL; only `http(s)` targets are accepted.
 * @returns true when the download was handed to the browser.
 */
export function startInstallerDownload(url: string | undefined): boolean {
  const target = url?.trim();
  if (!target || !/^https?:\/\//i.test(target) || typeof document === 'undefined') {
    return false;
  }
  const anchor = document.createElement('a');
  anchor.href = target;
  anchor.download = '';
  anchor.target = '_blank';
  anchor.rel = 'noopener noreferrer';
  anchor.style.display = 'none';
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  return true;
}

/** Whether the listing's pricing model gates adoption behind purchase.
 *  FREE/FREEMIUM adopt like free; only explicit PAID pricing is gated. */
export function paidPricing(pricingModel: string | undefined): boolean {
  return (pricingModel?.trim().toUpperCase() ?? 'FREE') === 'PAID';
}
