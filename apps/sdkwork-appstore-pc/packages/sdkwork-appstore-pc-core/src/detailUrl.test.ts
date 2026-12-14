import { describe, expect, it } from 'vitest';

import { APP_DETAIL_PATH_PREFIX, appDetailPath, appDetailUrl } from './detailUrl.ts';

describe('appDetailPath', () => {
  it('builds the canonical application detail path', () => {
    expect(APP_DETAIL_PATH_PREFIX).toBe('/app');
    expect(appDetailPath('sdkwork-appstore-pc')).toBe('/app/sdkwork-appstore-pc');
  });

  it('percent-encodes the application identity', () => {
    expect(appDetailPath('app/with space')).toBe('/app/app%2Fwith%20space');
  });

  it('trims the identity and degrades a blank one to the store root', () => {
    expect(appDetailPath('  app-1  ')).toBe('/app/app-1');
    expect(appDetailPath('   ')).toBe('/');
  });
});

describe('appDetailUrl', () => {
  it('joins the path onto an origin without doubling the separator', () => {
    expect(appDetailUrl('app-1', 'https://appstore.sdkwork.com')).toBe(
      'https://appstore.sdkwork.com/app/app-1',
    );
    expect(appDetailUrl('app-1', 'https://appstore.sdkwork.com/')).toBe(
      'https://appstore.sdkwork.com/app/app-1',
    );
  });

  it('returns a relative path when no origin is supplied', () => {
    expect(appDetailUrl('app-1')).toBe('/app/app-1');
    expect(appDetailUrl('app-1', '   ')).toBe('/app/app-1');
  });
});
