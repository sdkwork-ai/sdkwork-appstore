import type { AppstoreAdminI18nBundle } from '@sdkwork/appstore-pc-admin-core';

import { adminOperations as adminOperationsEnUS } from './en-US/appstore/admin/operations';
import { adminOperations as adminOperationsZhCN } from './zh-CN/appstore/admin/operations';

/** Fragment namespace owned by the operations capability. */
export const APPSTORE_ADMIN_OPERATIONS_I18N_NAMESPACE = 'adminOperations' as const;

/**
 * Locale bundle for the release/download capability.
 *
 * `en` is registered alongside `en-US` because the application runtime declares
 * its English active locale as `en`; authoring stays on the canonical BCP 47
 * tag required by `I18N_SPEC.md` §6.1.
 */
export const appstoreAdminOperationsI18nBundle: AppstoreAdminI18nBundle = {
  'zh-CN': { [APPSTORE_ADMIN_OPERATIONS_I18N_NAMESPACE]: adminOperationsZhCN },
  'en-US': { [APPSTORE_ADMIN_OPERATIONS_I18N_NAMESPACE]: adminOperationsEnUS },
  en: { [APPSTORE_ADMIN_OPERATIONS_I18N_NAMESPACE]: adminOperationsEnUS },
};

export { adminOperationsZhCN, adminOperationsEnUS };
