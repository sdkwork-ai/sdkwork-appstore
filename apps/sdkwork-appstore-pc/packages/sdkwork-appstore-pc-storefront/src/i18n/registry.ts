/**
 * Message catalog registry for the App Store PC client.
 *
 * The authored copy stays in the package-owned fragments under
 * `src/i18n/<locale>/appstore/**` (`I18N_SPEC.md` section 6); this module only
 * assembles them into the `locale -> namespace -> messages` map the runtime
 * i18next instance is initialized with. Both active catalogs are bundled, so the
 * provider can select the negotiated language before the first render instead of
 * fetching it afterwards (`I18N_SPEC.md` sections 6 and 12).
 */
import type { Resource } from 'i18next';

import { nav as navZh } from './zh-CN/appstore/storefront/nav';
import { common as commonZh } from './zh-CN/appstore/storefront/common';
import { discover as discoverZh } from './zh-CN/appstore/storefront/discover';
import { apps as appsZh } from './zh-CN/appstore/storefront/apps';
import { games as gamesZh } from './zh-CN/appstore/storefront/games';
import { aiEval as aiEvalZh } from './zh-CN/appstore/storefront/aiEval';
import { eduExperiment as eduExperimentZh } from './zh-CN/appstore/storefront/eduExperiment';
import { tourism as tourismZh } from './zh-CN/appstore/storefront/tourism';
import { healthcare as healthcareZh } from './zh-CN/appstore/storefront/healthcare';
import { aihub as aihubZh } from './zh-CN/appstore/storefront/aihub';
import { expertsZhCN as expertsZh } from '@sdkwork/appstore-pc-markets/i18n';
import { skillsZhCN as skillsZh } from '@sdkwork/appstore-pc-markets/i18n';
import { mcpZhCN as mcpZh } from '@sdkwork/appstore-pc-markets/i18n';
import { demands as demandsZh } from './zh-CN/appstore/storefront/demands';
import { updates as updatesZh } from './zh-CN/appstore/storefront/updates';
import { search as searchZh } from './zh-CN/appstore/storefront/search';
import { charts as chartsZh } from './zh-CN/appstore/storefront/charts';
import { appDetail as appDetailZh } from './zh-CN/appstore/storefront/appDetail';
import { library as libraryZh } from './zh-CN/appstore/storefront/library';
import { wishlist as wishlistZh } from './zh-CN/appstore/storefront/wishlist';
import { userStore as userStoreZh } from './zh-CN/appstore/storefront/userStore';
import { category as categoryZh } from './zh-CN/appstore/storefront/category';
import { collection as collectionZh } from './zh-CN/appstore/storefront/collection';
import { events as eventsZh } from './zh-CN/appstore/storefront/events';
import { publisher as publisherZh } from './zh-CN/appstore/storefront/publisher';
import { consoleLocales as consoleLocalesZh } from './zh-CN/appstore/console/console';
import { install as installZh } from './zh-CN/appstore/system/install';
import { remix as remixZh } from './zh-CN/appstore/storefront/remix';
import { developerMarketZhCN } from '@sdkwork/appstore-pc-developer-market/i18n';

import { nav as navEn } from './en/appstore/storefront/nav';
import { common as commonEn } from './en/appstore/storefront/common';
import { discover as discoverEn } from './en/appstore/storefront/discover';
import { apps as appsEn } from './en/appstore/storefront/apps';
import { games as gamesEn } from './en/appstore/storefront/games';
import { aiEval as aiEvalEn } from './en/appstore/storefront/aiEval';
import { eduExperiment as eduExperimentEn } from './en/appstore/storefront/eduExperiment';
import { tourism as tourismEn } from './en/appstore/storefront/tourism';
import { healthcare as healthcareEn } from './en/appstore/storefront/healthcare';
import { aihub as aihubEn } from './en/appstore/storefront/aihub';
import { expertsEn } from '@sdkwork/appstore-pc-markets/i18n';
import { skillsEn } from '@sdkwork/appstore-pc-markets/i18n';
import { mcpEn } from '@sdkwork/appstore-pc-markets/i18n';
import { demands as demandsEn } from './en/appstore/storefront/demands';
import { updates as updatesEn } from './en/appstore/storefront/updates';
import { search as searchEn } from './en/appstore/storefront/search';
import { charts as chartsEn } from './en/appstore/storefront/charts';
import { appDetail as appDetailEn } from './en/appstore/storefront/appDetail';
import { library as libraryEn } from './en/appstore/storefront/library';
import { wishlist as wishlistEn } from './en/appstore/storefront/wishlist';
import { userStore as userStoreEn } from './en/appstore/storefront/userStore';
import { category as categoryEn } from './en/appstore/storefront/category';
import { collection as collectionEn } from './en/appstore/storefront/collection';
import { events as eventsEn } from './en/appstore/storefront/events';
import { publisher as publisherEn } from './en/appstore/storefront/publisher';
import { consoleLocales as consoleLocalesEn } from './en/appstore/console/console';
import { install as installEn } from './en/appstore/system/install';
import { remix as remixEn } from './en/appstore/storefront/remix';
import { developerMarketEn } from '@sdkwork/appstore-pc-developer-market/i18n';

const zhCN = {
  // The developer-market bundles are flat documents keys (`api.title`, …) and
  // must live at the translation root, not inside a group object.
  ...developerMarketZhCN,
  nav: navZh,
  common: commonZh,
  discover: discoverZh,
  apps: appsZh,
  games: gamesZh,
  aiEval: aiEvalZh,
  eduExperiment: eduExperimentZh,
  tourism: tourismZh,
  healthcare: healthcareZh,
  aihub: aihubZh,
  experts: expertsZh,
  skills: skillsZh,
  mcp: mcpZh,
  demands: demandsZh,
  updates: updatesZh,
  search: searchZh,
  charts: chartsZh,
  appDetail: appDetailZh,
  library: libraryZh,
  wishlist: wishlistZh,
  userStore: userStoreZh,
  category: categoryZh,
  collection: collectionZh,
  events: eventsZh,
  publisher: publisherZh,
  console: consoleLocalesZh,
  install: installZh,
  remix: remixZh,
};

const enUS = {
  // The developer-market bundles are flat documents keys (`api.title`, …) and
  // must live at the translation root, not inside a group object.
  ...developerMarketEn,
  nav: navEn,
  common: commonEn,
  discover: discoverEn,
  apps: appsEn,
  games: gamesEn,
  aiEval: aiEvalEn,
  eduExperiment: eduExperimentEn,
  tourism: tourismEn,
  healthcare: healthcareEn,
  aihub: aihubEn,
  experts: expertsEn,
  skills: skillsEn,
  mcp: mcpEn,
  demands: demandsEn,
  updates: updatesEn,
  search: searchEn,
  charts: chartsEn,
  appDetail: appDetailEn,
  library: libraryEn,
  wishlist: wishlistEn,
  userStore: userStoreEn,
  category: categoryEn,
  collection: collectionEn,
  events: eventsEn,
  publisher: publisherEn,
  console: consoleLocalesEn,
  install: installEn,
  remix: remixEn,
};

/**
 * Bundled catalogs keyed by the canonical locale tags the negotiation returns.
 *
 * The English catalog is registered as `en-US`, not `en`: the operator console
 * registers its fragments under `zh-CN`/`en-US` (`I18N_SPEC.md` section 6.1), and
 * a language switch must resolve every registered fragment for the selected tag.
 */
export const appstorePcI18nResources: Resource = {
  'zh-CN': { translation: zhCN },
  'en-US': { translation: enUS },
};
