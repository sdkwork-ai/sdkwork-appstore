import { afterEach, describe, expect, it, vi } from 'vitest';

import {
  detectDesktopOs,
  desktopInstallCodes,
  openDistributionUrl,
  primaryDistributionAction,
  profileQrTarget,
  resolveDistributionActions,
  resolveDownloadSurfaces,
  startInstallerDownload,
} from './distribution.ts';

const WINDOWS_UA =
  'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Safari/537.36';
const MACOS_UA =
  'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Safari/605.1.15';
const LINUX_UA =
  'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Safari/537.36';
const ANDROID_UA =
  'Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Mobile Safari/537.36';

describe('detectDesktopOs', () => {
  it('detects the three desktop systems', () => {
    expect(detectDesktopOs(WINDOWS_UA)).toBe('windows');
    expect(detectDesktopOs(MACOS_UA)).toBe('macos');
    expect(detectDesktopOs(LINUX_UA)).toBe('linux');
  });

  it('returns null for mobile agents and empty input', () => {
    expect(detectDesktopOs(ANDROID_UA)).toBeNull();
    expect(detectDesktopOs('')).toBeNull();
  });
});

describe('desktopInstallCodes', () => {
  it('orders the detected OS first', () => {
    expect(desktopInstallCodes(['macos', 'windows', 'linux'], 'macos')).toEqual([
      'macos',
      'windows',
      'linux',
    ]);
  });

  it('keeps canonical order when nothing is detected', () => {
    expect(desktopInstallCodes(['linux', 'windows'], null)).toEqual(['windows', 'linux']);
    expect(desktopInstallCodes(['linux', 'windows'], 'macos')).toEqual(['windows', 'linux']);
  });

  it('ignores non-desktop codes', () => {
    expect(desktopInstallCodes(['android', 'ios', 'web'], 'windows')).toEqual([]);
  });
});

describe('resolveDistributionActions', () => {
  it('resolves web groups as open actions carrying the access URL', () => {
    const actions = resolveDistributionActions(
      { id: 'a', platforms: ['web'], accessUrl: 'https://store.example/app' },
      'windows',
    );
    expect(actions).toEqual([
      { group: 'pcWeb', kind: 'open', platformCodes: [], url: 'https://store.example/app' },
    ]);
  });

  it('adds a scan preview to the H5 group so a phone-first surface is reachable', () => {
    const actions = resolveDistributionActions(
      { id: 'a', platforms: ['h5'], accessUrl: 'https://h5.example/app' },
      'windows',
    );
    expect(actions).toEqual([
      { group: 'h5Web', kind: 'open', platformCodes: [], url: 'https://h5.example/app' },
      { group: 'h5Web', kind: 'qr', platformCodes: [], url: 'https://h5.example/app' },
    ]);
  });

  it('prefers the published h5 scan link over the access URL', () => {
    const actions = resolveDistributionActions(
      {
        id: 'a',
        platforms: ['h5'],
        accessUrl: 'https://h5.example/app',
        platformLinks: { h5: 'https://h5.example/scan' },
      },
      null,
    );
    expect(actions.find((action) => action.kind === 'qr')?.url).toBe('https://h5.example/scan');
  });

  it('keeps an open action without a URL for H5 listings that publish none', () => {
    const actions = resolveDistributionActions({ id: 'app-7', platforms: ['h5'] }, null);
    expect(actions[0]).toMatchObject({ group: 'h5Web', kind: 'open' });
    expect(actions[0].url).toBeUndefined();
    expect(actions[1].url).toContain('/app/app-7');
  });

  it('resolves the desktop group as an install action ordered for the detected OS', () => {
    const actions = resolveDistributionActions(
      { id: 'a', platforms: ['macos', 'windows'] },
      'macos',
    );
    expect(actions).toEqual([
      { group: 'pcDesktop', kind: 'install', platformCodes: ['macos', 'windows'] },
    ]);
  });

  it('falls back to the listing anchor for QR groups without an access URL', () => {
    const actions = resolveDistributionActions({ id: 'app-9', platforms: ['android'] }, null);
    expect(actions).toHaveLength(1);
    expect(actions[0].kind).toBe('qr');
    expect(actions[0].url).toContain('/app/app-9');
  });

  it('uses the access URL as the QR scan target when present', () => {
    const actions = resolveDistributionActions(
      { id: 'a', platforms: ['miniprogram-wechat'], accessUrl: 'https://mp.example' },
      null,
    );
    expect(actions[0]).toMatchObject({ group: 'miniprogram', kind: 'qr', url: 'https://mp.example' });
  });

  it('prefers the per-platform scan link over the access URL', () => {
    const actions = resolveDistributionActions(
      {
        id: 'a',
        platforms: ['android', 'ios'],
        accessUrl: 'https://a.example/web',
        platformLinks: { android: 'https://a.example/m/android', ios: 'https://a.example/m/ios' },
      },
      null,
    );
    const byGroup = new Map(actions.map((action) => [action.group, action]));
    expect(byGroup.get('android')?.url).toBe('https://a.example/m/android');
    expect(byGroup.get('ios')?.url).toBe('https://a.example/m/ios');
  });

  it('keeps the access URL for groups without a platform link', () => {
    const actions = resolveDistributionActions(
      {
        id: 'a',
        platforms: ['android', 'harmonyos'],
        accessUrl: 'https://a.example/web',
        platformLinks: { android: 'https://a.example/m/android' },
      },
      null,
    );
    const byGroup = new Map(actions.map((action) => [action.group, action]));
    expect(byGroup.get('android')?.url).toBe('https://a.example/m/android');
    expect(byGroup.get('harmonyos')?.url).toBe('https://a.example/web');
  });

  it('returns no actions for platform-less listings', () => {
    expect(resolveDistributionActions({ id: 'a', platforms: [] }, 'windows')).toEqual([]);
  });

  it('prefers the operator download profile over the seeded platform link', () => {
    const actions = resolveDistributionActions(
      {
        id: 'a',
        platforms: ['android', 'ios', 'miniprogram-wechat'],
        platformLinks: { android: 'https://seed.example/android' },
        downloadProfile: {
          mobileAppQrUrl: 'https://operator.example/mobile',
          miniprogramQrUrl: 'https://operator.example/mp',
          miniprogramPlatformCode: 'wechat',
        },
      },
      null,
    );
    const byGroup = new Map(actions.map((action) => [action.group, action]));
    expect(byGroup.get('android')?.url).toBe('https://operator.example/mobile');
    expect(byGroup.get('ios')?.url).toBe('https://operator.example/mobile');
    expect(byGroup.get('miniprogram')?.url).toBe('https://operator.example/mp');
  });
});

