/**
 * Locale negotiation for the App Store PC client.
 *
 * `I18N_SPEC.md` section 2 puts locale selection in the runtime/bootstrap and
 * section 7 forbids feature packages from reading browser, OS, or host language
 * on their own. This module is that single adapter for the App Store: it is the
 * only authored place that consults `localStorage`, `navigator`, and the OS/ICU
 * runtime default, and it answers with a normalized supported locale plus the
 * rule that decided it.
 *
 * The chain below follows `I18N_SPEC.md` section 2 (explicit choice, then
 * negotiated language, then the application default, then the explicit
 * fallback):
 *
 * 1. `host-locale` — an embedding host that owns its runtime locale states it
 *    explicitly; this is an imperative instruction, not a negotiation input.
 * 2. `user-preference` — the language the person picked in this client's
 *    language switcher (`localStorage`).
 * 3. `browser-language` — `navigator.languages`, the browser's ordered
 *    preference list, which is the browser configuration signal.
 * 4. `os-locale` — the operating system / ICU default the host runtime reports
 *    through `Intl`; it still answers when a WebView exposes an empty
 *    `navigator.languages` list.
 * 5. `app-default` — the deployment default (`VITE_SDKWORK_APPSTORE_DEFAULT_LOCALE`).
 * 6. `fallback` — the explicit final fallback.
 *
 * Unsupported requested languages never fail: they resolve to the next step of
 * the chain instead of producing ad hoc behavior (`I18N_SPEC.md` section 2).
 */

/** Product-supported locale tags, in switcher order. Normalized BCP 47 (`I18N_SPEC.md` section 0). */
export const APPSTORE_PC_SUPPORTED_LOCALES = ['zh-CN', 'en-US'] as const

/** One locale the client can render. */
export type AppstorePcLocale = (typeof APPSTORE_PC_SUPPORTED_LOCALES)[number]

/** Rule of the `I18N_SPEC.md` section 2 chain that produced the effective locale. */
export type AppstorePcLocaleSource =
  | 'host-locale'
  | 'user-preference'
  | 'browser-language'
  | 'os-locale'
  | 'app-default'
  | 'fallback'

/** Result of locale negotiation: the effective tag and the rule that chose it. */
export interface AppstorePcLocaleResolution {
  readonly locale: AppstorePcLocale
  readonly source: AppstorePcLocaleSource
}

/** Locale strategy values; it carries no translated content (`I18N_SPEC.md` section 12). */
export interface AppstorePcLocaleRuntimeConfig {
  readonly activeLocales: readonly AppstorePcLocale[]
  readonly defaultLocale: AppstorePcLocale
  readonly fallbackLocale: AppstorePcLocale
  readonly supportedLocales: readonly AppstorePcLocale[]
  /** Both authored catalogs ship in the client bundle; selection happens at bootstrap. */
  readonly loadingStrategy: 'eager'
}

/** Browser preference key; a stored value is the user's explicit language choice. */
export const APPSTORE_PC_LOCALE_STORAGE_KEY = 'app_language'

/** Environment keys that override the deployment locale strategy. */
export const APPSTORE_PC_LOCALE_ENV_KEYS = {
  defaultLocale: 'VITE_SDKWORK_APPSTORE_DEFAULT_LOCALE',
  fallbackLocale: 'VITE_SDKWORK_APPSTORE_FALLBACK_LOCALE',
} as const

/**
 * Bundlers that cannot keep `import.meta` semantics (test runners, plain ESM
 * library builds) collapse the expression to `{}.env === undefined`, so read
 * through an empty bag and let the defaults answer.
 */
const importMetaEnv: Record<string, string | undefined> =
  (import.meta as unknown as { env?: Record<string, string | undefined> }).env ?? {}

/**
 * Maps a requested language family onto the catalog that actually exists.
 *
 * Only `zh-CN` and `en-US` catalogs are authored, so every Chinese variant
 * (`zh`, `zh-Hans`, `zh-TW`, …) projects onto `zh-CN` and every English variant
 * (`en`, `en-GB`, `en-au`, …) onto `en-US`. A language outside both families is
 * unsupported and continues down the negotiation chain.
 */
const LOCALE_FAMILIES: Readonly<Record<string, AppstorePcLocale>> = {
  en: 'en-US',
  zh: 'zh-CN',
}

