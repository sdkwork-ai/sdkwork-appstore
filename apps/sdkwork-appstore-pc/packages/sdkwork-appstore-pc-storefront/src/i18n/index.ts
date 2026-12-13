/**
 * Runtime i18n provider for the App Store PC client.
 *
 * One dedicated i18next instance serves every entry surface (standalone app and
 * embedded hosts), and the negotiated locale is selected before the first render
 * so the correct catalog is always the one on screen
 * (`I18N_SPEC.md` sections 2, 7, and 12).
 *
 * Locale negotiation itself lives in `./locale` and catalog assembly in
 * `./registry`; this module stays a thin provider bootstrap.
 */
import { createInstance, type i18n as I18n } from 'i18next';
import { initReactI18next } from 'react-i18next';

import {
  APPSTORE_PC_LOCALE_CONFIG,
  applyAppstorePcDocumentLocale,
  commitAppstorePcLocalePreference,
  normalizeAppstorePcLocale,
  resolveAppstorePcLocale,
  type AppstorePcLocale,
} from './locale';
import { appstorePcI18nResources } from './registry';

export {
  APPSTORE_PC_LOCALE_CONFIG,
  APPSTORE_PC_LOCALE_ENV_KEYS,
  APPSTORE_PC_LOCALE_STORAGE_KEY,
  APPSTORE_PC_SUPPORTED_LOCALES,
  applyAppstorePcDocumentLocale,
  commitAppstorePcLocalePreference,
  detectAppstorePcLocale,
  normalizeAppstorePcLocale,
  readAppstorePcLocalePreference,
  readBrowserPreferredLocales,
  readRuntimeDefaultLocale,
  resolveAppstorePcLocale,
  resolveAppstorePcLocaleConfig,
  resolveBrowserLocaleStorage,
} from './locale';
export type {
  AppstorePcLocale,
  AppstorePcLocaleDetectionInput,
  AppstorePcLocaleResolution,
  AppstorePcLocaleRuntimeConfig,
  AppstorePcLocaleSource,
  AppstorePcLocaleStorage,
} from './locale';

// A dedicated instance, not the i18next module singleton: the storefront is
// inlined into several client bundles (App Store host, demand hall), and every
// copy running the module-level `init()` against the shared singleton would
// re-run i18next's init and drop the resources the previous copy registered.
// Each bundle therefore owns its instance, and the embed surfaces hand it to
// their components through I18nextProvider.
const i18n: I18n = createInstance();

/**
 * Locale negotiated from the host, the browser preference list, and the OS
 * default before any component renders (`I18N_SPEC.md` section 2).
 */
const initialLocale: AppstorePcLocale = resolveAppstorePcLocale().locale;

i18n
  .use(initReactI18next)
  .init({
    resources: appstorePcI18nResources,
    lng: initialLocale,
    fallbackLng: APPSTORE_PC_LOCALE_CONFIG.fallbackLocale,
    supportedLngs: [...APPSTORE_PC_LOCALE_CONFIG.supportedLocales],
    // Both catalogs are bundled, so i18next can finish initialization in the
    // same tick. Its default deferred init would paint raw message keys for one
    // frame before the negotiated resources were registered.
    initAsync: false,
    interpolation: {
      escapeValue: false,
      // The documents reference copy interpolates {{platformName}}; without a
      // default the sentences render with a hole.
      defaultVariables: { platformName: 'SDKWork' }
    }
  });

applyAppstorePcDocumentLocale(initialLocale);

/**
 * Apply a locale to the running instance and the document.
 *
 * `lng` is always a supported catalog, so `changeLanguage` resolves
 * synchronously against the bundled resources and the returned promise only
 * hands back the new `t` function, which no caller here needs.
 */
function applyAppstorePcLocale(locale: AppstorePcLocale): void {
  if (i18n.language !== locale) {
    void i18n.changeLanguage(locale);
  }
  applyAppstorePcDocumentLocale(locale);
}

/**
 * Switch the application language and remember the explicit choice.
 *
 * An unsupported tag resolves through the configured fallback chain instead of
 * failing, so a stale stored value or a host typo cannot blank the UI
 * (`I18N_SPEC.md` section 2).
 * @param lang - requested BCP 47 tag such as `zh-CN`, `en-US`, or `en`.
 * @returns the normalized locale actually applied.
 */
export function changeLanguage(lang: string): AppstorePcLocale {
  const locale = normalizeAppstorePcLocale(lang) ?? APPSTORE_PC_LOCALE_CONFIG.fallbackLocale;
  commitAppstorePcLocalePreference(locale);
  applyAppstorePcLocale(locale);
  return locale;
}

/**
 * Ensure i18n is initialized and optionally apply a host locale.
 *
 * Without an argument the bootstrap negotiates the browser/OS language; an
 * embedding host that owns its runtime locale passes it explicitly and wins
 * over that negotiation (`I18N_SPEC.md` sections 2 and 7).
 * @param locale - BCP 47 tag such as `zh-CN` or `en-US`.
 * @returns the shared i18n instance.
 */
export function initializeAppstorePcI18n(locale?: string): I18n {
  applyAppstorePcLocale(resolveAppstorePcLocale(locale).locale);
  return i18n;
}

export default i18n;