describe('profileQrTarget', () => {
  it('maps the mobile and mini-program targets onto their display groups', () => {
    const app = {
      downloadProfile: {
        mobileAppQrUrl: 'https://operator.example/mobile',
        miniprogramQrUrl: 'https://operator.example/mp',
      },
    };
    expect(profileQrTarget(app, 'android')).toBe('https://operator.example/mobile');
    expect(profileQrTarget(app, 'harmonyos')).toBe('https://operator.example/mobile');
    expect(profileQrTarget(app, 'miniprogram')).toBe('https://operator.example/mp');
    expect(profileQrTarget(app, 'h5Web')).toBeUndefined();
  });

  it('ignores blank targets and missing profiles', () => {
    expect(profileQrTarget({ downloadProfile: { mobileAppQrUrl: '   ' } }, 'android')).toBeUndefined();
    expect(profileQrTarget({}, 'android')).toBeUndefined();
  });
});

describe('resolveDownloadSurfaces', () => {
  it('lists the four delivery surfaces in product-page order', () => {
    const surfaces = resolveDownloadSurfaces(
      {
        id: 'app-1',
        platforms: ['windows', 'macos', 'h5', 'android', 'miniprogram-wechat'],
        accessUrl: 'https://app.example/web',
        platformLinks: { h5: 'https://app.example/h5', android: 'https://seed.example/android' },
        downloadProfile: {
          mobileAppQrUrl: 'https://operator.example/mobile',
          miniprogramQrUrl: 'https://operator.example/mp',
          miniprogramPlatformCode: 'wechat',
        },
      },
      'windows',
    );
    expect(surfaces.map((surface) => surface.kind)).toEqual([
      'pc',
      'h5',
      'mobileApp',
      'miniprogram',
    ]);
    expect(surfaces[0]?.platformCodes).toEqual(['windows', 'macos']);
    expect(surfaces[1]).toMatchObject({ scan: false, url: 'https://app.example/h5' });
    expect(surfaces[2]).toMatchObject({ scan: true, url: 'https://operator.example/mobile' });
    expect(surfaces[3]).toMatchObject({
      scan: true,
      url: 'https://operator.example/mp',
      platformCode: 'wechat',
    });
  });

  it('drops a scan surface that resolves no target', () => {
    const surfaces = resolveDownloadSurfaces({ id: 'app-2', platforms: ['android'] }, null);
    expect(surfaces).toEqual([]);
  });

  it('offers the PC surface for a desktop-less web listing with an access URL', () => {
    const surfaces = resolveDownloadSurfaces(
      { id: 'app-3', platforms: ['web'], accessUrl: 'https://app.example' },
      'windows',
    );
    expect(surfaces).toEqual([
      { kind: 'pc', platformCodes: [], scan: false, url: 'https://app.example' },
    ]);
  });

  it('returns nothing for platform-less listings', () => {
    expect(resolveDownloadSurfaces({ id: 'app-4', platforms: [] }, null)).toEqual([]);
  });
});

