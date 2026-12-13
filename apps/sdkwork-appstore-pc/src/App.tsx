import { BrowserRouter } from 'react-router-dom'
import { I18nextProvider } from 'react-i18next'
import type { ComponentProps } from 'react'
import {
  ThemeProvider,
  InstallProvider,
  initializeAppstorePcI18n,
  i18n,
  resolveAppstorePcLocale,
} from '@sdkwork/appstore-pc-storefront'
import {
  createAppstorePcRuntime,
  resolveAppstorePcRuntimeConfig,
} from '@sdkwork/appstore-pc-runtime'
import { AppstorePcRoutes } from '@sdkwork/appstore-pc-embed'
import '@sdkwork/appstore-pc-embed/styles.css'

// Locale the i18n bootstrap negotiated from the host, the browser preference
// list, and the operating-system default (I18N_SPEC.md section 2). The runtime
// is created with it so the IAM SDK's `Accept-Language` and the sign-in screens
// speak the same language as the rendered copy (I18N_SPEC.md section 10).
const initialLocale = resolveAppstorePcLocale().locale

const runtime = createAppstorePcRuntime(
  resolveAppstorePcRuntimeConfig({ locale: initialLocale }),
  {
    // The standalone window never hard-redirects on a 401: the storefront
    // AuthGate owns sign-in at route level for protected prefixes, and the
    // anonymous-browsable marketplace pages (/experts, /skills, ...) must
    // render their own honest error state instead of bouncing into a
    // login↔page redirect loop when the catalog API rejects the anonymous
    // bootstrap token.
    sessionAuth: { shouldRedirectOnUnauthorized: () => false },
  },
)

/** Standalone SDKWork App Store PC application root. */
export default function App() {
  // The storefront i18n module owns a dedicated instance (not the i18next
  // module singleton), so every entry surface provides it explicitly —
  // components using useTranslation read the instance from context.
  initializeAppstorePcI18n()
  return (
    // The storefront owns this i18next instance; a linked second copy can make
    // the structural type nominal in development, so bind the runtime instance
    // explicitly to the provider's expected type.
    <I18nextProvider i18n={i18n as unknown as ComponentProps<typeof I18nextProvider>['i18n']}>
      <ThemeProvider>
        <InstallProvider session={runtime.session}>
          <BrowserRouter>
            <AppstorePcRoutes runtime={runtime} />
          </BrowserRouter>
        </InstallProvider>
      </ThemeProvider>
    </I18nextProvider>
  )
}
