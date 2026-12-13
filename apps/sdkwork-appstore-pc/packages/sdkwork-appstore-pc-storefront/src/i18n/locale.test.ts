import { describe, expect, it } from 'vitest';

import {
  APPSTORE_PC_LOCALE_CONFIG,
  APPSTORE_PC_LOCALE_STORAGE_KEY,
  APPSTORE_PC_SUPPORTED_LOCALES,
  commitAppstorePcLocalePreference,
  detectAppstorePcLocale,
  normalizeAppstorePcLocale,
  readAppstorePcLocalePreference,
  resolveAppstorePcLocaleConfig,
  type AppstorePcLocaleStorage,
  type AppstorePcLocaleRuntimeConfig,
} from './locale';

function createMemoryStorage(initial?: string): AppstorePcLocaleStorage & {
  readonly written: Map<string, string>;
} {
  const written = new Map<string, string>();
  return {
    written,
    getItem: (key) => written.get(key) ?? (key === APPSTORE_PC_LOCALE_STORAGE_KEY ? initial ?? null : null),
    setItem: (key, value) => {
      written.set(key, value);
    },
  };
}

const CONFIG: AppstorePcLocaleRuntimeConfig = {
  activeLocales: APPSTORE_PC_SUPPORTED_LOCALES,
  defaultLocale: 'zh-CN',
  fallbackLocale: 'zh-CN',
  supportedLocales: APPSTORE_PC_SUPPORTED_LOCALES,
  loadingStrategy: 'eager',
};

describe('locale normalization', () => {
  it('projects every Chinese variant onto the authored zh-CN catalog', () => {
    for (const tag of ['zh', 'zh-CN', 'zh-Hans', 'zh-TW', 'zh_CN', ' ZH-cn ']) {
      expect(normalizeAppstorePcLocale(tag)).toBe('zh-CN');
    }
  });

  it('projects every English variant onto the authored en-US catalog', () => {
    for (const tag of ['en', 'en-US', 'en-GB', 'en-au', 'EN_us']) {
      expect(normalizeAppstorePcLocale(tag)).toBe('en-US');
    }
  });

  it('reports languages the client cannot render as unsupported', () => {
    for (const tag of ['ja-JP', 'de-DE', 'fr', '', '   ', undefined, null]) {
      expect(normalizeAppstorePcLocale(tag)).toBeUndefined();
    }
  });
});

describe('locale strategy configuration', () => {
  it('defaults to the product locale when the environment configures nothing', () => {
    expect(resolveAppstorePcLocaleConfig({})).toEqual({
      activeLocales: ['zh-CN', 'en-US'],
      defaultLocale: 'zh-CN',
      fallbackLocale: 'zh-CN',
      supportedLocales: ['zh-CN', 'en-US'],
      loadingStrategy: 'eager',
    });
  });

  it('accepts a supported deployment default and fallback', () => {
    const config = resolveAppstorePcLocaleConfig({
      VITE_SDKWORK_APPSTORE_DEFAULT_LOCALE: 'en-US',
      VITE_SDKWORK_APPSTORE_FALLBACK_LOCALE: 'zh-CN',
    });
    expect(config.defaultLocale).toBe('en-US');
    expect(config.fallbackLocale).toBe('zh-CN');
  });

  it('collapses an unsupported or misspelled deployment locale to the product default', () => {
    const config = resolveAppstorePcLocaleConfig({
      VITE_SDKWORK_APPSTORE_DEFAULT_LOCALE: 'ja-JP',
      VITE_SDKWORK_APPSTORE_FALLBACK_LOCALE: 'klingon',
    });
    expect(config.defaultLocale).toBe('zh-CN');
    expect(config.fallbackLocale).toBe('zh-CN');
  });

  it('keeps the bundled-catalog loading strategy explicit', () => {
    expect(APPSTORE_PC_LOCALE_CONFIG.loadingStrategy).toBe('eager');
    expect([...APPSTORE_PC_LOCALE_CONFIG.supportedLocales]).toEqual(['zh-CN', 'en-US']);
  });
});