describe('primaryDistributionAction', () => {
  it('prefers open over install and qr', () => {
    const primary = primaryDistributionAction({
      id: 'a',
      platforms: ['web', 'windows', 'android'],
      accessUrl: 'https://a.example',
    });
    expect(primary?.kind).toBe('open');
  });

  it('prefers install over qr', () => {
    const primary = primaryDistributionAction({ id: 'a', platforms: ['windows', 'ios'] });
    expect(primary?.kind).toBe('install');
    expect(primary?.group).toBe('pcDesktop');
  });

  it('falls back to qr for mobile-only listings', () => {
    const primary = primaryDistributionAction({ id: 'a', platforms: ['harmonyos'] });
    expect(primary?.kind).toBe('qr');
  });
});

describe('openDistributionUrl', () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('opens the target in a new noopener window', () => {
    const open = vi.fn(() => ({}));
    vi.stubGlobal('window', { open });
    expect(openDistributionUrl(' https://store.example/app ')).toBe(true);
    expect(open).toHaveBeenCalledWith('https://store.example/app', '_blank', 'noopener,noreferrer');
  });

  it('is a no-op without a target or a blocked window', () => {
    const open = vi.fn(() => null);
    vi.stubGlobal('window', { open });
    expect(openDistributionUrl(undefined)).toBe(false);
    expect(openDistributionUrl('   ')).toBe(false);
    expect(openDistributionUrl('https://store.example/app')).toBe(false);
    expect(open).toHaveBeenCalledTimes(1);
  });
});

describe('startInstallerDownload', () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  function stubAnchor(): {
    anchor: {
      href: string;
      download: string;
      target: string;
      rel: string;
      style: Record<string, string>;
      click: ReturnType<typeof vi.fn>;
      remove: ReturnType<typeof vi.fn>;
    };
    appendChild: ReturnType<typeof vi.fn>;
  } {
    const anchor = {
      href: '',
      download: '',
      target: '',
      rel: '',
      style: {} as Record<string, string>,
      click: vi.fn(),
      remove: vi.fn(),
    };
    const appendChild = vi.fn();
    vi.stubGlobal('document', {
      createElement: vi.fn(() => anchor),
      body: { appendChild },
    });
    return { anchor, appendChild };
  }

  it('hands a presigned installer URL to the browser as a file download', () => {
    const { anchor, appendChild } = stubAnchor();

    expect(startInstallerDownload(' https://dl.example/x.msi ')).toBe(true);

    expect(anchor.href).toBe('https://dl.example/x.msi');
    expect(anchor.download).toBe('');
    expect(anchor.target).toBe('_blank');
    expect(anchor.rel).toBe('noopener noreferrer');
    expect(anchor.style.display).toBe('none');
    expect(appendChild).toHaveBeenCalledWith(anchor);
    expect(anchor.click).toHaveBeenCalledTimes(1);
    expect(anchor.remove).toHaveBeenCalledTimes(1);
  });

  it('refuses empty and non-http targets', () => {
    const { anchor } = stubAnchor();

    expect(startInstallerDownload(undefined)).toBe(false);
    expect(startInstallerDownload('   ')).toBe(false);
    expect(startInstallerDownload('javascript:alert(1)')).toBe(false);
    expect(startInstallerDownload('file:///tmp/x.msi')).toBe(false);
    expect(anchor.click).not.toHaveBeenCalled();
  });

  it('is a no-op outside a browser document', () => {
    vi.stubGlobal('document', undefined);
    expect(startInstallerDownload('https://dl.example/x.msi')).toBe(false);
  });
});