/** Normalize a locale tag onto a supported locale; `undefined` means unsupported. */
export function normalizeAppstorePcLocale(
  tag: string | null | undefined,
): AppstorePcLocale | undefined {
  if (typeof tag !== 'string') {
    return undefined
  }
  const normalized = tag.trim().replace(/_/gu, '-')
  if (!normalized) {
    return undefined
  }
  const language = normalized.split('-')[0]?.toLowerCase()
  return language ? LOCALE_FAMILIES[language] : undefined
}

function isSupportedAppstorePcLocale(locale: string | undefined): locale is AppstorePcLocale {
  return locale !== undefined
    && (APPSTORE_PC_SUPPORTED_LOCALES as readonly string[]).includes(locale)
}

function readEnv(
  key: string,
  env: Record<string, string | undefined> = importMetaEnv,
): string | undefined {
  const value = env[key]
  return typeof value === 'string' && value.trim() ? value.trim() : undefined
}

/**
 * Resolve the deployment locale strategy before the i18n provider is built
 * (`I18N_SPEC.md` section 12): the environment may point the default and the
 * fallback at a supported locale, and anything else collapses to the product
 * default instead of failing closed on a typo.
 */
export function resolveAppstorePcLocaleConfig(
  env: Record<string, string | undefined> = importMetaEnv,
): AppstorePcLocaleRuntimeConfig {
  const defaultLocale =
    normalizeAppstorePcLocale(readEnv(APPSTORE_PC_LOCALE_ENV_KEYS.defaultLocale, env))
    ?? 'zh-CN'
  const fallbackLocale =
    normalizeAppstorePcLocale(readEnv(APPSTORE_PC_LOCALE_ENV_KEYS.fallbackLocale, env))
    ?? defaultLocale
  return {
    activeLocales: APPSTORE_PC_SUPPORTED_LOCALES,
    defaultLocale,
    fallbackLocale,
    supportedLocales: APPSTORE_PC_SUPPORTED_LOCALES,
    loadingStrategy: 'eager',
  }
}

/** The deployment locale strategy this bundle was built with. */
export const APPSTORE_PC_LOCALE_CONFIG: AppstorePcLocaleRuntimeConfig =
  resolveAppstorePcLocaleConfig()

/** The subset of `Storage` locale negotiation needs; injectable for tests. */
export interface AppstorePcLocaleStorage {
  getItem(key: string): string | null
  setItem(key: string, value: string): void
}

/**
 * Browser storage, or `null` when it is unavailable.
 *
 * `localStorage` access throws in privacy-restricted and sandboxed contexts, so
 * the probe is guarded: a storage failure must degrade to negotiation, never
 * break bootstrapping.
 */
export function resolveBrowserLocaleStorage(): AppstorePcLocaleStorage | null {
  try {
    return typeof window === 'undefined' ? null : window.localStorage
  } catch {
    return null
  }
}

/** Read the explicit language choice, if the person ever made one. */
export function readAppstorePcLocalePreference(
  storage: AppstorePcLocaleStorage | null,
): AppstorePcLocale | undefined {
  if (!storage) {
    return undefined
  }
  try {
    return normalizeAppstorePcLocale(storage.getItem(APPSTORE_PC_LOCALE_STORAGE_KEY))
  } catch {
    return undefined
  }
}

/**
 * Record an explicit language choice so it outranks negotiation on the next load.
 * @returns the persisted locale tag.
 */
export function commitAppstorePcLocalePreference(
  locale: AppstorePcLocale,
  storage: AppstorePcLocaleStorage | null = resolveBrowserLocaleStorage(),
): AppstorePcLocale {
  try {
    storage?.setItem(APPSTORE_PC_LOCALE_STORAGE_KEY, locale)
  } catch {
    // A read-only storage must not block switching language for this session.
  }
  return locale
}

/**
 * The browser's ordered preference list.
 *
 * `navigator.languages` is authoritative when it carries entries; some embedded
 * WebViews expose it empty, in which case `navigator.language` still answers.
 */
export function readBrowserPreferredLocales(): readonly string[] {
  if (typeof navigator === 'undefined') {
    return []
  }
  const languages: unknown = navigator.languages
  if (Array.isArray(languages) && languages.length > 0) {
    return languages.filter((entry): entry is string => typeof entry === 'string')
  }
  return typeof navigator.language === 'string' && navigator.language
    ? [navigator.language]
    : []
}