describe('locale negotiation', () => {
  it('lets an explicit host locale outrank the stored preference and the browser', () => {
    expect(
      detectAppstorePcLocale({
        hostLocale: 'en-US',
        config: CONFIG,
        storage: createMemoryStorage('zh-CN'),
        browserLanguages: ['zh-CN'],
        runtimeDefaultLocale: 'zh-CN',
      }),
    ).toEqual({ locale: 'en-US', source: 'host-locale' });
  });

  it('continues negotiation when the host asks for an unsupported language', () => {
    expect(
      detectAppstorePcLocale({
        hostLocale: 'ja-JP',
        config: CONFIG,
        storage: null,
        browserLanguages: ['en-GB'],
        runtimeDefaultLocale: 'zh-CN',
      }),
    ).toEqual({ locale: 'en-US', source: 'browser-language' });
  });

  it('prefers the language the person picked in this client over the browser', () => {
    expect(
      detectAppstorePcLocale({
        config: CONFIG,
        storage: createMemoryStorage('en-US'),
        browserLanguages: ['zh-CN'],
        runtimeDefaultLocale: 'zh-CN',
      }),
    ).toEqual({ locale: 'en-US', source: 'user-preference' });
  });

  it('uses the browser preference list in the order the browser reports', () => {
    expect(
      detectAppstorePcLocale({
        config: CONFIG,
        storage: null,
        // A German-first browser falls through to its next supported entry.
        browserLanguages: ['de-DE', 'ja-JP', 'en-GB', 'zh-CN'],
        runtimeDefaultLocale: 'zh-CN',
      }),
    ).toEqual({ locale: 'en-US', source: 'browser-language' });
  });

  it('falls back to the operating-system default when the browser list is empty', () => {
    expect(
      detectAppstorePcLocale({
        config: CONFIG,
        storage: null,
        browserLanguages: [],
        runtimeDefaultLocale: 'en-US',
      }),
    ).toEqual({ locale: 'en-US', source: 'os-locale' });
  });

  it('falls back to the configured application default when no signal is supported', () => {
    expect(
      detectAppstorePcLocale({
        config: CONFIG,
        storage: null,
        browserLanguages: ['ja-JP', 'de-DE'],
        runtimeDefaultLocale: 'ko-KR',
      }),
    ).toEqual({ locale: 'zh-CN', source: 'app-default' });
  });

  it('ignores storage that throws instead of failing the bootstrap', () => {
    const throwingStorage: AppstorePcLocaleStorage = {
      getItem: () => {
        throw new Error('storage is blocked');
      },
      setItem: () => {
        throw new Error('storage is blocked');
      },
    };
    expect(
      detectAppstorePcLocale({
        config: CONFIG,
        storage: throwingStorage,
        browserLanguages: ['en-US'],
        runtimeDefaultLocale: undefined,
      }),
    ).toEqual({ locale: 'en-US', source: 'browser-language' });
    expect(() => commitAppstorePcLocalePreference('en-US', throwingStorage)).not.toThrow();
  });
});

describe('language preference storage', () => {
  it('round-trips an explicit choice under the documented key', () => {
    const storage = createMemoryStorage();
    commitAppstorePcLocalePreference('en-US', storage);
    expect(storage.written.get(APPSTORE_PC_LOCALE_STORAGE_KEY)).toBe('en-US');
    expect(readAppstorePcLocalePreference(storage)).toBe('en-US');
  });

  it('normalizes a stale legacy value such as a bare "en"', () => {
    expect(readAppstorePcLocalePreference(createMemoryStorage('en'))).toBe('en-US');
    expect(readAppstorePcLocalePreference(createMemoryStorage('zh-TW'))).toBe('zh-CN');
    expect(readAppstorePcLocalePreference(createMemoryStorage('klingon'))).toBeUndefined();
    expect(readAppstorePcLocalePreference(null)).toBeUndefined();
  });
});