/**
 * The locale the operating system / ICU runtime reports as its own default.
 *
 * A desktop WebView (Tauri/WebView2) and every browser expose the system
 * formatting locale through `Intl`, which is the OS-level language signal a
 * browser sandbox offers — and the only one left when the browser preference
 * list is empty. A runtime without `Intl` or with a malformed locale answers
 * `undefined` and lets the chain continue.
 */
export function readRuntimeDefaultLocale(): string | undefined {
  try {
    const locale = new Intl.DateTimeFormat().resolvedOptions().locale
    return typeof locale === 'string' && locale.trim() ? locale.trim() : undefined
  } catch {
    return undefined
  }
}

/** Inputs of one negotiation; every browser/OS signal is injectable for tests. */
export interface AppstorePcLocaleDetectionInput {
  /** Locale an embedding host explicitly requested. */
  hostLocale?: string | null
  /** Storage override; `null` disables the stored-preference step. */
  storage?: AppstorePcLocaleStorage | null
  /** Browser preference list override; omit to read `navigator`. */
  browserLanguages?: readonly string[]
  /** OS/ICU default override; omit to read `Intl`. */
  runtimeDefaultLocale?: string | null
  /** Locale strategy override. */
  config?: AppstorePcLocaleRuntimeConfig
}

/**
 * Negotiate the effective locale from the host, the browser, and the OS.
 *
 * Every step is total: an unsupported tag is skipped rather than returned, so
 * the result is always a renderable catalog (`I18N_SPEC.md` section 2).
 * @param input - optional host locale plus injected browser/storage/OS signals.
 * @returns the effective locale and the rule that produced it.
 */
export function detectAppstorePcLocale(
  input: AppstorePcLocaleDetectionInput = {},
): AppstorePcLocaleResolution {
  const config = input.config ?? APPSTORE_PC_LOCALE_CONFIG

  // 1. An embedding host that owns its runtime locale names the locale outright.
  const hostLocale = normalizeAppstorePcLocale(input.hostLocale)
  if (isSupportedAppstorePcLocale(hostLocale)) {
    return { locale: hostLocale, source: 'host-locale' }
  }

  // 2. The explicit choice made in this client's language switcher.
  const preference = readAppstorePcLocalePreference(
    input.storage === undefined ? resolveBrowserLocaleStorage() : input.storage,
  )
  if (preference) {
    return { locale: preference, source: 'user-preference' }
  }

  // 3. The browser's own ordered preference list, first supported entry wins.
  const browserLanguages = input.browserLanguages ?? readBrowserPreferredLocales()
  for (const candidate of browserLanguages) {
    const locale = normalizeAppstorePcLocale(candidate)
    if (isSupportedAppstorePcLocale(locale)) {
      return { locale, source: 'browser-language' }
    }
  }

  // 4. The OS/ICU default, which still answers when the browser list is empty.
  const osLocale = normalizeAppstorePcLocale(
    input.runtimeDefaultLocale === undefined ? readRuntimeDefaultLocale() : input.runtimeDefaultLocale,
  )
  if (isSupportedAppstorePcLocale(osLocale)) {
    return { locale: osLocale, source: 'os-locale' }
  }

  // 5. The deployment default, then its explicit fallback.
  const configuredDefault = normalizeAppstorePcLocale(config.defaultLocale)
  if (isSupportedAppstorePcLocale(configuredDefault)) {
    return { locale: configuredDefault, source: 'app-default' }
  }
  return {
    locale: normalizeAppstorePcLocale(config.fallbackLocale) ?? 'zh-CN',
    source: 'fallback',
  }
}

/**
 * Negotiate the initial locale for a bootstrap or an embedding surface.
 * @param hostLocale - locale an embedding host explicitly requested, if any.
 * @returns the effective locale and the rule that produced it.
 */
export function resolveAppstorePcLocale(
  hostLocale?: string | null,
): AppstorePcLocaleResolution {
  return detectAppstorePcLocale(hostLocale ? { hostLocale } : {})
}

/**
 * Publish the effective locale to the document so assistive technology, the
 * browser's spell checker, and translation tooling read the rendered language
 * instead of the document's build-time value.
 * @param locale - the effective locale tag.
 */
export function applyAppstorePcDocumentLocale(locale: AppstorePcLocale): void {
  if (typeof document === 'undefined') {
    return
  }
  const root = document.documentElement
  root.lang = locale
  // Every active locale is left-to-right; declare it so an embedding host that
  // wrote `dir="rtl"` on the outer document cannot leak into this surface.
  root.dir = 'ltr'
}
